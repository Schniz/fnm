mod confirm;
mod globals;
mod selection;

use super::command::Command;
use super::uninstall::remove_version;
use crate::alias::list_aliases;
use crate::config::FnmConfig;
use crate::current_version::current_version;
use crate::installed_versions;
use crate::outln;
use crate::version::Version;
use std::collections::HashSet;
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

    fn apply(self, config: &FnmConfig) -> Result<(), Self::Error> {
        outln!(config, Info, "Pruning old versions...");
        if self.dry_run {
            outln!(config, Info, "Dry run: nothing will be removed.");
        }

        let installed = installed_versions::list(config.installations_dir())
            .map_err(|source| Error::VersionListingError { source })?;
        let protected = protected_versions(config);

        let mut versions = vec![];
        let mut lines = vec![];
        for version in selection::versions_to_prune(&installed, &protected, self.minor) {
            let installation_path = version.installation_path(config);
            if !installation_path.exists() {
                continue;
            }
            lines.push(list_line(
                &version,
                globals::count_globals(&installation_path),
            ));
            versions.push(version);
        }

        if versions.is_empty() {
            outln!(
                config,
                Info,
                "Nothing to prune: every installed version is the newest in its group, the current version, or aliased."
            );
            return Ok(());
        }

        if self.dry_run {
            outln!(config, Info, "These versions would be removed:");
            for line in &lines {
                outln!(config, Info, "{}", line);
            }
            return Ok(());
        }

        if self.force {
            outln!(config, Info, "These versions will be removed:");
            for line in &lines {
                outln!(config, Info, "{}", line);
            }
        } else {
            // The confirmation needs the list, so it ignores the log level.
            println!("These versions will be removed:");
            for line in &lines {
                println!("{line}");
            }
            if !confirm::ask("Proceed? (y/N)") {
                outln!(config, Info, "Aborted.");
                return Ok(());
            }
        }

        remove_all(config, &versions, |version| {
            remove_version(config, version).is_ok()
        })
    }
}

/// The current version and every version an alias points to.
fn protected_versions(config: &FnmConfig) -> HashSet<String> {
    let mut protected: HashSet<String> = list_aliases(config)
        .unwrap_or_default()
        .iter()
        .map(|alias| alias.s_ver().to_string())
        .collect();
    if let Ok(Some(version @ Version::Semver(_))) = current_version(config) {
        protected.insert(version.v_str());
    }
    protected
}

fn list_line(version: &Version, globals: usize) -> String {
    if globals > 0 {
        format!("  {version} (warning: also removes {globals} global module(s))")
    } else {
        format!("  {version}")
    }
}

/// Removes every version, even if some of them fail.
fn remove_all(
    config: &FnmConfig,
    versions: &[Version],
    mut remove: impl FnMut(&Version) -> bool,
) -> Result<(), Error> {
    let mut removed = 0;
    let mut failed = 0;
    for version in versions {
        if remove(version) {
            outln!(config, Info, "Uninstalled {}.", version);
            removed += 1;
        } else {
            outln!(config, Error, "Failed to uninstall {}.", version);
            failed += 1;
        }
    }

    if failed > 0 {
        return Err(Error::SomeFailed { removed, failed });
    }
    outln!(config, Info, "Pruned {} version(s).", removed);
    Ok(())
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Can't get locally installed versions: {}", source)]
    VersionListingError { source: installed_versions::Error },
    #[error("Pruned {} version(s); {} failed.", removed, failed)]
    SomeFailed { removed: usize, failed: usize },
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn versions(list: &[&str]) -> Vec<Version> {
        list.iter().map(|v| Version::parse(v).unwrap()).collect()
    }

    #[test]
    fn test_remove_all_keeps_going_after_a_failure() {
        let versions = versions(&["v18.0.0", "v18.1.0", "v18.2.0"]);
        let mut attempted = vec![];
        let result = remove_all(&FnmConfig::default(), &versions, |version| {
            attempted.push(version.v_str());
            version.v_str() != "v18.0.0"
        });

        assert_eq!(attempted, vec!["v18.0.0", "v18.1.0", "v18.2.0"]);
        assert!(matches!(
            result,
            Err(Error::SomeFailed {
                removed: 2,
                failed: 1
            })
        ));
        assert_eq!(
            result.unwrap_err().to_string(),
            "Pruned 2 version(s); 1 failed."
        );
    }

    #[test]
    fn test_remove_all_succeeds_when_nothing_fails() {
        let versions = versions(&["v18.0.0", "v18.1.0"]);
        assert!(remove_all(&FnmConfig::default(), &versions, |_| true).is_ok());
    }

    #[test]
    fn test_list_line() {
        let version = Version::parse("v16.0.0").unwrap();
        assert_eq!(list_line(&version, 0), "  v16.0.0");
        assert_eq!(
            list_line(&version, 2),
            "  v16.0.0 (warning: also removes 2 global module(s))"
        );
    }
}
