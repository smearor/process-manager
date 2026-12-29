//! `process-manager-gtk` - GTK4 overview over the daemon's managed
//! processes: live list via the `processEvents` subscription, actions
//! (stop/restart/signal) dispatched through `process-manager-client`.

mod action_done;
mod app;
mod command;
mod contract_service;
mod format;
mod i18n;
mod programs;
mod row;
mod runtime;
mod sidebar;
mod start_dialog;
mod ui_msg;

use gtk4::glib;
use gtk4::prelude::*;
use process_manager_client::Endpoint;

fn main() -> glib::ExitCode {
    // GUI logging goes to stderr - RUST_LOG=process_manager_gtk=debug
    // surfaces the bridge traffic (snapshot counts, refresh failures).
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let (ui_tx, ui_rx) = async_channel::unbounded::<ui_msg::UiMsg>();
    let (command_tx, command_rx) = async_channel::unbounded::<command::UiCommand>();
    // The endpoint honors PROCESS_MANAGER_ENDPOINT > client.toml >
    // the 127.0.0.1:7080 default - same resolution as the CLI.
    let endpoint = Endpoint::resolve(std::env::var("PROCESS_MANAGER_ENDPOINT").ok());
    std::thread::spawn(move || runtime::run(endpoint, command_rx, ui_tx));

    let app = adw::Application::builder().application_id("io.smearor.ProcessManagerGtk").build();
    app.connect_activate(move |app| app::build(app, ui_rx.clone(), command_tx.clone()));
    app.run()
}
