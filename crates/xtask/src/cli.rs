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
    /// Render target/codegen/<api>.yml from spec/<api>/codegen with the current version of each
    /// polito-api-* crate
    SyncVersion,
    /// Apply spec/<api>/overlays/*.yaml to spec/<api>/openapi.yaml into
    /// target/codegen/<api>/openapi.yaml, for every API
    ApplyOverlays,
    /// Release one crate: bump its version if asked to, then commit, tag `<crate>-vX.Y.Z` and push
    Release {
        /// crate to release
        #[arg(value_enum, ignore_case = true, value_name = "CRATE")]
        krate: Crate,
        /// semver component to increment; omit it to release the current version
        #[arg(value_enum, ignore_case = true)]
        bump: Option<Bump>,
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
