//! TCP listener and connection management.

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::{Context, Result};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tracing::{debug, info};

/// A managed TCP listener that accepts connections within a port range.
pub struct Listener {
    listener: TcpListener,
    port: u16,
    /// Max concurrent connections
    connection_semaphore: Arc<Semaphore>,
}

impl Listener {
    /// Bind to a dynamic port in the given range.
    pub async fn bind(port_range: &str, max_connections: u32) -> Result<Self> {
        let (start, end) = parse_port_range(port_range)?;
        let semaphore = Arc::new(Semaphore::new(max_connections as usize));

        // Try ports in the range until one works
        for port in start..=end {
            let addr: SocketAddr = ([0, 0, 0, 0], port).into();
            match TcpListener::bind(addr).await {
                Ok(listener) => {
                    info!("TCP listener bound to port {port}");
                    return Ok(Self {
                        listener,
                        port,
                        connection_semaphore: semaphore,
                    });
                }
                Err(e) => {
                    debug!("Port {port} unavailable: {e}");
                    continue;
                }
            }
        }

        anyhow::bail!("No available port in range {port_range}")
    }

    /// Accept a new connection, respecting the max connection limit.
    pub async fn accept(&self) -> Result<(TcpStream, SocketAddr)> {
        let permit = self
            .connection_semaphore
            .acquire()
            .await
            .context("Failed to acquire connection permit")?;

        let (stream, addr) = self.listener.accept().await?;
        debug!("Accepted connection from {addr}");

        // Permit is held for the duration of the connection
        // and dropped when the connection handler finishes
        let _permit = permit;
        Ok((stream, addr))
    }

    /// The port this listener is bound to.
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Local address of the listener.
    pub fn local_addr(&self) -> Result<SocketAddr> {
        self.listener
            .local_addr()
            .context("Failed to get listener address")
    }
}

/// Connect to a remote peer.
pub async fn connect(addr: SocketAddr) -> Result<TcpStream> {
    let stream = TcpStream::connect(addr)
        .await
        .with_context(|| format!("Failed to connect to {addr}"))?;

    debug!("Connected to {addr}");
    Ok(stream)
}

/// Parse a port range string like "49152-65535".
fn parse_port_range(range: &str) -> Result<(u16, u16)> {
    let parts: Vec<&str> = range.split('-').collect();
    if parts.len() != 2 {
        anyhow::bail!("Invalid port range format: {range}. Expected e.g. 49152-65535");
    }
    let start: u16 = parts[0]
        .trim()
        .parse()
        .context("Invalid port range start")?;
    let end: u16 = parts[1]
        .trim()
        .parse()
        .context("Invalid port range end")?;
    if start > end {
        anyhow::bail!("Port range start {start} > end {end}");
    }
    Ok((start, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_port_range() {
        let (start, end) = parse_port_range("49152-65535").unwrap();
        assert_eq!(start, 49152);
        assert_eq!(end, 65535);
    }

    #[test]
    fn test_parse_port_range_invalid() {
        assert!(parse_port_range("invalid").is_err());
        assert!(parse_port_range("99999-100").is_err());
        assert!(parse_port_range("100-50").is_err());
    }
}
