//! `io.smearor.Rotation1` setters - `process(id)`/`processes(label)`
//! mutations plus the `report_rotation` batch path.

mod report;

pub use report::RotationReportInput;

contract_setters! {
    /// `Rotation` - the view orientation; a snapped turn or a free
    /// angle. Emits `ProcessRotationChanged` and carries into the next
    /// incarnation via `IO_SMEAROR_ROTATION_ROTATION`.
    mod set_rotation {
        #[arguments(rotation: $rotation)]
        rotation: crate::contract_args::RotationArgument,
    }

    /// `Fill` - grow the child to fill the rotated allocation.
    mod set_fill {
        #[arguments(fill: $fill)]
        fill: bool,
    }

    /// `FillStrategy` - how the child scales into the allocation.
    mod set_fill_strategy {
        #[arguments(strategy: $strategy)]
        strategy: crate::contract_args::FillStrategyArgument,
    }

    /// `NaturalChildSize` - measure the child at its natural size.
    mod set_natural_child_size {
        #[arguments(enabled: $enabled)]
        enabled: bool,
    }

    /// `MeasureRotatedBounds` - report rotated bounds to the layout.
    mod set_measure_rotated_bounds {
        #[arguments(enabled: $enabled)]
        enabled: bool,
    }

    /// `GestureRotation` - enable touch rotation gestures.
    mod set_gesture_rotation {
        #[arguments(enabled: $enabled)]
        enabled: bool,
    }

    /// `Animations` - animate rotation transitions.
    mod set_animations {
        #[arguments(enabled: $enabled)]
        enabled: bool,
    }

    /// `AnimationSpeedMs` - transition duration in milliseconds
    /// (GraphQL `Int` - callers pass `i32`).
    mod set_animation_speed_ms {
        #[arguments(speedMs: $speed_ms)]
        speed_ms: i32,
    }

    /// `AnimationOvershoot` - overshoot factor of the rotation spring.
    mod set_animation_overshoot {
        #[arguments(overshoot: $overshoot)]
        overshoot: f64,
    }

    /// `AnimationZoom` - zoom-out scale during animated rotations.
    mod set_animation_zoom {
        #[arguments(zoom: $zoom)]
        zoom: f64,
    }

    /// `AnimationKind` - which transition animation runs.
    mod set_animation_kind {
        #[arguments(kind: $kind)]
        kind: crate::contract_args::AnimationKindArgument,
    }

    /// `InputRegion` - rotate the input region along with the view.
    mod set_input_region {
        #[arguments(enabled: $enabled)]
        enabled: bool,
    }
}
