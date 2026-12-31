//! Encrypted account vault persistence.
//!
//! The caller must pass an app-private path and a DEK protected by the
//! platform keystore. This module never derives or persists the DEK.

use crate::otp::OtpAlgorithm;
use crate::otpauth::{OtpAccount, OtpKind};
use crate::vault::{self, MAX_PLAINTEXT_LEN, VaultError};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zeroize::Zeroize;

const PAYLOAD_MAGIC: &[u8; 8] = b"VAULTDB1";
const MAX_ACCOUNTS: usize = 1_000;
const MAX_TEXT: usize = 4_096;
const MAX_SECRET: usize = 128;
const MAX_FILE: u64 = (MAX_PLAINTEXT_LEN + 64) as u64;

#[derive(Debug)]
pub enum StoreError {
    Vault(VaultError),
    Io(std::io::Error),
    InvalidPayload,
    LimitExceeded,
}

impl From<VaultError> for StoreError {
    fn from(value: VaultError) -> Self {
        Self::Vault(value)
    }
}
impl From<std::io::Error> for StoreError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

fn put_u32(out: &mut Vec<u8>, value: usize) -> Result<(), StoreError> {
    let value = u32::try_from(value).map_err(|_| StoreError::LimitExceeded)?;
    out.extend_from_slice(&value.to_be_bytes());
    Ok(())
}
fn put_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_be_bytes());
}
fn put_text(out: &mut Vec<u8>, value: &str) -> Result<(), StoreError> {
    if value.len() > MAX_TEXT {
        return Err(StoreError::LimitExceeded);
    }
    put_u32(out, value.len())?;
    out.extend_from_slice(value.as_bytes());
    Ok(())
}

pub fn encode_accounts(accounts: &[OtpAccount]) -> Result<Vec<u8>, StoreError> {
    if accounts.len() > MAX_ACCOUNTS {
        return Err(StoreError::LimitExceeded);
    }
    let mut out = Vec::new();
    let result = (|| -> Result<(), StoreError> {
        out.extend_from_slice(PAYLOAD_MAGIC);
        put_u32(&mut out, accounts.len())?;
        for account in accounts {
            if account.secret.is_empty() || account.secret.len() > MAX_SECRET {
                return Err(StoreError::LimitExceeded);
            }
            out.push(match account.kind {
                OtpKind::Totp => 0,
                OtpKind::Hotp => 1,
            });
            out.push(match account.algorithm {
                OtpAlgorithm::Sha1 => 1,
                OtpAlgorithm::Sha256 => 2,
                OtpAlgorithm::Sha512 => 3,
            });
            out.push(account.digits as u8);
            match account.issuer.as_deref() {
                Some(issuer) => {
                    out.push(1);
                    put_text(&mut out, issuer)?;
                }
                None => out.push(0),
            }
            put_text(&mut out, &account.account_name)?;
            put_u32(&mut out, account.secret.len())?;
            out.extend_from_slice(&account.secret);
            match account.kind {
                OtpKind::Totp => {
                    let period = account
                        .period
                        .filter(|v| *v > 0)
                        .ok_or(StoreError::InvalidPayload)?;
                    put_u64(&mut out, period);
                }
                OtpKind::Hotp => {
                    let counter = account.counter.ok_or(StoreError::InvalidPayload)?;
                    put_u64(&mut out, counter);
                }
            }
            if out.len() > MAX_PLAINTEXT_LEN {
                return Err(StoreError::LimitExceeded);
            }
        }
        Ok(())
    })();
    if result.is_err() {
        out.zeroize();
    }
    result.map(|()| out)
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], StoreError> {
        let end = self
            .offset
            .checked_add(n)
            .ok_or(StoreError::InvalidPayload)?;
        let value = self
            .bytes
            .get(self.offset..end)
            .ok_or(StoreError::InvalidPayload)?;
        self.offset = end;
        Ok(value)
    }
    fn u8(&mut self) -> Result<u8, StoreError> {
        Ok(self.take(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, StoreError> {
        Ok(u32::from_be_bytes(
            self.take(4)?
                .try_into()
                .map_err(|_| StoreError::InvalidPayload)?,
        ))
    }
    fn u64(&mut self) -> Result<u64, StoreError> {
        Ok(u64::from_be_bytes(
            self.take(8)?
                .try_into()
                .map_err(|_| StoreError::InvalidPayload)?,
        ))
    }
    fn text(&mut self) -> Result<String, StoreError> {
        let len = self.u32()? as usize;
        if len > MAX_TEXT {
            return Err(StoreError::LimitExceeded);
        }
        String::from_utf8(self.take(len)?.to_vec()).map_err(|_| StoreError::InvalidPayload)
    }
}

pub fn decode_accounts(payload: &[u8]) -> Result<Vec<OtpAccount>, StoreError> {
    if payload.len() > MAX_PLAINTEXT_LEN || payload.len() < 12 || &payload[..8] != PAYLOAD_MAGIC {
        return Err(StoreError::InvalidPayload);
    }
    let mut reader = Reader {
        bytes: payload,
        offset: 8,
    };
    let count = reader.u32()? as usize;
    if count > MAX_ACCOUNTS {
        return Err(StoreError::LimitExceeded);
    }
    let mut accounts = Vec::with_capacity(count);
    for _ in 0..count {
        let kind = match reader.u8()? {
            0 => OtpKind::Totp,
            1 => OtpKind::Hotp,
            _ => return Err(StoreError::InvalidPayload),
        };
        let algorithm = match reader.u8()? {
            1 => OtpAlgorithm::Sha1,
            2 => OtpAlgorithm::Sha256,
            3 => OtpAlgorithm::Sha512,
            _ => return Err(StoreError::InvalidPayload),
        };
        let digits = reader.u8()? as u32;
        if !(6..=8).contains(&digits) {
            return Err(StoreError::InvalidPayload);
        }
        let issuer = match reader.u8()? {
            0 => None,
            1 => Some(reader.text()?),
            _ => return Err(StoreError::InvalidPayload),
        };
        let account_name = reader.text()?;
        if account_name.trim().is_empty() {
            return Err(StoreError::InvalidPayload);
        }
        let secret_len = reader.u32()? as usize;
        if secret_len == 0 || secret_len > MAX_SECRET {
            return Err(StoreError::InvalidPayload);
        }
        let mut secret = reader.take(secret_len)?.to_vec();
        let value = reader.u64()?;
        let (period, counter) = match kind {
            OtpKind::Totp if value > 0 => (Some(value), None),
            OtpKind::Hotp => (None, Some(value)),
            _ => {
                secret.zeroize();
                return Err(StoreError::InvalidPayload);
            }
        };
        accounts.push(OtpAccount {
            kind,
            issuer,
            account_name,
            secret,
            algorithm,
            digits,
            period,
            counter,
        });
    }
    if reader.offset != payload.len() {
        return Err(StoreError::InvalidPayload);
    }
    Ok(accounts)
}

fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".tmp");
    PathBuf::from(name)
}

