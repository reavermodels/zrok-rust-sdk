# zrok-rs

Async [Rust](https://www.rust-lang.org) SDK for the [zrok](https://zrok.io) controller REST API.

[![CI](https://github.com/reavermodels/zrok-rust-sdk/actions/workflows/ci.yml/badge.svg)](https://github.com/reavermodels/zrok-rust-sdk/actions/workflows/ci.yml)
[![Release](https://github.com/reavermodels/zrok-rust-sdk/actions/workflows/release.yml/badge.svg)](https://github.com/reavermodels/zrok-rust-sdk/actions/workflows/release.yml)
[![Latest release](https://img.shields.io/github/v/release/reavermodels/zrok-rust-sdk)](https://github.com/reavermodels/zrok-rust-sdk/releases/latest)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

[zrok](https://zrok.io) is an open-source, zero-trust sharing platform built on [OpenZiti](https://openziti.io). This crate implements the **zrok controller `api/v2` control plane** — the same API the official Python, Node.js and Go SDKs target — so your Rust applications, services and tooling can manage zrok accounts, environments, shares, accesses, frontends and more, natively and asynchronously.

## Compatibility

| | |
| --- | --- |
| API | zrok controller `api/v2` (zrok >= 2.0, e.g. `v2.0.11`) |
| Default endpoint | `https://api-v2.zrok.io` (the zrok.io service) |
| Authentication | account API token, sent as the `x-token` header |
| Media type | `application/zrok.v1+json` |
| MSRV | Rust 1.85 (edition 2024) |
| TLS | rustls with the `ring` provider, bundled Mozilla roots |

The controller of the hosted zrok.io service also serves the legacy `api/v1` (used by zrok 1.x); point `ZROK2_API_ENDPOINT` at any zrok >= 2.0 controller (self-hosted or the hosted v2 endpoint) to use this SDK.

## Installation

The library is not yet on crates.io; install it from the repository:

```bash
cargo add --git https://github.com/reavermodels/zrok-rust-sdk zrok-rs
```

Looking for a command line client? [`zrok3`](https://github.com/reavermodels/zrok3) is a standalone CLI built on this SDK.

## Quick start

```rust
use zrok_rs::{ZrokClient, ShareMode, BackendMode, ShareRequest};

#[tokio::main]
async fn main() -> Result<(), zrok_rs::Error> {
    let zrok = ZrokClient::from_env()?; // ZROK2_API_ENDPOINT / ZROK2_API_TOKEN
    let configuration = zrok.metadata().configuration().await?;
    println!("controller version: {}", configuration.version);

    let env_zid = std::env::var("ZROK2_ENV_ZID")?;
    let share = zrok
        .share()
        .share(&ShareRequest::new(
            &env_zid,
            ShareMode::Public,
            BackendMode::Proxy,
            "http://localhost:8080",
        ))
        .await?;
    println!("shared at: {}", share.frontend_proxy_endpoints.join(", "));

    Ok(())
}
```

The client is cheap to clone and all operations are async (`reqwest` under the hood). API operations are grouped into sub-clients, one per API group of the controller — mirroring the official zrok SDKs:

| Accessor | API group | Operations |
| --- | --- | --- |
| `zrok.account()` | Account | `change_password`, `invite`, `login`, `regenerate_account_token`, `register`, `reset_password`, `reset_password_request`, `verify` |
| `zrok.admin()` | Admin | accounts, frontends and grants, identities, invite tokens, namespaces and grants, organizations and members, limit classes, skip-interstitial |
| `zrok.agent()` | Agent | `enroll`, `unenroll`, `ping`, `remote_share`, `remote_unshare`, `remote_access`, `remote_unaccess`, `remote_status`, `share_http_healthcheck` |
| `zrok.environment()` | Environment | `enable`, `disable` |
| `zrok.metadata()` | Metadata | `configuration`, `client_version_check`, `overview`, `org_account_overview`, details, filtered listings, metrics, sparklines, `version_inventory` |
| `zrok.share()` | Share | `share`, `update_share`, `unshare`, `access`, `update_access`, `unaccess`, share names and namespaces |

The complete reference is in the rustdoc: `cargo doc --open -p zrok-rs`.

## Authentication

Authenticated calls send the account API token as the `x-token` header:

```rust
let zrok = ZrokClient::new("https://api-v2.zrok.io")?.with_token(token);
```

`ZrokClient::from_env()` reads the endpoint and the token from the environment, matching the official zrok v2 tooling:

| Variable | Meaning | Default |
| --- | --- | --- |
| `ZROK2_API_ENDPOINT` | Controller endpoint (`ZROK_API_ENDPOINT` works but is deprecated) | `https://api-v2.zrok.io` |
| `ZROK2_API_TOKEN` | Account API token | — |

## Error handling

Transport, decoding and controller errors share one type:

```rust
match zrok.share().share(&request).await {
    Ok(share) => println!("shared at {}", share.frontend_proxy_endpoints.join(", ")),
    Err(zrok_rs::Error::Api { status, code, message }) => {
        eprintln!("controller rejected the share: {status} {message} (code {code:?})");
    }
    Err(error) => eprintln!("request failed: {error}"),
}
```

Controller errors keep the HTTP status (`error.status()`), the reported `code` (e.g. `401`) and the message, e.g. `{"code":401,"message":"unauthenticated for invalid credentials"}` surfaces as `Error::Api`.

## Share defaults (matching the official tooling)

`ShareRequest::new` always sends two fields the controller cares about, mirroring the official zrok SDKs and the `zrok2` CLI:

| Field | Default | How to change it |
| --- | --- | --- |
| `authScheme` | `"none"` | `.with_basic_auth(users)` sets `basic` + users, `.with_oauth(provider, domains, interval)` sets `oauth` + provider |
| `permissionMode` | `"closed"` | `.with_open_permission()` opens the share; `.with_access_grants(accounts)` keeps it closed and lists the allowed accounts |

The controller rejects a `POST /share` without a known auth scheme (`error parsing auth scheme`), so the scheme is never omitted; and the official CLI creates shares closed by default, opting in with `--open`, so this crate does the same.

## Command line client

[`zrok3`](https://github.com/reavermodels/zrok3) is a command line client built on this SDK, with JSON
output covering all API groups. It is developed in its own repository — see there for installation
and usage.

## Examples

Runnable examples live in [`examples`](examples):

| Example | What it shows |
| --- | --- |
| `configuration` | Public controller information, no authentication |
| `overview` | Environments, shares and names of the account |
| `environment` | The enable/disable lifecycle |
| `share_lifecycle` | Creating, listing and deleting a share |

Run one with `cargo run --example configuration`.

## Testing

```bash
cargo test --workspace      # unit tests with a mock controller (httpmock)
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

The unit tests run against an in-process mock of the controller — no zrok instance is needed. The same suite runs on Linux, macOS and Windows in [CI](.github/workflows/ci.yml) on every push.

## Roadmap

- **Data plane.** Like the official SDKs' bindings for Go/Python/Node, dialing and listening on shares requires the OpenZiti data plane. Rust has no OpenZiti bindings yet; a follow-up could link `libziti` over FFI. Until then this crate covers the complete control plane: managing environments, shares, accesses, frontends and account resources.
- **crates.io publishing** once the API surface settles.

## License

Apache-2.0 — see [LICENSE](LICENSE).
