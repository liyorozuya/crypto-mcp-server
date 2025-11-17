# Deployment Scripts

This directory contains deployment scripts and service configuration files for the Crypto MCP Server.

## Files

- **`deploy.sh`** - Main deployment script (Linux/macOS)
- **`crypto-mcp.service`** - Systemd service file for Linux
- **`com.crypto-mcp.plist`** - Launchd plist file for macOS

## Quick Start

### Automated Deployment

```bash
# Run the deployment script
./scripts/deploy.sh

# Or with environment variables
ETH_RPC_URL="https://eth.llamarpc.com" ./scripts/deploy.sh
```

### Manual Service Setup (Linux)

```bash
# Copy service file
sudo cp scripts/crypto-mcp.service /etc/systemd/system/

# Edit paths if needed
sudo nano /etc/systemd/system/crypto-mcp.service

# Reload systemd
sudo systemctl daemon-reload

# Start service
sudo systemctl start crypto-mcp

# Enable on boot
sudo systemctl enable crypto-mcp

# Check status
sudo systemctl status crypto-mcp

# View logs
sudo journalctl -u crypto-mcp -f
```

### Manual Service Setup (macOS)

```bash
# Copy plist file
cp scripts/com.crypto-mcp.plist ~/Library/LaunchAgents/

# Edit paths if needed
nano ~/Library/LaunchAgents/com.crypto-mcp.plist

# Load service
launchctl load ~/Library/LaunchAgents/com.crypto-mcp.plist

# Start service
launchctl start com.crypto-mcp

# Check status
launchctl list | grep crypto-mcp

# Unload service
launchctl unload ~/Library/LaunchAgents/com.crypto-mcp.plist
```

## Service Configuration

### Linux (systemd)

The service runs as user `crypto-mcp` with:
- Auto-restart on failure
- Logging to journald
- Resource limits (512MB memory)
- Security hardening (no new privileges, protected system)

**Before using the service file:**
1. Create the user: `sudo useradd -r -s /bin/false crypto-mcp`
2. Set ownership: `sudo chown -R crypto-mcp:crypto-mcp /opt/crypto-mcp`
3. Update paths in the service file if using a different deployment directory

### macOS (launchd)

The service runs as the current user with:
- Auto-restart on failure
- Logging to `/opt/crypto-mcp/logs/`
- Background process type

**Before using the plist file:**
1. Create logs directory: `mkdir -p /opt/crypto-mcp/logs`
2. Update paths in the plist file if using a different deployment directory

## Environment Variables

Set environment variables in:
- **Linux**: `/etc/systemd/system/crypto-mcp.service.d/env.conf` (create directory first)
- **macOS**: Edit the `EnvironmentVariables` section in the plist file

Or use a `.env` file in the working directory (requires dotenvy support).

## Troubleshooting

### Service won't start

1. Check logs:
   - Linux: `sudo journalctl -u crypto-mcp -n 50`
   - macOS: `tail -f /opt/crypto-mcp/logs/stderr.log`

2. Verify binary exists and is executable:
   ```bash
   ls -lh /opt/crypto-mcp/crypto_mcp
   ```

3. Test running manually:
   ```bash
   /opt/crypto-mcp/crypto_mcp
   ```

### Permission denied

- Ensure the binary is executable: `chmod +x /opt/crypto-mcp/crypto_mcp`
- Check file ownership matches the service user
- Verify working directory permissions

### Configuration not found

- Ensure `config.toml` exists in the working directory
- Or set environment variables (`ETH_RPC_URL`, etc.)
- Check the service file's `WorkingDirectory` setting

