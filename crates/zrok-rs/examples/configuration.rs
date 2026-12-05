//! Prints the public configuration of a zrok controller.
//!
//! This call does not need authentication:
//!
//! ```bash
//! cargo run --example configuration
//! ```

use zrok_rs::ZrokClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let zrok = ZrokClient::from_env()?;

    let configuration = zrok.metadata().configuration().await?;
    let version = zrok.metadata().version_inventory().await?;

    println!("controller:      {}", zrok.endpoint());
    println!("controllerVersion: {}", version.controller_version);
    println!("version:         {}", configuration.version);
    println!("invites open:    {}", configuration.invites_open);
    println!("invite contact:  {}", configuration.invite_token_contact);
    Ok(())
}
