use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Commander {
    pub id: Uuid,
    pub name: Option<String>,
    pub fdev_token: Option<String>,
    pub journal_dir: PathBuf,
}

impl Commander {
    pub fn new(journal_dir: &Path) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: None,
            fdev_token: None,
            journal_dir: journal_dir.to_path_buf(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    pub cmdrs: HashMap<Uuid, Commander>,
    pub last_selected: Option<Uuid>,
}

impl Config {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, anyhow::Error> {
        Self::load_impl(path.as_ref())
    }

    fn load_impl(path: &Path) -> Result<Self, anyhow::Error> {
        match std::fs::read(path) {
            Ok(v) => toml::from_slice(&v).map_err(anyhow::Error::from),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub async fn save(&self, path: &Path) -> Result<(), anyhow::Error> {
        let toml = toml::to_string_pretty(self)?;
        tokio::fs::write(path, toml).await?;
        Ok(())
    }

    pub fn save_soon(&self, path: &Path) {
        let conf = self.clone();
        let path = path.to_owned();
        tokio::spawn(async move {
            let toml = toml::to_string_pretty(&conf);
            if let Ok(toml) = toml {
                let _ = tokio::fs::write(path, toml).await;
            }
        });
    }

    pub fn fdev_token(&self, cmdr: &str) -> Option<String> {
        None
    }

    pub fn add_directory(&mut self, path: &Path) -> Commander {
        let commander = Commander::new(path);
        self.cmdrs.insert(commander.id, commander.clone());
        commander
    }

    pub fn get_directory(&self, id: Uuid) -> Option<&Commander> {
        self.cmdrs.get(&id)
    }

}