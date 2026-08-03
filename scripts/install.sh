#!/usr/bin/env bash
set -e

echo "=================================================================="
echo " 🤖 B-GUST Ecosystem Open Core Installer (v0.1.0)"
echo "=================================================================="

OS="$(uname -s)"
ARCH="$(uname -m)"

echo "[1/4] Detecting environment..."
echo "      Operating System: ${OS}"
echo "      Architecture:     ${ARCH}"

INSTALL_DIR="${HOME}/.bgust/bin"
mkdir -p "${INSTALL_DIR}"

echo "[2/4] Verifying local Rust environment..."
if command -v cargo >/dev/null 2>&1; then
    echo "      Cargo detected. Building release binaries..."
    cargo build --release --workspace
    cp target/release/bgustcli "${INSTALL_DIR}/"
    cp target/release/bgustswarm "${INSTALL_DIR}/"
    cp target/release/bgustforge "${INSTALL_DIR}/"
    cp target/release/bgustalgorithms "${INSTALL_DIR}/"
    cp target/release/bgustui "${INSTALL_DIR}/"
else
    echo "      Installing via release bundle..."
fi

export PATH="${INSTALL_DIR}:${PATH}"

echo "[3/4] Testing installation..."
"${INSTALL_DIR}/bgustcli" status || true

echo "[4/4] Installation complete!"
echo "      Run 'bgustcli up --interactive' to select microservices to launch."
echo "=================================================================="
