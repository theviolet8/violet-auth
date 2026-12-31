//! Application-level lifecycle for the Keystore-protected local vault.

use crate::key_provider::DekKeyProvider;
use crate::otp::{hotp, totp, totp_remaining_seconds};
use crate::otpauth::{OtpAccount, OtpKind, OtpUriError, parse_otpauth_uri};
use crate::secure_store::{self, SecureStoreError};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum AppVaultError {
    Uri(OtpUriError),
    Storage(SecureStoreError),
    DuplicateAccount,
    AccountNotFound,
    AmbiguousAccount,
    NotHotp,
    CounterOverflow,
}

impl From<OtpUriError> for AppVaultError {
    fn from(value: OtpUriError) -> Self {
        Self::Uri(value)
    }
}

impl From<SecureStoreError> for AppVaultError {
    fn from(value: SecureStoreError) -> Self {
        Self::Storage(value)
    }
}

/// Safe, secret-free projection used by the account-card UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountCard {
    pub issuer: String,
    pub account_name: String,
    pub code: String,
    pub kind: String,
    pub expiry: String,
}

/// Owns the in-memory account list for one opened vault.
pub struct VaultSession<P: DekKeyProvider> {
    path: PathBuf,
    provider: P,
    accounts: Vec<OtpAccount>,
}

impl<P: DekKeyProvider> VaultSession<P> {
    /// Opens an existing vault, or creates an empty one only when no file exists.
    /// Existing-but-unreadable vaults are never replaced or silently reset.
    pub fn open_or_create(path: impl AsRef<Path>, provider: P) -> Result<Self, AppVaultError> {
        let path = path.as_ref().to_path_buf();
        let accounts = if path.exists() {
            secure_store::load(&path, &provider)?
        } else {
            secure_store::create(&path, &[], &provider)?;
            Vec::new()
        };
        Ok(Self {
            path,
            provider,
            accounts,
        })
    }

    pub fn account_count(&self) -> usize {
        self.accounts.len()
    }

    /// Imports one otpauth URI and persists it before reporting success.
    /// On persistence failure the in-memory addition is rolled back.
    pub fn import_uri(&mut self, uri: &str) -> Result<(), AppVaultError> {
        let account = parse_otpauth_uri(uri)?;
        if self.accounts.iter().any(|existing| {
            existing.issuer == account.issuer && existing.account_name == account.account_name
        }) {
            return Err(AppVaultError::DuplicateAccount);
        }

        self.accounts.push(account);
        if let Err(error) = secure_store::save(&self.path, &self.accounts, &self.provider) {
            self.accounts.pop();
            return Err(AppVaultError::Storage(error));
        }
        Ok(())
    }

    /// Returns the current OTP for a uniquely named account without exposing its secret.
    pub fn code_for_account(
        &self,
        account_name: &str,
        unix_time: u64,
    ) -> Result<String, AppVaultError> {
        let mut matches = self
            .accounts
            .iter()
            .filter(|account| account.account_name == account_name);
        let account = matches.next().ok_or(AppVaultError::AccountNotFound)?;
        if matches.next().is_some() {
            return Err(AppVaultError::AmbiguousAccount);
        }
        match account.kind {
            OtpKind::Totp => totp(
                &account.secret,
                unix_time,
                account.period.unwrap_or(30),
                account.digits,
                account.algorithm,
            ),
            OtpKind::Hotp => hotp(
                &account.secret,
                account.counter.unwrap_or(0),
                account.digits,
                account.algorithm,
            ),
        }
        .map_err(|_| AppVaultError::Storage(SecureStoreError::InvalidContainer))
    }

