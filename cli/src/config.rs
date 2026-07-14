use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

pub const DEFAULT_CONVERSION_COMMAND: &str =
    "codex exec -C /path/to/repo -m gpt-5.6-sol -c 'model_reasoning_effort=\"medium\"' - < prompt.md";

#[derive(Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct Config {
    pub repository_path: Option<PathBuf>,
    pub conversion_command: String,
    pub lang: String,
    pub sharer: String,
    pub editor: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            repository_path: None,
            conversion_command: DEFAULT_CONVERSION_COMMAND.into(),
            lang: "cn".into(),
            sharer: "unknown".into(),
            editor: "vi".into(),
        }
    }
}

impl Config {
    pub fn apply_runtime_overrides(
        &mut self,
        conversion_command: Option<String>,
        repository_path: Option<PathBuf>,
        lang: Option<String>,
        sharer: Option<String>,
    ) -> Result<()> {
        if let Some(command) = conversion_command {
            validate_conversion_command(&command)?;
            self.conversion_command = command;
        }
        if let Some(path) = repository_path {
            self.repository_path = Some(validate_repository(&path)?);
        }
        if let Some(lang) = lang {
            self.lang = lang;
        }
        if let Some(sharer) = sharer {
            self.sharer = sharer;
        }
        Ok(())
    }
}

pub struct ConfigStore {
    path: PathBuf,
}

impl ConfigStore {
    pub fn from_home() -> Result<Self> {
        let home = std::env::var_os("HOME").context("HOME is not set")?;
        Ok(Self::new(PathBuf::from(home).join(".config/news/config.toml")))
    }

    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<Config> {
        if !self.path.exists() {
            return Ok(Config::default());
        }
        let contents = fs::read_to_string(&self.path)
            .with_context(|| format!("failed to read {}", self.path.display()))?;
        toml::from_str(&contents)
            .with_context(|| format!("failed to parse {}", self.path.display()))
    }

    pub fn save(&self, config: &Config) -> Result<()> {
        let parent = self.path.parent().context("config path has no parent")?;
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
        let contents = toml::to_string_pretty(config).context("failed to serialize configuration")?;
        fs::write(&self.path, contents)
            .with_context(|| format!("failed to write {}", self.path.display()))
    }
}

pub fn validate_conversion_command(command: &str) -> Result<()> {
    ensure!(
        command.contains("/path/to/repo") && command.contains("prompt.md"),
        "conversion command must contain /path/to/repo and prompt.md"
    );
    Ok(())
}

pub fn validate_repository(path: &Path) -> Result<PathBuf> {
    ensure!(path.join("_posts").is_dir() && path.join("assets").is_dir(), "Not a valid repository");
    path.canonicalize()
        .with_context(|| format!("failed to resolve {}", path.display()))
}

pub fn display_path(path: Option<&Path>) -> String {
    path.map_or_else(|| "None".into(), |path| path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_cli_contract() {
        let config = Config::default();
        assert!(config.repository_path.is_none());
        assert_eq!(config.conversion_command, DEFAULT_CONVERSION_COMMAND);
        assert_eq!(config.lang, "cn");
        assert_eq!(config.sharer, "unknown");
        assert_eq!(config.editor, "vi");
    }

    #[test]
    fn conversion_command_requires_both_placeholders() {
        assert!(validate_conversion_command("tool /path/to/repo < prompt.md").is_ok());
        assert!(validate_conversion_command("tool prompt.md").is_err());
        assert!(validate_conversion_command("tool /path/to/repo").is_err());
    }

    #[test]
    fn repository_requires_posts_and_assets() {
        let temp = tempfile::tempdir().unwrap();
        assert!(validate_repository(temp.path()).is_err());
        fs::create_dir(temp.path().join("_posts")).unwrap();
        fs::create_dir(temp.path().join("assets")).unwrap();
        assert_eq!(validate_repository(temp.path()).unwrap(), temp.path().canonicalize().unwrap());
    }

    #[test]
    fn store_round_trips_configuration() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("nested/config.toml"));
        let config = Config {
            repository_path: Some(PathBuf::from("/tmp/site")),
            conversion_command: "tool /path/to/repo prompt.md".into(),
            lang: "en".into(),
            sharer: "Alice".into(),
            editor: "nvim".into(),
        };
        store.save(&config).unwrap();
        let loaded = store.load().unwrap();
        assert_eq!(loaded.repository_path, config.repository_path);
        assert_eq!(loaded.conversion_command, config.conversion_command);
        assert_eq!(loaded.lang, config.lang);
        assert_eq!(loaded.sharer, config.sharer);
        assert_eq!(loaded.editor, config.editor);
    }

    #[test]
    fn runtime_overrides_are_validated_without_being_persisted() {
        let temp = tempfile::tempdir().unwrap();
        let repository = temp.path().join("site");
        fs::create_dir_all(repository.join("_posts")).unwrap();
        fs::create_dir(repository.join("assets")).unwrap();
        let store = ConfigStore::new(temp.path().join("config.toml"));
        store.save(&Config::default()).unwrap();

        let mut runtime_config = store.load().unwrap();
        runtime_config
            .apply_runtime_overrides(
                Some("other -C /path/to/repo < prompt.md".into()),
                Some(repository.clone()),
                Some("en".into()),
                Some("Bob".into()),
            )
            .unwrap();

        assert_eq!(runtime_config.repository_path, Some(repository.canonicalize().unwrap()));
        assert_eq!(runtime_config.conversion_command, "other -C /path/to/repo < prompt.md");
        assert_eq!(runtime_config.lang, "en");
        assert_eq!(runtime_config.sharer, "Bob");
        let persisted = store.load().unwrap();
        assert!(persisted.repository_path.is_none());
        assert_eq!(persisted.conversion_command, DEFAULT_CONVERSION_COMMAND);
        assert_eq!(persisted.lang, "cn");
        assert_eq!(persisted.sharer, "unknown");
        assert_eq!(persisted.editor, "vi");
    }

    #[test]
    fn missing_new_fields_use_defaults() {
        let config: Config = toml::from_str(&format!(
            "conversion_command = {:?}\n",
            DEFAULT_CONVERSION_COMMAND
        ))
        .unwrap();
        assert_eq!(config.lang, "cn");
        assert_eq!(config.sharer, "unknown");
        assert_eq!(config.editor, "vi");
    }
}
