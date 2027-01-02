//! The tokio side of the bridge - owns the `ProcessManagerClient`
//! and the `processEvents` subscription on a dedicated runtime
//! thread; commands arrive over `async_channel`, snapshots and
//! status flow back into the GTK main context.

use std::time::Duration;

use async_channel::Receiver;
use async_channel::Sender;
use futures_lite::StreamExt;
use process_manager_client::ClientError;
use process_manager_client::Endpoint;
use process_manager_client::ProcessEvent;
use process_manager_client::ProcessEventsFilter;
use process_manager_client::ProcessManagerClient;
use process_manager_client::ProcessSelector;
use process_manager_client::presentation_model::PresentationProperty;
use process_manager_client::rotation_model::RotationProperty;
use process_manager_client::theme_model::StyleProperty;
use process_manager_client::translucency_model::SurfaceProperty;
use process_manager_model::ApplicationKey;
use process_manager_model::EventKind;
use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use smearor_commons_geometry::Rotation;
use tracing::debug;
use tracing::warn;

use crate::action_done::ActionDone;
use crate::command::UiCommand;
use crate::ui_msg::UiMsg;

/// Pause between reconnect attempts after a dropped session.
const RETRY_DELAY: Duration = Duration::from_secs(3);

/// Runs the client session on its own tokio runtime - meant to be
/// spawned on a `std::thread` next to the GTK main loop. Reconnects
/// after transport failures until the UI side drops the channels.
pub fn run(endpoint: Endpoint, commands: Receiver<UiCommand>, ui: Sender<UiMsg>) {
    let runtime = match tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build() {
        Ok(runtime) => runtime,
        Err(error) => {
            let _ = ui.send_blocking(UiMsg::Error(error.to_string()));
            return;
        }
    };
    runtime.block_on(session_loop(endpoint, commands, ui));
}

/// Outer reconnect loop - every iteration builds a fresh client and
/// subscription; `session` returns when the event stream or the
/// command channel ends.
///
/// Deliberately uses [`ProcessManagerClient::event_stream`] (fail-fast)
/// over `events()`: the internally-reconnecting variant pins the token
/// resolved at client construction, so a restarted daemon - which
/// generates a new `auth.token` - would be retried with stale
/// credentials forever. Rebuilding the client here re-resolves the
/// token file on every attempt.
async fn session_loop(endpoint: Endpoint, commands: Receiver<UiCommand>, ui: Sender<UiMsg>) {
    // Identical failures repeat every RETRY_DELAY while the daemon is
    // down - toast once per distinct error, not per attempt.
    let mut last_error: Option<String> = None;
    loop {
        match ProcessManagerClient::new(endpoint.clone()).map_err(|e| e.to_string()) {
            Ok(client) => match client.event_stream(&ProcessEventsFilter::all()).await {
                Ok(events) => {
                    last_error = None;
                    if ui.send(UiMsg::Connected).await.is_err() {
                        return;
                    }
                    session(client, Box::pin(events), &commands, &ui).await;
                }
                Err(error) => report_once(&ui, &mut last_error, error.to_string()).await,
            },
            Err(error) => report_once(&ui, &mut last_error, error).await,
        }
        if ui.send(UiMsg::Disconnected).await.is_err() {
            return;
        }
        tokio::time::sleep(RETRY_DELAY).await;
    }
}

/// Sends `UiMsg::Error` only when the message differs from the last
/// reported one.
async fn report_once(ui: &Sender<UiMsg>, last_error: &mut Option<String>, error: String) {
    if last_error.as_deref() != Some(error.as_str()) {
        *last_error = Some(error.clone());
        let _ = ui.send(UiMsg::Error(error)).await;
    }
}

