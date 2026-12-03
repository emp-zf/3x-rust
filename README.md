# 3x-rust

**Lean Rust port of 3x-ui panel with sing-box proxy engine.**

Targets **0.25 vCPU / 0.5 GB RAM** container instances.

| Component | Language | Idle RSS | Under Load |
|---|---|---|---|
| Panel (Rust) | Rust | ~5-10 MB | ~10-15 MB |
| Proxy Engine (sing-box) | Go | ~20-30 MB | ~40-80 MB |
| **Total** | | **~25-40 MB** | **~50-95 MB** |

## Quick Start

### Docker Compose (recommended)

```bash
git clone https://github.com/emp-zf/3x-rust
cd 3x-rust

# Set a session secret
export XUI_SESSION_SECRET=$(openssl rand -hex 32)

# Build and start
docker compose up -d

# Open http://localhost:2053
```

### Docker CLI

```bash
docker run -d --restart unless-stopped \
  --name 3x-rust \
  -p 2053:2053 \
  -e XUI_SESSION_SECRET=$(openssl rand -hex 32) \
  -e XUI_LOG_LEVEL=info \
  -v xui-data:/var/lib/3x-rust \
  -v singbox-data:/var/lib/sing-box \
  --cpus=0.25 --memory=512M \
  --cap-add=NET_ADMIN \
  --cap-add=NET_BIND_SERVICE \
  --cap-add=NET_RAW \
  3x-rust:latest
```

### Build from source

```bash
cargo build --release
cp .env.example .env
# Edit .env with your settings
./target/release/3x-rust
```

## Container Deployment

### Azure Container Instances

```bash
# Build and push to Azure Container Registry
az acr build --registry myregistry --image 3x-rust:latest .

# Deploy to ACI
az container create \
  --resource-group mygroup \
  --name 3x-rust \
  --image myregistry.azurecr.io/3x-rust:latest \
  --cpu 0.25 --memory 0.5 \
  --ports 2053 \
  --environment-variables \
    XUI_SESSION_SECRET=$(openssl rand -hex 32) \
  --secure-environment-variables \
    XUI_SESSION_SECRET=your-secret \
  --volume-mount xui-data:/var/lib/3x-rust \
  --volume-mount singbox-data:/var/lib/sing-box
```

### Google Cloud Run

```bash
# Build and push to Artifact Registry
gcloud builds submit --tag gcr.io/myproject/3x-rust:latest

# Deploy to Cloud Run (note: Cloud Run requires HTTP-request-driven, sing-box needs background process)
gcloud run deploy 3x-rust \
  --image gcr.io/myproject/3x-rust:latest \
  --cpu=1 --memory=512Mi \
  --port=2053 \
  --set-env-vars="XUI_SESSION_SECRET=your-secret" \
  --allow-unauthenticated
```

> **Note**: Cloud Run kills containers when idle — sing-box background process will stop.
> Use **ACI**, **AWS ECS**, or **Google GKE** for persistent proxy services.

### AWS ECS / Fargate

```json
{
  "family": "3x-rust",
  "taskRoleArn": "arn:aws:iam::...",
  "executionRoleArn": "arn:aws:iam::...",
  "networkMode": "awsvpc",
  "containerDefinitions": [{
    "name": "3x-rust",
    "image": "your-registry/3x-rust:latest",
    "cpu": 256,
    "memoryReservation": 512,
    "portMappings": [{
      "containerPort": 2053,
      "protocol": "tcp"
    }],
    "linuxParameters": {
      "capabilities": {
        "add": ["NET_ADMIN", "NET_BIND_SERVICE", "NET_RAW"]
      }
    },
    "environment": [
      {"name": "XUI_SESSION_SECRET", "value": "your-secret"}
    ],
    "logConfiguration": {
      "logDriver": "awslogs",
      "options": {
        "awslogs-group": "/ecs/3x-rust",
        "awslogs-region": "us-east-1"
      }
    }
  }]
}
```

## Architecture

```
┌──────────────┐     ┌──────────────────────────────────┐
│  React SPA   │────▶│  Rust Panel (Axum, port 2053)    │
│  (embedded)  │     │  - Auth / Session                │
└──────────────┘     │  - Inbound/Client CRUD           │
                     │  - Config Generator              │
                     │  - Traffic Stats                 │
                     │  - WebSocket push                │
                     └────────┬─────────────────────────┘
                              │ child process
                              ▼
                     ┌──────────────────────────────────┐
                     │  sing-box (proxy engine)         │
                     │  VLESS · VMess · REALITY         │
                     │  Shadowsocks · Trojan · WG       │
                     │  Hysteria2 · TUIC · HTTP/SOCKS   │
                     └──────────────────────────────────┘
```

## Project Structure

```
src/
├── main.rs              # Entry point, CLI, graceful shutdown
├── config/              # Environment-based configuration
├── db/                  # SQLx models, queries, migrations
│   ├── models/          # User, Inbound, Client, Host, Setting
│   ├── queries/         # CRUD operations
│   └── migrations/      # SQL schema
├── web/                 # Axum HTTP server
│   ├── middleware/      # Auth, rate limiting
│   ├── routes/          # API handlers (~120 routes)
│   └── ws.rs            # WebSocket
├── proxy/               # sing-box integration
│   ├── supervisor.rs    # Process lifecycle
│   ├── config_gen.rs    # DB → sing-box JSON config
│   └── stats.rs         # Traffic stats collection
├── tgbot/               # Telegram bot (teloxide)
└── util/                # Cron, QR code, backup
```

## Resource Limits

The container is designed for **0.25 vCPU / 0.5 GB RAM**:

- **Memory**: 512 MB is comfortable for panel + sing-box + moderate traffic
- **CPU**: 0.25 vCPU is sufficient for panel operations and low-traffic proxy
- **Storage**: SQLite database is tiny; sing-box config is a few KB

## Configuration

All settings via `XUI_*` environment variables (see [.env.example](.env.example)):

| Variable | Default | Description |
|---|---|---|
| `XUI_DATABASE_URL` | `sqlite:///var/lib/3x-rust/data.db` | Database URL |
| `XUI_BIND_ADDR` | `0.0.0.0:2053` | Panel listen address |
| `XUI_SESSION_SECRET` | *(required)* | Session encryption key |
| `XUI_SINGBOX_BIN` | `/usr/local/bin/sing-box` | sing-box binary path |
| `XUI_SINGBOX_CONFIG_PATH` | `/var/lib/sing-box` | Config directory |
| `XUI_LOG_LEVEL` | `info` | Log level |
| `XUI_TELEGRAM_BOT_TOKEN` | *(optional)* | Telegram bot token |

## Status

**Early development** — scaffold complete, CRUD logic pending implementation.
