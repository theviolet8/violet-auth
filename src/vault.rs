//! Versioned encrypted vault envelope.
//!
//! The caller supplies a 256-bit DEK. This module generates a fresh
//! XChaCha20-Poly1305 nonce for every seal operation. Device key wrapping
//! remains the responsibility of the Android Keystore bridge.

use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use core::fmt;

const MAGIC: &[u8; 8] = b"VLT_AUTH";
const VERSION: u8 = 1;
const HEADER_LEN: usize = 8 + 1 + 24;
const TAG_LEN: usize = 16;
/// Bound parsing and encryption to 1 MiB to avoid unbounded allocations.
pub const MAX_PLAINTEXT_LEN: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultError {
    RandomnessUnavailable,
    InvalidKey,
    InvalidEnvelope,
    PayloadTooLarge,
    AuthenticationFailed,
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::RandomnessUnavailable => "secure random source unavailable",
            Self::InvalidKey => "invalid vault key",
            Self::InvalidEnvelope => "invalid or unsupported vault envelope",
            Self::PayloadTooLarge => "vault payload exceeds size limit",
            Self::AuthenticationFailed => "vault authentication failed",
        })
    }
}

impl std::error::Error for VaultError {}

/// Encrypt plaintext with a caller-owned 256-bit DEK and a fresh random nonce.
///
/// The DEK must be protected by the platform key store and zeroized by the
/// caller when no longer needed. This function never persists the key.
pub fn seal(plaintext: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, VaultError> {
    if plaintext.len() > MAX_PLAINTEXT_LEN {
        return Err(VaultError::PayloadTooLarge);
    }

    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| VaultError::InvalidKey)?;
    let mut nonce_bytes = [0u8; 24];
    getrandom::fill(&mut nonce_bytes).map_err(|_| VaultError::RandomnessUnavailable)?;
    let nonce = XNonce::from_slice(&nonce_bytes);
    let aad = [MAGIC.as_slice(), &[VERSION]].concat();
    let ciphertext = cipher
        .encrypt(
            nonce,
            Payload {
                msg: plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| VaultError::AuthenticationFailed)?;

    let mut envelope = Vec::with_capacity(HEADER_LEN + ciphertext.len());
    envelope.extend_from_slice(MAGIC);
    envelope.push(VERSION);
    envelope.extend_from_slice(&nonce_bytes);
    envelope.extend_from_slice(&ciphertext);
    nonce_bytes.fill(0);
    Ok(envelope)
}

/// Authenticate and decrypt a vault envelope. No plaintext is returned unless
/// the complete AEAD tag verifies successfully.
pub fn open(envelope: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, VaultError> {
    if envelope.len() < HEADER_LEN + TAG_LEN
        || envelope.len() > HEADER_LEN + MAX_PLAINTEXT_LEN + TAG_LEN
    {
        return Err(VaultError::InvalidEnvelope);
    }
    if &envelope[..8] != MAGIC || envelope[8] != VERSION {
        return Err(VaultError::InvalidEnvelope);
    }

    let nonce = XNonce::from_slice(&envelope[9..HEADER_LEN]);
    let ciphertext = &envelope[HEADER_LEN..];
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| VaultError::InvalidKey)?;
    let aad = [MAGIC.as_slice(), &[VERSION]].concat();
    cipher
        .decrypt(
            nonce,
            Payload {
                msg: ciphertext,
                aad: &aad,
            },
        )
        .map_err(|_| VaultError::AuthenticationFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_unique_nonces() {
        let key = [0x42; 32];
        let plaintext = b"local OTP account payload";
        let first = seal(plaintext, &key).unwrap();
        let second = seal(plaintext, &key).unwrap();
        assert_ne!(&first[9..HEADER_LEN], &second[9..HEADER_LEN]);
        assert_eq!(open(&first, &key).unwrap(), plaintext);
        assert_eq!(open(&second, &key).unwrap(), plaintext);
    }

    #[test]
    fn rejects_wrong_key_and_tampering() {
        let key = [0x11; 32];
        let mut envelope = seal(b"secret seed", &key).unwrap();
        assert_eq!(
            open(&envelope, &[0x22; 32]),
            Err(VaultError::AuthenticationFailed)
        );
        let last = envelope.len() - 1;
        envelope[last] ^= 0x80;
        assert_eq!(open(&envelope, &key), Err(VaultError::AuthenticationFailed));
    }

    #[test]
    fn rejects_bad_header_and_truncation() {
        let key = [0x33; 32];
        let envelope = seal(b"payload", &key).unwrap();
        assert_eq!(
            open(&envelope[..envelope.len() - 1], &key),
            Err(VaultError::AuthenticationFailed)
        );
        let mut bad_magic = envelope.clone();
        bad_magic[0] ^= 1;
        assert_eq!(open(&bad_magic, &key), Err(VaultError::InvalidEnvelope));
        assert_eq!(open(b"short", &key), Err(VaultError::InvalidEnvelope));
    }

    #[test]
    fn rejects_oversized_payload_before_encryption() {
        let payload = vec![0u8; MAX_PLAINTEXT_LEN + 1];
        assert_eq!(seal(&payload, &[0u8; 32]), Err(VaultError::PayloadTooLarge));
    }
}
