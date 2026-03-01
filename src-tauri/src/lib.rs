use crate::config::{Commander, Config};
use noot::watcher::JournalWatcher;
use noot::capi;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::fs;
use tauri::{Manager, State};
use uuid::Uuid;

mod config;
mod journals;

pub static CONFIG_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    dirs::config_local_dir().map(|p| p.join("edd/config.toml")).unwrap()
});

pub struct AppState {
    journal_watcher: JournalWatcher,
    capi: HashMap<Uuid, capi::Client>,
    config: Config
}

#[derive(Serialize, Debug, Clone)]
enum CAPIStatus {
    Linked,
    Expired,
    Unlinked
}

#[derive(Serialize, Debug, Clone)]
struct FrontendCommander {
    id: Uuid,
    name: Option<String>,
    journal_dir: PathBuf,
    capi_link: CAPIStatus
}

impl From<Commander> for FrontendCommander {
    fn from(commander: Commander) -> Self {
        Self {
            id: commander.id,
            name: commander.name,
            journal_dir: commander.journal_dir,
            capi_link: match commander.fdev_token {
                Some(_) => CAPIStatus::Linked,
                None => CAPIStatus::Unlinked
            }
        }
    }
}

#[tauri::command]
fn retrieve_journals(state: State<Mutex<AppState>>) -> Vec<FrontendCommander> {
    let app = state.lock().unwrap();
    let cmdrs = app.config.cmdrs.values().cloned().collect::<Vec<_>>();
    cmdrs.into_iter().map(FrontendCommander::from).collect()
}

#[tauri::command]
async fn link_capi(state: State<'_, Mutex<AppState>>, id: Uuid) -> Result<String, String> {
    {
        let app = state.lock().unwrap();
        if !app.config.cmdrs.contains_key(&id) {
            return Err("Commander ID not found".to_string());
        }
    }

    let mut client = capi::Client::new().map_err(|e| e.to_string())?;
    let refresh = client
        .start_auth(webbrowser::open)
        .await
        .map_err(|e| format!("Authentication failed: {}", e))?;

    {
        let mut app = state.lock().unwrap();
        let cmdr = app.config.cmdrs
            .get_mut(&id)
            .ok_or_else(|| "Commander was removed during linking".to_string())?;

        app.capi.insert(id, client);
        cmdr.fdev_token = Some(refresh.into_secret());
        app.config.save_soon(CONFIG_FILE.as_path());
    }

    Ok("linked".to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(move |app| {
            let mut watcher = JournalWatcher::new();
            watcher.start();

            if let Some(path) = CONFIG_FILE.as_path().parent() {
                fs::create_dir_all(path).expect("Failed to create config directory");
            }

            let conf = Config::load(CONFIG_FILE.as_path())?;

            app.manage(Mutex::new(AppState {
                journal_watcher: watcher,
                capi: Default::default(),
                config: conf,
            }));

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![journals::listen_journal, journals::add_journal, retrieve_journals, link_capi])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
