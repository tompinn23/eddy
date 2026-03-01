use crate::journal::Journal;
use crate::schema2::JournalEvent;
use crate::state::GameState;
use crossbeam::channel::{bounded, unbounded, Sender};
use crossbeam::select;
use dashmap::DashMap;
use notify_debouncer_full::{new_debouncer, notify::*};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::sync::broadcast::Receiver;
use crate::journal;

enum Action {
    Remove,
    Add,
}

#[derive(Debug)]
pub struct JournalWatcher {
    journals: Arc<DashMap<PathBuf, Journal>>,
    journal_ids: Arc<DashMap<u64, PathBuf>>,
    next_id: Arc<AtomicU64>,
    pending: Option<Sender<(Action, PathBuf)>>,
    shutdown: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl JournalWatcher {
    pub fn new() -> Self {
        Self {
            journals: Arc::new(DashMap::new()),
            journal_ids: Arc::new(DashMap::new()),
            next_id: Arc::new(AtomicU64::new(0)),
            pending: None,
            shutdown: None,
            thread: None,
        }
    }

    pub fn start(&mut self) {
        let journals = self.journals.clone();
        let (pending_tx, pending_rx) = unbounded();
        let (shutdown_tx, shutdown_rx) = bounded(1);
        self.pending = Some(pending_tx);
        self.shutdown = Some(shutdown_tx);
        self.thread = Some(std::thread::spawn(move || {
            let (tx, rx) = unbounded();
            let mut watcher = new_debouncer(Duration::from_millis(200), None, tx).unwrap();
            for mut ev in journals.iter_mut() {
                ev.init();
                let _ = watcher.watch(ev.key(), RecursiveMode::NonRecursive);
            }

            loop {
                select! {
                    recv(shutdown_rx) -> _ => break,
                    recv(pending_rx) -> msg => {
                        if let Ok((action, v)) = msg {
                            let _ = match action {
                                Action::Add => watcher.watch(&v, RecursiveMode::NonRecursive),
                                Action::Remove => watcher.unwatch(&v),
                            };
                        }
                    }
                    recv(rx) -> msg => {
                        match msg {
                            Ok(Ok(events)) => {
                                for ev in events {
                                    if let Some(Some(path)) = ev.paths.get(0).map(|p| Path::parent(p)) {
                                        if let Some(mut journal) = journals.get_mut(path) {
                                            journal.handle_event(ev.event);
                                        }
                                    }
                                }
                            }
                            Ok(Err(errors)) => {
                                for err in errors {
                                    log::warn!("notify error: {}", err)
                                }
                            },
                            Err(_) => {} // sender dropped
                        }
                    }
                }
            }
        }));
    }

    pub fn stop(&mut self, wait: bool) {
        if let Some(shutdown) = &self.shutdown {
            let _ = shutdown.try_send(());
        }
        if wait && let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

    pub fn add<P: AsRef<Path>>(&self, path: P) -> Result<(u64, Receiver<journal::Result<(GameState, JournalEvent)>>)> {
        self.add_impl(path.as_ref())
    }

    fn add_impl(&self, journal_dir: &Path) -> Result<(u64, Receiver<journal::Result<(GameState, JournalEvent)>>)> {
        if let Some(e) = self.journals.get(journal_dir) {
            let id = e.value().id();
            return Ok((id, e.value().receiver()));
        }

        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = broadcast::channel(32);
        let mut journal = Journal::new(
            id,
            journal_dir.to_path_buf(),
            chrono::Duration::seconds(5),
            tx
        );
        journal.init();

        self.journals.insert(journal_dir.to_path_buf(), journal);
        self.journal_ids.insert(id, journal_dir.to_path_buf());

        if let Some(pending) = &self.pending {
            let _ = pending.send((Action::Add, journal_dir.to_path_buf()));
        }

        Ok((id, rx))
    }

    fn remove_by_id(&mut self, id: u64) -> Result<()> {
        if let Some((_, path)) = self.journal_ids.remove(&id) {
            self.journals.remove(&path);
            if let Some(pending) = &self.pending {
                let _ = pending.send((Action::Remove, path));
            }
        }
        Ok(())
    }

    pub fn remove<P: AsRef<Path>>(& mut self, journal_dir: P) {
        self.remove_impl(journal_dir.as_ref());
    }

    fn remove_impl(&mut self, journal_dir: &Path) {
        self.journals.remove(journal_dir);
        if let Some(pending) = &self.pending {
            let _ = pending.send((Action::Remove, journal_dir.to_path_buf()));
        }
    }
}