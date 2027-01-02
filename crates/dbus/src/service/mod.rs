//! D-Bus service - one object per served interface:
//! [`ProcessManagerService`] holds the shared engine state and serves
//! the lifecycle surface of `io.smearor.ProcessManager1`;
//! [`RotationService`], [`SurfaceService`], [`StyleService`] and
//! [`PresentationService`] serve the contract sub-interfaces
//! (`io.smearor.ProcessManager1.Rotation`/`.Surface`/`.Style`/
//! `.Presentation`) on the same object path. `interface` holds the
//! `#[interface]` wire impls, `signal_sink` the domain-event mapping,
//! `dispatch` the shared command-resolution helper.

pub(crate) mod dispatch;
mod instance_registry;
mod interface;
mod presentation_service;
mod process_manager_service;
mod rotation_service;
mod signal_sink;
mod style_service;
mod surface_service;

pub use instance_registry::InstanceRegistry;
pub(crate) use presentation_service::PresentationService;
pub use process_manager_service::ProcessManagerService;
pub(crate) use rotation_service::RotationService;
pub(crate) use signal_sink::SignalSink;
pub(crate) use style_service::StyleService;
pub(crate) use surface_service::SurfaceService;
