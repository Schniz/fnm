use etcetera::BaseStrategy;
use log::debug;
use std::path::{Path, PathBuf};

use crate::path_ext::PathExt;

fn xdg_dir(env: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        let env_var = std::env::var_os(env)?;
        Some(PathBuf::from(env_var))
    } else {
        // On non-Windows platforms, `etcetera` already handles XDG variables
        None
    }
}

fn runtime_dir(basedirs: &impl BaseStrategy) -> Option<PathBuf> {
    xdg_dir("XDG_RUNTIME_DIR").or_else(|| basedirs.runtime_dir())
}

fn state_dir(basedirs: &impl BaseStrategy) -> Option<PathBuf> {
    xdg_dir("XDG_STATE_HOME").or_else(|| basedirs.state_dir())
}

fn cache_dir(basedirs: &impl BaseStrategy) -> PathBuf {
    xdg_dir("XDG_CACHE_HOME").unwrap_or_else(|| basedirs.cache_dir())
}

struct MultishellCandidate {
    base: PathBuf,
    /// When false, `base` is used only if it already exists.
    /// `$XDG_RUNTIME_DIR` is created by the session manager; applications must
    /// not create it (SSH, WSL, and containers often point at a missing path).
    create_if_missing: bool,
}

/// A helper struct for directories in fnm that uses XDG Base Directory Specification
/// if applicable for the platform.
#[derive(Debug, Clone)]
pub struct Directories(
    #[cfg(windows)] etcetera::base_strategy::Windows,
    #[cfg(not(windows))] etcetera::base_strategy::Xdg,
);

impl Default for Directories {
    fn default() -> Self {
        Self(etcetera::choose_base_strategy().expect("choosing base strategy"))
    }
}

impl Directories {
    pub fn strategy(&self) -> &impl BaseStrategy {
        &self.0
    }

    pub fn default_base_dir(&self) -> PathBuf {
        let strategy = self.strategy();
        let modern = strategy.data_dir().join("fnm");
        if modern.exists() {
            return modern;
        }

        let legacy = strategy.home_dir().join(".fnm");
        if legacy.exists() {
            return legacy;
        }

        #[cfg(target_os = "macos")]
        {
            let basedirs = etcetera::base_strategy::Apple::new().expect("Can't get home directory");
            let legacy = basedirs.data_dir().join("fnm");
            if legacy.exists() {
                return legacy;
            }
        }

        modern.ensure_exists_silently()
    }

    pub fn multishell_storage(&self) -> PathBuf {
        let basedirs = self.strategy();
        let mut candidates = Vec::with_capacity(3);
        if let Some(base) = runtime_dir(basedirs) {
            candidates.push(MultishellCandidate {
                base,
                create_if_missing: false,
            });
        }
        if let Some(base) = state_dir(basedirs) {
            candidates.push(MultishellCandidate {
                base,
                create_if_missing: true,
            });
        }
        candidates.push(MultishellCandidate {
            base: cache_dir(basedirs),
            create_if_missing: true,
        });
        select_multishell_dir(&candidates)
    }
}

fn select_multishell_dir(candidates: &[MultishellCandidate]) -> PathBuf {
    let fallback = candidates.last().map_or_else(
        || PathBuf::from("fnm_multishells"),
        |candidate| candidate.base.join("fnm_multishells"),
    );

    for candidate in candidates {
        let dest = candidate.base.join("fnm_multishells");
        if !candidate.create_if_missing && !candidate.base.is_dir() {
            debug!(
                "Multishell directory {} does not exist; trying the next location",
                candidate.base.display()
            );
            continue;
        }
        if directory_is_usable(&dest) {
            return dest;
        }
        debug!("Skipping unusable multishell directory {}", dest.display());
    }

    fallback
}

fn directory_is_usable(dir: &Path) -> bool {
    if dir.is_dir() {
        return directory_is_writable(dir);
    }
    std::fs::create_dir_all(dir).is_ok()
}

fn directory_is_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(
        ".fnm-write-test-{}-{}",
        std::process::id(),
        fastrand::u64(..)
    ));
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(file) => {
            drop(file);
            let _ = std::fs::remove_file(probe);
            true
        }
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn candidate(base: PathBuf, create_if_missing: bool) -> MultishellCandidate {
        MultishellCandidate {
            base,
            create_if_missing,
        }
    }

    #[test]
    fn missing_runtime_directory_falls_back_without_creating_it() {
        let root = tempfile::tempdir().unwrap();
        let runtime = root.path().join("runtime");
        let state = root.path().join("state");
        fs::create_dir(&state).unwrap();

        let chosen = select_multishell_dir(&[
            candidate(runtime.clone(), false),
            candidate(state.clone(), true),
        ]);

        assert_eq!(chosen, state.join("fnm_multishells"));
        assert!(chosen.is_dir());
        assert!(
            !runtime.exists(),
            "a missing XDG_RUNTIME_DIR must not be created"
        );
    }

    #[test]
    fn existing_runtime_directory_is_preferred() {
        let root = tempfile::tempdir().unwrap();
        let runtime = root.path().join("runtime");
        let state = root.path().join("state");
        fs::create_dir(&runtime).unwrap();
        fs::create_dir(&state).unwrap();

        let chosen =
            select_multishell_dir(&[candidate(runtime.clone(), false), candidate(state, true)]);

        assert_eq!(chosen, runtime.join("fnm_multishells"));
        assert!(chosen.is_dir());
    }

    #[test]
    fn missing_state_directory_is_created() {
        let root = tempfile::tempdir().unwrap();
        let state = root.path().join("state");

        let chosen = select_multishell_dir(&[candidate(state.clone(), true)]);

        assert_eq!(chosen, state.join("fnm_multishells"));
        assert!(chosen.is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn unwritable_directory_falls_back_to_the_next_candidate() {
        use std::os::unix::fs::PermissionsExt;

        let root = tempfile::tempdir().unwrap();
        let locked = root.path().join("locked");
        let cache = root.path().join("cache");
        fs::create_dir(&locked).unwrap();
        fs::create_dir(&cache).unwrap();
        let mut locked_perms = fs::metadata(&locked).unwrap().permissions();
        locked_perms.set_mode(0o555);
        fs::set_permissions(&locked, locked_perms).unwrap();

        struct RestorePerms(PathBuf);
        impl Drop for RestorePerms {
            fn drop(&mut self) {
                if let Ok(meta) = fs::metadata(&self.0) {
                    let mut perms = meta.permissions();
                    perms.set_mode(0o755);
                    let _ = fs::set_permissions(&self.0, perms);
                }
            }
        }
        let _restore = RestorePerms(locked.clone());

        let chosen =
            select_multishell_dir(&[candidate(locked, true), candidate(cache.clone(), true)]);

        assert_eq!(chosen, cache.join("fnm_multishells"));
        assert!(chosen.is_dir());
    }
}
