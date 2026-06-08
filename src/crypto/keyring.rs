//! Persistent key storage for Noise Protocol identity keys.
//!
//! The static keypair is stored in `~/.config/aeroshare/identity.key`
//! and reused across sessions for peer identity verification.

use std::path::PathBuf;

use anyhow::{Context, Result};
use snowstorm::{Builder, Keypair};
use tracing::info;

/// Default path for the identity keypair.
fn default_key_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".config/aeroshare/identity.key")
}

/// Load or generate a persistent identity keypair.
pub fn load_or_generate_keypair() -> Result<Keypair> {
    let path = key_path();

    if path.exists() {
        let data = std::fs::read(&path)
            .with_context(|| format!("Failed to read keypair from {path:?}"))?;

        // Format: 32 bytes private key + 32 bytes public key
        if data.len() < 64 {
            anyhow::bail!("Invalid keypair file: expected 64 bytes, got {}", data.len());
        }
        let private = data[..32].to_vec();
        let public = data[32..64].to_vec();

        info!("Loaded identity keypair from {path:?}");
        return Ok(Keypair { private, public });
    }

    // Generate new keypair
    let builder = Builder::new(
        "Noise_XX_25519_ChaChaPoly_SHA256"
            .parse()
            .context("Invalid Noise params")?,
    );
    let keypair = builder
        .generate_keypair()
        .context("Failed to generate Noise keypair")?;

    // Ensure directory exists
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .context("Failed to create config directory")?;
    }

    // Write private + public keys
    let mut data = Vec::with_capacity(64);
    data.extend_from_slice(&keypair.private);
    data.extend_from_slice(&keypair.public);
    std::fs::write(&path, &data)
        .with_context(|| format!("Failed to write keypair to {path:?}"))?;

    info!("Generated new identity keypair at {path:?}");
    Ok(keypair)
}

/// Get the key path from environment or default.
fn key_path() -> PathBuf {
    std::env::var("AEROSHARE_CONFIG_DIR")
        .map(|d| PathBuf::from(d).join("identity.key"))
        .unwrap_or_else(|_| default_key_path())
}

/// Get the SHA-256 fingerprint of a keypair (used as device_id).
pub fn key_fingerprint(keypair: &Keypair) -> String {
    public_key_fingerprint(&keypair.public)
}

/// Get the SHA-256 fingerprint of a raw public key (32-byte Curve25519 point).
pub fn public_key_fingerprint(public_key: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(public_key);
    let result = hasher.finalize();
    hex::encode(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keypair_generation() {
        let builder = Builder::new(
            "Noise_XX_25519_ChaChaPoly_SHA256"
                .parse()
                .unwrap(),
        );
        let kp = builder.generate_keypair().unwrap();
        let bytes_private = kp.private.clone();
        let bytes_public = kp.public.clone();
        assert_eq!(bytes_private.len(), 32);
        assert_eq!(bytes_public.len(), 32);
    }

    #[test]
    fn test_fingerprint_is_64_hex_chars() {
        let builder = Builder::new(
            "Noise_XX_25519_ChaChaPoly_SHA256"
                .parse()
                .unwrap(),
        );
        let kp = builder.generate_keypair().unwrap();
        let fp = key_fingerprint(&kp);
        assert_eq!(fp.len(), 64);
        assert!(fp.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
