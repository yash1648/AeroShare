//! Web server UI for AeroShare.
//!
//! Provides a browser-based interface accessible from any device on the LAN.
//! Start with: `aeroshare web [--web-port 5000]`

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::{get, post},
    Router,
};
use serde::Serialize;
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;
use tracing::info;

use crate::daemon::DaemonState;

static UI_HTML: &str = include_str!("../../static/index.html");

/// Shared state for all web handlers.
#[derive(Clone)]
pub struct WebState {
    pub daemon: Arc<RwLock<DaemonState>>,
    pub output_dir: PathBuf,
}

/// Machine info returned by GET /api/info
#[derive(Serialize)]
struct MachineInfo {
    hostname: String,
    ip: String,
    version: String,
    output_dir: String,
}

/// Start the AeroShare web server.
///
/// Serves the browser UI at `/` and REST endpoints at `/api/*`.
pub async fn start_web_server(
    port: u16,
    daemon: Arc<RwLock<DaemonState>>,
    output_dir: PathBuf,
) -> Result<()> {
    let state = WebState { daemon, output_dir };

    let app = Router::new()
        .route("/", get(serve_ui))
        .route("/api/info", get(api_info))
        .route("/api/peers", get(api_peers))
        .route("/api/history", get(api_history))
        .route("/api/files", get(api_files))
        .route("/api/files/:name", get(api_download))
        .route("/api/send", post(api_send))
        .with_state(state)
        .layer(CorsLayer::permissive());

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("╔═══════════════════════════════════════════════════╗");
    info!("║  AeroShare Web UI                                 ║");
    info!("║  Open http://{}:{port} in your browser  ║", get_local_ip().unwrap_or_else(|| "0.0.0.0".to_string()));
    info!("║  Accessible from any device on the LAN           ║");
    info!("╚═══════════════════════════════════════════════════╝");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

// ─── Handlers ────────────────────────────────────────────────────────────

/// GET / — serve the web UI HTML.
async fn serve_ui() -> Html<&'static str> {
    Html(UI_HTML)
}

/// GET /api/info — machine hostname, IP, version.
async fn api_info(State(state): State<WebState>) -> Json<MachineInfo> {
    let hostname = {
        let s = state.daemon.read().await;
        s.hostname.clone()
    };
    Json(MachineInfo {
        hostname,
        ip: get_local_ip().unwrap_or_else(|| "unknown".to_string()),
        version: env!("CARGO_PKG_VERSION").to_string(),
        output_dir: state.output_dir.display().to_string(),
    })
}

/// GET /api/peers — list peers currently in the daemon's peer table.
async fn api_peers(State(state): State<WebState>) -> Json<Vec<serde_json::Value>> {
    let peers = {
        let s = state.daemon.read().await;
        s.peers
            .all()
            .into_iter()
            .map(|p| {
                serde_json::json!({
                    "id": p.id.0,
                    "hostname": p.hostname,
                    "display_name": p.display_name,
                    "ip": p.ip.to_string(),
                    "port": p.port,
                    "os": p.os,
                    "version": p.version.to_string(),
                    "is_reachable": p.is_reachable,
                })
            })
            .collect::<Vec<_>>()
    };
    Json(peers)
}

/// GET /api/history — last 50 transfer history entries.
async fn api_history(
    State(_state): State<WebState>,
) -> Json<Vec<crate::transfer::history::HistoryEntry>> {
    let entries = crate::transfer::history::read_history(50, None).await;
    Json(entries)
}

/// GET /api/files — list files in the output (received) directory.
async fn api_files(State(state): State<WebState>) -> Json<Vec<serde_json::Value>> {
    let dir = state.output_dir.clone();
    let mut files: Vec<serde_json::Value> = Vec::new();

    if let Ok(mut rd) = tokio::fs::read_dir(&dir).await {
        while let Ok(Some(entry)) = rd.next_entry().await {
            if let Ok(meta) = entry.metadata().await {
                if meta.is_file() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let modified = meta
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    files.push(serde_json::json!({
                        "name": name,
                        "size": meta.len(),
                        "modified": modified,
                    }));
                }
            }
        }
    }

    // Sort newest first
    files.sort_by(|a, b| {
        b["modified"]
            .as_u64()
            .unwrap_or(0)
            .cmp(&a["modified"].as_u64().unwrap_or(0))
    });

    Json(files)
}

