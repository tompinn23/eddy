mod data;

use std::sync::{Arc};
use dashmap::DashMap;
use tokio::select;
use tokio::sync::broadcast::Receiver;
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;
use crate::journal::Journal;
use crate::{capi, journal, JournalEvent};
use crate::eddn::data::{CodexEntry, EDDNHeader, EDDNMessage, Message};
use crate::state::GameState;

pub enum Error {
    JournalAlreadyRegistered
}

struct EddnTask {
    shutdown: oneshot::Sender<()>,
    capi: mpsc::Sender<capi::Client>,
    task: tokio::task::JoinHandle<()>,
}

pub struct EDDNProcessor {
    tasks: DashMap<Uuid, EddnTask>,
}

impl EDDNProcessor {
    pub fn new() -> Self {
        Self {
            tasks: DashMap::new(),
        }
    }

    pub fn add(&self, id: Uuid, journal: &Journal, capi: Option<capi::Client>) -> Result<(), Error> {
        if self.tasks.contains_key(&id) {
            return Err(Error::JournalAlreadyRegistered);
        }

        let rx = journal.receiver();
        let (shutdown_tx, shutdown) = oneshot::channel();
        let (capi_tx, capi_rx) = mpsc::channel(1);
        let task = tokio::spawn(eddn_task(capi_rx, rx, shutdown));
        self.tasks.insert(id, EddnTask {
            task,
            shutdown: shutdown_tx,
            capi: capi_tx,
        });
        Ok(())
    }

    pub fn capi_linked(&self, id: &Uuid, capi: capi::Client) {

    }
}

async fn eddn_task(mut capi: mpsc::Receiver<capi::Client>, mut rx: journal::Receiver, mut shutdown: oneshot::Receiver<()>) {
    let mut client = capi.try_recv().ok();
    loop {
        select! {
            _ = &mut shutdown => {
                break;
            },
            new_client = capi.recv() => client = new_client,
            val = rx.recv() => match val {
                Ok(Ok((state, event))) => {
                    let msg = match event {
                        JournalEvent::CodexEntry(entry) => {
                            if state.system_address != Some(entry.system_address) || state.system_name != Some(entry.system) {
                                continue;
                            }

                            EDDNMessage{
                                schema_ref: "https://eddn.edcd.io/schemas/codexentry/1".to_string(),
                                header: EDDNHeader {
                                    uploader: state.cmdr.expect("CMDR should've been populated"),
                                    game_version: state.game_version.expect("Game Version should've been populated"),
                                    game_build: state.game_build.expect("Game Build should've been populated"),
                                    software_name: "EDD".to_string(),
                                    software_version: "0.1.0".to_string(),
                                },
                                message: Message::CodexEntry(CodexEntry::from_some(entry,
                                    state.horizons,
                                    Some(state.odyssey),
                                    state.star_pos,
                                ))
                            }
                        },
                        JournalEvent::Docked(entry) => {
                            if state.system_address != Some(entry.system_address) || state.system_name != Some(entry.star_system) {
                                continue;
                            }

                            EDDNMessage{
                                schema_ref: "https://eddn.edcd.io/schemas/codexentry/1".to_string(),
                                header: EDDNHeader {
                                    uploader: state.cmdr.expect("CMDR should've been populated"),
                                    game_version: state.game_version.expect("Game Version should've been populated"),
                                    game_build: state.game_build.expect("Game Build should've been populated"),
                                    software_name: "EDD".to_string(),
                                    software_version: "0.1.0".to_string(),
                                },
                                message: Message::CodexEntry(CodexEntry::from_some(entry,
                                    state.horizons,
                                    Some(state.odyssey),
                                    state.star_pos,
                                ))
                            }
                        }
                    }
                },
                Ok(Err(e)) => {},
                Err(_) => {}
            }
        }
    }
}