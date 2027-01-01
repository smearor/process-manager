use process_manager_model::InstanceId;
use process_manager_model::SmearorInterface;

/// One served contract endpoint: an `io.smearor.*` interface bound
/// to a concrete object path - the canonical path for
/// `instance: None`, otherwise `/io/smearor/<Contract>/<segment>`.
///
/// Discovery-internal (not serialized): `ProcessInfo.instances`
/// carries the durable per-instance state.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct ContractEndpoint {
    /// The contract served at `path()`.
    pub interface: SmearorInterface,

    /// `None` = canonical path (single-instance), `Some` = named
    /// instance segment as discovered under the contract's node.
    pub instance: Option<InstanceId>,
}

impl ContractEndpoint {
    /// The object path to address: `interface.object_path()` for the
    /// canonical endpoint, `<object_path>/<segment>` for instances.
    pub fn path(&self) -> String {
        match &self.instance {
            Some(segment) => segment.object_path(self.interface.object_path()),
            None => self.interface.object_path().to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_path_is_the_interface_object_path() {
        let endpoint = ContractEndpoint {
            interface: SmearorInterface::Surface,
            instance: None,
        };
        assert_eq!(endpoint.path(), "/io/smearor/Surface");
    }

    #[test]
    fn instance_path_appends_the_segment() {
        let endpoint = ContractEndpoint {
            interface: SmearorInterface::Surface,
            instance: InstanceId::from_id("north").ok(),
        };
        assert_eq!(endpoint.path(), "/io/smearor/Surface/north");
    }

    #[test]
    fn instance_path_is_per_contract() {
        for interface in SmearorInterface::ALL {
            let endpoint = ContractEndpoint {
                interface,
                instance: InstanceId::from_id("east").ok(),
            };
            assert_eq!(endpoint.path(), format!("{}/east", interface.object_path()));
        }
    }
}
