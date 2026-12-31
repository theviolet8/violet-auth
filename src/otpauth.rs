use crate::otp::OtpAlgorithm;
use data_encoding::{BASE32, BASE32_NOPAD};
use percent_encoding::percent_decode_str;
use std::collections::BTreeMap;
use url::Url;
use zeroize::Zeroize;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OtpKind {
    Totp,
    Hotp,
}

pub struct OtpAccount {
    pub kind: OtpKind,
    pub issuer: Option<String>,
    pub account_name: String,
    pub secret: Vec<u8>,
    pub algorithm: OtpAlgorithm,
    pub digits: u32,
    /// TOTP time-step in seconds. Present only for TOTP.
    pub period: Option<u64>,
    /// HOTP moving factor. Present only for HOTP.
    pub counter: Option<u64>,
}

impl Drop for OtpAccount {
    fn drop(&mut self) {
        self.secret.zeroize();
    }
}

impl core::fmt::Debug for OtpAccount {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("OtpAccount")
            .field("kind", &self.kind)
            .field("issuer", &self.issuer)
            .field("account_name", &self.account_name)
            .field("secret", &"[REDACTED]")
            .field("algorithm", &self.algorithm)
            .field("digits", &self.digits)
            .field("period", &self.period)
            .field("counter", &self.counter)
            .finish()
    }
}

impl core::fmt::Debug for OtpKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Totp => "Totp",
            Self::Hotp => "Hotp",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtpUriError {
    InvalidUri,
    UnsupportedType,
    InvalidLabel,
    DuplicateParameter,
    UnknownParameter,
    MissingSecret,
    InvalidSecret,
    InvalidIssuer,
    InvalidAlgorithm,
    InvalidDigits,
    InvalidPeriod,
    MissingCounter,
    InvalidCounter,
    UnexpectedParameter,
}

impl core::fmt::Display for OtpUriError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Self::InvalidUri => "invalid otpauth URI",
            Self::UnsupportedType => "unsupported OTP type",
            Self::InvalidLabel => "missing or invalid account label",
            Self::DuplicateParameter => "duplicate query parameter",
            Self::UnknownParameter => "unknown query parameter",
            Self::MissingSecret => "missing secret parameter",
            Self::InvalidSecret => "secret is not valid Base32",
            Self::InvalidIssuer => "issuer is empty or conflicts with the label",
            Self::InvalidAlgorithm => "unsupported OTP algorithm",
            Self::InvalidDigits => "digits must be between 6 and 8",
            Self::InvalidPeriod => "period must be a positive integer",
            Self::MissingCounter => "HOTP URI requires a counter",
            Self::InvalidCounter => "counter must be a non-negative integer",
            Self::UnexpectedParameter => "parameter is not valid for this OTP type",
        };
        f.write_str(message)
    }
}

impl std::error::Error for OtpUriError {}

fn decode_label(value: &str) -> Result<String, OtpUriError> {
    let decoded = percent_decode_str(value)
        .decode_utf8()
        .map_err(|_| OtpUriError::InvalidLabel)?
        .into_owned();
    let trimmed = decoded.trim();
    if trimmed.is_empty() {
        return Err(OtpUriError::InvalidLabel);
    }
    Ok(trimmed.to_owned())
}

fn decode_secret(value: &str) -> Result<Vec<u8>, OtpUriError> {
    let compact: String = value
        .chars()
        .filter(|c| !c.is_ascii_whitespace() && *c != '-')
        .flat_map(char::to_uppercase)
        .collect();
    if compact.is_empty() {
        return Err(OtpUriError::MissingSecret);
    }
    BASE32_NOPAD
        .decode(compact.as_bytes())
        .or_else(|_| BASE32.decode(compact.as_bytes()))
        .map_err(|_| OtpUriError::InvalidSecret)
}

