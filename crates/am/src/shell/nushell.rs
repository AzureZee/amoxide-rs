use std::{
    ops::Deref,
    path::{Path, PathBuf},
};

use crate::{
    alias::AliasEntry,
    shell::{has_template_args, quote_cmd, ShellAdapter},
};

#[derive(Debug)]
pub struct Nushell;

impl ShellAdapter for Nushell {
    fn unalias(&self, alias_name: &str) -> String {
        format!("hide {alias_name}")
    }

    fn alias(&self, entry: &AliasEntry) -> String {
        if !entry.raw && has_template_args(entry.command) {
            todo!()
        } else {
            format!("alias {} = {}", entry.name, entry.command)
        }
    }

    fn set_env(&self, var_name: &str, value: &str) -> String {
        format!("$env.{var_name} = {}", quote_cmd(value))
    }

    fn unset_env(&self, var_name: &str) -> String {
        format!("hide-env --ignore-errors {var_name}")
    }

    fn echo(&self, message: &str) -> String {
        format!("echo \"{}\"", message.replace("\'", "\\'"))
    }

    fn subcommand_wrapper(
        &self,
        _program: &str,
        _base_cmd: &str,
        _entries: &[crate::subcommand::SubcommandEntry],
    ) -> String {
        todo!()
    }
}

fn nushell_config_dir() -> PathBuf {
    let home = crate::dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    #[cfg(target_os = "windows")]
    let config_dir = home.join("AppData/Roaming/nushell");
    #[cfg(target_os = "linux")]
    let config_dir = home.join(".config/nushell");
    #[cfg(target_os = "macos")]
    let config_dir = home.join("Library/Application Support/nushell");
    config_dir
}

pub fn nushell_config() -> (NuEnvPath, NuConfigPath) {
    let config_dir = nushell_config_dir();
    let config_path = config_dir.join("config.nu");
    let env_path = config_dir.join("env.nu");
    (NuEnvPath(env_path), NuConfigPath(config_path))
}

pub struct NuEnvPath(PathBuf);

pub struct NuConfigPath(PathBuf);

impl AsRef<Path> for NuEnvPath {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Deref for NuEnvPath {
    type Target = PathBuf;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<Path> for NuConfigPath {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}
impl Deref for NuConfigPath {
    type Target = PathBuf;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