/// One connected session: dispatches UI commands and event-driven
/// snapshot refreshes until the stream or the UI goes away.
async fn session(
    client: ProcessManagerClient,
    mut events: std::pin::Pin<Box<impl futures_lite::Stream<Item = Result<ProcessEvent, ClientError>>>>,
    commands: &Receiver<UiCommand>,
    ui: &Sender<UiMsg>,
) {
    refresh(&client, ui).await;
    // The allowlist feeds the start dialog's known-programs list - a
    // failure is non-fatal (older daemons lack the field).
    if let Ok(commands) = client.allowed_commands().await {
        debug!("allowed_commands: {} entries", commands.len());
        let _ = ui.send(UiMsg::AllowedCommands(commands)).await;
    }
    loop {
        tokio::select! {
            command = commands.recv() => match command {
                Ok(command) => {
                    if handle(&client, command, ui).await {
                        refresh(&client, ui).await;
                    }
                }
                // UI closed - leave the whole loop.
                Err(_) => return,
            },
            item = events.next() => match item {
                // Metrics events carry their own payload - a full
                // snapshot fetch would defeat the push channel.
                Some(Ok(ProcessEvent::Domain { kind: EventKind::Metrics, data, metrics })) => {
                    if let Some(metrics) = metrics
                        && ui.send(UiMsg::Metrics { id: data.id, metrics }).await.is_err()
                    {
                        return;
                    }
                }
                // Any domain event (and every LAGGED notice) refreshes
                // the snapshot - cheaper than tracking per-row deltas
                // and always consistent after a gap.
                Some(Ok(ProcessEvent::Domain { .. })) | Some(Ok(ProcessEvent::Lagged { .. })) => refresh(&client, ui).await,
                // Reconnect attempts inside `events()` surface as items.
                Some(Err(error)) => {
                    if ui.send(UiMsg::Error(error.to_string())).await.is_err() {
                        return;
                    }
                }
                // Stream ended (server closed) - reconnect outside.
                None => return,
            },
        }
    }
}

/// Executes one UI command and reports the outcome; the return value
/// tells the session whether the process table needs a refresh
/// (`FetchContract`/`Refresh` handle their own output - refetching
/// the snapshot after a sidebar query would loop `Snapshot ->
/// reselect -> FetchContract` forever).
async fn handle(client: &ProcessManagerClient, command: UiCommand, ui: &Sender<UiMsg>) -> bool {
    let result = match command {
        UiCommand::Refresh => {
            refresh(client, ui).await;
            return false;
        }
        UiCommand::Start { label, input } => client.start_process(&label, input.as_ref()).await.map(|_| Some(ActionDone::Started)),
        UiCommand::Stop(id) => client
            .stop_process(&ProcessSelector::id(id))
            .await
            .map(|stopped| stopped.then_some(ActionDone::Stopped)),
        UiCommand::Restart(id) => client
            .restart_process(&ProcessSelector::id(id))
            .await
            .map(|ids| (!ids.is_empty()).then_some(ActionDone::Restarted)),
        UiCommand::SendSignal(id, signal) => client
            .send_signal(&ProcessSelector::id(id), signal)
            .await
            .map(|sent| sent.then_some(ActionDone::SignalSent)),
        UiCommand::FetchContract(id) => {
            let message = match client.process(&ProcessSelector::id(id)).await {
                Ok(mut infos) => UiMsg::ContractState {
                    id,
                    info: infos.pop().map(Box::new),
                },
                Err(error) => UiMsg::Error(error.to_string()),
            };
            let _ = ui.send(message).await;
            return false;
        }
        UiCommand::SetRotation(id, instance, property) => set_rotation(client, id, instance, property).await,
        UiCommand::SetStyle(id, instance, property) => set_style(client, id, instance, property).await,
        UiCommand::SetSurface(id, instance, property) => set_surface(client, id, instance, property).await,
        UiCommand::SetSurfaceBackground { id, instance, color, opacity } => client
            .set_background(&ProcessSelector::id(id), instance, color, opacity.as_f64())
            .await
            .map(|set| set.then_some(ActionDone::Updated)),
        UiCommand::SetSurfaceChildBackground { id, instance, color, opacity } => client
            .set_child_background(&ProcessSelector::id(id), instance, color, opacity.as_f64())
            .await
            .map(|set| set.then_some(ActionDone::Updated)),
        UiCommand::SetPresentation(id, instance, property) => set_presentation(client, id, instance, property).await,
        UiCommand::FetchProfiles(label) => {
            push_profiles(client, ui, &label).await;
            return false;
        }
        UiCommand::SaveContractProfile { id, name } => {
            let result = client.save_contract_profile(id, &name).await;
            if let Ok(true) = result
                && let Some(label) = process_label(client, id).await
            {
                push_profiles(client, ui, &label).await;
            }
            result.map(|saved| saved.then_some(ActionDone::ProfileSaved))
        }
        UiCommand::ApplyContractProfile { label, name } => client
            .apply_contract_profile(&label, &name)
            .await
            .map(|ids| (!ids.is_empty()).then_some(ActionDone::ProfileApplied)),
        UiCommand::DeleteContractProfile { label, name } => {
            let result = match ApplicationKey::new(label.as_str()) {
                Ok(application) => client.delete_contract_profile(&application, &name).await,
                Err(error) => Err(ClientError::Protocol(error.to_string())),
            };
            if let Ok(true) = result {
                push_profiles(client, ui, &label).await;
            }
            result.map(|deleted| deleted.then_some(ActionDone::ProfileDeleted))
        }
    };
    let message = match result {
        Ok(Some(action)) => UiMsg::ActionDone(action),
        // `false` means the daemon reached the engine but nothing
        // matched - surface it like a failure.
        Ok(None) => UiMsg::Error("nothing matched".into()),
        Err(error) => UiMsg::Error(error.to_string()),
    };
    let _ = ui.send(message).await;
    true
}

