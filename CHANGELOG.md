# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1] - 2026-12-05

Repository reorganization; no functional API changes.

### Changed

- Repository renamed to `zrok-rust-sdk` and flattened to a single-crate
  layout: the `zrok-rs` package now lives at the repository root.
- The release workflow ships only the crate package and its checksum;
  prebuilt binaries moved to the
  [zrok3](https://github.com/aldan9610/zrok3) repository.

### Removed

- The `zrok-rs` command line client moved out of this repository; it is
  now developed as [`zrok3`](https://github.com/aldan9610/zrok3).

## [0.1.0] - 2026-12-05

Initial release.

### Added

- `ZrokClient`: async client for the zrok controller `api/v2` REST API
  (zrok >= 2.0), with `x-token` authentication, the
  `application/zrok.v1+json` media type and `ZROK2_API_ENDPOINT` /
  `ZROK2_API_TOKEN` environment construction (deprecated `ZROK_API_ENDPOINT`
  still honored).
- Full API groups, mirroring the official zrok SDKs:
  - Account: invitations, login, registration, password management,
    token regeneration, registration-token verification.
  - Environment: enable and disable.
  - Share: create/update/delete shares and accesses, share names and
    namespaces, name reservations.
  - Metadata: configuration, overview (including per-organization accounts),
    account/environment/share/frontend details, filtered listings with
    operator and activity filters, metrics and sparklines, version inventory.
  - Admin: accounts, frontends and grants, identities, invite tokens,
    namespaces and grants, organizations and members, limit classes,
    skip-interstitial grants.
  - Agent: enroll, unenroll, ping, remote share/access lifecycle, remote
    status, share HTTP health checks.
- Typed request/response models with tolerant deserialization, enums for
  share/backend/permission modes.
- Unified `Error` type that preserves controller error codes and messages.
- `zrok-rs` CLI with JSON output covering all API groups.
- Runnable examples: configuration, overview, environment, share lifecycle.
- CI (fmt, clippy, tests on Linux/macOS/Windows) and release workflow
  (crate package plus prebuilt static binaries for Linux amd64/arm64,
  macOS amd64/arm64 and Windows amd64 with checksums).

[0.1.1]: https://github.com/aldan9610/zrok-rust-sdk/releases/tag/v0.1.1
[0.1.0]: https://github.com/aldan9610/zrok-rust-sdk/commit/740e134
