# =============================================================================
# Stage 1: Build the Rust panel binary
# =============================================================================
FROM rust:bookworm AS builder

RUN apt-get update -qq && apt-get install -y -qq pkg-config libssl-dev

WORKDIR /app

COPY Cargo.toml Cargo.lock* ./
COPY src/ ./src/

RUN cargo build --release && \
    cp target/release/3x-rust /3x-rust

# =============================================================================
# Stage 2: Download sing-box binary
# =============================================================================
FROM alpine:3.20 AS singbox-download

ARG TARGETARCH
ARG SINGBOX_VERSION=1.11.0

RUN apk add --no-cache curl tar binutils

RUN ARCH="${TARGETARCH:-$(uname -m)}" && \
    case "$ARCH" in \
        x86_64|amd64)  ARCH="amd64" ;; \
        aarch64|arm64)  ARCH="arm64" ;; \
        armv7l|arm)     ARCH="armv7" ;; \
        *) echo "Unsupported arch: $ARCH"; exit 1 ;; \
    esac && \
    curl -fsSL "https://github.com/SagerNet/sing-box/releases/download/v${SINGBOX_VERSION}/sing-box-${SINGBOX_VERSION}-linux-${ARCH}.tar.gz" \
      -o /sing-box.tar.gz && \
    tar xzf /sing-box.tar.gz && \
    cp "sing-box-${SINGBOX_VERSION}-linux-${ARCH}/sing-box" /sing-box && \
    strip /sing-box && \
    rm -rf "sing-box-${SINGBOX_VERSION}-linux-${ARCH}" /sing-box.tar.gz

# =============================================================================
# Stage 3: Minimal runtime image
# =============================================================================
FROM debian:bookworm-slim

RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends \
    ca-certificates tzdata libcap2-bin wget && \
    rm -rf /var/lib/apt/lists/*

COPY --from=builder /3x-rust /usr/local/bin/3x-rust
COPY --from=singbox-download /sing-box /usr/local/bin/sing-box

RUN mkdir -p /var/lib/3x-rust /var/lib/sing-box /etc/sing-box && \
    useradd -m -d /var/lib/3x-rust xui && \
    chown -R xui:xui /var/lib/3x-rust /var/lib/sing-box /etc/sing-box && \
    setcap 'cap_net_admin,cap_net_bind_service,cap_net_raw+eip' /usr/local/bin/sing-box

COPY docker/entrypoint.sh /entrypoint.sh
RUN chmod +x /entrypoint.sh

EXPOSE 2053 443 80
VOLUME ["/var/lib/3x-rust", "/var/lib/sing-box"]

USER xui
WORKDIR /var/lib/3x-rust

ENV XUI_DATABASE_URL=sqlite:///var/lib/3x-rust/data.db
ENV XUI_SINGBOX_BIN=/usr/local/bin/sing-box
ENV XUI_SINGBOX_CONFIG_PATH=/var/lib/sing-box
ENV XUI_SINGBOX_API_ADDR=127.0.0.1:9090
ENV XUI_BIND_ADDR=0.0.0.0:2053
ENV XUI_LOG_LEVEL=info

ENTRYPOINT ["/entrypoint.sh"]
CMD ["3x-rust"]
