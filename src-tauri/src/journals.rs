use std::path::Path;
use std::sync::Mutex;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use tauri::WebviewUrl::App;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::broadcast::Receiver;
use uuid::Uuid;
use noot::{journal, JournalEvent};
use noot::state::GameState;
use crate::{AppState, CONFIG_FILE};

#[tauri::command]
pub async fn add_journal(
    state: State<'_, Mutex<AppState>>,
    path: &Path,
) -> Result<Uuid, String> {
    let mut app = state.lock().unwrap();
    let cmdr = app.config.add_directory(path);
    app.config.save_soon(CONFIG_FILE.as_path());
    Ok(cmdr.id)
}

#[tauri::command]
pub async fn listen_journal(
    app: AppHandle,
    id: Uuid,
    on_event: Channel<(GameState, JournalEvent)>
) -> Result<(), String> {
    let state = app.state::<Mutex<AppState>>();
    let (_, mut rx) = {
        let journal_dir = {
            let state = state.lock().unwrap();
            state.config.get_directory(id).map(|d| d.journal_dir.clone())
        };

        if let Some(journal_dir) = journal_dir {
            let state = state.lock().unwrap();
            state.journal_watcher.add(&journal_dir).map_err(|e| e.to_string())?
        } else {
            return Err("No journal found".to_string());
        }
    };
    cmdr_info_listener(app, id, rx.resubscribe());
    tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(e) => match e {
                    Ok(v) => {
                        if on_event.send(v).is_err() {
                            break;
                        }
                    },
                    Err(e) => log::error!("Journal Error: {}", e),
                },
                Err(e) => match e {
                    RecvError::Closed => break,
                    _ => log::error!("receieve error: {}", e),
                }
            }
        }
    });
    Ok(())
}

fn cmdr_info_listener(app: AppHandle, id: Uuid, mut rx: Receiver<journal::Result<(GameState, JournalEvent)>>) {
    let app = app.clone();
    tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(e) => match e {
                    Ok((state, event)) => {
                        if let Some(cmdr) = state.cmdr {
                            let state = app.state::<Mutex<AppState>>();
                            let mut state = state.lock().unwrap();
                            if let Some(v) = state.config.cmdrs.get_mut(&id) {
                                v.name = Some(cmdr);
                            }
                            state.config.save_soon(CONFIG_FILE.as_path());
                            break;
                        }
                    },
                    Err(e) => log::error!("Journal Error: {}", e),
                },
                Err(e) => match e {
                    RecvError::Closed => break,
                    _ => log::error!("receive error: {}", e),
                }
            }
        }
    });
}