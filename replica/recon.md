# Violet Auth — Product Recon Map

Scope: clean-room Android authenticator, offline-first, starting with TOTP.

## Core user journey

Add account by QR or manual entry → validate otpauth data → save in encrypted local vault → display current TOTP and countdown → copy on explicit user action.

## Screen inventory

| Screen | Purpose | Key states |
|---|---|---|
| Onboarding | Explain local-first behavior and create vault | Fresh install, interrupted setup |
| Unlock/setup | Create or unlock vault | Setup, locked, invalid credential, throttled, biometric unavailable |
| Authenticator list | Show accounts and current codes | Empty, populated, searching, locked |
| Add account | Choose QR or manual entry | Permission rationale, invalid input |
| QR scanner | Scan and parse otpauth URI | Permission denied, scanning, malformed/unsupported QR |
| Manual editor | Enter issuer, account, secret, algorithm, digits, period | Validation and success |
| Account detail | Edit metadata or delete account | Read, edit, destructive confirmation |
| Settings | Security, theme, timeout, backup/import | Defaults, changed, unsupported hardware |
| Backup/restore | Export encrypted backup or restore | Progress, wrong passphrase, success/failure |
| Import | Import compatible account exports | Preview, duplicates, unsupported format |
| About/security | Version, privacy, disclosures | Normal |

## Main flows

- Create vault and configure recovery.
- Unlock with primary credential or supported biometric.
- Add manually with strict Base32 and parameter validation.
- Scan QR and accept only supported otpauth payloads.
- Generate TOTP from trusted wall-clock time and show remaining validity.
- Copy code only on explicit tap.
- Edit/delete with confirmation.
- Configure theme, auto-lock, biometric and clipboard behavior.
- Export/restore encrypted backup.
- Import selected formats with preview and conflict handling.

## Component inventory

App bar; account row/card; OTP digits; countdown/progress; copy affordance; search; empty state; primary/secondary/destructive buttons; labeled fields and validation; QR preview; confirmation sheet; permission rationale; theme selector; security settings; backup progress/result.

## Domain model (initial)

OtpAccount:
- stable random ID
- issuer and account label
- Base32-decoded secret bytes (sensitive)
- algorithm: SHA1, SHA256, SHA512
- digits: validated supported value, normally 6 or 8
- period_seconds: bounded positive integer, normally 30
- optional HOTP counter for future support
- created/updated timestamps and sort order

Vault metadata:
- schema version
- salt and KDF parameters
- encryption and key-wrapping metadata
- migration/version metadata

## MVP exclusions

Cloud sync, accounts/login, server-side OTP, push auth, password-manager features, desktop clients, proprietary protocols, copying reference branding/assets/code, and importing every vendor format.

## Risks

Highest risks: key lifecycle and Android Keystore integration; robust QR/URI parsing; Android lifecycle and clock changes; backup/restore; UI toolkit compatibility and release signing.


## Delivery status — M7.11

The current implementation covers manual `otpauth://` import, encrypted local persistence prototype, TOTP/HOTP generation, countdown, copy, search, deletion, HOTP advancement, and foundational account-card/rename APIs. The complete screen inventory above remains the product target, not a claim of completion. QR scanner, onboarding/unlock, settings, backup/restore, account-detail editing UI, and complete account-card list UI remain to be implemented.
