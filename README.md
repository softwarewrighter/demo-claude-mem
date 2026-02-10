# demo-claude-mem

A demonstration Rust project showcasing a CLI with an Axum HTTP server and Yew WebAssembly UI. This project was built using Claude Code CLI with the [claude-mem](https://github.com/thedotmack/claude-mem) MCP server for persistent memory across sessions.

## Features

- **Axum 0.8 HTTP Server** - REST API with health endpoint
- **Yew 0.21 WASM Frontend** - Reactive UI compiled to WebAssembly
- **Health Monitoring** - Real-time server status with auto-refresh
- **CLI Interface** - Configurable port and static file directory

## Quick Start

```bash
# Check development environment
./scripts/check-setup.sh

# Build everything (WASM + server)
./scripts/build-all.sh

# Start the server
./target/release/server --port 8080

# Open http://localhost:8080 in your browser
```

## API Endpoints

### GET /api/health

Returns server health information:

```json
{
  "status": "healthy",
  "uptime_seconds": 12345,
  "uptime_human": "3h 25m 45s",
  "server_start": "2026-02-10T13:00:00Z"
}
```

## Project Structure

```
demo-claude-mem/
|-- Cargo.toml              # Workspace root
|-- server/                 # Axum HTTP server crate
|   |-- src/
|   |   |-- main.rs         # CLI entry point
|   |   |-- lib.rs          # Library with format_duration
|   |   |-- api/health.rs   # Health endpoint handler
|   |   |-- server.rs       # Router configuration
|   |   |-- state.rs        # AppState with uptime tracking
|-- wasm-ui/                # Yew frontend crate
|   |-- src/
|   |   |-- lib.rs          # App component
|   |   |-- components/     # UI components
|   |   |-- api/client.rs   # REST client
|   |-- index.html          # HTML shell
|-- scripts/                # Build and dev scripts
|-- static/                 # Built WASM files (generated)
```

## Development

### Prerequisites

- Rust toolchain (rustup)
- wasm-pack (`cargo install wasm-pack`)
- wasm32-unknown-unknown target (`rustup target add wasm32-unknown-unknown`)

### Commands

```bash
# Run tests
cargo test

# Run clippy
cargo clippy --all-targets --all-features -- -D warnings

# Format code
cargo fmt --all

# Development server
./scripts/run-dev.sh 8080
```

## Built With Claude Code + claude-mem

This project was developed using [Claude Code CLI](https://claude.ai/claude-code) with the [claude-mem](https://github.com/thedotmack/claude-mem) MCP server installed. claude-mem provides persistent memory across Claude Code sessions, enabling:

- **Cross-session context** - Claude remembers decisions, architecture choices, and learnings from previous sessions
- **Semantic search** - Query past observations and decisions using natural language
- **Development continuity** - Resume complex multi-session projects without re-explaining context

The claude-mem server was instrumental in maintaining context during the TDD implementation of this project, tracking architectural decisions like the Axum-Yew workspace structure, and preserving learnings about Rust edition compatibility and sw-checklist requirements.

### Installing claude-mem for Claude Code

```bash
# Add to your Claude Code MCP configuration
claude mcp add claude-mem -- npx -y @anthropic/claude-mem
```

See [claude-mem documentation](https://github.com/thedotmack/claude-mem) for full setup instructions.

## License

MIT License - see [LICENSE](LICENSE) for details.

Copyright (c) 2026 Michael A Wright
