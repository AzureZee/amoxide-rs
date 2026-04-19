use std::path::PathBuf;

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

pub struct NuConfig<'a>(pub PathBuf, pub &'a str);

pub struct NuProfile<'a> {
    pub env: NuConfig<'a>,
    pub config: NuConfig<'a>,
}

impl<'a> NuProfile<'a> {
    pub fn new() -> Self {
        let config_dir = nushell_config_dir();
        let env_path = config_dir.join("env.nu");
        let config_path = config_dir.join("config.nu");

        let init_env = "am init nushell | save -f $\"($nu.cache-dir)/amoxide.nu\"";
        let init_config = "source $\"($nu.cache-dir)/amoxide.nu\"";

        let env = NuConfig(env_path, init_env);
        let config = NuConfig(config_path, init_config);
        Self { env, config }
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
