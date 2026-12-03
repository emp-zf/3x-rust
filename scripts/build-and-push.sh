#!/bin/sh
# Build and push the container image to a registry.
# Usage: ./scripts/build-and-push.sh [registry-url] [tag]
#
# Examples:
#   ./scripts/build-and-push.sh                          # local build only
#   ./scripts/build-and-push.sh ghcr.io/emp-zf/3x-rust   # push to GitHub Container Registry
#   ./scripts/build-and-push.sh myregistry.io/3x-rust     # push to custom registry

set -e

REGISTRY="${1:-3x-rust}"
TAG="${2:-latest}"
PLATFORMS="${3:-linux/amd64,linux/arm64}"

echo "Building 3x-rust image for platforms: ${PLATFORMS}"

if [ "${REGISTRY}" != "3x-rust" ]; then
    # Multi-arch build with push
    docker buildx build \
        --platform "${PLATFORMS}" \
        --tag "${REGISTRY}:${TAG}" \
        --push \
        .
    echo "Pushed ${REGISTRY}:${TAG}"
else
    # Local single-arch build
    docker build \
        --tag "${REGISTRY}:${TAG}" \
        .
    echo "Built ${REGISTRY}:${TAG} locally"
fi

echo ""
echo "Run locally:"
echo "  docker compose up -d"
echo ""
echo "Run directly:"
echo "  docker run -d --restart unless-stopped \\"
echo "    --name 3x-rust \\"
echo "    -p 2053:2053 \\"
echo "    -v xui-data:/var/lib/3x-rust \\"
echo "    -v singbox-data:/var/lib/sing-box \\"
echo "    --cpus=0.25 --memory=512M \\"
echo "    --cap-add=NET_ADMIN --cap-add=NET_BIND_SERVICE --cap-add=NET_RAW \\"
echo "    ${REGISTRY}:${TAG}"
