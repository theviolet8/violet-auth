# Security Policy

Violet Auth is in early development and is not suitable yet for protecting important accounts.

Never post OTP seeds, recovery codes, passwords, vault files, or account exports in public issues.

For suspected vulnerabilities, contact the repository owner privately through GitHub Security Advisories if enabled. Include affected commit/version, impact, and reproduction steps without real credentials. No response-time SLA is promised at this stage.


## Current security status — 2026-12-31

The project now contains an encrypted local vault prototype, Android Keystore AES-GCM DEK wrapping via JNI, and fail-closed storage paths. These controls have not received an independent security audit or complete device/runtime validation. Do not rely on Violet Auth as the sole authenticator for critical accounts. Backup/restore, full unlock/auto-lock and biometric flows, release signing, and recovery testing remain incomplete. Report suspected vulnerabilities privately; never include real OTP seeds or vault exports.
