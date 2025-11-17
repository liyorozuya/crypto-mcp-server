#!/bin/bash

# Crypto MCP Server Source Code Packaging Script
# This script packages the source code for distribution

set -e  # Exit on error

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
PROJECT_NAME="crypto-mcp"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
VERSION=$(grep "^version" "${PROJECT_ROOT}/Cargo.toml" | cut -d'"' -f2)
PACKAGE_NAME="${PROJECT_NAME}-${VERSION}-source"
BUILD_DIR="${PROJECT_ROOT}/dist"
PACKAGE_DIR="${BUILD_DIR}/${PACKAGE_NAME}"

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

# Clean previous builds
print_info "Cleaning previous builds..."
rm -rf "${BUILD_DIR}"
mkdir -p "${PACKAGE_DIR}"

# Copy source files
print_info "Copying source files..."

# Copy source code
cp -r "${PROJECT_ROOT}/src" "${PACKAGE_DIR}/"

# Copy configuration files
cp "${PROJECT_ROOT}/Cargo.toml" "${PACKAGE_DIR}/"
cp "${PROJECT_ROOT}/Cargo.lock" "${PACKAGE_DIR}/" 2>/dev/null || print_warning "Cargo.lock not found, skipping"
cp "${PROJECT_ROOT}/config.toml.example" "${PACKAGE_DIR}/" 2>/dev/null || print_warning "config.toml.example not found, skipping"

# Copy documentation
if [ -f "${PROJECT_ROOT}/README.md" ]; then
    cp "${PROJECT_ROOT}/README.md" "${PACKAGE_DIR}/"
fi

# Copy scripts directory
if [ -d "${PROJECT_ROOT}/scripts" ]; then
    cp -r "${PROJECT_ROOT}/scripts" "${PACKAGE_DIR}/"
fi

# Copy Dockerfile if exists
if [ -f "${PROJECT_ROOT}/Dockerfile" ]; then
    cp "${PROJECT_ROOT}/Dockerfile" "${PACKAGE_DIR}/"
fi

# Create .gitignore if it doesn't exist in package
if [ -f "${PROJECT_ROOT}/.gitignore" ]; then
    cp "${PROJECT_ROOT}/.gitignore" "${PACKAGE_DIR}/"
fi

# Create package info file
cat > "${PACKAGE_DIR}/PACKAGE_INFO.txt" << EOF
Crypto MCP Server - Source Code Package
=======================================

Version: ${VERSION}
Package Date: $(date -u +"%Y-%m-%d %H:%M:%S UTC")

Contents:
- src/ - Source code
- Cargo.toml - Rust project configuration
- Cargo.lock - Dependency lock file
- config.toml.example - Configuration template
- README.md - Project documentation
- scripts/ - Deployment and service scripts
- Dockerfile - Docker container configuration

Build Instructions:
1. Install Rust: https://rustup.rs/
2. Build: cargo build --release
3. Run: cargo run
4. See README.md for detailed instructions

Requirements:
- Rust 1.78+ (edition 2024)
- Network access to Ethereum RPC endpoint
EOF

# Create compressed archive
print_info "Creating compressed archive..."
cd "${BUILD_DIR}"

# Create tar.gz archive
if command -v tar &> /dev/null; then
    tar -czf "${PACKAGE_NAME}.tar.gz" "${PACKAGE_NAME}"
    ARCHIVE_SIZE=$(du -h "${PACKAGE_NAME}.tar.gz" | cut -f1)
    print_success "Created archive: ${BUILD_DIR}/${PACKAGE_NAME}.tar.gz (${ARCHIVE_SIZE})"
fi

# Create zip archive (if zip is available)
if command -v zip &> /dev/null; then
    zip -r "${PACKAGE_NAME}.zip" "${PACKAGE_NAME}" > /dev/null
    ZIP_SIZE=$(du -h "${PACKAGE_NAME}.zip" | cut -f1)
    print_success "Created archive: ${BUILD_DIR}/${PACKAGE_NAME}.zip (${ZIP_SIZE})"
fi

# Create checksums
print_info "Generating checksums..."
cd "${BUILD_DIR}"

if [ -f "${PACKAGE_NAME}.tar.gz" ]; then
    if command -v shasum &> /dev/null; then
        shasum -a 256 "${PACKAGE_NAME}.tar.gz" > "${PACKAGE_NAME}.tar.gz.sha256"
        print_success "Created checksum: ${PACKAGE_NAME}.tar.gz.sha256"
    elif command -v sha256sum &> /dev/null; then
        sha256sum "${PACKAGE_NAME}.tar.gz" > "${PACKAGE_NAME}.tar.gz.sha256"
        print_success "Created checksum: ${PACKAGE_NAME}.tar.gz.sha256"
    fi
fi

if [ -f "${PACKAGE_NAME}.zip" ]; then
    if command -v shasum &> /dev/null; then
        shasum -a 256 "${PACKAGE_NAME}.zip" > "${PACKAGE_NAME}.zip.sha256"
        print_success "Created checksum: ${PACKAGE_NAME}.zip.sha256"
    elif command -v sha256sum &> /dev/null; then
        sha256sum "${PACKAGE_NAME}.zip" > "${PACKAGE_NAME}.zip.sha256"
        print_success "Created checksum: ${PACKAGE_NAME}.zip.sha256"
    fi
fi

# Summary
echo ""
print_success "Packaging completed!"
echo ""
echo "Package Summary:"
echo "  Version: ${VERSION}"
echo "  Package Type: Source Code"
echo "  Package Directory: ${PACKAGE_DIR}"
echo ""
echo "Created files in ${BUILD_DIR}:"
ls -lh "${BUILD_DIR}" | grep -E "\.(tar\.gz|zip|sha256)$" | awk '{print "  " $9 " (" $5 ")"}'
echo ""
echo "Package contents:"
echo "  - Source code (src/)"
echo "  - Configuration files (Cargo.toml, config.toml.example)"
echo "  - Documentation (README.md)"
echo "  - Scripts (scripts/)"
echo "  - Dockerfile"
echo ""
echo "To extract:"
echo "  cd ${BUILD_DIR}"
echo "  tar -xzf ${PACKAGE_NAME}.tar.gz"
echo "  # or"
echo "  unzip ${PACKAGE_NAME}.zip"
