# Torrent-Chat

<div align="center">

**A decentralized chat application with P2P file sharing**

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[Features](#features) • [Quick Start](#quick-start) • [Documentation](#documentation) • [Architecture](#architecture)

</div>

---

## Overview

Torrent-Chat is a hybrid P2P chat system that combines centralized coordination with decentralized file sharing. It features secure authentication, real-time messaging, and efficient file transfer through direct peer-to-peer connections.

### Highlights

- 🔐 **Secure by Design**: One-time invite tokens + session-based authentication
- 💬 **Real-time Chat**: WebSocket-based instant messaging
- 📁 **P2P File Sharing**: Direct file transfer between peers with automatic failover
- 🔄 **Auto-reconnect**: Persistent session keys for seamless reconnection
- ❤️ **Connection Management**: Heartbeat monitoring with 5-minute timeout
- 👥 **Group Management**: Support up to 16 members per group

## Features

### Authentication & Security
- **One-time Invite System**: Secure `.ryu` invite files with single-use tokens
- **Session Management**: Automatic session key generation and persistence
- **Graceful Reconnection**: Rejoin with saved session keys

### Messaging
- **Real-time Chat**: Instant group messaging via WebSocket
- **System Notifications**: Automatic alerts for member joins/leaves and file sharing
- **Broadcast Support**: Messages delivered to all connected members

### File Sharing
- **HTTP-based P2P Transfer**: Direct file transfer between peers
- **Chunk-based Streaming**: 256KB chunks for memory efficiency
- **Multi-peer Download**: Automatic failover to alternative peers
- **Progress Tracking**: Real-time download progress display
- **Directory Sharing**: Share all files in a directory at once

### Connection Management
- **Heartbeat Protocol**: 4-minute client heartbeat, 5-minute server timeout
- **Automatic Cleanup**: Disconnected members automatically removed
- **Graceful Shutdown**: Clean server shutdown with client notifications

## Quick Start

### Installation

```bash
# Clone the repository
git clone <repository-url>
cd torrent-chat

# Build in release mode
cargo build --release
```

Binaries will be available at:
- Server: `target/release/torrent-chat-server` (or `.exe` on Windows)
- Client: `target/release/torrent-chat` (or `.exe` on Windows)

### Starting a Group

```bash
# Terminal 1: Start the server
./target/release/torrent-chat-server

# Terminal 2: Create an invite file
./target/release/torrent-chat invite
# Output: invite_001.ryu created

# Terminal 3: Join the group
./target/release/torrent-chat join --file invite_001.ryu
# Output: Session key saved, nickname assigned

# Terminal 3: Listen for messages
./target/release/torrent-chat listen
```

### Sharing Files

```bash
# Share a file
torrent-chat share --file movie.mp4

# Share a directory
torrent-chat share --dir ~/photos

# List shared files
torrent-chat list

# Download a file
torrent-chat download --id <file-id> --output ~/Downloads
```

## Documentation

- **[CLI User Guide (English)](./docs/CLI_GUIDE_EN.md)** - Comprehensive command reference
- **[CLI User Guide (한국어)](./docs/CLI_GUIDE_KR.md)** - 한국어 명령어 참조서
- **[Documentation Index](./docs/README.md)** - All available documentation

## Architecture

```
┌──────────────────────────────────────────────────┐
│             Central Server (Port 3000)           │
│  - Member authentication & management            │
│  - Message broadcasting                          │
│  - File metadata & peer tracking                 │
│  - Connection monitoring (Heartbeat)             │
└─────────────────┬────────────────────────────────┘
                  │
          ┌───────┴───────┐
          │   WebSocket   │
          └───────┬───────┘
                  │
     ┌────────────┼────────────┐
     │            │            │
┌────▼────┐  ┌───▼─────┐  ┌──▼──────┐
│ Peer A  │  │ Peer B  │  │ Peer C  │
│ (4000)  │  │ (4000)  │  │ (4000)  │
└────┬────┘  └────┬────┘  └────┬────┘
     │            │            │
     └────────────┼────────────┘
                  │
            P2P File Transfer
          (HTTP, 256KB chunks)
```

### Components

#### Server (`server/`)
- WebSocket handler for client connections
- Authentication system (token & session key)
- Member state management
- File metadata tracking
- Heartbeat monitoring
- Message broadcasting

#### Client (`cli/`)
- CLI interface for all operations
- WebSocket client for server communication
- P2P file server (HTTP, port 4000)
- File download client with chunk management
- Configuration persistence

#### API (`api/`)
- Shared types and protocols
- Authentication primitives (Token, SessionKey, Member)
- Message formats (Chat, System, Notification)
- File metadata (SharedFile, FileId)
- P2P transfer types (ChunkRequest, ChunkResponse)

## Project Structure

```
torrent-chat/
├── api/                 # Shared library
│   └── src/
│       └── core/
│           ├── auth/    # Authentication types
│           ├── chat/    # Message types
│           ├── file/    # File sharing types
│           └── p2p/     # P2P transfer types
├── server/              # Central server
│   └── src/
│       ├── handlers.rs  # WebSocket & HTTP handlers
│       ├── protocol.rs  # Protocol definitions
│       └── state.rs     # Server state management
├── cli/                 # Command-line client
│   └── src/
│       ├── client.rs    # WebSocket client
│       ├── commands.rs  # CLI command implementations
│       ├── download.rs  # P2P download client
│       └── file_server.rs # P2P file server
└── docs/                # Documentation
    ├── CLI_GUIDE_EN.md  # English CLI guide
    └── CLI_GUIDE_KR.md  # Korean CLI guide
```

## Technology Stack

- **Language**: Rust (Edition 2024)
- **Async Runtime**: [Tokio](https://tokio.rs/)
- **WebSocket**: [Axum](https://github.com/tokio-rs/axum) + [tokio-tungstenite](https://github.com/snapview/tokio-tungstenite)
- **Serialization**: [Serde](https://serde.rs/) + [bincode](https://github.com/bincode-org/bincode)
- **CLI**: [clap](https://github.com/clap-rs/clap)
- **HTTP Client**: [reqwest](https://github.com/seanmonstar/reqwest)
- **Logging**: [tracing](https://github.com/tokio-rs/tracing)

## Key Design Decisions

### Hybrid P2P Architecture
- **Central coordination** for simplicity and reliability
- **Direct P2P transfer** for efficiency and privacy
- Best of both worlds: easy peer discovery + fast file transfer

### HTTP-based File Transfer
- Simpler than libp2p implementation
- Better firewall/NAT compatibility
- Leverages existing HTTP infrastructure
- Easy to debug and monitor

### Chunk-based Streaming
- 256KB chunks for optimal memory usage
- Enables partial downloads and resume capability
- Allows concurrent multi-peer downloads
- Reduces memory footprint for large files

### Session-based Authentication
- One-time invite tokens prevent unauthorized access
- Persistent session keys enable seamless reconnection
- Automatic key rotation on each reconnection
- Maximum 16 members per group for quality control

## Commands at a Glance

| Command | Description |
|---------|-------------|
| `host` | Start a server |
| `invite` | Create an invite file |
| `join` | Join a group with invite file |
| `rejoin` | Reconnect with session key |
| `share` | Share a file or directory |
| `list` | List shared files |
| `download` | Download a file |
| `send` | Send a chat message |
| `listen` | Listen for messages |
| `status` | Show server status |
| `members` | List all members |
| `stop` | Stop the server |

For detailed usage, see [CLI Guide](./docs/CLI_GUIDE_EN.md).

## Development

### Prerequisites
- Rust 1.70+
- Cargo

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Run specific binary
cargo run --bin torrent-chat-server
cargo run --bin torrent-chat -- --help
```

### Testing

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_token_authentication
```

All tests pass (30 total):
- API: 22 tests (auth, chat, file, p2p)
- Server: 8 tests (state management, broadcasting, heartbeat)

## Roadmap

- [ ] Daemon mode for persistent file serving
- [ ] Multi-source download (download from multiple peers simultaneously)
- [ ] Chunk verification (checksums for integrity)
- [ ] Bandwidth limiting (QoS)
- [ ] NAT traversal (STUN/TURN)
- [ ] End-to-end encryption
- [ ] File search and filtering
- [ ] Member permissions and roles

## Contributing

Contributions are welcome! Please feel free to submit issues and pull requests.

### Areas for Improvement
1. Documentation (add more examples)
2. Test coverage (integration tests)
3. Error handling (more descriptive errors)
4. Performance optimization (concurrent downloads)
5. Security enhancements (E2E encryption)

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

Built with ❤️ using:
- [Tokio](https://tokio.rs/) - Async runtime
- [Axum](https://github.com/tokio-rs/axum) - Web framework
- [Serde](https://serde.rs/) - Serialization
- [Clap](https://github.com/clap-rs/clap) - CLI parsing

---

<div align="center">

**[Documentation](./docs)** • **[Issues](https://github.com/yourusername/torrent-chat/issues)** • **[Discussions](https://github.com/yourusername/torrent-chat/discussions)**

</div>
