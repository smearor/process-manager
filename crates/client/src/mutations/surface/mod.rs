//! `io.smearor.Surface1` setters - `process(id)`/`processes(label)`
//! mutations plus the `report_surface` batch path. The animation
//! setters carry the `surface_` prefix of the flat schema field set
//! (`animations`/`animationSpeedMs` also exist on Rotation1).

mod report;

pub use report::SurfaceReportInput;

contract_setters! {
    /// `BackgroundColor` + `BackgroundOpacity` - the surface backdrop
    /// (the contract's `SetBackground` pair).
    mod set_background {
        #[arguments(color: $color, opacity: $opacity)]
        color: String,
        opacity: f64,
    }

    /// `ChildBackgroundColor` + `ChildBackgroundOpacity` - the child
    /// backdrop (the contract's `SetChildBackground` pair).
    mod set_child_background {
        #[arguments(color: $color, opacity: $opacity)]
        color: String,
        opacity: f64,
    }

    /// `ClickThrough` - pass input through the surface to windows
    /// below.
    mod set_click_through {
        #[arguments(enabled: $enabled)]
        enabled: bool,
    }

    /// `Hidden` - unmap the surface while the process keeps running.
    mod set_hidden {
        #[arguments(enabled: $enabled)]
        enabled: bool,
    }

    /// `Animations` (Surface1) - animate opacity transitions.
    mod set_surface_animations {
        #[arguments(enabled: $enabled)]
        enabled: bool,
    }

    /// `AnimationSpeedMs` (Surface1) - transition duration in
    /// milliseconds (GraphQL `Int` - callers pass `i32`).
    mod set_surface_animation_speed_ms {
        #[arguments(speedMs: $speed_ms)]
        speed_ms: i32,
    }

    /// `AnimationEasing` (Surface1) - the transition timing curve.
    mod set_surface_animation_easing {
        #[arguments(easing: $easing)]
        easing: crate::contract_args::AnimationEasingArgument,
    }
}
