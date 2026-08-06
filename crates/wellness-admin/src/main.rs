//! Administrative command-line interface for Wildfire Wellness.

use anyhow::{Context, ensure};
use clap::{Parser, Subcommand};
use wildfire_wellness_core::{NO_CLAIM_STATEMENT, PRODUCT_RELEASE_LABEL};
use wildfire_wellness_storage::WellnessStore;

/// Administrative commands for a local or shared deployment.
#[derive(Debug, Parser)]
#[command(
    name = "wildfire-wellness-admin",
    version,
    about = "Administer Wildfire Wellness."
)]
struct Args {
    /// Database URL. The default is a local SQLite file.
    #[arg(
        long,
        env = "WILDFIRE_WELLNESS_DATABASE_URL",
        default_value = "sqlite://wildfire-wellness.db?mode=rwc"
    )]
    database_url: String,
    #[command(subcommand)]
    command: Command,
}

/// Supported administrative operations.
#[derive(Debug, Subcommand)]
enum Command {
    /// Validate storage connectivity and apply the package schema.
    Check,
    /// Insert a minimal synthetic data set for local evaluation.
    SeedDemo,
    /// Print the public product statement.
    Statement,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    require_local_sqlite(&args.database_url)?;
    match args.command {
        Command::Statement => {
            println!("{PRODUCT_RELEASE_LABEL}\n\n{NO_CLAIM_STATEMENT}");
        }
        Command::Check => {
            WellnessStore::connect(&args.database_url)
                .await
                .with_context(|| "storage validation failed")?;
            println!("Storage is ready.");
        }
        Command::SeedDemo => {
            let store = WellnessStore::connect(&args.database_url)
                .await
                .with_context(|| "unable to open the configured data store")?;
            store
                .seed_demo()
                .await
                .context("unable to add synthetic demo data")?;
            println!("Synthetic local demo data added.");
        }
    }
    Ok(())
}

fn require_local_sqlite(database_url: &str) -> anyhow::Result<()> {
    ensure!(
        database_url.starts_with("sqlite:"),
        "Wildfire Wellness only supports local SQLite database URLs."
    );
    Ok(())
}
