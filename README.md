# zrok-rs

Async [Rust](https://www.rust-lang.org) SDK for the [zrok](https://zrok.io) controller REST API, plus the `zrok-rs` command line client.

[![CI](https://github.com/aldan9610/zrok-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/aldan9610/zrok-rs/actions/workflows/ci.yml)
[![Release](https://github.com/aldan9610/zrok-rs/actions/workflows/release.yml/badge.svg)](https://github.com/aldan9610/zrok-rs/actions/workflows/release.yml)
[![Latest release](https://img.shields.io/github/v/release/aldan9610/zrok-rs)](https://github.com/aldan9610/zrok-rs/releases/latest)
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
cargo add --git https://github.com/aldan9610/zrok-rs zrok-rs
```

or grab a prebuilt `zrok-rs` CLI binary from the [releases page](https://github.com/aldan9610/zrok-rs/releases/latest) (Linux amd64/arm64, macOS amd64/arm64, Windows amd64).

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

## Command line client

The workspace also builds `zrok-rs`, a small CLI that exercises the whole SDK and is handy on its own (JSON output, script-friendly):

```console
$ zrok-rs configuration
{
  "version": "v2.0.11 [d8e5316d]",
  "invitesOpen": true,
  "inviteTokenContact": "invite@zrok.io",
  ...
}

$ export ZROK2_API_TOKEN=<token>

$ zrok-rs env enable --description ci-runner
{ "identity": "zid-...", "cfg": "{...}" }

$ zrok-rs share create --env-zid zid-... \
    --share-mode public --backend-mode proxy --target http://localhost:8080
{
  "frontendProxyEndpoints": ["https://share.example.com"],
  "shareToken": "shr-..."
}

$ zrok-rs share list --env-zid zid-...
$ zrok-rs share get shr-...
$ zrok-rs metrics share shr-... --duration 24h
$ zrok-rs agent status zid-...
$ zrok-rs share delete --env-zid zid-... shr-...
$ zrok-rs env disable zid-...
```

Install it from the repository (requires Rust 1.85+):

```bash
cargo install --git https://github.com/aldan9610/zrok-rs zrok-cli
```

## Examples

Runnable examples live in [`crates/zrok-rs/examples`](crates/zrok-rs/examples):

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
