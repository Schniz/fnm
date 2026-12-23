use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// Counts the global packages installed in a Node installation directory,
/// ignoring the bundled `npm` and `corepack` and any hidden entry.
pub fn count_globals(installation_dir: &Path) -> usize {
    let modules_dir = modules_dir(installation_dir);

    visible_entries(&modules_dir)
        .filter(|name| name != "npm" && name != "corepack")
        .map(|name| {
            if name.to_string_lossy().starts_with('@') {
                visible_entries(&modules_dir.join(name)).count()
            } else {
                1
            }
        })
        .sum()
}

fn modules_dir(installation_dir: &Path) -> PathBuf {
    if cfg!(windows) {
        installation_dir.join("node_modules")
    } else {
        installation_dir.join("lib").join("node_modules")
    }
}

/// Names of the non-hidden entries of `dir`, or nothing if it can't be read.
fn visible_entries(dir: &Path) -> impl Iterator<Item = OsString> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .filter(|name| !is_hidden(name))
}

fn is_hidden(name: &OsStr) -> bool {
    name.to_string_lossy().starts_with('.')
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use std::fs;

    fn installation_with(packages: &[&str]) -> tempfile::TempDir {
        let installation = tempfile::tempdir().unwrap();
        for package in packages {
            fs::create_dir_all(modules_dir(installation.path()).join(package)).unwrap();
        }
        installation
    }

    #[test]
    fn test_missing_directory() {
        let installation = tempfile::tempdir().unwrap();
        assert_eq!(count_globals(&installation.path().join("nope")), 0);
    }

    #[test]
    fn test_ignores_bundled_and_hidden_entries() {
        let installation = installation_with(&["npm", "corepack", ".bin"]);
        assert_eq!(count_globals(installation.path()), 0);
    }

    #[test]
    fn test_counts_packages_and_scoped_packages() {
        let installation = installation_with(&[
            "npm",
            "corepack",
            ".bin",
            "foo",
            "@scope/a",
            "@scope/b",
            "@scope/.hidden",
        ]);
        assert_eq!(count_globals(installation.path()), 3);
    }

    #[test]
    fn test_counts_a_loose_file() {
        let installation = installation_with(&[""]);
        fs::write(modules_dir(installation.path()).join("file"), "").unwrap();
        assert_eq!(count_globals(installation.path()), 1);
    }

    #[test]
    fn test_empty_scope() {
        let installation = installation_with(&["@empty"]);
        assert_eq!(count_globals(installation.path()), 0);
    }

    #[cfg(unix)]
    #[test]
    fn test_follows_symlinked_scope() {
        let installation = installation_with(&[""]);
        let target = tempfile::tempdir().unwrap();
        fs::create_dir(target.path().join("c")).unwrap();
        std::os::unix::fs::symlink(
            target.path(),
            modules_dir(installation.path()).join("@linked"),
        )
        .unwrap();
        assert_eq!(count_globals(installation.path()), 1);
    }
}
