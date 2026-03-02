use crate::config::{Commander, Config};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::fs;
use tauri::{Manager, State};
use uuid::Uuid;


pub mod journal;
mod process;

pub mod schema2;
pub mod state;
pub mod watcher;
pub mod capi;

pub use schema2::JournalEvent;
use crate::watcher::JournalWatcher;

mod config;
mod journals;

mod window;
mod eddn;

pub static CONFIG_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    dirs::config_local_dir().map(|p| p.join("edd/config.toml")).unwrap()
});

pub struct AppState {
    journal_watcher: JournalWatcher,
    capi: HashMap<Uuid, capi::Client>,
    config: Config
}

impl AppState {
    pub fn new(watcher: JournalWatcher, config :Config) -> Self {
        let mut capi = HashMap::new();
        for (id, cmdr) in &config.cmdrs {
            if let Some(token) = &cmdr.fdev_token {
                match capi::Client::load(token) {
                    Ok(client) => {capi.insert(id.clone(), client); },
                    _ => {}
                };
            }
        }
        Self {
            journal_watcher: watcher,
            capi,
            config,
        }
    }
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
    let mut cmdrs: Vec<_> = cmdrs.into_iter().map(FrontendCommander::from).collect();
    cmdrs.sort_by(|a, b| a.journal_dir.cmp(&b.journal_dir));
    cmdrs
}


#[tauri::command]
async fn link_capi(state: State<'_, Mutex<AppState>>, id: Uuid) -> Result<String, String> {
    let mut cmdr = {
        let app = state.lock().unwrap();
        if let Some(cmdr) = app.config.cmdrs.get(&id) {
            cmdr.clone()
        } else {
            return Err("Commander ID not found".to_string());
        }
    };

    let mut client = capi::Client::new().map_err(|e| e.to_string())?;
    let refresh = client
        .start_auth(webbrowser::open)
        .await
        .map_err(|e| format!("Authentication failed: {}", e))?;

    {
        let mut app = state.lock().unwrap();

        app.capi.insert(id, client);

        cmdr.fdev_token = Some(refresh.into_secret());
        app.config.cmdrs.insert(id, cmdr);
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

            // for (id, cmdr) in &conf.cmdrs {
            //     let _ = watcher.add(cmdr.journal_dir.as_path(), cmdr.name.clone());
            // }

            app.manage(Mutex::new(AppState::new(watcher, conf)));

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![journals::listen_journal, journals::add_journal, retrieve_journals, link_capi])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