/// Encrypt and atomically replace a vault file. The path must be inside the
/// application's private, non-backed-up storage directory.
pub fn save_atomic(path: &Path, accounts: &[OtpAccount], dek: &[u8; 32]) -> Result<(), StoreError> {
    let mut payload = encode_accounts(accounts)?;
    let envelope = vault::seal(&payload, dek)?;
    payload.zeroize();

    let temp = temp_path(path);
    let result = (|| -> Result<(), StoreError> {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temp)?;
        file.write_all(&envelope)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)?;
        if let Some(parent) = path.parent() {
            if let Ok(dir) = OpenOptions::new().read(true).open(parent) {
                let _ = dir.sync_all();
            }
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Load and authenticate a vault file. Rejects oversized files before reading.
pub fn load(path: &Path, dek: &[u8; 32]) -> Result<Vec<OtpAccount>, StoreError> {
    let metadata = fs::metadata(path)?;
    if metadata.len() > MAX_FILE {
        return Err(StoreError::LimitExceeded);
    }
    let file = OpenOptions::new().read(true).open(path)?;
    let mut envelope = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_FILE + 1).read_to_end(&mut envelope)?;
    if envelope.len() as u64 > MAX_FILE {
        return Err(StoreError::LimitExceeded);
    }
    let mut payload = vault::open(&envelope, dek)?;
    let accounts = decode_accounts(&payload);
    payload.zeroize();
    accounts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::otpauth::parse_otpauth_uri;

    #[test]
    fn account_payload_round_trip_and_secret_redaction() {
        let account =
            parse_otpauth_uri("otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP").unwrap();
        let payload = encode_accounts(&[account]).unwrap();
        let restored = decode_accounts(&payload).unwrap();
        assert_eq!(restored.len(), 1);
        assert_eq!(restored[0].account_name, "alice");
        assert_eq!(restored[0].secret, b"Hello!\xde\xad\xbe\xef");
        assert!(!format!("{:?}", restored[0]).contains("Hello!"));
    }

    fn test_vault_path() -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "violet-auth-store-{}-{}.vault",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn encrypted_file_round_trip_and_wrong_key_rejection() {
        let path = test_vault_path();
        let account =
            parse_otpauth_uri("otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP").unwrap();
        let key = [7u8; 32];
        let wrong_key = [8u8; 32];

        save_atomic(&path, &[account], &key).unwrap();
        let restored = load(&path, &key).unwrap();
        assert_eq!(restored.len(), 1);
        assert_eq!(restored[0].account_name, "alice");
        assert!(load(&path, &wrong_key).is_err());

        let _ = fs::remove_file(path);
    }

    #[test]
    fn encrypted_file_rejects_ciphertext_tampering() {
        let path = test_vault_path();
        let account =
            parse_otpauth_uri("otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP").unwrap();
        let key = [9u8; 32];

        save_atomic(&path, &[account], &key).unwrap();
        let mut bytes = fs::read(&path).unwrap();
        let last = bytes.last_mut().expect("vault envelope is non-empty");
        *last ^= 0x80;
        fs::write(&path, bytes).unwrap();

        assert!(load(&path, &key).is_err());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_trailing_bytes_and_invalid_payloads() {
        let account = parse_otpauth_uri("otpauth://totp/a?secret=JBSWY3DPEHPK3PXP").unwrap();
        let mut payload = encode_accounts(&[account]).unwrap();
        payload.push(0);
        assert!(matches!(
            decode_accounts(&payload),
            Err(StoreError::InvalidPayload)
        ));
        assert!(decode_accounts(b"bad").is_err());
    }
}
