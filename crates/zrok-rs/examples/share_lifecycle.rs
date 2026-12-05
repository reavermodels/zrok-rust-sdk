//! Creates a public share of a local HTTP service, lists it and deletes it.
//!
//! The control plane registers the share, but the data plane (the OpenZiti
//! overlay that actually proxies traffic) is out of scope of the SDK for now,
//! so the share backend is not served: this example demonstrates the share
//! lifecycle only.
//!
//! Requires `ZROK2_API_TOKEN` (and optionally `ZROK2_API_ENDPOINT`):
//!
//! ```bash
//! ZROK2_API_TOKEN=<token> cargo run --example share_lifecycle
//! ```

use zrok_rs::{BackendMode, ListSharesParams, ShareMode, ShareRequest, UnshareRequest, ZrokClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let zrok = ZrokClient::from_env()?;

    // Environments need to exist first; use `zrok-rs env enable` or the
    // `environment` example to create one and set its ziti identity here.
    let env_zid = std::env::var("ZROK2_ENV_ZID")
        .map_err(|_| "set ZROK2_ENV_ZID to the ziti identity of an enabled environment")?;

    println!("creating share...");
    let share = zrok
        .share()
        .share(&ShareRequest::new(
            &env_zid,
            ShareMode::Public,
            BackendMode::Proxy,
            "http://localhost:8080",
        ))
        .await?;
    println!("created share: {}", share.share_token);
    println!(
        "endpoints:     {}",
        share.frontend_proxy_endpoints.join(", ")
    );

    let list = zrok
        .metadata()
        .list_shares(&ListSharesParams {
            env_zid: Some(env_zid.clone()),
            ..ListSharesParams::default()
        })
        .await?;
    println!("shares in environment: {}", list.shares.len());

    zrok.share()
        .unshare(&UnshareRequest {
            env_zid,
            share_token: share.share_token.clone(),
        })
        .await?;
    println!("deleted share: {}", share.share_token);
    Ok(())
}
