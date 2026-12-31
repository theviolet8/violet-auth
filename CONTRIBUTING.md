# Contributing

Read `PROGRESS.md`, `docs/architecture.md`, and `docs/security-model.md` before making changes.

- Keep implementation clean-room; do not copy code or assets from reference projects.
- Discuss crypto/storage changes before implementation.
- Format Rust with `cargo fmt`; run tests and clippy for affected crates.
- Add RFC-based test vectors for OTP and URI behavior.
- Never log or commit secrets.
- Update documentation and `PROGRESS.md` at each milestone.

Changes to vault encryption, KDF parameters, key storage, backup/restore, authentication, or secret lifetime require explicit design notes and review. Do not invent cryptography.