/// The label of process `id` - `None` when the process vanished or
/// the fetch failed.
async fn process_label(client: &ProcessManagerClient, id: ProcessId) -> Option<Label> {
    client.process(&ProcessSelector::id(id)).await.ok()?.pop().map(|info| info.label)
}

/// Lists the profiles under `label`'s application directory and
/// pushes them as `UiMsg::Profiles` - a label that is no valid
/// [`ApplicationKey`] pushes an empty list; fetch failures surface
/// as `UiMsg::Error`.
async fn push_profiles(client: &ProcessManagerClient, ui: &Sender<UiMsg>, label: &Label) {
    let message = match ApplicationKey::new(label.as_str()) {
        Ok(application) => match client.contract_profiles(&application).await {
            Ok(profiles) => UiMsg::Profiles {
                application: application.as_str().to_string(),
                profiles,
            },
            Err(error) => UiMsg::Error(error.to_string()),
        },
        Err(_) => UiMsg::Profiles {
            application: label.as_str().to_string(),
            profiles: Vec::new(),
        },
    };
    let _ = ui.send(message).await;
}

/// `io.smearor.Rotation1` - one property variant onto its named
/// setter (`process(id) { set* }`).
async fn set_rotation(
    client: &ProcessManagerClient,
    id: ProcessId,
    instance: Option<InstanceId>,
    property: RotationProperty,
) -> Result<Option<ActionDone>, ClientError> {
    let selector = ProcessSelector::id(id);
    let set = match property {
        RotationProperty::Rotation(degrees) => client.set_rotation(&selector, instance, Rotation::from_degrees(degrees)).await?,
        RotationProperty::Fill(value) => client.set_fill(&selector, instance, value).await?,
        RotationProperty::FillStrategy(strategy) => client.set_fill_strategy(&selector, instance, strategy).await?,
        RotationProperty::NaturalChildSize(value) => client.set_natural_child_size(&selector, instance, value).await?,
        RotationProperty::MeasureRotatedBounds(value) => client.set_measure_rotated_bounds(&selector, instance, value).await?,
        RotationProperty::GestureRotation(value) => client.set_gesture_rotation(&selector, instance, value).await?,
        RotationProperty::Animations(value) => client.set_animations(&selector, instance, value).await?,
        RotationProperty::AnimationSpeedMs(speed_ms) => {
            client
                .set_animation_speed_ms(&selector, instance, i32::try_from(speed_ms.as_u64()).unwrap_or(i32::MAX))
                .await?
        }
        RotationProperty::AnimationOvershoot(factor) => client.set_animation_overshoot(&selector, instance, factor).await?,
        RotationProperty::AnimationZoom(factor) => client.set_animation_zoom(&selector, instance, factor).await?,
        RotationProperty::AnimationKind(kind) => client.set_animation_kind(&selector, instance, kind).await?,
        RotationProperty::InputRegion(value) => client.set_input_region(&selector, instance, value).await?,
        RotationProperty::SupportedProperties(_) => {
            warn!("SetRotation got a read-only property - SupportedProperties arrives via reports only");
            false
        }
        RotationProperty::RotationMode(_) | RotationProperty::AllowedRotations(_) | RotationProperty::PreferredRotations(_) => {
            warn!("SetRotation got a read-only property - the vocabulary arrives via reports only");
            false
        }
    };
    Ok(set.then_some(ActionDone::Updated))
}

/// `io.smearor.Style1` - one property variant onto its named setter.
async fn set_style(
    client: &ProcessManagerClient,
    id: ProcessId,
    instance: Option<InstanceId>,
    property: StyleProperty,
) -> Result<Option<ActionDone>, ClientError> {
    let selector = ProcessSelector::id(id);
    let set = match property {
        StyleProperty::ColorScheme(scheme) => client.set_color_scheme(&selector, instance, scheme).await?,
        StyleProperty::ThemeName(name) => client.set_theme_name(&selector, instance, name.into_string()).await?,
        StyleProperty::NamedColors(colors) => client.set_named_colors(&selector, instance, colors).await?,
        StyleProperty::Stylesheet(css) => client.set_stylesheet(&selector, instance, css.into_string()).await?,
        StyleProperty::StyleMode(mode) => client.set_style_mode(&selector, instance, mode).await?,
        StyleProperty::KnownColorNames(_) | StyleProperty::SupportedProperties(_) => {
            warn!("SetStyle got a read-only property - it arrives via reports only");
            false
        }
    };
    Ok(set.then_some(ActionDone::Updated))
}