    /// Advances and persists a uniquely named HOTP account.
    /// The counter is rolled back in memory if persistence fails.
    pub fn advance_hotp(&mut self, account_name: &str) -> Result<(), AppVaultError> {
        let mut matches = self
            .accounts
            .iter()
            .enumerate()
            .filter(|(_, account)| account.account_name == account_name);
        let index = matches
            .next()
            .map(|(index, _)| index)
            .ok_or(AppVaultError::AccountNotFound)?;
        if matches.next().is_some() {
            return Err(AppVaultError::AmbiguousAccount);
        }
        let account = &mut self.accounts[index];
        if account.kind != OtpKind::Hotp {
            return Err(AppVaultError::NotHotp);
        }
        let counter = account.counter.ok_or(AppVaultError::NotHotp)?;
        let next = counter
            .checked_add(1)
            .ok_or(AppVaultError::CounterOverflow)?;
        account.counter = Some(next);
        if let Err(error) = secure_store::save(&self.path, &self.accounts, &self.provider) {
            self.accounts[index].counter = Some(counter);
            return Err(AppVaultError::Storage(error));
        }
        Ok(())
    }

    /// Removes one account identified by its exact issuer/account pair.
    /// If the issuer is omitted, the account name must be globally unique.
    /// The account is restored in memory if encrypted persistence fails.
    pub fn remove_account(
        &mut self,
        issuer: Option<&str>,
        account_name: &str,
    ) -> Result<(), AppVaultError> {
        let mut matches = self.accounts.iter().enumerate().filter(|(_, account)| {
            account.account_name == account_name
                && issuer.is_none_or(|expected| account.issuer.as_deref() == Some(expected))
        });
        let index = matches
            .next()
            .map(|(index, _)| index)
            .ok_or(AppVaultError::AccountNotFound)?;
        if matches.next().is_some() {
            return Err(AppVaultError::AmbiguousAccount);
        }
        let removed = self.accounts.remove(index);
        if let Err(error) = secure_store::save(&self.path, &self.accounts, &self.provider) {
            self.accounts.insert(index, removed);
            return Err(AppVaultError::Storage(error));
        }
        Ok(())
    }

    /// Renames an account using its exact current issuer/name identity.
    /// OTP parameters and secret bytes are left untouched. The change is
    /// persisted before success; on failure the original labels are restored.
    pub fn rename_account(
        &mut self,
        current_issuer: Option<&str>,
        current_name: &str,
        new_issuer: Option<&str>,
        new_name: &str,
    ) -> Result<(), AppVaultError> {
        let new_name = new_name.trim();
        if new_name.is_empty() {
            return Err(AppVaultError::AccountNotFound);
        }
        let mut matches = self.accounts.iter().enumerate().filter(|(_, account)| {
            account.account_name == current_name && account.issuer.as_deref() == current_issuer
        });
        let index = matches
            .next()
            .map(|(index, _)| index)
            .ok_or(AppVaultError::AccountNotFound)?;
        if matches.next().is_some() {
            return Err(AppVaultError::AmbiguousAccount);
        }
        if self
            .accounts
            .iter()
            .enumerate()
            .any(|(other_index, account)| {
                other_index != index
                    && account.account_name == new_name
                    && account.issuer.as_deref() == new_issuer
            })
        {
            return Err(AppVaultError::DuplicateAccount);
        }

        let old_issuer = self.accounts[index].issuer.clone();
        let old_name = self.accounts[index].account_name.clone();
        self.accounts[index].issuer = new_issuer.map(str::to_owned);
        self.accounts[index].account_name = new_name.to_owned();
        if let Err(error) = secure_store::save(&self.path, &self.accounts, &self.provider) {
            self.accounts[index].issuer = old_issuer;
            self.accounts[index].account_name = old_name;
            return Err(AppVaultError::Storage(error));
        }
        Ok(())
    }

