//! Keystore-backed vault file lifecycle.
//!
//! The on-disk file contains a wrapped DEK and an authenticated encrypted
//! account payload in one atomically replaced container. Plaintext DEKs are
//! never written to disk. The caller must zeroize DEKs returned by providers.

use crate::key_provider::{DekKeyProvider, KeyProviderError};
use crate::store::{self, StoreError};
use crate::vault::{self, MAX_PLAINTEXT_LEN, VaultError};
use getrandom::fill as random_fill;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use zeroize::Zeroize;

const MAGIC: &[u8; 8] = b"VASEC001";
const HEADER_LEN: usize = 16;
const MAX_WRAPPED_DEK: usize = 128;
const MAX_FILE: usize = HEADER_LEN + MAX_WRAPPED_DEK + MAX_PLAINTEXT_LEN + 49;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub enum SecureStoreError {
    Store(StoreError),
    KeyProvider(KeyProviderError),
    Vault(VaultError),
    Io(std::io::Error),
    InvalidContainer,
    AlreadyExists,
}

impl From<StoreError> for SecureStoreError {
    fn from(value: StoreError) -> Self {
        Self::Store(value)
    }
}
impl From<KeyProviderError> for SecureStoreError {
    fn from(value: KeyProviderError) -> Self {
        Self::KeyProvider(value)
    }
}
impl From<VaultError> for SecureStoreError {
    fn from(value: VaultError) -> Self {
        Self::Vault(value)
    }
}
impl From<std::io::Error> for SecureStoreError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

fn encode_container(
    wrapped_dek: &[u8],
    encrypted_vault: &[u8],
) -> Result<Vec<u8>, SecureStoreError> {
    if wrapped_dek.is_empty()
        || wrapped_dek.len() > MAX_WRAPPED_DEK
        || encrypted_vault.len() < 49
        || encrypted_vault.len() > MAX_PLAINTEXT_LEN + 49
    {
        return Err(SecureStoreError::InvalidContainer);
    }
    let wrapped_len =
        u32::try_from(wrapped_dek.len()).map_err(|_| SecureStoreError::InvalidContainer)?;
    let vault_len =
        u32::try_from(encrypted_vault.len()).map_err(|_| SecureStoreError::InvalidContainer)?;
    let mut out = Vec::with_capacity(HEADER_LEN + wrapped_dek.len() + encrypted_vault.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&wrapped_len.to_be_bytes());
    out.extend_from_slice(&vault_len.to_be_bytes());
    out.extend_from_slice(wrapped_dek);
    out.extend_from_slice(encrypted_vault);
    Ok(out)
}

fn decode_container(bytes: &[u8]) -> Result<(&[u8], &[u8]), SecureStoreError> {
    if bytes.len() < HEADER_LEN + 1 + 49 || bytes.len() > MAX_FILE || &bytes[..8] != MAGIC {
        return Err(SecureStoreError::InvalidContainer);
    }
    let wrapped_len = u32::from_be_bytes(
        bytes[8..12]
            .try_into()
            .map_err(|_| SecureStoreError::InvalidContainer)?,
    ) as usize;
    let vault_len = u32::from_be_bytes(
        bytes[12..16]
            .try_into()
            .map_err(|_| SecureStoreError::InvalidContainer)?,
    ) as usize;
    if wrapped_len == 0
        || wrapped_len > MAX_WRAPPED_DEK
        || vault_len < 49
        || vault_len > MAX_PLAINTEXT_LEN + 49
        || HEADER_LEN
            .checked_add(wrapped_len)
            .and_then(|n| n.checked_add(vault_len))
            != Some(bytes.len())
    {
        return Err(SecureStoreError::InvalidContainer);
    }
    Ok((
        &bytes[HEADER_LEN..HEADER_LEN + wrapped_len],
        &bytes[HEADER_LEN + wrapped_len..],
    ))
}