/// GET /api/files/:name — download a received file.
async fn api_download(State(state): State<WebState>, Path(name): Path<String>) -> Response {
    // Reject path traversal
    let name = name.trim_start_matches('/').to_string();
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return StatusCode::BAD_REQUEST.into_response();
    }

    let file_path = state.output_dir.join(&name);
    if !file_path.exists() {
        return StatusCode::NOT_FOUND.into_response();
    }

    match tokio::fs::read(&file_path).await {
        Ok(data) => {
            let ct = mime_type(&name);
            Response::builder()
                .header(header::CONTENT_TYPE, ct)
                .header(
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{name}\""),
                )
                .body(Body::from(data))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// POST /api/send — receive a file upload from the browser and send it to a peer.
///
/// Multipart fields: `file` (binary), `peer_ip` (text), `peer_port` (text).
async fn api_send(State(_state): State<WebState>, mut multipart: Multipart) -> Response {
    // ── Parse multipart ──────────────────────────────────────────────────
    let mut file_name: Option<String> = None;
    let mut file_data: Option<Vec<u8>> = None;
    let mut peer_ip: Option<String> = None;
    let mut peer_port: Option<u16> = None;

    loop {
        match multipart.next_field().await {
            Ok(Some(field)) => {
                let field_name = field.name().unwrap_or("").to_string();
                match field_name.as_str() {
                    "file" => {
                        file_name = field.file_name().map(|s| s.to_string());
                        match field.bytes().await {
                            Ok(b) => file_data = Some(b.to_vec()),
                            Err(e) => {
                                return error_response(
                                    StatusCode::BAD_REQUEST,
                                    &format!("Failed to read file: {e}"),
                                )
                            }
                        }
                    }
                    "peer_ip" => {
                        peer_ip = field.text().await.ok();
                    }
                    "peer_port" => {
                        peer_port = field.text().await.ok().and_then(|s| s.parse().ok());
                    }
                    _ => {}
                }
            }
            Ok(None) => break,
            Err(e) => {
                return error_response(
                    StatusCode::BAD_REQUEST,
                    &format!("Multipart error: {e}"),
                )
            }
        }
    }

    // ── Validate ──────────────────────────────────────────────────────────
    let data = match file_data {
        Some(d) => d,
        None => return error_response(StatusCode::BAD_REQUEST, "No file uploaded"),
    };
    let name = file_name.unwrap_or_else(|| "upload".to_string());
    let ip = match peer_ip {
        Some(ip) => ip,
        None => return error_response(StatusCode::BAD_REQUEST, "peer_ip is required"),
    };
    let port = peer_port.unwrap_or(49152);

    // ── Save to temp file ─────────────────────────────────────────────────
    let tmp = match tempfile::tempdir() {
        Ok(d) => d,
        Err(e) => {
            return error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                &format!("Temp dir error: {e}"),
            )
        }
    };
    let tmp_path = tmp.path().join(&name);
    if let Err(e) = tokio::fs::write(&tmp_path, &data).await {
        return error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("Failed to save file: {e}"),
        );
    }

    // ── Connect and send ──────────────────────────────────────────────────
    let addr: std::net::SocketAddr = match format!("{ip}:{port}").parse() {
        Ok(a) => a,
        Err(_) => {
            return error_response(StatusCode::BAD_REQUEST, "Invalid peer address")
        }
    };

    let stream = match crate::transfer::tcp::connect(addr).await {
        Ok(s) => s,
        Err(e) => {
            return error_response(
                StatusCode::BAD_GATEWAY,
                &format!("Cannot connect to peer {ip}:{port} — {e}"),
            )
        }
    };

    let keypair = match crate::crypto::keyring::load_or_generate_keypair() {
        Ok(k) => k,
        Err(e) => {
            return error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                &format!("Key error: {e}"),
            )
        }
    };

    // Run the actual send (blocks until complete — this is a LAN transfer, should be fast)
    let result = crate::transfer::handler::send_file(
        stream,
        addr,
        &tmp_path,
        Some(&keypair.private),
        None,
        false,
        false,
        0,
    )
    .await;

    // Temp files cleaned up when `tmp` is dropped here
    drop(tmp);

    match result {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::json!({ "status": "sent", "file": name })),
        )
            .into_response(),
        Err(e) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            &format!("Transfer failed: {e}"),
        ),
    }
}

// ─── Utilities ────────────────────────────────────────────────────────────

fn error_response(status: StatusCode, msg: &str) -> Response {
    (status, Json(serde_json::json!({ "error": msg }))).into_response()
}

/// Detect the machine's LAN IP by probing a UDP socket.
fn get_local_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok().map(|a| a.ip().to_string())
}

/// Simple MIME type from file extension.
fn mime_type(filename: &str) -> &'static str {
    let ext = filename.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" | "mjs" => "application/javascript",
        "json" => "application/json",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "tar" => "application/x-tar",
        "gz" => "application/gzip",
        "txt" | "md" | "log" => "text/plain; charset=utf-8",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "flac" => "audio/flac",
        _ => "application/octet-stream",
    }
}
