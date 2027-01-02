//! `InstanceRegistry` - serves the four contract sub-interfaces under
//! `<OBJECT_PATH>/<segment>` for every named instance segment that
//! discovery or an instance-scoped domain event brings up. The path
//! layout mirrors the child side's `<base>/<segment>` scheme: the
//! instance lives in the object path, so the whole named-method
//! surface of `io.smearor.ProcessManager1.*` applies unchanged.

use crate::OBJECT_PATH;
use crate::service::PresentationService;
use crate::service::RotationService;
use crate::service::StyleService;
use crate::service::SurfaceService;
use dashmap::DashSet;
use process_manager_model::InstanceId;
use process_manager_runtime::EngineHandle;
use std::sync::Arc;
use tracing::debug;
use tracing::warn;
use zbus::Connection;

/// Registers and tracks per-instance objects under
/// `<OBJECT_PATH>/<segment>` - idempotent, additive (segments never
/// deregister; a vanished child's objects answer `NotFound` through
/// the engine instead of leaving stale state behind).
///
/// Note the bootstrap limit: a `Set` on a never-seen segment hits
/// `UnknownObject` - the object exists only once discovery, a report
/// or an earlier set through another transport created the instance.
#[derive(Clone)]
pub struct InstanceRegistry {
    /// The session connection the instance objects register on.
    connection: Connection,

    /// Cloneable runtime handle handed to each instance-scoped
    /// service object.
    handle: EngineHandle,

    /// The segments already served - `DashSet` makes `ensure`
    /// idempotent and lets concurrent registrations settle on a
    /// single winner.
    segments: Arc<DashSet<InstanceId>>,
}

impl InstanceRegistry {
    /// The registry over the session `connection` and the engine
    /// `handle` every instance object dispatches into.
    pub fn new(connection: Connection, handle: EngineHandle) -> Self {
        Self {
            connection,
            handle,
            segments: Arc::new(DashSet::new()),
        }
    }

    /// The object path an instance segment is served at -
    /// `<OBJECT_PATH>/<segment>`.
    pub fn object_path(segment: &InstanceId) -> String {
        segment.object_path(OBJECT_PATH)
    }

    /// Serves the four contract sub-interfaces under
    /// `<OBJECT_PATH>/<segment>` unless a previous call already did -
    /// cheap to call from every code path that learns a segment.
    pub async fn ensure(&self, segment: &InstanceId) {
        if !self.segments.insert(segment.clone()) {
            return;
        }
        let path = Self::object_path(segment);
        let server = self.connection.object_server();
        let results = [
            server
                .at(path.as_str(), RotationService::new_at(self.handle.clone(), Some(segment.clone())))
                .await
                .is_ok(),
            server
                .at(path.as_str(), SurfaceService::new_at(self.handle.clone(), Some(segment.clone())))
                .await
                .is_ok(),
            server
                .at(path.as_str(), StyleService::new_at(self.handle.clone(), Some(segment.clone())))
                .await
                .is_ok(),
            server
                .at(path.as_str(), PresentationService::new_at(self.handle.clone(), Some(segment.clone())))
                .await
                .is_ok(),
        ];
        if results.iter().all(|registered| *registered) {
            debug!(%path, "serving instance-scoped contract interfaces");
        } else {
            // Partial registration is possible - dropping the segment
            // lets the next `ensure` retry instead of sticking half
            // an object on the bus.
            self.segments.remove(segment);
            warn!(%path, "instance object registration failed - will retry on next sighting");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The instance path nests the sanitized segment under the
    /// canonical object path - mirroring the child side's
    /// `<base>/<segment>` scheme.
    #[test]
    fn object_path_nests_the_segment() {
        let segment = InstanceId::from_id("north").expect("valid segment");
        assert_eq!(InstanceRegistry::object_path(&segment), "/io/smearor/ProcessManager/north");
    }

    /// Sanitized segments keep the path scheme intact.
    #[test]
    fn object_path_uses_the_sanitized_form() {
        let segment = InstanceId::from_id("my-instance").expect("valid segment");
        assert_eq!(InstanceRegistry::object_path(&segment), "/io/smearor/ProcessManager/my_instance");
    }
}