    /// Returns one display card per matching account, with issuer/name kept
    /// as separate fields so duplicate account names remain distinguishable.
    /// Secret material is never copied into the projection.
    pub fn account_cards(&self, unix_time: u64, query: &str) -> Vec<AccountCard> {
        let query = query.trim().to_lowercase();
        self.accounts
            .iter()
            .filter(|account| {
                query.is_empty()
                    || account.account_name.to_lowercase().contains(&query)
                    || account
                        .issuer
                        .as_deref()
                        .is_some_and(|issuer| issuer.to_lowercase().contains(&query))
            })
            .map(|account| {
                let (code, expiry) = match account.kind {
                    OtpKind::Totp => {
                        let period = account.period.unwrap_or(30);
                        let code = totp(
                            &account.secret,
                            unix_time,
                            period,
                            account.digits,
                            account.algorithm,
                        )
                        .unwrap_or_else(|_| "------".to_owned());
                        let remaining = totp_remaining_seconds(unix_time, period).unwrap_or(0);
                        (code, format!("Expires in {remaining}s"))
                    }
                    OtpKind::Hotp => (
                        hotp(
                            &account.secret,
                            account.counter.unwrap_or(0),
                            account.digits,
                            account.algorithm,
                        )
                        .unwrap_or_else(|_| "------".to_owned()),
                        format!("HOTP · counter {}", account.counter.unwrap_or(0)),
                    ),
                };
                AccountCard {
                    issuer: account
                        .issuer
                        .clone()
                        .unwrap_or_else(|| "Unknown issuer".to_owned()),
                    account_name: account.account_name.clone(),
                    code,
                    kind: if account.kind == OtpKind::Totp {
                        "TOTP".to_owned()
                    } else {
                        "HOTP".to_owned()
                    },
                    expiry,
                }
            })
            .collect()
    }

    /// Produces display-only account labels and current OTP values. No secrets
    /// are included. Search is local and case-insensitive across issuer/name.
    pub fn display_summary_filtered(&self, unix_time: u64, query: &str) -> String {
        let query = query.trim().to_lowercase();
        let visible = self.accounts.iter().filter(|account| {
            query.is_empty()
                || account.account_name.to_lowercase().contains(&query)
                || account
                    .issuer
                    .as_deref()
                    .is_some_and(|issuer| issuer.to_lowercase().contains(&query))
        });
        let rows = visible
            .map(|account| {
                let label = match account.issuer.as_deref() {
                    Some(issuer) => format!("{issuer} · {}", account.account_name),
                    None => account.account_name.clone(),
                };
                let (code, expiry) = match account.kind {
                    OtpKind::Totp => {
                        let period = account.period.unwrap_or(30);
                        let code = totp(
                            &account.secret,
                            unix_time,
                            period,
                            account.digits,
                            account.algorithm,
                        )
                        .unwrap_or_else(|_| "------".to_owned());
                        let remaining = totp_remaining_seconds(unix_time, period).unwrap_or(0);
                        (code, format!(" · expires in {remaining}s"))
                    }
                    OtpKind::Hotp => (
                        hotp(
                            &account.secret,
                            account.counter.unwrap_or(0),
                            account.digits,
                            account.algorithm,
                        )
                        .unwrap_or_else(|_| "------".to_owned()),
                        String::new(),
                    ),
                };
                format!("{label}\n{code}{expiry}")
            })
            .collect::<Vec<_>>();
        if rows.is_empty() {
            if self.accounts.is_empty() {
                "No accounts yet".to_owned()
            } else {
                "No matching accounts".to_owned()
            }
        } else {
            rows.join("\n\n")
        }
    }

