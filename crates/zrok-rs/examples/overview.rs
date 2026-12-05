//! Prints the overview of the account: environments, shares and names.
//!
//! Requires `ZROK2_API_TOKEN` (and optionally `ZROK2_API_ENDPOINT`):
//!
//! ```bash
//! ZROK2_API_TOKEN=<token> cargo run --example overview
//! ```

use zrok_rs::ZrokClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let zrok = ZrokClient::from_env()?;

    let overview = zrok.metadata().overview().await?;
    println!("account limited: {}", overview.account_limited);

    for item in &overview.environments {
        let environment = &item.environment;
        println!(
            "environment {} ({})",
            environment.z_id, environment.description
        );
        for share in &item.shares {
            println!(
                "  share {} [{} {}] -> {}",
                share.share_token,
                share.share_mode,
                share.backend_mode,
                share.frontend_endpoints.join(", ")
            );
        }
    }

    if !overview.names.is_empty() {
        println!("names:");
        for name in &overview.names {
            println!("  {} (namespace {})", name.name, name.namespace_name);
        }
    }
    Ok(())
}
