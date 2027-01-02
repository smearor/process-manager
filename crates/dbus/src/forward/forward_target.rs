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

#[cfg(test)]
mod tests {
    use super::*;
    use process_manager_model::Label;
    use process_manager_model::ProcessEventData;
    use process_manager_model::ProcessState;
    use smearor_translucency_model::SurfaceProperty;
    use smearor_translucency_model::SurfaceRegion;

    fn data() -> ProcessEventData {
        ProcessEventData {
            id: ProcessId::new(7),
            pid: 4242,
            label: Label::new("app"),
            program_name: "app".to_string(),
            state: ProcessState::Running,
            exit_code: None,
            exit_signal: None,
            signal: None,
        }
    }

    #[test]
    fn instance_event_targets_the_named_endpoint() {
        let north = InstanceId::from_id("north").ok();
        let event = DomainEvent::SurfaceChanged {
            data: data(),
            instance: north.clone(),
            property: SurfaceProperty::Hidden(true),
        };
        let target = forward_target(&event).expect("writable property forwards");
        assert_eq!(target.id, ProcessId::new(7));
        assert_eq!(target.instance, north);
        assert!(matches!(target.property, ContractProperty::Surface(SurfaceProperty::Hidden(true))));
    }

    #[test]
    fn canonical_event_carries_no_instance() {
        let event = DomainEvent::SurfaceChanged {
            data: data(),
            instance: None,
            property: SurfaceProperty::Hidden(true),
        };
        assert!(forward_target(&event).expect("writable property forwards").instance.is_none());
    }

    #[test]
    fn read_only_property_does_not_forward() {
        let event = DomainEvent::SurfaceChanged {
            data: data(),
            instance: InstanceId::from_id("north").ok(),
            property: SurfaceProperty::ClickThroughRegion(SurfaceRegion(vec![])),
        };
        assert!(forward_target(&event).is_none());
    }

    #[test]
    fn non_contract_event_does_not_forward() {
        assert!(forward_target(&DomainEvent::Spawned(data())).is_none());
    }
}