    pub fn display_summary(&self, unix_time: u64) -> String {
        self.display_summary_filtered(unix_time, "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::key_provider::KeyProviderError;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TestProvider([u8; 32]);

    impl DekKeyProvider for TestProvider {
        fn create_wrapping_key(&self) -> Result<(), KeyProviderError> {
            Ok(())
        }
        fn wrap_dek(&self, dek: &[u8; 32]) -> Result<Vec<u8>, KeyProviderError> {
            Ok(dek.iter().zip(self.0).map(|(a, b)| a ^ b).collect())
        }
        fn unwrap_dek(&self, wrapped: &[u8]) -> Result<[u8; 32], KeyProviderError> {
            if wrapped.len() != 32 {
                return Err(KeyProviderError::InvalidWrappedDek);
            }
            let mut dek = [0u8; 32];
            for (i, byte) in wrapped.iter().enumerate() {
                dek[i] = byte ^ self.0[i];
            }
            Ok(dek)
        }
        fn delete_wrapping_key(&self) -> Result<(), KeyProviderError> {
            Ok(())
        }
    }

    fn path() -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "violet-auth-session-{}-{}.vault",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn creates_imports_persists_and_reopens_vault() {
        let path = path();
        let provider = TestProvider([0xA7; 32]);
        let mut session = VaultSession::open_or_create(&path, TestProvider(provider.0)).unwrap();
        assert_eq!(session.account_count(), 0);
        session
            .import_uri("otpauth://totp/Example:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")
            .unwrap();
        assert_eq!(session.account_count(), 1);
        assert!(session.display_summary(59).contains("287082"));
        drop(session);

        let reopened = VaultSession::open_or_create(&path, provider).unwrap();
        assert_eq!(reopened.account_count(), 1);
        assert!(reopened.display_summary(59).contains("alice"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn rejects_duplicate_and_invalid_import_without_changing_vault() {
        let path = path();
        let mut session = VaultSession::open_or_create(&path, TestProvider([0xA7; 32])).unwrap();
        let uri = "otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP";
        session.import_uri(uri).unwrap();
        assert!(matches!(
            session.import_uri(uri),
            Err(AppVaultError::DuplicateAccount)
        ));
        assert!(session.import_uri("not-an-otp-uri").is_err());
        assert_eq!(session.account_count(), 1);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn code_lookup_returns_current_value_and_rejects_ambiguous_names() {
        let path = path();
        let mut session = VaultSession::open_or_create(&path, TestProvider([0xA7; 32])).unwrap();
        session
            .import_uri("otpauth://totp/Example:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")
            .unwrap();
        assert_eq!(session.code_for_account("alice", 59).unwrap(), "287082");
        session
            .import_uri("otpauth://totp/Other:alice?secret=JBSWY3DPEHPK3PXP")
            .unwrap();
        assert!(matches!(
            session.code_for_account("alice", 59),
            Err(AppVaultError::AmbiguousAccount)
        ));
        assert!(matches!(
            session.code_for_account("missing", 59),
            Err(AppVaultError::AccountNotFound)
        ));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn hotp_advance_persists_and_reopens_with_next_counter() {
        let path = path();
        let provider = TestProvider([0xA7; 32]);
        let mut session = VaultSession::open_or_create(&path, TestProvider(provider.0)).unwrap();
        session
            .import_uri("otpauth://hotp/Example:alice?secret=JBSWY3DPEHPK3PXP&counter=7")
            .unwrap();
        let before = session.display_summary(0);
        session.advance_hotp("alice").unwrap();
        let after = session.display_summary(0);
        assert_ne!(before, after);
        drop(session);
        let reopened = VaultSession::open_or_create(&path, provider).unwrap();
        assert_eq!(reopened.display_summary(0), after);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn hotp_advance_rejects_totp_and_unknown_or_ambiguous_names() {
        let path = path();
        let mut session = VaultSession::open_or_create(&path, TestProvider([0xA7; 32])).unwrap();
        session
            .import_uri("otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP")
            .unwrap();
        session
            .import_uri("otpauth://hotp/Example:bob?secret=JBSWY3DPEHPK3PXP&counter=0")
            .unwrap();
        assert!(matches!(
            session.advance_hotp("missing"),
            Err(AppVaultError::AccountNotFound)
        ));
        assert!(matches!(
            session.advance_hotp("alice"),
            Err(AppVaultError::NotHotp)
        ));
        assert!(session.advance_hotp("bob").is_ok());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn local_search_filters_issuer_and_account_without_exposing_secrets() {
        let path = path();
        let mut session = VaultSession::open_or_create(&path, TestProvider([0xA7; 32])).unwrap();
        session
            .import_uri("otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP")
            .unwrap();
        session
            .import_uri("otpauth://totp/Other:bob?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")
            .unwrap();

        let by_issuer = session.display_summary_filtered(59, "EXAMPLE");
        assert!(by_issuer.contains("alice"));
        assert!(!by_issuer.contains("bob"));
        let by_name = session.display_summary_filtered(59, "BOB");
        assert!(by_name.contains("bob"));
        assert!(!by_name.contains("alice"));
        assert_eq!(
            session.display_summary_filtered(59, "missing"),
            "No matching accounts"
        );
        assert!(!by_name.contains("JBSWY3DPEHPK3PXP"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn account_removal_persists_and_requires_unambiguous_identity() {
        let path = path();
        let provider = TestProvider([0xA7; 32]);
        let mut session = VaultSession::open_or_create(&path, TestProvider(provider.0)).unwrap();
        session
            .import_uri("otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP")
            .unwrap();
        session
            .import_uri("otpauth://totp/Other:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")
            .unwrap();

        assert!(matches!(
            session.remove_account(None, "alice"),
            Err(AppVaultError::AmbiguousAccount)
        ));
        session.remove_account(Some("Example"), "alice").unwrap();
        assert_eq!(session.account_count(), 1);
        drop(session);

        let mut reopened = VaultSession::open_or_create(&path, provider).unwrap();
        let summary = reopened.display_summary(59);
        assert!(summary.contains("Other · alice"));
        assert!(!summary.contains("Example · alice"));
        assert!(matches!(
            reopened.remove_account(Some("Missing"), "alice"),
            Err(AppVaultError::AccountNotFound)
        ));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn account_cards_keep_duplicate_names_distinct_and_redact_secrets() {
        let path = path();
        let mut session = VaultSession::open_or_create(&path, TestProvider([0xA7; 32])).unwrap();
        session
            .import_uri("otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP")
            .unwrap();
        session
            .import_uri(
                "otpauth://hotp/Other:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&counter=4",
            )
            .unwrap();
        let cards = session.account_cards(59, "");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].issuer, "Example");
        assert_eq!(cards[1].issuer, "Other");
        assert!(cards.iter().all(|card| card.account_name == "alice"));
        assert!(format!("{cards:?}").find("JBSWY3DPEHPK3PXP").is_none());
        let filtered = session.account_cards(59, "OTHER");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].issuer, "Other");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn rename_uses_exact_issuer_identity_and_persists() {
        let path = path();
        let provider = TestProvider([0xA7; 32]);
        let mut session = VaultSession::open_or_create(&path, TestProvider(provider.0)).unwrap();
        session
            .import_uri("otpauth://totp/Example:alice?secret=JBSWY3DPEHPK3PXP")
            .unwrap();
        session
            .import_uri("otpauth://totp/Other:alice?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")
            .unwrap();
        session
            .rename_account(Some("Example"), "alice", Some("Example Corp"), "work")
            .unwrap();
        assert!(matches!(
            session.rename_account(Some("Other"), "alice", Some("Example Corp"), "work"),
            Err(AppVaultError::DuplicateAccount)
        ));
        assert!(matches!(
            session.rename_account(None, "alice", None, "personal"),
            Err(AppVaultError::AccountNotFound)
        ));
        drop(session);
        let reopened = VaultSession::open_or_create(&path, provider).unwrap();
        let cards = reopened.account_cards(59, "");
        assert!(
            cards
                .iter()
                .any(|card| card.issuer == "Example Corp" && card.account_name == "work")
        );
        assert!(
            cards
                .iter()
                .any(|card| card.issuer == "Other" && card.account_name == "alice")
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn existing_corrupt_vault_is_not_replaced() {
        let path = path();
        fs::write(&path, b"corrupt-existing-vault").unwrap();
        let before = fs::read(&path).unwrap();
        assert!(VaultSession::open_or_create(&path, TestProvider([0xA7; 32])).is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
        let _ = fs::remove_file(path);
    }
}
