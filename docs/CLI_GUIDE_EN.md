# Torrent-Chat CLI User Guide

A decentralized chat application with P2P file sharing capabilities.

## Table of Contents
- [Introduction](#introduction)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [Command Reference](#command-reference)
- [Usage Scenarios](#usage-scenarios)
- [Configuration](#configuration)
- [Troubleshooting](#troubleshooting)

## Introduction

Torrent-Chat is a decentralized chat system with integrated P2P file sharing. A central server handles member management and coordination, while actual file transfers occur through direct peer-to-peer connections.

### Key Features
- 🔐 **Secure Authentication**: One-time invite tokens + session key-based authentication
- 💬 **Real-time Chat**: Instant messaging to all group members
- 📁 **P2P File Sharing**: HTTP-based chunk transfer for large files
- 🔄 **Auto-reconnect**: Automatic session key storage for easy reconnection
- ❤️ **Heartbeat Monitoring**: 5-minute timeout for connection status management
- 👥 **Member Management**: Support up to 16 members per group

## Installation

### Prerequisites
- Rust 1.70 or higher
- Cargo

### Build

```bash
# Clone repository
git clone <repository-url>
cd torrent-chat

# Release build
cargo build --release

# Executable locations:
# - Server: target/release/torrent-chat-server
# - Client: target/release/torrent-chat
```

## Quick Start

### 1. Start Server

```bash
# Run server (default port 3000)
./target/release/torrent-chat-server
```

**Sample Output:**
```
INFO Starting torrent-chat server
INFO Group ID: af260ba5c7d5f9b83162a8c7350e77c1
INFO Server listening on 127.0.0.1:3000
```

### 2. Create Invite File

```bash
# Create invite file
torrent-chat invite
```

**Sample Output:**
```
Invite file created: invite_001.ryu
Share this file with members.
※ Single-use only. Can be used by one person.
```

### 3. Join Group

```bash
# Join with invite file
torrent-chat join --file invite_001.ryu
```

**Sample Output:**
```
✓ Welcome! Your nickname: #Mason
✓ Session key: 539dc220ec11015e684578f2c125c496980ff28803328ccfeefa84f1f7dcf158
✓ Session key saved for auto-reconnect
```

### 4. Share Files

```bash
# Share a file
torrent-chat share --file myfile.zip
```

**Sample Output:**
```
File shared: myfile.zip
P2P file server running on 0.0.0.0:4000
New file shared: myfile.zip (1.2 MB)
```

## Command Reference

### Server Commands

#### `host`
Host a server.

```bash
torrent-chat host [--port <PORT>]
```

**Options:**
- `--port <PORT>`: Server port (default: 3000)

**Example:**
```bash
torrent-chat host --port 8080
```

---

### Authentication Commands

#### `invite`
Create an invite file (.ryu) to invite new members.

```bash
torrent-chat invite
```

**Behavior:**
- Request token from server
- Generate invite file (invite_001.ryu)
- File contains server address, group ID, and one-time token

**Notes:**
- ⚠️ Invite files are single-use only
- ⚠️ Can be used by one person only
- ⚠️ Used tokens are immediately revoked

---

#### `join`
Join a group using an invite file.

```bash
torrent-chat join --file <FILE>
```

**Arguments:**
- `--file <FILE>`: Path to invite file (.ryu)

**Behavior:**
1. Read and parse invite file
2. Authenticate with server using token
3. Receive session key
4. Auto-save session key to `~/.torrent-chat.json`
5. Assign random nickname (e.g., #Mason)

**Example:**
```bash
torrent-chat join --file invite_001.ryu
```

---

#### `rejoin`
Reconnect using a session key.

```bash
torrent-chat rejoin --session <SESSION_KEY>
```

**Arguments:**
- `--session <SESSION_KEY>`: Previously issued session key

**Behavior:**
1. Re-authenticate with session key
2. Reconnect with existing nickname
3. Auto-save updated session key

**Example:**
```bash
torrent-chat rejoin --session 539dc220ec11015e684578f2c125c496...
```

**Tip:**
- Session keys are auto-saved to `~/.torrent-chat.json`
- Can be manually entered or loaded from saved key

---

### File Sharing Commands

#### `share`
Share a file or directory with the group.

```bash
# Share a file
torrent-chat share --file <FILE>

# Share all files in a directory
torrent-chat share --dir <DIRECTORY>
```

**Arguments:**
- `--file <FILE>`: Path to file to share
- `--dir <DIRECTORY>`: Path to directory to share

**Behavior:**
1. Start P2P file server (port 4000)
2. Generate and register file ID
3. Send file info to server (name, size, P2P address)
4. Notify group members of new shared file

**Examples:**
```bash
# Share single file
torrent-chat share --file document.pdf

# Share directory
torrent-chat share --dir ./photos
```

**Notes:**
- P2P file server runs in the background
- Must keep program running to serve files
- Port 4000 must be allowed in firewall

---

#### `list`
List all currently shared files.

```bash
torrent-chat list
```

**Sample Output:**
```
Shared Files
─────────────────────────────────────
[1] movie.mp4   1.5 GB   Peers: 3
[2] document.pdf   2.3 MB   Peers: 1
[3] photo.jpg   450.2 KB   Peers: 2
─────────────────────────────────────
```

**Information:**
- File name
- File size (auto-formatted: B/KB/MB/GB)
- Current peer count (members serving the file)

---

#### `download`
Download a shared file via P2P.

```bash
torrent-chat download --id <FILE_ID> [--output <DIRECTORY>]
```

**Arguments:**
- `--id <FILE_ID>`: ID of file to download
- `--output <DIRECTORY>`: Destination directory (default: ./downloads)

**Behavior:**
1. Query server for file info and peer list
2. Split file into 256KB chunks
3. Download each chunk from peers
4. Merge chunks and create file
5. Display real-time progress

**Examples:**
```bash
# Basic download
torrent-chat download --id a1b2c3d4...

# Specify output directory
torrent-chat download --id a1b2c3d4... --output ~/Downloads
```

**Sample Output:**
```
Downloading: movie.mp4
Size: 1.5 GB
Peers: 3 peer(s)
Starting P2P download from 3 peer(s)...

Progress: 45.2%
```

**Features:**
- Auto-retry with different peer on failure
- Memory-efficient chunk-based download
- Real-time progress display

---

### Chat Commands

#### `send`
Send a chat message to the group.

```bash
torrent-chat send --message <MESSAGE>
```

**Arguments:**
- `--message <MESSAGE>`: Message to send

**Example:**
```bash
torrent-chat send --message "Hello, everyone!"
```

**Notes:**
- Must be authenticated
- Broadcast to all connected members

---

#### `listen`
Listen for real-time chat messages from the group.

```bash
torrent-chat listen
```

**Behavior:**
1. Maintain WebSocket connection
2. Receive all messages in real-time
3. Send heartbeat every 4 minutes (keep-alive)

**Sample Output:**
```
[System] #Mason joined
[#Alice] Hello everyone!
[#Bob] Hi there!
[System] New file shared: document.pdf (2.3 MB)
```

**Exit:**
- Press `Ctrl+C` to exit

---

### Server Management Commands

#### `status`
Query current server status.

```bash
torrent-chat status
```

**Sample Output:**
```
Server Status
─────────────────────────────────────
  Total Members:     5
  Connected:         3
  Shared Files:      8
  Uptime:            3600s
─────────────────────────────────────
```

**Information:**
- **Total Members**: All members with sessions (max 16)
- **Connected**: Currently connected via WebSocket
- **Shared Files**: Number of currently shared files
- **Uptime**: Time since server start (seconds)

---

#### `members`
List all group members.

```bash
torrent-chat members
```

**Sample Output:**
```
Member List
─────────────────────────────────────
[1] #Mason  Connected  (127.0.0.1:56789)
[2] #Alice  Connected  (192.168.1.100:45123)
[3] #Bob    Disconnected  (192.168.1.101:45124)
─────────────────────────────────────
```

**Information:**
- Nickname
- Connection status (Connected/Disconnected)
- IP address and port

---

#### `stop`
Stop the server.

```bash
torrent-chat stop
```

**Behavior:**
1. Send shutdown notification to all clients
2. Execute graceful server shutdown
3. Clean up all connections

**Sample Output:**
```
✓ Server is shutting down...
```

**Notes:**
- Server shutdown permission required (currently all members)
- All sessions are invalidated after shutdown

---

## Usage Scenarios

### Scenario 1: Creating Your First Group

```bash
# 1. Start server
./target/release/torrent-chat-server

# 2. Create first invite
torrent-chat invite
# -> Creates invite_001.ryu

# 3. Join with invite file
torrent-chat join --file invite_001.ryu
# -> Session key issued and saved

# 4. Start listening for messages
torrent-chat listen
```

### Scenario 2: Inviting Other Members

```bash
# 1. Create new invite file
torrent-chat invite
# -> invite_001.ryu (or invite_002.ryu)

# 2. Share invite file with others
# (email, messenger, etc.)

# 3. They join with the file
torrent-chat join --file invite_001.ryu
```

### Scenario 3: File Sharing and Download

```bash
# === Member A (File Provider) ===

# 1. Share file
torrent-chat share --file big_movie.mp4
# -> P2P server starts (port 4000)

# 2. Keep running (to serve file)
torrent-chat listen


# === Member B (Downloader) ===

# 1. Check shared files
torrent-chat list

# 2. Download file
torrent-chat download --id <file_id> --output ~/Downloads

# 3. Download complete!
```

### Scenario 4: Reconnecting

```bash
# 1. Reconnect with previously saved session key
torrent-chat rejoin --session <your_session_key>

# Or check config file for session key
cat ~/.torrent-chat.json

# 2. Copy session key and reconnect
torrent-chat rejoin --session 539dc220ec11015e...
```

### Scenario 5: Sharing Entire Directory

```bash
# 1. Share directory with multiple files
torrent-chat share --dir ~/photos

# Output:
# Sharing files from directory: ~/photos
# ✓ Shared 25 files
```

## Configuration

### Configuration File

Settings are auto-saved to `~/.torrent-chat.json`.

```json
{
  "server_url": "ws://127.0.0.1:3000/ws",
  "session_key": "539dc220ec11015e684578f2c125c496980ff28803328ccfeefa84f1f7dcf158"
}
```

**Configuration Items:**
- `server_url`: WebSocket server address
- `session_key`: Auto-saved session key

### Port Configuration

| Purpose | Default Port | How to Change |
|---------|--------------|---------------|
| WebSocket Server | 3000 | `host --port <PORT>` |
| P2P File Server | 4000 | Code modification required |

### Firewall Configuration

Allow these ports for P2P file sharing:

```bash
# Linux (ufw)
sudo ufw allow 3000/tcp  # WebSocket
sudo ufw allow 4000/tcp  # P2P file server

# Windows Firewall
# Control Panel -> Firewall -> Advanced Settings -> Inbound Rules
# Allow ports 3000, 4000 TCP
```

## Troubleshooting

### Connection Failed

**Symptom:**
```
Error: Failed to connect to server
```

**Solution:**
1. Verify server is running
   ```bash
   # Check server logs
   ./target/release/torrent-chat-server
   ```

2. Verify server address is correct
   ```bash
   # Check config file
   cat ~/.torrent-chat.json
   ```

3. Check firewall
   ```bash
   # Verify port 3000 is open
   netstat -an | grep 3000
   ```

### Authentication Failed

**Symptom:**
```
Error: Authentication failed: Invalid or expired token
```

**Causes:**
- Invite file already used (single-use)
- Invite file expired
- Server restarted and tokens invalidated

**Solution:**
```bash
# Create new invite file
torrent-chat invite
```

### File Download Failed

**Symptom:**
```
Error: No peers available for this file
```

**Causes:**
- Member who shared the file is offline
- P2P file server is not running

**Solution:**
1. Verify file provider is online
2. Verify file provider is running P2P server
   ```bash
   # After sharing file, keep running
   torrent-chat share --file myfile.zip
   torrent-chat listen  # Or other command to maintain connection
   ```

### Heartbeat Timeout

**Symptom:**
```
WARN Heartbeat timeout for 127.0.0.1:56789, disconnecting
```

**Causes:**
- Client didn't send heartbeat for 5 minutes
- Network connection lost

**Solution:**
- Use `listen` command to maintain connection (auto-sends heartbeat)
- Or reconnect with `rejoin`

### Maximum Members Exceeded

**Symptom:**
```
Error: Maximum members reached
```

**Cause:**
- Group already has 16 members

**Solution:**
- Remove existing members (currently requires server restart)
- Or create new group

## Advanced Usage

### Adjust Log Level

```bash
# Enable debug logs
RUST_LOG=debug torrent-chat listen

# Module-specific logs
RUST_LOG=torrent_chat::client=debug torrent-chat listen
```

### Multi-Group Operation

```bash
# Group 1 (port 3000)
./target/release/torrent-chat-server &

# Group 2 (port 3001)
torrent-chat host --port 3001 &

# Join group 1
torrent-chat join --file group1_invite.ryu

# Join group 2
torrent-chat join --file group2_invite.ryu
```

### Script Automation

```bash
#!/bin/bash
# auto_share.sh - Watch directory and auto-share

watch_dir="$1"

while true; do
    for file in "$watch_dir"/*; do
        if [[ -f "$file" ]]; then
            torrent-chat share --file "$file"
        fi
    done
    sleep 60
done
```

## References

- [Server Architecture](./ARCHITECTURE.md) (Coming soon)
- [Protocol Specification](./PROTOCOL.md) (Coming soon)
- [Development Guide](./DEVELOPMENT.md) (Coming soon)

## License

This project is distributed under the MIT License.
