use crate::version::Version;
use std::collections::HashSet;

/// Every installed semver version except the newest of its group, sorted
/// from oldest to newest. A group is a major version, or a `major.minor`
/// pair when `by_minor` is set or the major is `0`. Versions whose `v_str()`
/// is in `protected` are never returned.
pub fn versions_to_prune(
    installed: &[Version],
    protected: &HashSet<String>,
    by_minor: bool,
) -> Vec<Version> {
    let _ = (installed, protected, by_minor);
    todo!()
}
