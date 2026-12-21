use std::fmt::{Debug, Display};
use std::path::Path;

use clap::ValueEnum;
use indoc::formatdoc;

use crate::config::FnmConfig;
use crate::version_file_strategy::VersionFileStrategy;

// Bash and Zsh subshells inherit a copy of the environment, but share the link
// that `fnm use` updates. Only copy it on the first use at a deeper shell level.
pub(super) fn use_on_cd_hook(config: &FnmConfig, hook: &str, depth: &str) -> String {
    let should_use = match config.version_file_strategy() {
        VersionFileStrategy::Local if config.resolve_engines() => {
            "[[ -f .node-version || -f .nvmrc || -f package.json ]]"
        }
        VersionFileStrategy::Local => "[[ -f .node-version || -f .nvmrc ]]",
        VersionFileStrategy::Recursive => "true",
    };

    // Only replace the link name: Git Bash uses different path formats in
    // PATH and FNM_MULTISHELL_PATH, and prepending would leave the parent on PATH.
    formatdoc!(
        r#"
            __fnm_multishell_depth=${depth}
            {hook}() {{
                if {should_use}; then
                    if (( {depth} > __fnm_multishell_depth )); then
                        local __fnm_old="${{FNM_MULTISHELL_PATH##*[\\/]}}" __fnm_new || return $?
                        __fnm_new=$(fnm env --fork-multishell "$FNM_MULTISHELL_PATH") || return $?
                        export FNM_MULTISHELL_PATH="${{FNM_MULTISHELL_PATH%"$__fnm_old"}}$__fnm_new" || return $?
                        export PATH="${{PATH//"$__fnm_old"/$__fnm_new}}" || return $?
                        __fnm_multishell_depth=${depth}
                    fi
                    fnm use --silent-if-unchanged
                fi
            }}
        "#,
        should_use = should_use,
        hook = hook,
        depth = depth,
    )
}

pub trait Shell: Debug {
    fn path(&self, path: &Path) -> anyhow::Result<String>;
    fn set_env_var(&self, name: &str, value: &str) -> String;
    fn use_on_cd(&self, config: &crate::config::FnmConfig) -> anyhow::Result<String>;
    fn rehash(&self) -> Option<&'static str> {
        None
    }
    fn to_clap_shell(&self) -> clap_complete::Shell;
}

#[derive(Debug, Clone, ValueEnum)]
pub enum Shells {
    Bash,
    Zsh,
    Fish,
    #[clap(name = "powershell", alias = "power-shell")]
    PowerShell,
    #[cfg(windows)]
    Cmd,
}

impl Display for Shells {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Shells::Bash => f.write_str("bash"),
            Shells::Zsh => f.write_str("zsh"),
            Shells::Fish => f.write_str("fish"),
            Shells::PowerShell => f.write_str("powershell"),
            #[cfg(windows)]
            Shells::Cmd => f.write_str("cmd"),
        }
    }
}

impl From<Shells> for Box<dyn Shell> {
    fn from(shell: Shells) -> Box<dyn Shell> {
        match shell {
            Shells::Zsh => Box::from(super::zsh::Zsh),
            Shells::Bash => Box::from(super::bash::Bash),
            Shells::Fish => Box::from(super::fish::Fish),
            Shells::PowerShell => Box::from(super::powershell::PowerShell),
            #[cfg(windows)]
            Shells::Cmd => Box::from(super::windows_cmd::WindowsCmd),
        }
    }
}

impl From<Box<dyn Shell>> for clap_complete::Shell {
    fn from(shell: Box<dyn Shell>) -> Self {
        shell.to_clap_shell()
    }
}
