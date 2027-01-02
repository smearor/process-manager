//! Process-control tools - `list_processes`, `start_process`,
//! `stop_process`, `restart_process`, `send_signal`, `stop_label`,
//! `restart_label`, plus the named contract setters mirroring the
//! D-Bus methods (`set_rotation`, `set_fill`, `set_color_scheme`,
//! `set_background`, ...) and the `report_*` batch tools. Setter
//! tools take the `id`/`label` selector (exactly one must be set).
//! Mutating tools check `security.remote_mutation` via the shared
//! [`InterfaceAuth`] policy.

use crate::server::ProcessManagerMcp;
use crate::server::helpers::json_pretty;
use crate::tool_args::ApplyContractProfileArgs;
use crate::tool_args::DeleteContractProfileArgs;
use crate::tool_args::GetContractProfileArgs;
use crate::tool_args::LabelArgs;
use crate::tool_args::ListContractProfilesArgs;
use crate::tool_args::ProcessIdArgs;
use crate::tool_args::ReportPresentationArgs;
use crate::tool_args::ReportRotationArgs;
use crate::tool_args::ReportStyleArgs;
use crate::tool_args::ReportSurfaceArgs;
use crate::tool_args::SaveContractProfileArgs;
use crate::tool_args::Selection;
use crate::tool_args::SendSignalArgs;
use crate::tool_args::SetAnchorsArgs;
use crate::tool_args::SetAnimationKindArgs;
use crate::tool_args::SetAnimationOvershootArgs;
use crate::tool_args::SetAnimationSpeedMsArgs;
use crate::tool_args::SetAnimationZoomArgs;
use crate::tool_args::SetAnimationsArgs;
use crate::tool_args::SetBackgroundArgs;
use crate::tool_args::SetChildBackgroundArgs;
use crate::tool_args::SetClickThroughArgs;
use crate::tool_args::SetColorSchemeArgs;
use crate::tool_args::SetExclusiveZoneArgs;
use crate::tool_args::SetFillArgs;
use crate::tool_args::SetFillStrategyArgs;
use crate::tool_args::SetGestureRotationArgs;
use crate::tool_args::SetHiddenArgs;
use crate::tool_args::SetInputRegionArgs;
use crate::tool_args::SetKeyboardInteractivityArgs;
use crate::tool_args::SetLayerArgs;
use crate::tool_args::SetMarginsArgs;
use crate::tool_args::SetMeasureRotatedBoundsArgs;
use crate::tool_args::SetModeArgs;
use crate::tool_args::SetNamedColorsArgs;
use crate::tool_args::SetNaturalChildSizeArgs;
use crate::tool_args::SetOnAllWorkspacesArgs;
use crate::tool_args::SetRotationArgs;
use crate::tool_args::SetStyleModeArgs;
use crate::tool_args::SetStylesheetArgs;
use crate::tool_args::SetSurfaceAnimationEasingArgs;
use crate::tool_args::SetSurfaceAnimationSpeedMsArgs;
use crate::tool_args::SetSurfaceAnimationsArgs;
use crate::tool_args::SetThemeNameArgs;
use crate::tool_args::StartApplicationToolArgs;
use crate::tool_args::StartToolArgs;
use process_manager_model::InstanceId;
use process_manager_model::Label;
use process_manager_model::ProcessId;
use process_manager_runtime::CommandReply;
use process_manager_runtime::ControlCommand;
use process_manager_runtime::PolicyError;
use process_manager_runtime::ReplyReceiver;
use rmcp::ErrorData;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::model::ContentBlock;
use rmcp::tool;
use rmcp::tool_router;
use smearor_commons_color::Color;
use smearor_presentation_model::PresentationProperty;
use smearor_rotation_model::RotationProperty;
use smearor_theme_model::StyleProperty;
use smearor_translucency_model::SurfaceProperty;
use std::collections::BTreeSet;
use std::fmt::Display;

