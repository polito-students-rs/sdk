pub mod api;
pub mod cli;
pub mod overlay;
pub mod release;
pub mod sync_version;

use anyhow::Result;
use cli::Cli;

fn main() -> Result<()> {
    Cli::process()
}
