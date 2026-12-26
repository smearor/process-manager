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
}
