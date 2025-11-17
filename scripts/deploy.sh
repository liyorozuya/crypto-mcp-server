#!/bin/bash

# Crypto MCP Server Deployment Script
# This script automates the build and deployment process

set -e  # Exit on error

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
PROJECT_NAME="crypto-mcp"
BINARY_NAME="crypto_mcp"
DEPLOY_DIR="/opt/${PROJECT_NAME}"
SERVICE_NAME="${PROJECT_NAME}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Functions
print_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

check_command() {
    if ! command -v "$1" &> /dev/null; then
        print_error "$1 is not installed. Please install it first."
        exit 1
    fi
}

# Check prerequisites
print_info "Checking prerequisites..."

check_command "cargo"
check_command "rustc"

RUST_VERSION=$(rustc --version | cut -d' ' -f2)
print_success "Rust ${RUST_VERSION} found"

# Detect OS
if [[ "$OSTYPE" == "linux-gnu"* ]]; then
    OS="linux"
    SERVICE_MANAGER="systemd"
elif [[ "$OSTYPE" == "darwin"* ]]; then
    OS="macos"
    SERVICE_MANAGER="launchd"
else
    print_warning "Unknown OS: $OSTYPE. Continuing with generic deployment..."
    OS="unknown"
    SERVICE_MANAGER="none"
fi

print_info "Detected OS: ${OS}"

# Build the project
print_info "Building release binary..."
cd "${PROJECT_ROOT}"

if cargo build --release; then
    print_success "Build completed successfully"
else
    print_error "Build failed"
    exit 1
fi

BINARY_PATH="${PROJECT_ROOT}/target/release/${BINARY_NAME}"

if [ ! -f "${BINARY_PATH}" ]; then
    print_error "Binary not found at ${BINARY_PATH}"
    exit 1
fi

BINARY_SIZE=$(du -h "${BINARY_PATH}" | cut -f1)
print_success "Binary built: ${BINARY_PATH} (${BINARY_SIZE})"

# Create deployment directory
print_info "Creating deployment directory..."
if [ "$EUID" -eq 0 ]; then
    mkdir -p "${DEPLOY_DIR}"
    DEPLOY_AS_ROOT=true
else
    print_warning "Not running as root. Using local deployment directory: ${PROJECT_ROOT}/deploy"
    DEPLOY_DIR="${PROJECT_ROOT}/deploy"
    mkdir -p "${DEPLOY_DIR}"
    DEPLOY_AS_ROOT=false
fi

# Copy files
print_info "Copying files to deployment directory..."
cp "${BINARY_PATH}" "${DEPLOY_DIR}/${BINARY_NAME}"
chmod +x "${DEPLOY_DIR}/${BINARY_NAME}"

# Copy config file if it doesn't exist
if [ ! -f "${DEPLOY_DIR}/config.toml" ]; then
    if [ -f "${PROJECT_ROOT}/config.toml.example" ]; then
        cp "${PROJECT_ROOT}/config.toml.example" "${DEPLOY_DIR}/config.toml"
        print_info "Created config.toml from example. Please edit it with your settings."
    fi
else
    print_info "config.toml already exists, skipping copy"
fi

# Setup service (if running as root)
if [ "$DEPLOY_AS_ROOT" = true ]; then
    print_info "Setting up service..."
    
    if [ "$OS" = "linux" ] && [ -d "/etc/systemd/system" ]; then
        # Linux systemd
        SERVICE_FILE="/etc/systemd/system/${SERVICE_NAME}.service"
        cp "${SCRIPT_DIR}/crypto-mcp.service" "${SERVICE_FILE}"
        
        # Update paths in service file
        sed -i "s|ExecStart=.*|ExecStart=${DEPLOY_DIR}/${BINARY_NAME}|g" "${SERVICE_FILE}"
        sed -i "s|WorkingDirectory=.*|WorkingDirectory=${DEPLOY_DIR}|g" "${SERVICE_FILE}"
        
        systemctl daemon-reload
        print_success "Systemd service installed: ${SERVICE_FILE}"
        print_info "To start the service: sudo systemctl start ${SERVICE_NAME}"
        print_info "To enable on boot: sudo systemctl enable ${SERVICE_NAME}"
        
    elif [ "$OS" = "macos" ]; then
        # macOS launchd
        PLIST_FILE="${HOME}/Library/LaunchAgents/com.${PROJECT_NAME}.plist"
        cp "${SCRIPT_DIR}/com.crypto-mcp.plist" "${PLIST_FILE}"
        
        # Update paths in plist file
        sed -i '' "s|/opt/crypto-mcp|${DEPLOY_DIR}|g" "${PLIST_FILE}"
        
        print_success "Launchd plist installed: ${PLIST_FILE}"
        print_info "To load the service: launchctl load ${PLIST_FILE}"
        print_info "To start the service: launchctl start com.${PROJECT_NAME}"
    fi
else
    print_warning "Not running as root. Skipping service setup."
    print_info "To set up as a service, run this script with sudo"
fi

# Environment variables
print_info "Checking environment variables..."
if [ -z "$ETH_RPC_URL" ]; then
    print_warning "ETH_RPC_URL is not set. Please set it before running:"
    print_info "  export ETH_RPC_URL='https://eth.llamarpc.com'"
else
    print_success "ETH_RPC_URL is set"
fi

# Summary
echo ""
print_success "Deployment completed!"
echo ""
echo "Deployment Summary:"
echo "  Binary: ${DEPLOY_DIR}/${BINARY_NAME}"
echo "  Config: ${DEPLOY_DIR}/config.toml"
echo "  OS: ${OS}"
echo ""
echo "To run the server:"
echo "  ${DEPLOY_DIR}/${BINARY_NAME}"
echo ""
if [ "$DEPLOY_AS_ROOT" = true ] && [ "$OS" = "linux" ]; then
    echo "To manage the service:"
    echo "  sudo systemctl start ${SERVICE_NAME}"
    echo "  sudo systemctl stop ${SERVICE_NAME}"
    echo "  sudo systemctl status ${SERVICE_NAME}"
    echo "  sudo journalctl -u ${SERVICE_NAME} -f"
elif [ "$DEPLOY_AS_ROOT" = false ]; then
    echo "Note: Run with sudo to install as a system service"
fi

