//! D-Bus service - one object per served interface:
//! [`ProcessManagerService`] holds the shared engine state and serves
//! the lifecycle surface of `io.smearor.ProcessManager1`;
//! [`RotationService`], [`SurfaceService`] and [`StyleService`] serve
//! the contract sub-interfaces (`io.smearor.ProcessManager1.Rotation`/
//! `.Surface`/`.Style`) on the same object path. `interface` holds the
//! `#[interface]` wire impls, `signals` the domain-event mapping,
//! `dispatch` the shared command-resolution helper.

pub(crate) mod dispatch;
mod interface;
mod process_manager_service;
mod rotation_service;
pub(crate) mod signals;
mod style_service;
mod surface_service;

pub use process_manager_service::ProcessManagerService;
pub(crate) use rotation_service::RotationService;
pub(crate) use style_service::StyleService;
pub(crate) use surface_service::SurfaceService;
