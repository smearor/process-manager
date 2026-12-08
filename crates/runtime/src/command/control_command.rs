use super::Reply;
use super::ReplyReceiver;
use process_manager_engine::ProcessConfig;
use process_manager_engine::StopManyError;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_model::Rotation;
use process_manager_model::Signal;

/// Control command sent by an interface to the runtime's engine loop.
///
/// Commands are drained once per iteration by [`crate::EngineRuntime::run`]
/// and applied to the [`process_manager_engine::ProcessManager`]; variants
/// with a `reply` channel answer the caller with the engine operation's
/// result.
#[derive(Debug)]
pub enum ControlCommand {
    /// Start a new process under `label` with `config`.
    Start {
        /// The label grouping the process.
        label: Label,
        /// The configuration the process is spawned with - boxed:
        /// `ProcessConfig` is large; boxing keeps `ControlCommand` small
        /// for the channel.
        config: Box<ProcessConfig>,
        /// Receives the new `ProcessId` on success.
        reply: Reply<ProcessId>,
    },
    /// Stop a single process - signals and waits for termination.
    Stop {
        /// The process to stop.
        id: ProcessId,
        /// Receives the stop result.
        reply: Reply<()>,
    },
    /// Stop all processes running under `label`.
    StopLabel {
        /// The label whose processes are stopped.
        label: Label,
        /// Receives the stop result.
        reply: Reply<()>,
    },
    /// Restart a single process - replies with the new `ProcessId`.
    Restart {
        /// The process to restart.
        id: ProcessId,
        /// Receives the new `ProcessId` on success.
        reply: Reply<ProcessId>,
    },
    /// Restart all processes under `label` - replies with the new IDs.
    RestartLabel {
        /// The label whose processes are restarted.
        label: Label,
        /// Receives the new `ProcessId`s on success.
        reply: Reply<Vec<ProcessId>>,
    },
    /// Deliver `signal` to a process - emits a `SignalSent` domain event.
    SendSignal {
        /// The process to signal.
        id: ProcessId,
        /// The signal to deliver.
        signal: Signal,
        /// Receives the signal result.
        reply: Reply<()>,
    },
    /// Deliver `signal` to all processes under `label` - emits one
    /// `SignalSent` domain event per process.
    SendSignalLabel {
        /// The label whose processes are signalled.
        label: Label,
        /// The signal to deliver.
        signal: Signal,
        /// Receives the signal result.
        reply: Reply<(), StopManyError>,
    },
    /// Set the view orientation of a process - emits a
    /// `RotationChanged` domain event on success.
    SetRotation {
        /// The process to rotate.
        id: ProcessId,
        /// The new rotation.
        rotation: Rotation,
        /// Receives the result.
        reply: Reply<()>,
    },
    /// Set the view orientation of every process under `label` - emits
    /// one `RotationChanged` domain event per process and replies with
    /// the affected `ProcessId`s.
    SetRotationLabel {
        /// The label whose processes are rotated.
        label: Label,
        /// The new rotation.
        rotation: Rotation,
        /// Receives the affected `ProcessId`s.
        reply: Reply<Vec<ProcessId>>,
    },
    /// Shut the runtime down - the loop exits and the engine drops,
    /// terminating processes marked `terminate_on_exit`.
    Shutdown,
}

impl ControlCommand {
    /// Creates a [`ControlCommand::Start`] command and the receiving half
    /// of its reply channel.
    pub fn start<L: Into<Label>>(label: L, config: ProcessConfig) -> (Self, ReplyReceiver<ProcessId>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::Start {
                label: label.into(),
                config: Box::new(config),
                reply,
            },
            receiver,
        )
    }

    /// Creates a [`ControlCommand::Stop`] command and the receiving half
    /// of its reply channel.
    pub fn stop(id: ProcessId) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::Stop { id, reply }, receiver)
    }

    /// Creates a [`ControlCommand::StopLabel`] command and the receiving
    /// half of its reply channel.
    pub fn stop_label<L: Into<Label>>(label: L) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::StopLabel { label: label.into(), reply }, receiver)
    }

    /// Creates a [`ControlCommand::Restart`] command and the receiving
    /// half of its reply channel.
    pub fn restart(id: ProcessId) -> (Self, ReplyReceiver<ProcessId>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::Restart { id, reply }, receiver)
    }

    /// Creates a [`ControlCommand::RestartLabel`] command and the
    /// receiving half of its reply channel.
    pub fn restart_label<L: Into<Label>>(label: L) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::RestartLabel { label: label.into(), reply }, receiver)
    }

    /// Creates a [`ControlCommand::SendSignal`] command and the receiving
    /// half of its reply channel.
    pub fn send_signal(id: ProcessId, signal: Signal) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::SendSignal { id, signal, reply }, receiver)
    }

    /// Creates a [`ControlCommand::SetRotation`] command and the
    /// receiving half of its reply channel.
    pub fn set_rotation(id: ProcessId, rotation: Rotation) -> (Self, ReplyReceiver<()>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (Self::SetRotation { id, rotation, reply }, receiver)
    }

    /// Creates a [`ControlCommand::SetRotationLabel`] command and the
    /// receiving half of its reply channel.
    pub fn set_rotation_label<L: Into<Label>>(label: L, rotation: Rotation) -> (Self, ReplyReceiver<Vec<ProcessId>>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::SetRotationLabel {
                label: label.into(),
                rotation,
                reply,
            },
            receiver,
        )
    }

    /// Creates a [`ControlCommand::SendSignalLabel`] command and the
    /// receiving half of its reply channel.
    pub fn send_signal_label<L: Into<Label>>(label: L, signal: Signal) -> (Self, ReplyReceiver<(), StopManyError>) {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        (
            Self::SendSignalLabel {
                label: label.into(),
                signal,
                reply,
            },
            receiver,
        )
    }
}
