use process_manager_model::SmearorInterface;
use zbus::names::OwnedWellKnownName;

/// The smearor contracts one managed process exposes on the session
/// bus.
///
/// `bus_name` is the well-known name the process owns (conventionally
/// the app's `application_id`); `interfaces` lists the contracts
/// confirmed by introspecting the fixed `/io/smearor/*` object paths.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct ChildServices {
    /// Well-known bus name owning the smearor objects - the type
    /// itself excludes unique `:` names, which can never carry the
    /// contracts.
    pub bus_name: OwnedWellKnownName,

    /// The `io.smearor.*` contracts present under `/io/smearor/*` on
    /// `bus_name`.
    pub interfaces: Vec<SmearorInterface>,
}
