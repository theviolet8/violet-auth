# OTP core implementation

## Scope

The Rust core currently implements the cryptographic one-time password calculation only:

- HOTP counter mode from RFC 4226.
- TOTP time-step mode from RFC 6238.
- HMAC-SHA-1, HMAC-SHA-256 and HMAC-SHA-512.
- 6–8 decimal digits, preserving leading zeroes.
- TOTP period validation and empty-secret rejection.

## Implementation notes

HMAC and digest operations use the maintained RustCrypto crates hmac, sha1 and sha2. The implementation uses the RFC dynamic truncation operation: the low four bits of the final digest byte select a 4-byte window, interpreted as a big-endian integer with its sign bit cleared, then reduced modulo 10^digits.

TOTP derives the moving counter as floor(unix_time / period) and delegates to HOTP. The time argument is Unix seconds; the core does not read a clock or apply a local timezone.

## Test coverage authored

The unit tests encode the published RFC 4226 SHA-1 HOTP vectors and RFC 6238 SHA-1, SHA-256 and SHA-512 TOTP vectors. Input tests cover empty secrets, invalid digit count, zero period and leading-zero output.

## Not implemented yet

- otpauth:// URI parsing and percent/label handling.
- Base32 decoding and strict secret canonicalization.
- Issuer/account metadata validation.
- Clock abstraction, drift handling and user-facing countdown.
- Secure memory handling / vault encryption.
- End-to-end tests on Android.

## Validation status

Tests are committed but have not yet been executed in this environment because Rust/Cargo are not installed here. The GitHub Actions workflow now runs cargo test --lib before building the Android library; no workflow run is visible yet, so test status remains pending.


## URI parser addition

The otpauth module now parses TOTP and HOTP URIs with the url crate, decodes Base32 secrets, applies standard defaults (SHA-1, six digits, 30-second TOTP period), and validates type-specific fields. Duplicate and unknown query parameters are rejected. If issuer appears in both the label prefix and issuer query parameter, the values must agree. OtpAccount's Debug implementation redacts the decoded secret.

The parser currently supports the core Google Authenticator key URI fields only. Compatibility with vendor-specific extension parameters has not been added. The URI parser tests are committed but await execution in CI.


## Current implementation status — M7.11

The historical "not implemented yet" list above is superseded for these areas: the repository now includes an `otpauth://` parser and Base32 decoding, HOTP/TOTP code paths for SHA-1/SHA-256/SHA-512, account-level integration, TOTP remaining-time calculation, HOTP advancement, and account summary/card projections. Rust host tests passed in Actions run #154. QR camera capture, broader compatibility validation, and end-to-end Android UI tests remain outstanding.
