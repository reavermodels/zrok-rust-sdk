//! Enables and immediately disables a zrok environment.
//!
//! The `enable` call returns the ziti identity and its configuration; the
//! official tooling stores both under `~/.zrok2` to bring up the data plane.
//! This example only exercises the control plane and leaves the identity
//! unused, so it disables the environment again right away.
//!
//! Requires `ZROK2_API_TOKEN` (and optionally `ZROK2_API_ENDPOINT`):
//!
//! ```bash
//! ZROK2_API_TOKEN=<token> cargo run --example environment
//! ```

use zrok_rs::{EnableRequest, ZrokClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let zrok = ZrokClient::from_env()?;

    let response = zrok
        .environment()
        .enable(&EnableRequest {
            description: Some("zrok-rs example".to_string()),
            host: Some(
                hostname()
                    .await
                    .unwrap_or_else(|_| "zrok-rs-example".to_string()),
            ),
        })
        .await?;

    println!("enabled environment: {}", response.identity);
    println!("identity configuration ({} bytes)", response.cfg.len());

    zrok.environment().disable(&response.identity).await?;
    println!("disabled environment: {}", response.identity);
    Ok(())
}

/// Returns the system host name, like the official tooling does by default.
async fn hostname() -> Result<String, Box<dyn std::error::Error>> {
    Ok(tokio::task::spawn_blocking(|| {
        std::env::var("HOSTNAME")
            .or_else(|_| {
                std::fs::read_to_string("/proc/sys/kernel/hostname").map(|h| h.trim().to_string())
            })
            .map_err(|err| err.to_string())
    })
    .await??)
}
