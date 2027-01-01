use super::shell::{use_on_cd_hook, Shell};
use indoc::formatdoc;
use std::path::Path;

#[derive(Debug)]
pub struct Zsh;

impl Shell for Zsh {
    fn to_clap_shell(&self) -> clap_complete::Shell {
        clap_complete::Shell::Zsh
    }

    fn path(&self, path: &Path) -> anyhow::Result<String> {
        let path = path
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Path is not valid UTF-8"))?;
        let path =
            super::windows_compat::maybe_fix_windows_path(path).unwrap_or_else(|| path.to_string());
        Ok(format!("export PATH={path:?}:$PATH"))
    }

    fn set_env_var(&self, name: &str, value: &str) -> String {
        format!("export {name}={value:?}")
    }

    fn rehash(&self) -> Option<&'static str> {
        Some("rehash")
    }

    fn use_on_cd(&self, config: &crate::config::FnmConfig) -> anyhow::Result<String> {
        Ok(formatdoc!(
            r"
                autoload -U add-zsh-hook
                {autoload_hook}
                add-zsh-hook -D chpwd _fnm_autoload_hook
                add-zsh-hook chpwd _fnm_autoload_hook
            ",
            autoload_hook = use_on_cd_hook(config, "_fnm_autoload_hook", "ZSH_SUBSHELL")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_on_cd_removes_existing_hook_before_adding() {
        let output = Zsh.use_on_cd(&crate::config::FnmConfig::default()).unwrap();
        assert!(output.contains("add-zsh-hook -D chpwd _fnm_autoload_hook"));
    }
}
