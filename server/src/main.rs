use clap::Parser;
use server_lib::{server::create_router, state::AppState};
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

const VERSION_INFO: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "\nCopyright: (c) 2026 Michael A Wright",
    "\nLicense: MIT",
    "\nRepository: https://github.com/softwarewrighter/demo-claude-mem",
    "\nBuild Host: ",
    env!("BUILD_HOST"),
    "\nBuild Commit: ",
    env!("BUILD_COMMIT"),
    "\nBuild Time: ",
    env!("BUILD_TIME"),
);

const LONG_ABOUT: &str = "\
HTTP server with Yew WASM UI

Starts an HTTP server that serves a REST API and static WASM files.
The /api/health endpoint returns server health and uptime information.

AI CODING AGENT INSTRUCTIONS:

This server provides a health monitoring interface. To use:

1. Build the WASM UI first: ./scripts/build-all.sh
2. Start the server: server --port 8080
3. Open http://localhost:8080 in a browser
4. The UI auto-refreshes health status every 5 seconds

API Endpoints:
  GET /api/health - Returns JSON with status, uptime, and start time

Example:
  curl http://localhost:8080/api/health";

#[derive(Parser, Debug)]
#[command(name = "server")]
#[command(version = VERSION_INFO)]
#[command(about = "HTTP server with Yew WASM UI")]
#[command(long_about = LONG_ABOUT)]
struct Args {
    /// Port to listen on
    #[arg(short, long, default_value = "8080")]
    port: u16,

    /// Directory containing static files
    #[arg(short, long, default_value = "static")]
    static_dir: String,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let args = Args::parse();
    let state = Arc::new(AppState::new());
    let app = create_router(state, &args.static_dir);

    let addr = format!("0.0.0.0:{}", args.port);
    tracing::info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parses_default_port() {
        let args = Args::parse_from(["server"]);
        assert_eq!(args.port, 8080);
    }

    #[test]
    fn test_cli_parses_custom_port() {
        let args = Args::parse_from(["server", "--port", "3000"]);
        assert_eq!(args.port, 3000);
    }

    #[test]
    fn test_cli_parses_static_dir() {
        let args = Args::parse_from(["server", "--static-dir", "/var/www"]);
        assert_eq!(args.static_dir, "/var/www");
    }
}
