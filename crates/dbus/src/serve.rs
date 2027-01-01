//! `serve` - runs the D-Bus service on the session bus and forwards
//! domain events as signals until the engine runtime stops.

use crate::contract_state::ContractStateSource;
use crate::discovery::Discovery;
use crate::discovery::ServiceMap;
use crate::forward::forward;
use crate::service::PresentationService;
use crate::service::ProcessManagerService;
use crate::service::RotationService;
use crate::service::StyleService;
use crate::service::SurfaceService;
use crate::service::signals::emit_lagged;
use crate::service::signals::emit_signal;
use process_manager_runtime::EngineHandle;
use smearor_commons_daemon::BusName;
use std::future::pending;
use std::sync::Arc;
use std::sync::OnceLock;
use tokio::sync::Notify;
use tokio::sync::broadcast::error::RecvError;
use tracing::info;
use tracing::warn;
use zbus::connection;
use zbus::object_server::SignalEmitter;

/// Default well-known bus name of the daemon's D-Bus service - a
/// `bus_name` override lets a second daemon instance coexist with the
/// first.
pub const BUS_NAME: &str = "io.smearor.ProcessManager";

/// Object path of the process manager service.
pub const OBJECT_PATH: &str = "/io/smearor/ProcessManager";

/// Serves `io.smearor.ProcessManager1` on the session bus and forwards
/// [`DomainEvent`](process_manager_model::DomainEvent)s from the runtime's
/// broadcast channel as D-Bus signals.
///
/// `bus_name` overrides the well-known name requested on the
/// session bus ([`BUS_NAME`] when `None`) - a second daemon
/// instance can coexist with the first under a custom name.
///
/// Returns when the connection builder fails (no session bus, name
/// already owned); an engine shutdown only stops the signal forwarder -
/// methods stay callable while the daemon lives.
pub async fn serve(
    handle: EngineHandle,
    bus_name: Option<BusName>,
    remote_shutdown: Arc<Notify>,
    contract_state: Arc<OnceLock<ContractStateSource>>,
) -> zbus::Result<()> {
    let services = ServiceMap::default();
    let bus_name = bus_name.map(|name| name.into_inner()).unwrap_or_else(|| BUS_NAME.to_string());
    let connection = connection::Builder::session()
        .name(bus_name.as_str())
        .serve_at(OBJECT_PATH, ProcessManagerService::new(handle.clone(), remote_shutdown, services.clone()))
        .serve_at(OBJECT_PATH, RotationService::new(handle.clone()))
        .serve_at(OBJECT_PATH, SurfaceService::new(handle.clone()))
        .serve_at(OBJECT_PATH, StyleService::new(handle.clone()))
        .serve_at(OBJECT_PATH, PresentationService::new(handle.clone()))
        .build()
        .await?;
    info!(bus = %bus_name, path = OBJECT_PATH, "D-Bus service listening");

    // Live contract reads share this connection - published so the
    // GraphQL resolvers can merge `GetAll` results into `config`.
    let _ = contract_state.set(ContractStateSource::new(connection.clone(), services.clone()));

    // Child-service discovery shares the session connection - it only
    // ever calls `org.freedesktop.DBus`/`Introspectable` on it.
    tokio::spawn(Discovery::new(connection.clone(), handle.clone(), services.clone()).run());

    let emitter = SignalEmitter::new(&connection, OBJECT_PATH)?;
    let mut events = handle.subscribe();
    loop {
        match events.recv().await {
            Ok(event) => {
                emit_signal(&emitter, &event).await;
                forward(&connection, &services, &event).await;
            }
            Err(RecvError::Lagged(skipped)) => {
                warn!(skipped, "D-Bus signal forwarder lagged");
                emit_lagged(&emitter, skipped).await;
            }
            Err(RecvError::Closed) => {
                info!("event stream closed, stopping D-Bus signals");
                break;
            }
        }
    }

    // Keep the connection alive after the event stream ends so methods
    // stay callable.
    pending::<()>().await;
    Ok(())
}
