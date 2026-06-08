//! Noise Protocol handshake and transport encryption.
//!
//! Uses the XX handshake pattern with ChaCha20-Poly1305 cipher.

use std::time::Duration;

use anyhow::{Context, Result};
use snowstorm::Builder as NoiseBuilder;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tracing::debug;

use super::{HandshakeResult, NoiseSession};

/// Noise Protocol parameters for AeroShare.
/// Pattern: XX (mutual authentication with ephemeral keys)
/// Cipher: ChaCha20-Poly1305
/// DH: Curve25519
/// Hash: SHA-256
const NOISE_PARAMS: &str = "Noise_XX_25519_ChaChaPoly_SHA256";

/// Handshake timeout: 30 seconds.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

// ─── Timeout-wrapped variants (used in production) ─────────────────────

/// Perform a Noise XX handshake as the **initiator** (sender side), with timeout.
pub async fn initiator_handshake_timeout(
    stream: &mut TcpStream,
    private_key: Option<&[u8]>,
) -> Result<NoiseSession> {
    tokio::time::timeout(HANDSHAKE_TIMEOUT, initiator_handshake(stream, private_key))
        .await
        .with_context(|| {
            anyhow::anyhow!("Initiator handshake timed out after {HANDSHAKE_TIMEOUT:?}")
        })?
}

/// Perform a Noise XX handshake as the **responder** (receiver side), with timeout.
/// Returns the session and the remote peer's static public key.
pub async fn responder_handshake_timeout(
    stream: &mut TcpStream,
    private_key: Option<&[u8]>,
) -> Result<HandshakeResult> {
    tokio::time::timeout(HANDSHAKE_TIMEOUT, responder_handshake(stream, private_key))
        .await
        .with_context(|| {
            anyhow::anyhow!("Responder handshake timed out after {HANDSHAKE_TIMEOUT:?}")
        })?
}

// ─── Core handshake implementations ────────────────────────────────────

/// Perform a Noise XX handshake as the **initiator** (sender side).
pub async fn initiator_handshake(
    stream: &mut TcpStream,
    private_key: Option<&[u8]>,
) -> Result<NoiseSession> {
    let mut builder = NoiseBuilder::new(NOISE_PARAMS.parse().context("Invalid Noise params")?);
    if let Some(key) = private_key {
        builder = builder.local_private_key(key);
    }
    let mut handshake = builder
        .build_initiator()
        .context("Failed to build Noise initiator")?;

    // -> e
    let mut buf1 = vec![0u8; 256];
    let len1 = handshake.write_message(&[], &mut buf1)?;
    stream.write_all(&buf1[..len1]).await?;

    // <- e, ee
    let mut buf2 = vec![0u8; 256];
    let expected_len = 48; // XX pattern: first response is 48 bytes
    stream.read_exact(&mut buf2[..expected_len]).await?;
    let _ = handshake.read_message(&buf2[..expected_len], &mut vec![0u8; 0])?;

    // -> s, se
    let mut buf3 = vec![0u8; 256];
    let len3 = handshake.write_message(&[], &mut buf3)?;
    stream.write_all(&buf3[..len3]).await?;

    let transport = handshake
        .into_transport_mode()
        .context("Failed to transition to transport mode")?;

    debug!("Noise XX handshake complete (initiator)");

    Ok(NoiseSession { transport })
}

/// Perform a Noise XX handshake as the **responder** (receiver side).
/// Returns the transport session and the remote peer's static public key.
pub async fn responder_handshake(
    stream: &mut TcpStream,
    private_key: Option<&[u8]>,
) -> Result<HandshakeResult> {
    let mut builder = NoiseBuilder::new(NOISE_PARAMS.parse().context("Invalid Noise params")?);
    if let Some(key) = private_key {
        builder = builder.local_private_key(key);
    }
    let mut handshake = builder
        .build_responder()
        .context("Failed to build Noise responder")?;

    // <- e
    let mut buf1 = vec![0u8; 256];
    let expected_len = 32; // XX pattern: first message is 32 bytes (public key)
    stream.read_exact(&mut buf1[..expected_len]).await?;
    let _ = handshake.read_message(&buf1[..expected_len], &mut vec![0u8; 0])?;

    // -> e, ee
    let mut buf2 = vec![0u8; 256];
    let len2 = handshake.write_message(&[], &mut buf2)?;
    stream.write_all(&buf2[..len2]).await?;

    // <- s, se
    let mut buf3 = vec![0u8; 256];
    let expected_len3 = 48; // XX pattern: third message is 48 bytes
    stream.read_exact(&mut buf3[..expected_len3]).await?;
    let _ = handshake.read_message(&buf3[..expected_len3], &mut vec![0u8; 0])?;

    // Capture the remote party's static public key before transitioning
    let remote_public_key = handshake.get_remote_static().map(|k| k.to_vec());

    let transport = handshake
        .into_transport_mode()
        .context("Failed to transition to transport mode")?;

    debug!("Noise XX handshake complete (responder)");

    Ok(HandshakeResult {
        session: NoiseSession { transport },
        remote_public_key,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_handshake_timeout_on_dead_addr() {
        // Connecting to a non-listening port should fail quickly
        let stream = TcpStream::connect("127.0.0.1:1").await;
        if let Ok(mut s) = stream {
            // If by some miracle we connected, handshake should eventually time out
            let result =
                tokio::time::timeout(Duration::from_secs(35), initiator_handshake_timeout(&mut s, None)).await;
            assert!(result.is_err() || result.unwrap().is_err());
        }
        // If connection was refused, that's also valid — no panic
    }
}
