//! `surface` - `io.smearor.Surface1` contract calls.

use process_manager_client::ClientError;
use process_manager_client::ProcessManagerClient;
use process_manager_client::SurfaceReportInput;
use process_manager_client::model::ProcessId;
use process_manager_client::translucency_model::SurfaceProperty;

use crate::args::ReportArgs;
use crate::args::SurfaceArgs;
use crate::args::SurfaceCommand;
use crate::commands::rotation::emit;
use crate::commands::rotation::selector;
use crate::parse;

/// Runs the selected surface contract operation.
pub async fn run(client: &ProcessManagerClient, args: &SurfaceArgs, json: bool) -> Result<(), ClientError> {
    match &args.command {
        SurfaceCommand::SetBackground(set) => emit(
            json,
            client
                .set_background(&selector(&set.selector)?, set.instance.instance(), set.color.to_string(), set.opacity.as_f64())
                .await?,
        ),
        SurfaceCommand::SetChildBackground(set) => emit(
            json,
            client
                .set_child_background(&selector(&set.selector)?, set.instance.instance(), set.color.to_string(), set.opacity.as_f64())
                .await?,
        ),
        SurfaceCommand::SetClickThrough(set) => emit(
            json,
            client
                .set_click_through(&selector(&set.selector)?, set.instance.instance(), set.enabled)
                .await?,
        ),
        SurfaceCommand::SetHidden(set) => emit(json, client.set_hidden(&selector(&set.selector)?, set.instance.instance(), set.enabled).await?),
        SurfaceCommand::SetAnimations(set) => emit(
            json,
            client
                .set_surface_animations(&selector(&set.selector)?, set.instance.instance(), set.enabled)
                .await?,
        ),
        SurfaceCommand::SetAnimationSpeedMs(set) => emit(
            json,
            client
                .set_surface_animation_speed_ms(
                    &selector(&set.selector)?,
                    set.instance.instance(),
                    i32::try_from(set.ms.as_u64()).map_err(|error| ClientError::Protocol(format!("animation speed {error}")))?,
                )
                .await?,
        ),
        SurfaceCommand::SetAnimationEasing(set) => emit(
            json,
            client
                .set_surface_animation_easing(&selector(&set.selector)?, set.instance.instance(), set.easing)
                .await?,
        ),
        SurfaceCommand::Report(report) => emit(json, report_batch(client, report).await?),
    }
}

/// Parses the `PROPERTY=VALUE` pairs into `SurfaceProperty`s and
/// submits the `report_surface` batch.
async fn report_batch(client: &ProcessManagerClient, args: &ReportArgs) -> Result<bool, ClientError> {
    let properties: Vec<SurfaceProperty> = args
        .properties
        .iter()
        .map(|pair| parse::contract_property(pair))
        .collect::<Result<_, _>>()
        .map_err(ClientError::Protocol)?;
    client
        .report_surface(ProcessId::from(args.id), args.instance.instance(), properties.into_iter().collect::<SurfaceReportInput>())
        .await
}