/// Process query and control tools.
#[tool_router(router = process_router, vis = "pub(crate)")]
impl ProcessManagerMcp {
    /// All managed processes with their current state and configuration.
    #[tool(description = "List all processes managed by the daemon, with state, pid, label and spawn configuration.")]
    async fn list_processes(&self) -> Result<CallToolResult, ErrorData> {
        let snapshot = self.handle.snapshot();
        Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&snapshot.state)?)]))
    }

    /// Spawns a process under `label` and returns its `ProcessId`. Under
    /// `security.remote_mutation = "allowlist"`, `config.command` must be
    /// declared in `security.allowed_commands`.
    #[tool(description = "Spawn a process under a label. config.command is required; other fields keep engine defaults.")]
    async fn start_process(&self, Parameters(args): Parameters<StartToolArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        self.auth.check_command_allowed(&args.config.command).map_err(policy_error)?;
        let label = Label::scoped(args.config.namespace.as_ref(), args.label.as_str());
        let CommandReply { command, reply } = ControlCommand::start(label, args.config.into());
        match self.dispatch(command, reply).await? {
            Ok(id) => Ok(CallToolResult::success(vec![ContentBlock::text(format!("process started with id {}", id.raw()))])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Resolves a `.desktop` entry (path, desktop-file id or display
    /// name) on the daemon's host and spawns it under `label` - the entry
    /// supplies `command`/base `args`; `config` carries the same optional
    /// overrides as `start_process` (incl. `rotation`).
    #[tool(description = "Launch a desktop application by .desktop path, id or display name (resolved on the daemon's host).")]
    async fn start_application(&self, Parameters(args): Parameters<StartApplicationToolArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let Some(application) = process_manager_applications::find(&args.desktop_file) else {
            return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "unknown or unlaunchable desktop application: {}",
                args.desktop_file
            ))]));
        };
        self.auth.check_command_allowed(&application.command).map_err(policy_error)?;
        if let Some(wrapper) = &args.config.wrapper {
            self.auth.check_command_allowed(&wrapper.command).map_err(policy_error)?;
        }
        let label = Label::scoped(args.config.namespace.as_ref(), args.label.as_str());
        let CommandReply { command, reply } = ControlCommand::start(label, args.config.into_start_args(application.command, application.args).into());
        match self.dispatch(command, reply).await? {
            Ok(id) => Ok(CallToolResult::success(vec![ContentBlock::text(format!("application started with id {}", id.raw()))])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Stops the process `id` - signals, waits, escalates to `SIGKILL`.
    #[tool(description = "Stop a managed process by id (graceful signal, escalation to SIGKILL).")]
    async fn stop_process(&self, Parameters(args): Parameters<ProcessIdArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let CommandReply { command, reply } = ControlCommand::stop(args.id);
        match self.dispatch(command, reply).await? {
            Ok(()) => Ok(CallToolResult::success(vec![ContentBlock::text("process stopped")])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Restarts the process `id`, returning the new `ProcessId`.
    #[tool(description = "Restart a managed process by id and return the new process id.")]
    async fn restart_process(&self, Parameters(args): Parameters<ProcessIdArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let CommandReply { command, reply } = ControlCommand::restart(args.id);
        match self.dispatch(command, reply).await? {
            Ok(id) => Ok(CallToolResult::success(vec![ContentBlock::text(format!("process restarted with id {}", id.raw()))])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Stops every process under `label`.
    #[tool(description = "Stop all processes registered under a label.")]
    async fn stop_label(&self, Parameters(args): Parameters<LabelArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let CommandReply { command, reply } = ControlCommand::stop_label(args.label);
        match self.dispatch(command, reply).await? {
            Ok(()) => Ok(CallToolResult::success(vec![ContentBlock::text("processes stopped")])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Restarts every process under `label`, returning the new
    /// `ProcessId`s.
    #[tool(description = "Restart all processes registered under a label and return the new process ids.")]
    async fn restart_label(&self, Parameters(args): Parameters<LabelArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let CommandReply { command, reply } = ControlCommand::restart_label(args.label);
        match self.dispatch(command, reply).await? {
            Ok(ids) => Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                "processes restarted with ids {}",
                ids.iter().map(|id| id.raw().to_string()).collect::<Vec<_>>().join(", ")
            ))])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Delivers `signal` (variant name, e.g. `"SIGUSR_1"`) to the process
    /// `id`; emits a `SignalSent` domain event.
    #[tool(description = "Deliver a Unix signal to a managed process by id.")]
    async fn send_signal(&self, Parameters(args): Parameters<SendSignalArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let CommandReply { command, reply } = ControlCommand::send_signal(args.id, args.signal);
        match self.dispatch(command, reply).await? {
            Ok(()) => Ok(CallToolResult::success(vec![ContentBlock::text("signal delivered")])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Captures the four desired `io.smearor.*` config sections of
    /// process `id` as the named contract profile under the process's
    /// application directory (the label doubles as the directory).
    #[tool(description = "Capture the desired contract config of a managed process as a named contract profile.")]
    async fn save_contract_profile(&self, Parameters(args): Parameters<SaveContractProfileArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let CommandReply { command, reply } = ControlCommand::save_contract_profile(args.id, args.name);
        match self.dispatch(command, reply).await? {
            Ok(()) => Ok(CallToolResult::success(vec![ContentBlock::text("contract profile saved")])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Applies the contract profile `<label>/<name>` to every process
    /// running under `label` - each property flows through the
    /// `set_*` path and emits its `*Changed` event.
    #[tool(description = "Apply a stored contract profile to every process running under a label.")]
    async fn apply_contract_profile(&self, Parameters(args): Parameters<ApplyContractProfileArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let CommandReply { command, reply } = ControlCommand::apply_contract_profile(args.label, args.name);
        match self.dispatch(command, reply).await? {
            Ok(ids) => Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                "contract profile applied to process ids {}",
                ids.iter().map(|id| id.raw().to_string()).collect::<Vec<_>>().join(", ")
            ))])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Lists the contract profiles stored under `application` - the
    /// managed app's label doubles as its profile directory.
    #[tool(description = "List the contract profiles stored under an application directory.")]
    async fn list_contract_profiles(&self, Parameters(args): Parameters<ListContractProfilesArgs>) -> Result<CallToolResult, ErrorData> {
        let CommandReply { command, reply } = ControlCommand::list_contract_profiles(args.application);
        match self.dispatch(command, reply).await? {
            Ok(profiles) => Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&profiles)?)])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Loads the contract profile `<application>/<name>` - `null`
    /// when it does not exist.
    #[tool(description = "Show one stored contract profile.")]
    async fn get_contract_profile(&self, Parameters(args): Parameters<GetContractProfileArgs>) -> Result<CallToolResult, ErrorData> {
        let CommandReply { command, reply } = ControlCommand::get_contract_profile(args.application, args.name);
        match self.dispatch(command, reply).await? {
            Ok(profile) => Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(&profile)?)])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// Deletes the contract profile `<application>/<name>` - reports
    /// whether a file was removed.
    #[tool(description = "Delete a stored contract profile.")]
    async fn delete_contract_profile(&self, Parameters(args): Parameters<DeleteContractProfileArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        let CommandReply { command, reply } = ControlCommand::delete_contract_profile(args.application, args.name);
        match self.dispatch(command, reply).await? {
            Ok(true) => Ok(CallToolResult::success(vec![ContentBlock::text("contract profile deleted")])),
            Ok(false) => Ok(CallToolResult::error(vec![ContentBlock::text("contract profile not found")])),
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
        }
    }

    /// The current view orientation of process `id` in degrees -
    /// `null` when the process has no rotation or does not exist.
    #[tool(description = "Get the view orientation of a managed process in degrees.")]
    async fn get_rotation(&self, Parameters(args): Parameters<ProcessIdArgs>) -> Result<CallToolResult, ErrorData> {
        let rotation = self
            .handle
            .snapshot()
            .state
            .iter()
            .find(|info| info.id == args.id)
            .and_then(|info| info.rotation);
        Ok(CallToolResult::success(vec![ContentBlock::text(
            rotation.map(|rotation| rotation.degrees().to_string()).unwrap_or_else(|| "null".to_string()),
        )]))
    }

    /// `io.smearor.Rotation1::SetRotation` - the view orientation of the
    /// selected process(es); a snapped turn (`{"QuarterTurn": "Deg90"}`)
    /// or a free angle (`{"Free": <radians>}`).
    #[tool(description = "Set the view orientation of the selected process(es) - io.smearor.Rotation1.")]
    async fn set_rotation(&self, Parameters(args): Parameters<SetRotationArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::Rotation(args.rotation.degrees())],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "rotation",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetFill` - grow the child to fill the
    /// rotated allocation.
    #[tool(description = "Grow the selected process(es) child to fill the rotated allocation - io.smearor.Rotation1.")]
    async fn set_fill(&self, Parameters(args): Parameters<SetFillArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::Fill(args.fill)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "fill",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetFillStrategy` - how the child scales
    /// into the allocation (`"fit"`, `"cover"` or `"clamp"`).
    #[tool(description = "Set the fill strategy of the selected process(es) - io.smearor.Rotation1.")]
    async fn set_fill_strategy(&self, Parameters(args): Parameters<SetFillStrategyArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::FillStrategy(args.strategy)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "fill strategy",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetNaturalChildSize` - measure the child
    /// at its natural size.
    #[tool(description = "Measure the selected process(es) child at its natural size - io.smearor.Rotation1.")]
    async fn set_natural_child_size(&self, Parameters(args): Parameters<SetNaturalChildSizeArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::NaturalChildSize(args.enabled)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "natural child size",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetMeasureRotatedBounds` - report rotated
    /// bounds to the layout.
    #[tool(description = "Report rotated bounds to the layout for the selected process(es) - io.smearor.Rotation1.")]
    async fn set_measure_rotated_bounds(&self, Parameters(args): Parameters<SetMeasureRotatedBoundsArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::MeasureRotatedBounds(args.enabled)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "measure rotated bounds",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetGestureRotation` - enable touch
    /// rotation gestures.
    #[tool(description = "Enable touch rotation gestures on the selected process(es) - io.smearor.Rotation1.")]
    async fn set_gesture_rotation(&self, Parameters(args): Parameters<SetGestureRotationArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::GestureRotation(args.enabled)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "gesture rotation",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetAnimations` - animate rotation
    /// transitions.
    #[tool(description = "Animate rotation transitions of the selected process(es) - io.smearor.Rotation1.")]
    async fn set_animations(&self, Parameters(args): Parameters<SetAnimationsArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::Animations(args.enabled)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "animations",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetAnimationSpeedMs` - transition
    /// duration in milliseconds.
    #[tool(description = "Set the rotation transition duration of the selected process(es) - io.smearor.Rotation1.")]
    async fn set_animation_speed_ms(&self, Parameters(args): Parameters<SetAnimationSpeedMsArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::AnimationSpeedMs(args.speed_ms)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "animation speed",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetAnimationOvershoot` - overshoot factor
    /// of the rotation spring.
    #[tool(description = "Set the rotation spring overshoot of the selected process(es) - io.smearor.Rotation1.")]
    async fn set_animation_overshoot(&self, Parameters(args): Parameters<SetAnimationOvershootArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::AnimationOvershoot(args.overshoot)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "animation overshoot",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetAnimationZoom` - zoom-out scale during
    /// animated rotations.
    #[tool(description = "Set the rotation transition zoom-out scale of the selected process(es) - io.smearor.Rotation1.")]
    async fn set_animation_zoom(&self, Parameters(args): Parameters<SetAnimationZoomArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::AnimationZoom(args.zoom)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "animation zoom",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetAnimationKind` - which transition
    /// animation runs.
    #[tool(description = "Set the transition animation kind of the selected process(es) - io.smearor.Rotation1.")]
    async fn set_animation_kind(&self, Parameters(args): Parameters<SetAnimationKindArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::AnimationKind(args.kind)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "animation kind",
        )
        .await
    }

    /// `io.smearor.Rotation1::SetInputRegion` - rotate the input
    /// region along with the view.
    #[tool(description = "Rotate the input region along with the view of the selected process(es) - io.smearor.Rotation1.")]
    async fn set_input_region(&self, Parameters(args): Parameters<SetInputRegionArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![RotationProperty::InputRegion(args.enabled)],
            ControlCommand::set_rotation_property_at,
            ControlCommand::set_rotation_property_label_at,
            "input region",
        )
        .await
    }

    /// A process reports its own `io.smearor.Rotation1` properties -
    /// e.g. a wrapper after a user rotation gesture. Same engine
    /// operation as the setters, but expresses actual state instead of
    /// a requested target: the daemon learns the real values.
    #[tool(description = "Report a process's own io.smearor.Rotation1 properties (actual state, e.g. after a user rotation gesture).")]
    async fn report_rotation(&self, Parameters(args): Parameters<ReportRotationArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        for property in &args.properties {
            let CommandReply { command, reply } = ControlCommand::set_rotation_property_at(args.id, args.instance.clone(), property.clone());
            if let Err(error) = self.dispatch(command, reply).await? {
                return Ok(CallToolResult::error(vec![ContentBlock::text(error)]));
            }
        }
        Ok(CallToolResult::success(vec![ContentBlock::text(format!(
            "{} rotation properties reported",
            args.properties.len()
        ))]))
    }

    /// `io.smearor.Style1::SetColorScheme` - the requested color
    /// scheme.
    #[tool(description = "Set the color scheme of the selected process(es) - io.smearor.Style1.")]
    async fn set_color_scheme(&self, Parameters(args): Parameters<SetColorSchemeArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![StyleProperty::ColorScheme(args.scheme)],
            ControlCommand::set_style_property_at,
            ControlCommand::set_style_property_label_at,
            "color scheme",
        )
        .await
    }

    /// `io.smearor.Style1::SetThemeName` - the requested
    /// `gtk-theme-name`.
    #[tool(description = "Set the theme name of the selected process(es) - io.smearor.Style1.")]
    async fn set_theme_name(&self, Parameters(args): Parameters<SetThemeNameArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![StyleProperty::ThemeName(args.name)],
            ControlCommand::set_style_property_at,
            ControlCommand::set_style_property_label_at,
            "theme name",
        )
        .await
    }

    /// `io.smearor.Style1::SetNamedColors` - `name -> CSS color`
    /// overrides.
    #[tool(description = "Set the named color overrides of the selected process(es) - io.smearor.Style1.")]
    async fn set_named_colors(&self, Parameters(args): Parameters<SetNamedColorsArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![StyleProperty::NamedColors(args.colors)],
            ControlCommand::set_style_property_at,
            ControlCommand::set_style_property_label_at,
            "named colors",
        )
        .await
    }

    /// `io.smearor.Style1::SetStylesheet` - inline CSS for the child's
    /// dedicated provider (`""` removes it).
    #[tool(description = "Set the stylesheet of the selected process(es) - io.smearor.Style1.")]
    async fn set_stylesheet(&self, Parameters(args): Parameters<SetStylesheetArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![StyleProperty::Stylesheet(args.css)],
            ControlCommand::set_style_property_at,
            ControlCommand::set_style_property_label_at,
            "stylesheet",
        )
        .await
    }

    /// `io.smearor.Style1::SetStyleMode` - the declared rollout
    /// participation (meta-state).
    #[tool(description = "Set the style mode of the selected process(es) - io.smearor.Style1.")]
    async fn set_style_mode(&self, Parameters(args): Parameters<SetStyleModeArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![StyleProperty::StyleMode(args.mode)],
            ControlCommand::set_style_property_at,
            ControlCommand::set_style_property_label_at,
            "style mode",
        )
        .await
    }

    /// A process reports its own `io.smearor.Style1` properties - same
    /// engine operation as the setters (emits `StyleChanged`, carries
    /// into the next incarnation), but expresses actual state instead
    /// of a requested target.
    #[tool(description = "Report a process's own io.smearor.Style1 properties (actual state, e.g. color scheme in use).")]
    async fn report_style(&self, Parameters(args): Parameters<ReportStyleArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        for property in &args.properties {
            let CommandReply { command, reply } = ControlCommand::set_style_property_at(args.id, args.instance.clone(), property.clone());
            if let Err(error) = self.dispatch(command, reply).await? {
                return Ok(CallToolResult::error(vec![ContentBlock::text(error)]));
            }
        }
        Ok(CallToolResult::success(vec![ContentBlock::text(format!(
            "{} style properties reported",
            args.properties.len()
        ))]))
    }

    /// `io.smearor.Surface1::SetBackground` - color and opacity of the
    /// surface backdrop.
    #[tool(description = "Set the surface backdrop color and opacity of the selected process(es) - io.smearor.Surface1.")]
    async fn set_background(&self, Parameters(args): Parameters<SetBackgroundArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![
                SurfaceProperty::BackgroundColor(color_arg(&args.color)?),
                SurfaceProperty::BackgroundOpacity(args.opacity),
            ],
            ControlCommand::set_surface_property_at,
            ControlCommand::set_surface_property_label_at,
            "background",
        )
        .await
    }

    /// `io.smearor.Surface1::SetChildBackground` - color and opacity of
    /// the child backdrop.
    #[tool(description = "Set the child backdrop color and opacity of the selected process(es) - io.smearor.Surface1.")]
    async fn set_child_background(&self, Parameters(args): Parameters<SetChildBackgroundArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![
                SurfaceProperty::ChildBackgroundColor(color_arg(&args.color)?),
                SurfaceProperty::ChildBackgroundOpacity(args.opacity),
            ],
            ControlCommand::set_surface_property_at,
            ControlCommand::set_surface_property_label_at,
            "child background",
        )
        .await
    }

    /// `io.smearor.Surface1::SetClickThrough` - pass input through the
    /// surface to windows below.
    #[tool(description = "Pass input through the surface of the selected process(es) to windows below - io.smearor.Surface1.")]
    async fn set_click_through(&self, Parameters(args): Parameters<SetClickThroughArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![SurfaceProperty::ClickThrough(args.enabled)],
            ControlCommand::set_surface_property_at,
            ControlCommand::set_surface_property_label_at,
            "click-through",
        )
        .await
    }

    /// `io.smearor.Surface1::SetHidden` - unmap the surface while the
    /// process keeps running.
    #[tool(description = "Unmap the surface of the selected process(es) while the process keeps running - io.smearor.Surface1.")]
    async fn set_hidden(&self, Parameters(args): Parameters<SetHiddenArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![SurfaceProperty::Hidden(args.enabled)],
            ControlCommand::set_surface_property_at,
            ControlCommand::set_surface_property_label_at,
            "hidden",
        )
        .await
    }

    /// `io.smearor.Surface1::SetAnimations` - animate opacity
    /// transitions.
    #[tool(description = "Animate opacity transitions of the selected process(es) - io.smearor.Surface1.")]
    async fn set_surface_animations(&self, Parameters(args): Parameters<SetSurfaceAnimationsArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![SurfaceProperty::Animations(args.enabled)],
            ControlCommand::set_surface_property_at,
            ControlCommand::set_surface_property_label_at,
            "surface animations",
        )
        .await
    }

    /// `io.smearor.Surface1::SetAnimationSpeedMs` - transition
    /// duration in milliseconds.
    #[tool(description = "Set the opacity transition duration of the selected process(es) - io.smearor.Surface1.")]
    async fn set_surface_animation_speed_ms(&self, Parameters(args): Parameters<SetSurfaceAnimationSpeedMsArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![SurfaceProperty::AnimationSpeedMs(args.speed_ms)],
            ControlCommand::set_surface_property_at,
            ControlCommand::set_surface_property_label_at,
            "surface animation speed",
        )
        .await
    }

    /// `io.smearor.Surface1::SetAnimationEasing` - the transition
    /// timing curve.
    #[tool(description = "Set the opacity transition easing of the selected process(es) - io.smearor.Surface1.")]
    async fn set_surface_animation_easing(&self, Parameters(args): Parameters<SetSurfaceAnimationEasingArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![SurfaceProperty::AnimationEasing(args.easing)],
            ControlCommand::set_surface_property_at,
            ControlCommand::set_surface_property_label_at,
            "surface animation easing",
        )
        .await
    }

    /// A process reports its own `io.smearor.Surface1` properties -
    /// same engine operation as the setters (emits `SurfaceChanged`,
    /// carries into the next incarnation), but expresses actual state
    /// instead of a requested target.
    #[tool(description = "Report a process's own io.smearor.Surface1 properties (actual state, e.g. measured background opacity).")]
    async fn report_surface(&self, Parameters(args): Parameters<ReportSurfaceArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        for property in &args.properties {
            let CommandReply { command, reply } = ControlCommand::set_surface_property_at(args.id, args.instance.clone(), property.clone());
            if let Err(error) = self.dispatch(command, reply).await? {
                return Ok(CallToolResult::error(vec![ContentBlock::text(error)]));
            }
        }
        Ok(CallToolResult::success(vec![ContentBlock::text(format!(
            "{} surface properties reported",
            args.properties.len()
        ))]))
    }

    /// `io.smearor.Presentation1::SetMode` - the desired surface mode.
    #[tool(description = "Set the surface mode (windowed/fullscreen/layer) of the selected process(es) - io.smearor.Presentation1.")]
    async fn set_mode(&self, Parameters(args): Parameters<SetModeArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![PresentationProperty::Mode(args.mode)],
            ControlCommand::set_presentation_property_at,
            ControlCommand::set_presentation_property_label_at,
            "presentation mode",
        )
        .await
    }

    /// `io.smearor.Presentation1::SetLayer` - the layer-shell level.
    #[tool(description = "Set the layer-shell level of the selected process(es) - io.smearor.Presentation1.")]
    async fn set_layer(&self, Parameters(args): Parameters<SetLayerArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![PresentationProperty::Layer(args.layer)],
            ControlCommand::set_presentation_property_at,
            ControlCommand::set_presentation_property_label_at,
            "presentation layer",
        )
        .await
    }

    /// `io.smearor.Presentation1::SetExclusiveZone` - reserved edge
    /// pixels.
    #[tool(description = "Set the exclusive zone of the selected process(es) - io.smearor.Presentation1.")]
    async fn set_exclusive_zone(&self, Parameters(args): Parameters<SetExclusiveZoneArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![PresentationProperty::ExclusiveZone(args.exclusive_zone)],
            ControlCommand::set_presentation_property_at,
            ControlCommand::set_presentation_property_label_at,
            "presentation exclusive zone",
        )
        .await
    }

    /// `io.smearor.Presentation1::SetAnchors` - the docked edges.
    #[tool(description = "Set the edges the layer surface docks to of the selected process(es) - io.smearor.Presentation1.")]
    async fn set_anchors(&self, Parameters(args): Parameters<SetAnchorsArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![PresentationProperty::Anchors(args.anchors)],
            ControlCommand::set_presentation_property_at,
            ControlCommand::set_presentation_property_label_at,
            "presentation anchors",
        )
        .await
    }

    /// `io.smearor.Presentation1::SetMargins` - per-edge pixel offsets.
    #[tool(description = "Set the per-edge pixel offsets of the selected process(es) - io.smearor.Presentation1.")]
    async fn set_margins(&self, Parameters(args): Parameters<SetMarginsArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![PresentationProperty::Margins(args.margins)],
            ControlCommand::set_presentation_property_at,
            ControlCommand::set_presentation_property_label_at,
            "presentation margins",
        )
        .await
    }

    /// `io.smearor.Presentation1::SetKeyboardInteractivity` - the
    /// layer-shell keyboard mode.
    #[tool(description = "Set the layer-shell keyboard mode of the selected process(es) - io.smearor.Presentation1.")]
    async fn set_keyboard_interactivity(&self, Parameters(args): Parameters<SetKeyboardInteractivityArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![PresentationProperty::KeyboardInteractivity(args.keyboard_interactivity)],
            ControlCommand::set_presentation_property_at,
            ControlCommand::set_presentation_property_label_at,
            "presentation keyboard interactivity",
        )
        .await
    }

    /// `io.smearor.Presentation1::SetOnAllWorkspaces` - the desired
    /// all-workspaces pick.
    #[tool(description = "Set the all-workspaces pick of the selected process(es) - io.smearor.Presentation1.")]
    async fn set_on_all_workspaces(&self, Parameters(args): Parameters<SetOnAllWorkspacesArgs>) -> Result<CallToolResult, ErrorData> {
        self.dispatch_properties(
            Selection {
                id: args.id,
                label: args.label,
                instance: args.instance,
            },
            vec![PresentationProperty::OnAllWorkspaces(args.on_all_workspaces)],
            ControlCommand::set_presentation_property_at,
            ControlCommand::set_presentation_property_label_at,
            "presentation on-all-workspaces",
        )
        .await
    }

    /// A process reports its own `io.smearor.Presentation1` properties -
    /// read-only `IsLayer`/`Namespace` refresh the mirrored live state
    /// only; the writable properties carry into the next incarnation.
    #[tool(description = "Report a process's own io.smearor.Presentation1 properties (actual state, e.g. the live surface kind).")]
    async fn report_presentation(&self, Parameters(args): Parameters<ReportPresentationArgs>) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        for property in &args.properties {
            let CommandReply { command, reply } = ControlCommand::set_presentation_property_at(args.id, args.instance.clone(), property.clone());
            if let Err(error) = self.dispatch(command, reply).await? {
                return Ok(CallToolResult::error(vec![ContentBlock::text(error)]));
            }
        }
        Ok(CallToolResult::success(vec![ContentBlock::text(format!(
            "{} presentation properties reported",
            args.properties.len()
        ))]))
    }
}

