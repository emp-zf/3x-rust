#!/bin/sh
# 3x-rust entrypoint for container deployments.
# Initializes the database and generates the default sing-box config on first run.

set -e

echo "[3x-rust] Starting container image..."

# ---- Database initialization ----
if [ ! -f "${XUI_DATABASE_URL#sqlite://}" ]; then
    echo "[3x-rust] No database found, first-run initialization..."
fi

# ---- sing-box default config ----
if [ ! -f "${XUI_SINGBOX_CONFIG_PATH}/config.json" ]; then
    echo "[3x-rust] Creating default sing-box config..."
    mkdir -p "${XUI_SINGBOX_CONFIG_PATH}"
    cat > "${XUI_SINGBOX_CONFIG_PATH}/config.json" << 'EOF'
{
  "log": {
    "level": "info"
  },
  "inbounds": [],
  "outbounds": [
    { "type": "direct", "tag": "direct" },
    { "type": "block",  "tag": "block" }
  ],
  "route": {
    "rules": [],
    "final": "direct",
    "auto_detect_interface": true
  },
  "experimental": {
    "clash_api": {
      "external_controller": "127.0.0.1:9090",
      "external_ui": "",
      "secret": ""
    }
  }
}
EOF
fi

echo "[3x-rust] Starting panel..."
exec "$@"
