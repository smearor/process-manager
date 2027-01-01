use crate::config::InstanceConfig;
use crate::process::ContractInstance;
use crate::process::SmearorInterface;
use crate::process::contract_fields::ContractFields;
use crate::process::contracts_view::ContractsView;
use crate::process::presentation_fields::PresentationFields;
use crate::process::rotation_fields::RotationFields;
use crate::process::style_fields::StyleFields;
use crate::process::surface_fields::SurfaceFields;
use smearor_commons_geometry::Rotation;
use smearor_presentation_model::PresentationReport;
use smearor_rotation_model::RotationReport;
use smearor_theme_model::StyleReport;
use smearor_translucency_model::SurfaceReport;

/// One named contract instance as the GraphQL surface sees it: the
/// live [`ContractInstance`] joined with its desired
/// [`InstanceConfig`] over `id`.
///
/// The contract fields surface nested under `contracts` - the same
/// [`ContractsView`] shape `Process.contracts` exposes, so clients
/// traverse `instance.contracts.surface` and
/// `process.contracts.surface` identically. The field logic itself
/// is shared through [`contract_fields`].
#[derive(async_graphql::SimpleObject)]
#[graphql(complex)]
pub struct ContractInstanceView {
    /// The instance's D-Bus path segment (`/io/smearor/<Contract>/<id>`).
    pub id: String,
    /// Contracts this instance serves - its own probe result, not
    /// merged into the process-level `capabilities`.
    pub capabilities: Vec<SmearorInterface>,
    /// The instance's live view-orientation mirror.
    pub rotation: Option<Rotation>,
    /// Live `Rotation1` report mirror - the resolvers read it.
    #[graphql(skip)]
    pub rotation_report: RotationReport,
    /// Live `Presentation1` report mirror.
    #[graphql(skip)]
    pub presentation_report: PresentationReport,
    /// Live `Style1` report mirror.
    #[graphql(skip)]
    pub style_report: StyleReport,
    /// Live `Surface1` report mirror.
    #[graphql(skip)]
    pub surface_report: SurfaceReport,
    /// The joined desired state - `None` for an instance pm never
    /// saw a `Set*` for (live-only entry).
    #[graphql(skip)]
    pub desired: Option<InstanceConfig>,
}

impl ContractInstanceView {
    /// Joins a live instance with its desired config over `id` -
    /// `desired` is `Some` only when `config.instances` knows `id`.
    pub fn new(live: &ContractInstance, desired: Option<&InstanceConfig>) -> Self {
        Self {
            id: live.id.as_str().to_string(),
            capabilities: live.capabilities.clone(),
            rotation: live.rotation,
            rotation_report: live.rotation_report.clone(),
            presentation_report: live.presentation_report.clone(),
            style_report: live.style_report.clone(),
            surface_report: live.surface_report.clone(),
            desired: desired.cloned(),
        }
    }

    /// The field slice over this instance's desired/live slots - the
    /// resolvers delegate to it.
    fn contract_fields(&self) -> ContractFields<'_> {
        ContractFields {
            rotation: RotationFields {
                desired: self.desired.as_ref().and_then(|desired| desired.rotation.as_ref()),
                report: Some(&self.rotation_report),
            },
            style: StyleFields {
                desired: self.desired.as_ref().and_then(|desired| desired.style.as_ref()),
                report: Some(&self.style_report),
            },
            surface: SurfaceFields {
                desired: self.desired.as_ref().and_then(|desired| desired.surface.as_ref()),
                report: Some(&self.surface_report),
            },
            presentation: PresentationFields {
                desired: self.desired.as_ref().and_then(|desired| desired.presentation.as_ref()),
                report: Some(&self.presentation_report),
            },
        }
    }
}

#[async_graphql::ComplexObject]
impl ContractInstanceView {
    /// The nested view over the four contract sets - the same shape
    /// `Process.contracts` exposes, so clients traverse
    /// `instance.contracts.surface` and `process.contracts.surface`
    /// identically.
    async fn contracts(&self) -> ContractsView<'_> {
        self.contract_fields().contracts()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::InstanceId;

    /// A live-only instance (`desired: None`) resolves desired fields
    /// to `None` and report fields through the live mirrors.
    #[test]
    fn live_only_instance_resolves_none_desired() {
        let mut live = ContractInstance::new(InstanceId::from_id("north").unwrap());
        live.surface_report.supported_properties = vec!["Hidden".to_string()];
        let view = ContractInstanceView::new(&live, None);
        assert_eq!(view.id, "north");
        assert!(view.contract_fields().surface.click_through().is_none());
        assert_eq!(view.contract_fields().surface.supported_properties(), Some(vec!["Hidden".to_string()]));
    }
}
