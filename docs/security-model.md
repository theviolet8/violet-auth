# Initial Security Model

This is a starting threat model, not a security certification.

## Assets

TOTP shared secrets; vault keys and wrapping material; backup files/passphrases; account metadata; clipboard and in-memory OTP values.

## Threats

Device theft; compromised/rooted OS; offline guessing against stolen backups; weak PIN/passphrase; leakage through logs, crash reports, screenshots, clipboard history or memory; malicious QR/import files; dependency or release pipeline compromise; clock manipulation.

## MVP controls

- Encrypt the complete vault at rest with a vetted AEAD.
- Protect key material with Android Keystore where supported; document fallback behavior.
- Use a memory-hard KDF with device-appropriate parameters for passphrase-derived material.
- Apply auto-lock and unlock throttling; do not claim client-side throttling defeats offline attacks.
- Strictly validate QR/URI/import data and bound all parsed sizes and numeric parameters.
- No telemetry, cloud sync, or network permission in MVP without explicit review.
- Redact secrets from logs and debug output.
- Export encrypted backups only by default.
- Clipboard cleanup is best-effort and must be described as such.
- Use signed releases and keep signing secrets outside Git.

## Review gates

Before beta: review KDF, key hierarchy, nonce generation, AEAD, metadata authentication, tamper handling, wrong-password behavior, interrupted writes, migration/rollback, restore, lock lifecycle, biometric enrollment changes, dependency audit, and static analysis. Obtain independent review of vault code.

Before production: external security review or clear disclosure of its absence; public vulnerability reporting; release signing custody; restore/device-migration tests across supported Android versions.

## Limitations

No app can protect secrets from a fully compromised operating system while unlocked. Root detection is not a security boundary. Biometrics are a convenience gate, not a substitute for sound key management.


## Current security implementation notes — M7.11

Implemented controls include XChaCha20-Poly1305 vault payload encryption, Android Keystore AES-GCM wrapping of a random DEK, bounded container parsing, authentication failure handling, app-private no-backup storage, secret-redacted account projections, and best-effort zeroization. This is a prototype, not a security certification. Backup passphrase/KDF flow, complete unlock/auto-lock and biometric UX, recovery/migration review, independent audit, and runtime device validation remain outstanding. Clipboard contents may be retained by the OS or other apps; clipboard erasure cannot be guaranteed.