/// Maps the shared mutation policy onto a protocol-level error.
fn policy_error(error: PolicyError) -> ErrorData {
    ErrorData::internal_error(error.to_string(), None)
}

/// A `ControlCommand` constructor targeting one process and one
/// contract instance (`None` = canonical surface).
type ById<T> = fn(ProcessId, Option<InstanceId>, T) -> CommandReply<()>;

/// A `ControlCommand` constructor targeting one contract instance of
/// every process under a label, replying the affected `ProcessId`s.
type ByLabel<T> = fn(Label, Option<InstanceId>, T) -> CommandReply<Vec<ProcessId>>;

impl ProcessManagerMcp {
    /// Rejects mutations under `security.remote_mutation = "off"`.
    fn check_policy(&self) -> Result<(), ErrorData> {
        self.auth.check_mutation().map_err(policy_error)
    }

    /// Sends `command` to the engine runtime and resolves its reply.
    /// Infra failures (closed channel, dropped reply) are protocol
    /// errors; domain rejections surface as tool error content.
    async fn dispatch<T, E: Display>(&self, command: ControlCommand, reply: ReplyReceiver<T, E>) -> Result<Result<T, String>, ErrorData> {
        self.handle
            .send_command(command)
            .await
            .map_err(|_| ErrorData::internal_error("engine runtime is not running", None))?;
        let result = reply.await.map_err(|_| ErrorData::internal_error("engine dropped the command reply", None))?;
        Ok(result.map_err(|error| error.to_string()))
    }

