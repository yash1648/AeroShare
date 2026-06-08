//! Encryption layer using the Noise Protocol.
//!
//! AeroShare uses the Noise Protocol XX handshake pattern for
//! peer-to-peer encrypted channels. All transfer frames after the
//! handshake are encrypted with ChaCha20-Poly1305.

pub mod keyring;
pub mod noise;

use anyhow::Result;

/// Noise tag length (16 bytes for ChaCha20-Poly1305).
pub const TAG_LEN: usize = 16;

/// A Noise transport session for encrypting/decrypting data after handshake.
pub struct NoiseSession {
    pub(crate) transport: snowstorm::snow::TransportState,
}

/// Result of a successful Noise XX handshake, including the remote peer's
/// static public key (if available) for identity verification / filtering.
pub struct HandshakeResult {
    pub session: NoiseSession,
    /// The remote peer's static public key (raw 32-byte Curve25519 point).
    /// `None` if the remote party didn't send a static key (should not happen with XX).
    pub remote_public_key: Option<Vec<u8>>,
}

impl NoiseSession {
    /// Encrypt a plaintext payload. Returns ciphertext + auth tag.
    pub fn encrypt(&mut self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let mut output = vec![0u8; plaintext.len() + TAG_LEN];
        let written = self.transport.write_message(plaintext, &mut output)?;
        output.truncate(written);
        Ok(output)
    }

    /// Decrypt a ciphertext payload. Returns plaintext.
    pub fn decrypt(&mut self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        let mut output = vec![0u8; ciphertext.len()];
        let written = self.transport.read_message(ciphertext, &mut output)?;
        output.truncate(written);
        Ok(output)
    }
}
