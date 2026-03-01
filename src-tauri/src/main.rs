// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tracing::Level;
use noot::capi;

fn main() {
    tracing_subscriber::fmt::fmt().with_max_level(Level::DEBUG).init();
    edd_lib::run()
}
