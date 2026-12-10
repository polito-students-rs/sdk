use crate::overlay::apply_overlays;
use crate::release::{Bump, Crate, release};
use crate::sync_version::render_rust_gen_config;
use anyhow::{Ok, Result};
use clap::{Parser, Subcommand};

/// Wrapper struct that encapsule all command
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Render target/codegen/*.yml from spec/codegen with the current polito-api version
    SyncVersion,
    /// Apply spec/overlays/*.yaml to spec/openapi.yaml into target/codegen/openapi.yaml
    ApplyOverlays,
    /// Bump the version of one crate, then commit, tag `<crate>-vX.Y.Z` and push
    Release {
        /// crate to release
        #[arg(value_enum, ignore_case = true, value_name = "CRATE")]
        krate: Crate,
        /// semver component to increment
        #[arg(value_enum, ignore_case = true)]
        bump: Bump,
        /// commit and tag locally without pushing
        #[arg(long)]
        no_push: bool,
    },
}

impl Cli {
    pub fn process() -> Result<()> {
        let cli = Self::parse();
        match &cli.command {
            Some(Commands::SyncVersion) => render_rust_gen_config(),
            Some(Commands::ApplyOverlays) => apply_overlays(),
            Some(Commands::Release {
                krate,
                bump,
                no_push,
            }) => release(*krate, *bump, !no_push),
            None => Ok(()),
        }
    }
}
