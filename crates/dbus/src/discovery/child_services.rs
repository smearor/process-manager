use crate::discovery::ContractEndpoint;
use zbus::names::OwnedWellKnownName;

/// The smearor contract endpoints one managed process exposes on the
/// session bus.
///
/// `bus_name` is the well-known name the process owns (conventionally
/// the app's `application_id`); `endpoints` lists the contracts
/// confirmed by introspecting the `/io/smearor/*` object paths -
/// canonical endpoints (`instance: None`) and named instances mixed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct ChildServices {
    /// Well-known bus name owning the smearor objects - the type
    /// itself excludes unique `:` names, which can never carry the
    /// contracts.
    pub bus_name: OwnedWellKnownName,

    /// Every confirmed endpoint - canonical (`instance: None`) and
    /// named instances mixed; order follows `SmearorInterface::ALL`
    /// then instance segment.
    pub endpoints: Vec<ContractEndpoint>,
}
