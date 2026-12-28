//! `io.smearor.Presentation1` setters - `process(id)`/`processes(label)`
//! mutations plus the `report_presentation` batch path. The read-only
//! `IsLayer`/`Namespace` properties have no setter - they arrive
//! through reports only.

mod report;

pub use report::PresentationReportInput;

contract_setters! {
    /// `Mode` - the desired surface mode (`windowed`/`fullscreen`/
    /// `layer`).
    mod set_mode {
        #[arguments(mode: $mode)]
        mode: crate::contract_args::DisplayModeArgument,
    }

    /// `Layer` - the desired layer-shell level (`background`/`bottom`/
    /// `top`/`overlay`); only effective on layer surfaces.
    mod set_layer {
        #[arguments(layer: $layer)]
        layer: crate::contract_args::SmearorLayerArgument,
    }

    /// `ExclusiveZone` - pixels reserved along the surface edges;
    /// `-2` asks for the automatic zone.
    mod set_exclusive_zone {
        #[arguments(exclusiveZone: $exclusive_zone)]
        exclusive_zone: i32,
    }

    /// `Anchors` - the edges the layer surface docks to
    /// (`["top","left"]` wire-name list).
    mod set_anchors {
        #[arguments(anchors: $anchors)]
        anchors: crate::contract_args::AnchorsArgument,
    }

    /// `Margins` - per-edge pixel offsets (`{"top": 12}` map over the
    /// anchor edges).
    mod set_margins {
        #[arguments(margins: $margins)]
        margins: crate::contract_args::MarginsArgument,
    }

    /// `KeyboardInteractivity` - the layer-shell keyboard mode
    /// (`none`/`exclusive`/`on-demand`).
    mod set_keyboard_interactivity {
        #[arguments(keyboardInteractivity: $keyboard_interactivity)]
        keyboard_interactivity: crate::contract_args::KeyboardInteractivityArgument,
    }

    /// `OnAllWorkspaces` - the desired all-workspaces pick.
    mod set_on_all_workspaces {
        #[arguments(onAllWorkspaces: $on_all_workspaces)]
        on_all_workspaces: bool,
    }
}
