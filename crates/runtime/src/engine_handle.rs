use crate::ControlCommand;
use crate::EngineSnapshot;
use process_manager_model::DomainEvent;
use tokio::sync::broadcast;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::SendError;
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::watch;

/// Cloneable consumer-side handle for interface crates.
///
/// Provides event subscription, snapshot access and the control channel -
/// everything an interface needs without engine access.
#[derive(Clone)]
pub struct EngineHandle {
    /// Broadcast sender for subscribing to the domain event stream.
    events: broadcast::Sender<DomainEvent>,
    /// Watch receiver for the latest snapshot (`snapshot()`,
    /// `watch_snapshot()`).
    snapshot: watch::Receiver<EngineSnapshot>,
    /// Sending half of the control channel - interface commands reach the
    /// engine loop through it.
    commands: mpsc::Sender<ControlCommand>,
}

impl EngineHandle {
    /// Creates the consumer-side channel ends - called by
    /// [`crate::EngineRuntime`], which pairs the halves.
    pub(super) fn new(events: broadcast::Sender<DomainEvent>, snapshot: watch::Receiver<EngineSnapshot>, commands: mpsc::Sender<ControlCommand>) -> Self {
        Self { events, snapshot, commands }
    }

    /// Subscribes to the domain event stream.
    ///
    /// Each call returns an independent receiver; lagging receivers drop
    /// the oldest events.
    pub fn subscribe(&self) -> broadcast::Receiver<DomainEvent> {
        self.events.subscribe()
    }

    /// The latest published snapshot.
    pub fn snapshot(&self) -> EngineSnapshot {
        self.snapshot.borrow().clone()
    }

    /// Watches the snapshot for change notifications.
    pub fn watch_snapshot(&self) -> watch::Receiver<EngineSnapshot> {
        self.snapshot.clone()
    }

    /// Sends a control command to the runtime's engine loop.
    pub async fn send_command(&self, command: ControlCommand) -> Result<(), SendError<ControlCommand>> {
        self.commands.send(command).await
    }

    /// Non-blocking variant of [`Self::send_command`].
    pub fn try_send_command(&self, command: ControlCommand) -> Result<(), TrySendError<ControlCommand>> {
        self.commands.try_send(command)
    }
}