/// `io.smearor.Surface1` - one property variant onto its named
/// setter; the `SetBackground`/`SetChildBackground` pairs go through
/// their own commands.
async fn set_surface(
    client: &ProcessManagerClient,
    id: ProcessId,
    instance: Option<InstanceId>,
    property: SurfaceProperty,
) -> Result<Option<ActionDone>, ClientError> {
    let selector = ProcessSelector::id(id);
    let set = match property {
        SurfaceProperty::ClickThrough(value) => client.set_click_through(&selector, instance, value).await?,
        SurfaceProperty::Hidden(value) => client.set_hidden(&selector, instance, value).await?,
        SurfaceProperty::Animations(value) => client.set_surface_animations(&selector, instance, value).await?,
        SurfaceProperty::AnimationSpeedMs(speed_ms) => {
            client
                .set_surface_animation_speed_ms(&selector, instance, i32::try_from(speed_ms.as_u64()).unwrap_or(i32::MAX))
                .await?
        }
        SurfaceProperty::AnimationEasing(easing) => client.set_surface_animation_easing(&selector, instance, easing).await?,
        // The background pairs travel as `SetSurfaceBackground` /
        // `SetSurfaceChildBackground` - the contract sets color and
        // opacity together.
        SurfaceProperty::BackgroundColor(_) | SurfaceProperty::BackgroundOpacity(_) => {
            warn!("SetSurface got a BackgroundColor/Opacity pair member - use SetSurfaceBackground");
            false
        }
        SurfaceProperty::ChildBackgroundColor(_) | SurfaceProperty::ChildBackgroundOpacity(_) => {
            warn!("SetSurface got a ChildBackground pair member - use SetSurfaceChildBackground");
            false
        }
        SurfaceProperty::ClickThroughRegion(_) | SurfaceProperty::SupportedProperties(_) => {
            warn!("SetSurface got a read-only property - it arrives via reports only");
            false
        }
    };
    Ok(set.then_some(ActionDone::Updated))
}

/// `io.smearor.Presentation1` - one property variant onto its named
/// setter; the read-only `IsLayer`/`Namespace` variants have no
/// setter (reports only).
async fn set_presentation(
    client: &ProcessManagerClient,
    id: ProcessId,
    instance: Option<InstanceId>,
    property: PresentationProperty,
) -> Result<Option<ActionDone>, ClientError> {
    let selector = ProcessSelector::id(id);
    let set = match property {
        PresentationProperty::Mode(mode) => client.set_mode(&selector, instance, mode).await?,
        PresentationProperty::Layer(layer) => client.set_layer(&selector, instance, layer).await?,
        PresentationProperty::ExclusiveZone(zone) => client.set_exclusive_zone(&selector, instance, zone.as_i32()).await?,
        PresentationProperty::Anchors(anchors) => client.set_anchors(&selector, instance, anchors).await?,
        PresentationProperty::Margins(margins) => client.set_margins(&selector, instance, margins).await?,
        PresentationProperty::KeyboardInteractivity(mode) => client.set_keyboard_interactivity(&selector, instance, mode).await?,
        PresentationProperty::OnAllWorkspaces(flag) => client.set_on_all_workspaces(&selector, instance, flag).await?,
        PresentationProperty::IsLayer(_)
        | PresentationProperty::Namespace(_)
        | PresentationProperty::SupportedProperties(_)
        | PresentationProperty::SupportedModes(_)
        | PresentationProperty::SupportedLayers(_) => {
            warn!("SetPresentation got a read-only property - it arrives via reports only");
            false
        }
    };
    Ok(set.then_some(ActionDone::Updated))
}

/// Fetches `processes()` and pushes the snapshot to the UI.
async fn refresh(client: &ProcessManagerClient, ui: &Sender<UiMsg>) {
    match client.processes().await {
        Ok(processes) => {
            debug!("snapshot: {} processes", processes.len());
            let _ = ui.send(UiMsg::Snapshot(processes)).await;
        }
        Err(error) => {
            warn!("processes() failed: {error}");
            let _ = ui.send(UiMsg::Error(error.to_string())).await;
        }
    }
}
