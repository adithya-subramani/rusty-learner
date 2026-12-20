use crate::cli::ConfigSubCommands;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Config {
    pub output: OutputConfig,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct OutputConfig {
    pub humor: bool,
    pub color: bool,
    pub show_memory: bool,
    pub show_executable: bool,
    pub show_start_time: bool,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            humor: true,
            color: true,
            show_memory: true,
            show_executable: true,
            show_start_time: true,
        }
    }
}

pub fn config_path() -> Result<PathBuf, String> {
    let dirs = ProjectDirs::from("", "", "killrs")
        .ok_or_else(|| String::from("Unable to locate configuration directory"))?;

    Ok(dirs.config_dir().join("config.toml"))
}

pub fn load_config() -> Result<Config, String> {
    let path = config_path()?;

    match fs::read_to_string(&path) {
        Ok(content) => {
            toml::from_str(&content).map_err(|error| format!("Invalid configuration: {}", error))
        }

        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Config::default()),

        Err(error) => Err(format!("Unable to read configuration: {}", error)),
    }
}

pub fn save_config(config: &Config) -> Result<(), String> {
    let path = config_path()?;

    let content = toml::to_string_pretty(config).map_err(|error| error.to_string())?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }

    fs::write(&path, content).map_err(|error| error.to_string())?;

    Ok(())
}

pub fn handle_config_command(command: Option<ConfigSubCommands>) -> Result<(), String> {
    match command {
        Some(ConfigSubCommands::Set { edits }) => {
            let valid_cmds = vec![
                "humor",
                "color",
                "show_memory",
                "show_executable",
                "show_start_time",
            ];
            let mut new_config = match load_config() {
                Ok(c) => c,
                Err(e) => {
                    crate::output::err_message(
                        &OutputConfig::default(),
                        &format!("Sum Ting Wong: {}", e),
                        &format!("Something went wrong: {}", e),
                    );
                    return Err(e);
                }
            };
            if edits.len() % 2 == 1 {
                return Err("The number of configuration edits must be even.".to_string());
            }
            let mut valid_edits: Vec<(String, bool)> = Vec::new();
            for edit in edits.chunks_exact(2) {
                let flag = edit[0].to_lowercase();
                let val = &edit[1];
                let is_valid_flag = valid_cmds.iter().any(|s| *s == flag);
                if !is_valid_flag {
                    return Err(format!("{} - Flag not recognized", flag).to_string());
                }
                let val_bool = match val.to_lowercase().parse::<bool>() {
                    Ok(x) => x,
                    Err(_) => {
                        return Err(format!("{} - That's not a boolean", val).to_string());
                    }
                };
                valid_edits.push((flag, val_bool));
            }
            for val_edit in valid_edits {
                let (flag, val) = val_edit;
                match flag.as_str() {
                    "humor" => {
                        new_config.output.humor = val;
                    }
                    "color" => {
                        new_config.output.color = val;
                    }
                    "show_memory" => {
                        new_config.output.show_memory = val;
                    }
                    "show_executable" => {
                        new_config.output.show_executable = val;
                    }
                    "show_start_time" => {
                        new_config.output.show_start_time = val;
                    }
                    _ => {
                        return Err(format!(
                            "Somehow an erroneous flag slipped in - {}",
                            flag.as_str()
                        )
                        .to_string());
                    }
                }
            }
            let _ = save_config(&new_config);
            crate::output::message(
                &new_config.output,
                crate::output::MessageLevel::Success,
                "Your config was edited!",
                "Configuration updated.",
            );
        }
        Some(ConfigSubCommands::Reset) => {
            let config = Config::default();
            let _ = save_config(&config);
            crate::output::message(
                &config.output,
                crate::output::MessageLevel::Success,
                "Your defaults are in another castle!",
                "Configuration reset to defaults.",
            );
        }
        Some(ConfigSubCommands::Path) => {
            let preferences = load_config().map(|c| c.output).unwrap_or_default();
            crate::output::message(
                &preferences,
                crate::output::MessageLevel::Neutral,
                &format!("Config path: {}", config_path()?.display()),
                &format!("Config path: {}", config_path()?.display()),
            );
        }
        None => {
            let config = load_config()?;
            crate::output::message(
                &config.output,
                crate::output::MessageLevel::Info,
                "Here's your current config",
                "Current configuration:",
            );
            let contents = toml::to_string_pretty(&config).map_err(|e| e.to_string())?;
            crate::output::message(
                &config.output,
                crate::output::MessageLevel::Neutral,
                &contents,
                &contents,
            );
        }
    }
    return Ok(());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_default_config() {
        let config = Config::default();

        let serialized = toml::to_string_pretty(&config).expect("Serialization failed");

        println!("{}", serialized);
    }

    #[test]
    fn deserialize_custom_config() {
        let input = "
        [output]
        humor = false
        color = false
        show_memory = true
        show_executable = false
        show_start_time = true
        ";
        let expected_config: Config = Config {
            output: OutputConfig {
                humor: false,
                color: false,
                show_memory: true,
                show_executable: false,
                show_start_time: true,
            },
        };

        let config: Config = toml::from_str(input).unwrap();

        assert_eq!(config, expected_config);
    }

    #[test]
    fn deserialize_partial_config() {
        let input = "
        [output]
        humor = false
        ";
        let expected_config: Config = Config {
            output: OutputConfig {
                humor: false,
                color: true,
                show_memory: true,
                show_executable: true,
                show_start_time: true,
            },
        };

        let config: Config = toml::from_str(input).unwrap();

        assert_eq!(config, expected_config);
    }
}