    /// The shared setter tail: selects the target - exactly one of
    /// `id`/`label` - then dispatches each `properties` entry through
    /// the matching `ControlCommand` constructor (the multi-property
    /// setters like `set_background` push more than one). Label
    /// dispatch returns the affected `ProcessId`s; they are merged
    /// across entries.
    async fn dispatch_properties<T: Clone>(
        &self,
        selection: Selection,
        properties: Vec<T>,
        by_id: ById<T>,
        by_label: ByLabel<T>,
        verb: &str,
    ) -> Result<CallToolResult, ErrorData> {
        self.check_policy()?;
        match (selection.id, selection.label) {
            (Some(id), None) => {
                for property in properties {
                    let CommandReply { command, reply } = by_id(id, selection.instance.clone(), property);
                    if let Err(error) = self.dispatch(command, reply).await? {
                        return Ok(CallToolResult::error(vec![ContentBlock::text(error)]));
                    }
                }
                Ok(CallToolResult::success(vec![ContentBlock::text(format!("{verb} set"))]))
            }
            (None, Some(label)) => {
                let mut affected = BTreeSet::new();
                for property in properties {
                    let CommandReply { command, reply } = by_label(label.clone(), selection.instance.clone(), property);
                    match self.dispatch(command, reply).await? {
                        Ok(ids) => affected.extend(ids.iter().map(|id| id.raw())),
                        Err(error) => return Ok(CallToolResult::error(vec![ContentBlock::text(error)])),
                    }
                }
                Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                    "{verb} set on process ids {}",
                    affected.iter().map(u64::to_string).collect::<Vec<_>>().join(", ")
                ))]))
            }
            _ => Ok(CallToolResult::error(vec![ContentBlock::text("exactly one of `id` or `label` is required")])),
        }
    }
}

/// Decodes a `set_*_background` color argument - the empty string
/// carries "unset"; anything else must parse as [`Color`].
fn color_arg(color: &str) -> Result<Option<Color<f64>>, ErrorData> {
    if color.is_empty() {
        return Ok(None);
    }
    color
        .parse::<Color<f64>>()
        .map(Some)
        .map_err(|error| ErrorData::invalid_params(error.to_string(), None))
}
