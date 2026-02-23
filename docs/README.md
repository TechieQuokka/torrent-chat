# Torrent-Chat Documentation

Welcome to the Torrent-Chat documentation!

## Available Documentation

### User Guides
- **[CLI User Guide (Korean)](./CLI_GUIDE_KR.md)** - 한국어 CLI 사용 가이드
- **[CLI User Guide (English)](./CLI_GUIDE_EN.md)** - English CLI User Guide

### Coming Soon
- **Architecture Documentation** - System architecture and design decisions
- **Protocol Specification** - Message protocol and data formats
- **Development Guide** - Contributing and development setup
- **API Reference** - API documentation for library usage

## Quick Links

### Getting Started
1. [Installation Guide](./CLI_GUIDE_EN.md#installation)
2. [Quick Start Tutorial](./CLI_GUIDE_EN.md#quick-start)
3. [Command Reference](./CLI_GUIDE_EN.md#command-reference)

### Common Tasks
- [Creating a Group](./CLI_GUIDE_EN.md#scenario-1-creating-your-first-group)
- [Sharing Files](./CLI_GUIDE_EN.md#scenario-3-file-sharing-and-download)
- [Troubleshooting](./CLI_GUIDE_EN.md#troubleshooting)

## Project Overview

Torrent-Chat is a decentralized chat application with P2P file sharing capabilities. It combines:

- **Secure Authentication**: Token-based invite system with session management
- **Real-time Chat**: WebSocket-based group messaging
- **P2P File Transfer**: HTTP-based chunk transfer with automatic peer discovery
- **Automatic Reconnection**: Session key persistence for seamless reconnects
- **Connection Management**: Heartbeat monitoring with 5-minute timeout

## Architecture Highlights

```
┌─────────────────┐
│  Central Server │  ← Manages members, coordinates P2P
│   (Port 3000)   │
└────────┬────────┘
         │
    ┌────┴────┐
    │ WebSocket│
    └────┬────┘
         │
    ┌────┴────────────────┐
    │                     │
┌───▼────┐          ┌────▼───┐
│ Peer A │◄────────►│ Peer B │  ← Direct P2P file transfer
│(Port   │  HTTP    │(Port   │     (Port 4000)
│ 4000)  │          │ 4000)  │
└────────┘          └────────┘
```

## Technology Stack

- **Language**: Rust (Edition 2024)
- **Async Runtime**: Tokio
- **WebSocket**: Axum + tokio-tungstenite
- **Serialization**: Serde + bincode
- **P2P Transfer**: HTTP-based chunk streaming
- **Logging**: Tracing

## Key Features

### 🔐 Security
- One-time invite tokens
- Session-based authentication
- Automatic session key rotation

### 💬 Messaging
- Real-time group chat
- System notifications
- Broadcast messaging

### 📁 File Sharing
- Chunk-based transfer (256KB chunks)
- Multi-peer download support
- Automatic peer failover
- Progress tracking

### 🔄 Reliability
- Automatic reconnection
- Heartbeat monitoring (5-minute timeout)
- Graceful shutdown

## Contributing

Documentation contributions are welcome! Please feel free to:

1. Report errors or unclear sections
2. Suggest improvements
3. Add examples and use cases
4. Translate to other languages

## License

This project is distributed under the MIT License.
