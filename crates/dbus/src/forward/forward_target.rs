//! `ForwardTarget` - the resolved destination of one `*Changed`
//! domain event: process, instance segment and typed property.

use super::contract_property::ContractProperty;
use process_manager_model::DomainEvent;
use process_manager_model::InstanceId;
use process_manager_model::ProcessId;

/// One resolved forwarding target: the managed process, the named
/// instance the change applies to (`None` = canonical contract
/// surface) and the typed contract property (name + value) to
/// deliver.
pub(super) struct ForwardTarget {
    /// The managed process the event belongs to.
    pub(super) id: ProcessId,

    /// The named instance the change applies to - `None` addresses the
    /// canonical contract surface.
    pub(super) instance: Option<InstanceId>,

    /// The contract property with its new value.
    pub(super) property: ContractProperty,
}

/// Maps a domain event onto its forwarding target, if the event kind
/// carries a contract property at all.
pub(super) fn forward_target(event: &DomainEvent) -> Option<ForwardTarget> {
    match event {
        DomainEvent::RotationChanged { data, instance, property } => {
            // Read-only `SupportedProperties` updates only refresh the
            // mirrored live state - `Properties.Set` would reject them.
            property.is_writable().then_some(ForwardTarget {
                id: data.id,
                instance: instance.clone(),
                property: ContractProperty::Rotation(property.clone()),
            })
        }
        DomainEvent::StyleChanged { data, instance, property } => {
            // Read-only `KnownColorNames`/`SupportedProperties` updates
            // only refresh the mirrored live state - `Properties.Set`
            // would reject them.
            property.is_writable().then_some(ForwardTarget {
                id: data.id,
                instance: instance.clone(),
                property: ContractProperty::Style(property.clone()),
            })
        }
        DomainEvent::SurfaceChanged { data, instance, property } => {
            // Read-only `ClickThroughRegion` updates only refresh the
            // mirrored live state - `Properties.Set` would reject
            // them.
            property.is_writable().then_some(ForwardTarget {
                id: data.id,
                instance: instance.clone(),
                property: ContractProperty::Surface(property.clone()),
            })
        }
        DomainEvent::PresentationChanged { data, instance, property } => {
            // Read-only `IsLayer`/`Namespace` updates only refresh the
            // mirrored live state - `Properties.Set` would reject them.
            property.is_writable().then_some(ForwardTarget {
                id: data.id,
                instance: instance.clone(),
                property: ContractProperty::Presentation(property.clone()),
            })
        }
        _ => None,
    }
}
