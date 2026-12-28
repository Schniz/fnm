use crate::version::Version;
use std::collections::HashSet;

/// Every installed stable semver version except the newest of its group,
/// sorted from oldest to newest, without duplicates. A group is a major
/// version, or a `major.minor` pair when `by_minor` is set or the major is `0`.
/// Pre-releases are ignored, as in `nvm prune`: they are never returned nor
/// considered the newest of a group. Versions whose `v_str()` is in
/// `protected` are never returned.
pub fn versions_to_prune(
    installed: &[Version],
    protected: &HashSet<String>,
    by_minor: bool,
) -> Vec<Version> {
    let mut semvers: Vec<_> = installed
        .iter()
        .filter_map(|version| match version {
            Version::Semver(semver) if !semver.is_prerelease() => Some(semver),
            _ => None,
        })
        .collect();
    semvers.sort_unstable();
    // Equality ignores build metadata, so a version can't outdate itself.
    semvers.dedup();

    let group = |v: &node_semver::Version| (v.major, (by_minor || v.major == 0).then_some(v.minor));

    // Once sorted, a version is outdated if the next one is in the same group.
    semvers
        .windows(2)
        .filter(|pair| group(pair[0]) == group(pair[1]))
        .map(|pair| Version::Semver(pair[0].clone()))
        .filter(|version| !protected.contains(&version.v_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn versions(list: &[&str]) -> Vec<Version> {
        list.iter().map(|v| Version::parse(v).unwrap()).collect()
    }

    fn prune(installed: &[&str], protected: &[&str], by_minor: bool) -> Vec<Version> {
        let protected = protected.iter().map(ToString::to_string).collect();
        versions_to_prune(&versions(installed), &protected, by_minor)
    }

    #[test]
    fn test_groups_by_major() {
        let installed = ["v16.20.2", "v18.20.5", "v18.20.7", "v20.17.0"];
        assert_eq!(prune(&installed, &[], false), versions(&["v18.20.5"]));
    }

    #[test]
    fn test_groups_by_minor() {
        let installed = ["v18.20.5", "v18.20.7", "v18.21.0"];
        assert_eq!(prune(&installed, &[], true), versions(&["v18.20.5"]));
    }

    #[test]
    fn test_groups_major_zero_by_minor() {
        let installed = ["v0.10.48", "v0.10.49", "v0.12.18"];
        assert_eq!(prune(&installed, &[], false), versions(&["v0.10.48"]));
    }

    #[test]
    fn test_keeps_newest_and_protected() {
        let installed = ["v18.0.0", "v18.1.0", "v18.2.0"];
        assert_eq!(
            prune(&installed, &["v18.1.0"], false),
            versions(&["v18.0.0"])
        );
    }

    #[test]
    fn test_protected_newest_does_not_keep_another_version() {
        let installed = ["v18.0.0", "v18.1.0", "v18.2.0"];
        assert_eq!(
            prune(&installed, &["v18.2.0"], false),
            versions(&["v18.0.0", "v18.1.0"])
        );
    }

    #[test]
    fn test_sorts_numerically() {
        let installed = ["v18.10.0", "v18.9.0", "v18.9.10", "v18.9.2"];
        assert_eq!(
            prune(&installed, &[], false),
            versions(&["v18.9.0", "v18.9.2", "v18.9.10"])
        );
    }

    #[test]
    fn test_ignores_non_semver_versions() {
        let installed = [
            "system",
            "my-alias",
            "lts-argon",
            "v18.0.0",
            "v18.1.0",
            "latest",
        ];
        let mut installed = versions(&installed);
        installed.push(Version::Latest);
        assert_eq!(
            versions_to_prune(&installed, &HashSet::new(), false),
            versions(&["v18.0.0"])
        );
    }

    #[test]
    fn test_prerelease_is_not_the_newest_of_its_group() {
        let installed = ["v22.11.0", "v22.12.0-rc.1"];
        assert_eq!(prune(&installed, &[], false), versions(&[]));
    }

    #[test]
    fn test_prereleases_are_never_pruned() {
        let installed = [
            "v22.9.0-nightly20240901",
            "v22.10.0",
            "v22.11.0",
            "v22.12.0-rc.1",
        ];
        assert_eq!(prune(&installed, &[], false), versions(&["v22.10.0"]));
    }

    #[test]
    fn test_duplicates_are_pruned_once() {
        let installed = ["v18.0.0", "v18.1.0", "18.0.0"];
        assert_eq!(prune(&installed, &[], false), versions(&["v18.0.0"]));
    }

    #[test]
    fn test_duplicated_newest_is_kept() {
        let installed = ["v18.1.0", "18.1.0", "v18.1.0+a", "v18.1.0+b"];
        assert_eq!(prune(&installed, &[], false), versions(&[]));
    }

    #[test]
    fn test_empty_list() {
        assert_eq!(prune(&[], &[], false), versions(&[]));
    }
}