fn read_container(path: &Path) -> Result<Vec<u8>, SecureStoreError> {
    let metadata = fs::metadata(path)?;
    let capacity =
        usize::try_from(metadata.len()).map_err(|_| SecureStoreError::InvalidContainer)?;
    if capacity > MAX_FILE {
        return Err(SecureStoreError::InvalidContainer);
    }
    let file = OpenOptions::new().read(true).open(path)?;
    let mut bytes = Vec::with_capacity(capacity);
    file.take((MAX_FILE + 1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_FILE {
        return Err(SecureStoreError::InvalidContainer);
    }
    Ok(bytes)
}

fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(
        ".tmp-{}-{}",
        std::process::id(),
        TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    PathBuf::from(name)
}

fn write_temp(path: &Path, bytes: &[u8]) -> Result<PathBuf, SecureStoreError> {
    let temp = temp_path(path);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    if let Err(error) = file.write_all(bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&temp);
        return Err(SecureStoreError::Io(error));
    }
    Ok(temp)
}

fn sync_parent(path: &Path) {
    if let Some(parent) = path.parent() {
        if let Ok(dir) = OpenOptions::new().read(true).open(parent) {
            let _ = dir.sync_all();
        }
    }
}

/// Create a new vault. Refuses to replace any existing file. The wrapping key
/// is created before the DEK is wrapped; any failure leaves the vault file intact.
pub fn create<P: DekKeyProvider>(
    path: &Path,
    accounts: &[crate::otpauth::OtpAccount],
    provider: &P,
) -> Result<(), SecureStoreError> {
    if path.exists() {
        return Err(SecureStoreError::AlreadyExists);
    }
    let mut dek = [0u8; 32];
    let result = (|| {
        random_fill(&mut dek).map_err(|_| SecureStoreError::InvalidContainer)?;
        provider.create_wrapping_key()?;
        let wrapped = provider.wrap_dek(&dek)?;
        let mut payload = store::encode_accounts(accounts)?;
        let encrypted = vault::seal(&payload, &dek);
        payload.zeroize();
        let encrypted = encrypted?;
        let container = encode_container(&wrapped, &encrypted)?;
        let temp = write_temp(path, &container)?;
        match fs::hard_link(&temp, path) {
            Ok(()) => {
                let _ = fs::remove_file(&temp);
                sync_parent(path);
                Ok(())
            }
            Err(error) => {
                let _ = fs::remove_file(&temp);
                Err(SecureStoreError::Io(error))
            }
        }
    })();
    dek.zeroize();
    result
}

/// Load a vault without ever recreating a missing or invalidated Keystore key.
pub fn load<P: DekKeyProvider>(
    path: &Path,
    provider: &P,
) -> Result<Vec<crate::otpauth::OtpAccount>, SecureStoreError> {
    let bytes = read_container(path)?;
    let (wrapped, encrypted) = decode_container(&bytes)?;
    let mut dek = provider.unwrap_dek(wrapped)?;
    let mut payload = vault::open(encrypted, &dek);
    dek.zeroize();
    let mut payload = payload?;
    let accounts = store::decode_accounts(&payload);
    payload.zeroize();
    Ok(accounts?)
}

/// Replace account contents while preserving the existing wrapped DEK.
/// A failed update never deletes or replaces the previous vault file.
pub fn save<P: DekKeyProvider>(
    path: &Path,
    accounts: &[crate::otpauth::OtpAccount],
    provider: &P,
) -> Result<(), SecureStoreError> {
    let existing = read_container(path)?;
    let (wrapped, _encrypted_old) = decode_container(&existing)?;
    let mut dek = provider.unwrap_dek(wrapped)?;
    let result = (|| {
        let mut payload = store::encode_accounts(accounts)?;
        let encrypted = vault::seal(&payload, &dek);
        payload.zeroize();
        let encrypted = encrypted?;
        let container = encode_container(wrapped, &encrypted)?;
        let temp = write_temp(path, &container)?;
        if let Err(error) = fs::rename(&temp, path) {
            let _ = fs::remove_file(&temp);
            return Err(SecureStoreError::Io(error));
        }
        sync_parent(path);
        Ok(())
    })();
    dek.zeroize();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::key_provider::KeyProviderError;
    use crate::otpauth::parse_otpauth_uri;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TestProvider {
        key: [u8; 32],
        available: bool,
    }

    impl DekKeyProvider for TestProvider {
        fn create_wrapping_key(&self) -> Result<(), KeyProviderError> {
            Ok(())
        }

        fn wrap_dek(&self, dek: &[u8; 32]) -> Result<Vec<u8>, KeyProviderError> {
            Ok(dek.iter().zip(self.key).map(|(a, b)| a ^ b).collect())
        }

        fn unwrap_dek(&self, envelope: &[u8]) -> Result<[u8; 32], KeyProviderError> {
            if !self.available {
                return Err(KeyProviderError::NotInitialized);
            }
            if envelope.len() != 32 {
                return Err(KeyProviderError::InvalidWrappedDek);
            }
            let mut dek = [0u8; 32];
            for (index, byte) in envelope.iter().enumerate() {
                dek[index] = byte ^ self.key[index];
            }
            Ok(dek)
        }

        fn delete_wrapping_key(&self) -> Result<(), KeyProviderError> {
            Ok(())
        }
    }

    fn test_path() -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "violet-auth-secure-store-{}-{}.vault",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn account(label: &str) -> crate::otpauth::OtpAccount {
        parse_otpauth_uri(&format!(
            "otpauth://totp/Example:{label}?secret=JBSWY3DPEHPK3PXP"
        ))
        .unwrap()
    }

    #[test]
    fn create_load_and_save_round_trip() {
        let path = test_path();
        let provider = TestProvider {
            key: [0xA5; 32],
            available: true,
        };
        create(&path, &[account("alice")], &provider).unwrap();
        assert_eq!(load(&path, &provider).unwrap()[0].account_name, "alice");
        save(&path, &[account("bob")], &provider).unwrap();
        assert_eq!(load(&path, &provider).unwrap()[0].account_name, "bob");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn create_refuses_to_overwrite_existing_vault() {
        let path = test_path();
        let provider = TestProvider {
            key: [0xA5; 32],
            available: true,
        };
        fs::write(&path, b"existing").unwrap();
        assert!(matches!(
            create(&path, &[account("alice")], &provider),
            Err(SecureStoreError::AlreadyExists)
        ));
        assert_eq!(fs::read(&path).unwrap(), b"existing");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn missing_platform_key_fails_closed_without_modifying_vault() {
        let path = test_path();
        let provider = TestProvider {
            key: [0xA5; 32],
            available: true,
        };
        create(&path, &[account("alice")], &provider).unwrap();
        let before = fs::read(&path).unwrap();
        let unavailable = TestProvider {
            key: [0xA5; 32],
            available: false,
        };
        assert!(load(&path, &unavailable).is_err());
        assert!(save(&path, &[account("bob")], &unavailable).is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn ciphertext_tampering_is_rejected() {
        let path = test_path();
        let provider = TestProvider {
            key: [0xA5; 32],
            available: true,
        };
        create(&path, &[account("alice")], &provider).unwrap();
        let mut bytes = fs::read(&path).unwrap();
        *bytes.last_mut().unwrap() ^= 0x40;
        fs::write(&path, bytes).unwrap();
        assert!(load(&path, &provider).is_err());
        let _ = fs::remove_file(path);
    }
}
