use hmac::{Hmac, Mac};
use sha1::Sha1;
use sha2::{Sha256, Sha512};

/// Hash function used by HOTP/TOTP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtpAlgorithm {
    Sha1,
    Sha256,
    Sha512,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtpError {
    EmptySecret,
    InvalidDigits,
    InvalidPeriod,
    CounterOverflow,
    InvalidMac,
}

impl core::fmt::Display for OtpError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Self::EmptySecret => "OTP secret must not be empty",
            Self::InvalidDigits => "OTP digits must be between 6 and 8",
            Self::InvalidPeriod => "TOTP period must be greater than zero",
            Self::CounterOverflow => "TOTP counter overflow",
            Self::InvalidMac => "unable to compute OTP authenticator",
        };
        f.write_str(message)
    }
}

impl std::error::Error for OtpError {}

fn truncate(mac: &[u8], digits: u32) -> Result<String, OtpError> {
    if !(6..=8).contains(&digits) {
        return Err(OtpError::InvalidDigits);
    }
    if mac.len() < 20 {
        return Err(OtpError::InvalidMac);
    }

    let offset = (mac[mac.len() - 1] & 0x0f) as usize;
    let chunk = mac.get(offset..offset + 4).ok_or(OtpError::InvalidMac)?;
    let binary = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) & 0x7fff_ffff;
    let modulus = 10_u32.pow(digits);
    Ok(format!(
        "{:0width$}",
        binary % modulus,
        width = digits as usize
    ))
}

fn counter_bytes(counter: u64) -> [u8; 8] {
    counter.to_be_bytes()
}

/// Return the number of whole seconds until the current TOTP step expires.
/// At an exact period boundary, a full period remains.
pub fn totp_remaining_seconds(unix_time: u64, period: u64) -> Result<u64, OtpError> {
    if period == 0 {
        return Err(OtpError::InvalidPeriod);
    }
    Ok(period - (unix_time % period))
}

/// Generate an HOTP value for a secret and moving counter (RFC 4226).
pub fn hotp(
    secret: &[u8],
    counter: u64,
    digits: u32,
    algorithm: OtpAlgorithm,
) -> Result<String, OtpError> {
    if secret.is_empty() {
        return Err(OtpError::EmptySecret);
    }
    let message = counter_bytes(counter);
    let mac = match algorithm {
        OtpAlgorithm::Sha1 => {
            let mut h = Hmac::<Sha1>::new_from_slice(secret).map_err(|_| OtpError::InvalidMac)?;
            h.update(&message);
            h.finalize().into_bytes().to_vec()
        }
        OtpAlgorithm::Sha256 => {
            let mut h = Hmac::<Sha256>::new_from_slice(secret).map_err(|_| OtpError::InvalidMac)?;
            h.update(&message);
            h.finalize().into_bytes().to_vec()
        }
        OtpAlgorithm::Sha512 => {
            let mut h = Hmac::<Sha512>::new_from_slice(secret).map_err(|_| OtpError::InvalidMac)?;
            h.update(&message);
            h.finalize().into_bytes().to_vec()
        }
    };
    truncate(&mac, digits)
}

/// Generate a TOTP value for Unix time in seconds (RFC 6238).
pub fn totp(
    secret: &[u8],
    unix_time: u64,
    period: u64,
    digits: u32,
    algorithm: OtpAlgorithm,
) -> Result<String, OtpError> {
    if period == 0 {
        return Err(OtpError::InvalidPeriod);
    }
    let counter = unix_time
        .checked_div(period)
        .ok_or(OtpError::CounterOverflow)?;
    hotp(secret, counter, digits, algorithm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc_4226_sha1_test_vectors() {
        let secret = b"12345678901234567890";
        let expected = [
            "755224", "287082", "359152", "969429", "338314", "254676", "287922", "162583",
            "399871", "520489",
        ];
        for (counter, code) in expected.iter().enumerate() {
            assert_eq!(
                hotp(secret, counter as u64, 6, OtpAlgorithm::Sha1).unwrap(),
                *code
            );
        }
    }

    #[test]
    fn rfc_6238_sha1_test_vectors() {
        let secret = b"12345678901234567890";
        let vectors = [
            (59, "94287082"),
            (1_111_111_109, "07081804"),
            (1_111_111_111, "14050471"),
            (1_234_567_890, "89005924"),
            (2_000_000_000, "69279037"),
            (20_000_000_000, "65353130"),
        ];
        for (time, expected) in vectors {
            assert_eq!(
                totp(secret, time, 30, 8, OtpAlgorithm::Sha1).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn rfc_6238_sha256_test_vectors() {
        let secret = b"12345678901234567890123456789012";
        let vectors = [
            (59, "46119246"),
            (1_111_111_109, "68084774"),
            (1_111_111_111, "67062674"),
            (1_234_567_890, "91819424"),
            (2_000_000_000, "90698825"),
            (20_000_000_000, "77737706"),
        ];
        for (time, expected) in vectors {
            assert_eq!(
                totp(secret, time, 30, 8, OtpAlgorithm::Sha256).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn rfc_6238_sha512_test_vectors() {
        let secret = b"1234567890123456789012345678901234567890123456789012345678901234";
        let vectors = [
            (59, "90693936"),
            (1_111_111_109, "25091201"),
            (1_111_111_111, "99943326"),
            (1_234_567_890, "93441116"),
            (2_000_000_000, "38618901"),
            (20_000_000_000, "47863826"),
        ];
        for (time, expected) in vectors {
            assert_eq!(
                totp(secret, time, 30, 8, OtpAlgorithm::Sha512).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn totp_remaining_time_handles_step_boundaries() {
        assert_eq!(totp_remaining_seconds(0, 30).unwrap(), 30);
        assert_eq!(totp_remaining_seconds(1, 30).unwrap(), 29);
        assert_eq!(totp_remaining_seconds(29, 30).unwrap(), 1);
        assert_eq!(totp_remaining_seconds(30, 30).unwrap(), 30);
        assert_eq!(totp_remaining_seconds(59, 30).unwrap(), 1);
        assert_eq!(totp_remaining_seconds(60, 30).unwrap(), 30);
        assert_eq!(totp_remaining_seconds(1, 0), Err(OtpError::InvalidPeriod));
    }

    #[test]
    fn rejects_invalid_inputs_and_preserves_leading_zeroes() {
        assert_eq!(
            hotp(b"", 0, 6, OtpAlgorithm::Sha1),
            Err(OtpError::EmptySecret)
        );
        assert_eq!(
            hotp(b"secret", 0, 5, OtpAlgorithm::Sha1),
            Err(OtpError::InvalidDigits)
        );
        assert_eq!(
            totp(b"secret", 1, 0, 6, OtpAlgorithm::Sha1),
            Err(OtpError::InvalidPeriod)
        );
        assert_eq!(
            totp(
                b"12345678901234567890",
                1_111_111_109,
                30,
                8,
                OtpAlgorithm::Sha1
            )
            .unwrap(),
            "07081804"
        );
    }
}
