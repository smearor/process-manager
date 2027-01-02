//! `rotation` - `io.smearor.Rotation1` contract calls; each setter
//! prints the boolean result, `report` submits a desired-state batch.

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;
use process_manager_client::ProcessSelector;
use process_manager_client::RotationReportInput;
use process_manager_client::model::ProcessId;
use process_manager_client::rotation_model::RotationProperty;

use crate::args::ReportArgs;
use crate::args::RotationArgs;
use crate::args::RotationCommand;
use crate::args::SelectorFlags;
use crate::out;
use crate::parse;

/// Runs the selected rotation contract operation.
pub async fn run(client: &ProcessManagerClient, args: &RotationArgs, json: bool) -> Result<(), ClientError> {
    match &args.command {
        RotationCommand::SetRotation(set) => emit(json, client.set_rotation(&selector(&set.selector)?, set.instance.instance(), set.rotation).await?),
        RotationCommand::SetFill(set) => emit(json, client.set_fill(&selector(&set.selector)?, set.instance.instance(), set.enabled).await?),
        RotationCommand::SetFillStrategy(set) => emit(
            json,
            client
                .set_fill_strategy(&selector(&set.selector)?, set.instance.instance(), set.strategy)
                .await?,
        ),
        RotationCommand::SetNaturalChildSize(set) => emit(
            json,
            client
                .set_natural_child_size(&selector(&set.selector)?, set.instance.instance(), set.enabled)
                .await?,
        ),
        RotationCommand::SetMeasureRotatedBounds(set) => emit(
            json,
            client
                .set_measure_rotated_bounds(&selector(&set.selector)?, set.instance.instance(), set.enabled)
                .await?,
        ),
        RotationCommand::SetGestureRotation(set) => emit(
            json,
            client
                .set_gesture_rotation(&selector(&set.selector)?, set.instance.instance(), set.enabled)
                .await?,
        ),
        RotationCommand::SetAnimations(set) => emit(json, client.set_animations(&selector(&set.selector)?, set.instance.instance(), set.enabled).await?),
        RotationCommand::SetAnimationSpeedMs(set) => emit(
            json,
            client
                .set_animation_speed_ms(
                    &selector(&set.selector)?,
                    set.instance.instance(),
                    i32::try_from(set.ms.as_u64()).map_err(|error| ClientError::Protocol(format!("animation speed {error}")))?,
                )
                .await?,
        ),
        RotationCommand::SetAnimationOvershoot(set) => emit(
            json,
            client
                .set_animation_overshoot(&selector(&set.selector)?, set.instance.instance(), set.overshoot)
                .await?,
        ),
        RotationCommand::SetAnimationZoom(set) => emit(json, client.set_animation_zoom(&selector(&set.selector)?, set.instance.instance(), set.zoom).await?),
        RotationCommand::SetAnimationKind(set) => emit(json, client.set_animation_kind(&selector(&set.selector)?, set.instance.instance(), set.kind).await?),
        RotationCommand::SetInputRegion(set) => emit(json, client.set_input_region(&selector(&set.selector)?, set.instance.instance(), set.enabled).await?),
        RotationCommand::Report(report) => emit(json, report_batch(client, report).await?),
    }
}

/// Shared one-of selector mapping, same contract as `stop`.
pub(crate) fn selector(selector: &SelectorFlags) -> Result<ProcessSelector, ClientError> {
    selector
        .to_selector()
        .ok_or_else(|| ClientError::Protocol("provide a process id or --label".into()))
}

/// Prints the boolean result and fails when nothing was applied.
pub(crate) fn emit(json: bool, applied: bool) -> Result<(), ClientError> {
    out::emit(json, &applied, |applied| println!("{applied}"));
    applied.then_some(()).ok_or_else(|| ClientError::Protocol("no process was updated".into()))
}

/// Parses the `PROPERTY=VALUE` pairs into `RotationProperty`s and
/// submits the `report_rotation` batch.
async fn report_batch(client: &ProcessManagerClient, args: &ReportArgs) -> Result<bool, ClientError> {
    let properties: Vec<RotationProperty> = args
        .properties
        .iter()
        .map(|pair| parse::contract_property(pair))
        .collect::<Result<_, _>>()
        .map_err(ClientError::Protocol)?;
    client
        .report_rotation(ProcessId::from(args.id), args.instance.instance(), properties.into_iter().collect::<RotationReportInput>())
        .await
}