/// Parse a Google Authenticator-compatible otpauth:// URI.
///
/// Unknown and repeated query parameters are rejected. Secret bytes are
/// deliberately redacted from Debug output and must never be logged.
pub fn parse_otpauth_uri(input: &str) -> Result<OtpAccount, OtpUriError> {
    let url = Url::parse(input).map_err(|_| OtpUriError::InvalidUri)?;
    if url.scheme() != "otpauth"
        || url.username() != ""
        || url.password().is_some()
        || url.port().is_some()
        || url.fragment().is_some()
    {
        return Err(OtpUriError::InvalidUri);
    }

    let kind = match url.host_str() {
        Some("totp") => OtpKind::Totp,
        Some("hotp") => OtpKind::Hotp,
        _ => return Err(OtpUriError::UnsupportedType),
    };

    let mut segments = url.path_segments().ok_or(OtpUriError::InvalidLabel)?;
    let raw_label = segments.next().ok_or(OtpUriError::InvalidLabel)?;
    if raw_label.is_empty() || segments.next().is_some() {
        return Err(OtpUriError::InvalidLabel);
    }
    let label = decode_label(raw_label)?;
    let (label_issuer, account_name) = match label.split_once(':') {
        Some((issuer, account)) => {
            let issuer = issuer.trim();
            let account = account.trim();
            if issuer.is_empty() || account.is_empty() {
                return Err(OtpUriError::InvalidLabel);
            }
            (Some(issuer.to_owned()), account.to_owned())
        }
        None => (None, label),
    };

    let mut params = BTreeMap::new();
    for (key, value) in url.query_pairs() {
        if params
            .insert(key.into_owned(), value.into_owned())
            .is_some()
        {
            return Err(OtpUriError::DuplicateParameter);
        }
    }

    const ALLOWED: &[&str] = &[
        "secret",
        "issuer",
        "algorithm",
        "digits",
        "period",
        "counter",
    ];
    if params.keys().any(|key| !ALLOWED.contains(&key.as_str())) {
        return Err(OtpUriError::UnknownParameter);
    }

    let raw_secret = params.get("secret").ok_or(OtpUriError::MissingSecret)?;
    let secret = decode_secret(raw_secret)?;

    let query_issuer = params.get("issuer").map(|value| value.trim().to_owned());
    if query_issuer
        .as_ref()
        .is_some_and(|issuer| issuer.is_empty())
    {
        return Err(OtpUriError::InvalidIssuer);
    }
    if let (Some(from_label), Some(from_query)) = (&label_issuer, &query_issuer) {
        if from_label != from_query {
            return Err(OtpUriError::InvalidIssuer);
        }
    }
    let issuer = query_issuer.or(label_issuer);

    let algorithm = match params
        .get("algorithm")
        .map(|v| v.to_ascii_uppercase())
        .as_deref()
    {
        None | Some("SHA1") => OtpAlgorithm::Sha1,
        Some("SHA256") => OtpAlgorithm::Sha256,
        Some("SHA512") => OtpAlgorithm::Sha512,
        _ => return Err(OtpUriError::InvalidAlgorithm),
    };

    let digits = match params.get("digits") {
        Some(value) => value
            .parse::<u32>()
            .map_err(|_| OtpUriError::InvalidDigits)?,
        None => 6,
    };
    if !(6..=8).contains(&digits) {
        return Err(OtpUriError::InvalidDigits);
    }

    let (period, counter) = match kind {
        OtpKind::Totp => {
            if params.contains_key("counter") {
                return Err(OtpUriError::UnexpectedParameter);
            }
            let period = match params.get("period") {
                Some(value) => value
                    .parse::<u64>()
                    .map_err(|_| OtpUriError::InvalidPeriod)?,
                None => 30,
            };
            if period == 0 {
                return Err(OtpUriError::InvalidPeriod);
            }
            (Some(period), None)
        }
        OtpKind::Hotp => {
            if params.contains_key("period") {
                return Err(OtpUriError::UnexpectedParameter);
            }
            let counter = params
                .get("counter")
                .ok_or(OtpUriError::MissingCounter)?
                .parse::<u64>()
                .map_err(|_| OtpUriError::InvalidCounter)?;
            (None, Some(counter))
        }
    };

    Ok(OtpAccount {
        kind,
        issuer,
        account_name,
        secret,
        algorithm,
        digits,
        period,
        counter,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_totp_with_issuer_prefix_and_defaults() {
        let account =
            parse_otpauth_uri("otpauth://totp/Example:alice%40example.com?secret=JBSWY3DPEHPK3PXP")
                .unwrap();
        assert_eq!(account.kind, OtpKind::Totp);
        assert_eq!(account.issuer.as_deref(), Some("Example"));
        assert_eq!(account.account_name, "alice@example.com");
        assert_eq!(account.secret, b"Hello!\xde\xad\xbe\xef");
        assert_eq!(account.algorithm, OtpAlgorithm::Sha1);
        assert_eq!(account.digits, 6);
        assert_eq!(account.period, Some(30));
    }

    #[test]
    fn parses_hotp_counter_and_algorithm() {
        let account = parse_otpauth_uri(
            "otpauth://hotp/Acme:user?secret=JBSWY3DPEHPK3PXP&issuer=Acme&algorithm=SHA256&digits=8&counter=42",
        ).unwrap();
        assert_eq!(account.kind, OtpKind::Hotp);
        assert_eq!(account.issuer.as_deref(), Some("Acme"));
        assert_eq!(account.counter, Some(42));
        assert_eq!(account.algorithm, OtpAlgorithm::Sha256);
        assert_eq!(account.digits, 8);
    }

    #[test]
    fn rejects_duplicate_unknown_and_conflicting_parameters() {
        assert_eq!(
            parse_otpauth_uri("otpauth://totp/a?secret=JBSWY3DPEHPK3PXP&secret=JBSWY3DPEHPK3PXP")
                .unwrap_err(),
            OtpUriError::DuplicateParameter
        );
        assert_eq!(
            parse_otpauth_uri("otpauth://totp/a?secret=JBSWY3DPEHPK3PXP&x=1").unwrap_err(),
            OtpUriError::UnknownParameter
        );
        assert_eq!(
            parse_otpauth_uri("otpauth://totp/One:a?secret=JBSWY3DPEHPK3PXP&issuer=Two")
                .unwrap_err(),
            OtpUriError::InvalidIssuer
        );
    }

    #[test]
    fn rejects_invalid_secrets_and_type_specific_fields() {
        assert_eq!(
            parse_otpauth_uri("otpauth://totp/a?secret=not-valid!").unwrap_err(),
            OtpUriError::InvalidSecret
        );
        assert_eq!(
            parse_otpauth_uri("otpauth://hotp/a?secret=JBSWY3DPEHPK3PXP").unwrap_err(),
            OtpUriError::MissingCounter
        );
        assert_eq!(
            parse_otpauth_uri("otpauth://totp/a?secret=JBSWY3DPEHPK3PXP&period=0").unwrap_err(),
            OtpUriError::InvalidPeriod
        );
    }

    #[test]
    fn debug_output_redacts_secret_material() {
        let account = parse_otpauth_uri("otpauth://totp/a?secret=JBSWY3DPEHPK3PXP").unwrap();
        let debug = format!("{account:?}");
        assert!(debug.contains("[REDACTED]"));
        assert!(!debug.contains("Hello!"));
    }
}
