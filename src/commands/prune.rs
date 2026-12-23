// Temporary: these allows go away once `Prune::apply` is implemented.
#[allow(dead_code)]
mod confirm;
#[allow(dead_code)]
mod globals;
#[allow(dead_code)]
mod selection;

use super::command::Command;
use crate::config::FnmConfig;
use crate::installed_versions;
use thiserror::Error;

#[derive(clap::Parser, Debug)]
pub struct Prune {
    /// Keep the newest install per minor version instead of per major version
    #[clap(long)]
    minor: bool,

    /// Show the versions that would be removed, without removing them
    #[clap(long)]
    dry_run: bool,

    /// Remove the versions without asking for confirmation
    #[clap(long)]
    force: bool,
}

impl Command for Prune {
    type Error = Error;

    fn apply(self, _config: &FnmConfig) -> Result<(), Self::Error> {
        todo!()
    }
}

#[allow(dead_code)]
#[derive(Debug, Error)]
pub enum Error {
    #[error("Can't get locally installed versions: {}", source)]
    VersionListingError { source: installed_versions::Error },
    #[error("Pruned {} version(s); {} failed.", removed, failed)]
    SomeFailed { removed: usize, failed: usize },
}
