use std::path::Path;

/// Counts the global packages installed in a Node installation directory,
/// ignoring the bundled `npm` and `corepack` and any hidden entry.
pub fn count_globals(installation_dir: &Path) -> usize {
    let _ = installation_dir;
    todo!()
}
