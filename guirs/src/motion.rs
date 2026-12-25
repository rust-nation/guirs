//! Durations and easing curves for [`Ui::animate_with`](crate::Ui::animate_with).

fenced! {
    "How a value moves toward its target: the seconds a change across the whole range takes, and\nthe curve it follows."; "use guirs::{Easing, Motion};\n\nlet page = Motion::new(0.18).cubic_bezier(0.2, 0.0, 0.0, 1.0);\nassert_eq!(page.easing, Easing::CubicBezier(0.2, 0.0, 0.0, 1.0));\nassert_eq!(Motion::new(0.12).easing, Easing::EaseOut);";
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[non_exhaustive]
    pub struct Motion {
        /// Seconds for a change across the whole range, 0 to 1. 0 jumps to the target.
        pub seconds: f32,
        /// Seconds to wait after a target change before moving. 0 starts immediately.
        pub delay: f32,
        /// Curve.
        pub easing: Easing,
    }
}

impl Motion {
    /// Instant transition (`transition-none`).
    pub const NONE: Motion = Motion {
        seconds: 0.0,
        delay: 0.0,
        easing: Easing::Linear,
    };
    /// Tailwind `duration-75` (75 ms).
    pub const DURATION_75: f32 = 0.075;
    /// Tailwind `duration-100` (100 ms).
    pub const DURATION_100: f32 = 0.100;
    /// Tailwind `duration-150` (150 ms).
    pub const DURATION_150: f32 = 0.150;
    /// Tailwind `duration-200` (200 ms).
    pub const DURATION_200: f32 = 0.200;
    /// Tailwind `duration-300` (300 ms).
    pub const DURATION_300: f32 = 0.300;
    /// Tailwind `duration-500` (500 ms).
    pub const DURATION_500: f32 = 0.500;
    /// Tailwind `duration-700` (700 ms).
    pub const DURATION_700: f32 = 0.700;
    /// Tailwind `duration-1000` (1000 ms).
    pub const DURATION_1000: f32 = 1.000;

    fenced! {
        "Takes `seconds` for a change across the whole range, easing out."; "use guirs::Motion;\n\nassert_eq!(Motion::new(0.18).seconds, 0.18);";
        #[must_use]
        pub fn new(seconds: f32) -> Motion {
            Motion {
                seconds,
                delay: 0.0,
                easing: Easing::EaseOut,
            }
        }
    }

    fenced! {
        "Creates a transition lasting `ms` milliseconds (`duration-[<ms>]`), easing out."; "use guirs::Motion;\n\nassert!((Motion::duration_ms(150.0).seconds - 0.15).abs() < 1e-6);";
        #[must_use]
        pub fn duration_ms(ms: f32) -> Motion {
            Motion::new((ms / 1000.0).max(0.0))
        }
    }

    fenced! {
        "Waits `seconds` after a target change before moving."; "use guirs::Motion;\n\nassert_eq!(Motion::new(0.2).delay(0.1).delay, 0.1);";
        #[must_use]
        pub fn delay(mut self, seconds: f32) -> Motion {
            self.delay = seconds.max(0.0);
            self
        }
    }

    fenced! {
        "Waits `ms` milliseconds after a target change before moving (`delay-[<ms>]`)."; "use guirs::Motion;\n\nassert!((Motion::duration_ms(200.0).delay_ms(75.0).delay - 0.075).abs() < 1e-6);";
        #[must_use]
        pub fn delay_ms(self, ms: f32) -> Motion {
            self.delay(ms / 1000.0)
        }
    }

    fenced! {
        "Uses Tailwind's `ease-in` cubic Bézier curve `(0.4, 0.0, 1.0, 1.0)`."; "use guirs::{Easing, Motion};\n\nassert_eq!(Motion::new(0.15).tailwind_ease_in().easing, Easing::TAILWIND_EASE_IN);";
        #[must_use]
        pub fn tailwind_ease_in(self) -> Motion {
            self.easing(Easing::TAILWIND_EASE_IN)
        }
    }

    fenced! {
        "Uses Tailwind's `ease-out` cubic Bézier curve `(0.0, 0.0, 0.2, 1.0)`."; "use guirs::{Easing, Motion};\n\nassert_eq!(Motion::new(0.15).tailwind_ease_out().easing, Easing::TAILWIND_EASE_OUT);";
        #[must_use]
        pub fn tailwind_ease_out(self) -> Motion {
            self.easing(Easing::TAILWIND_EASE_OUT)
        }
    }

    fenced! {
        "Uses Tailwind's `ease-in-out` cubic Bézier curve `(0.4, 0.0, 0.2, 1.0)`."; "use guirs::{Easing, Motion};\n\nassert_eq!(Motion::new(0.15).tailwind_ease_in_out().easing, Easing::TAILWIND_EASE_IN_OUT);";
        #[must_use]
        pub fn tailwind_ease_in_out(self) -> Motion {
            self.easing(Easing::TAILWIND_EASE_IN_OUT)
        }
    }

    fenced! {
        "Moves at a constant speed."; "use guirs::{Easing, Motion};\n\nassert_eq!(Motion::new(1.0).linear().easing, Easing::Linear);";
        #[must_use]
        pub fn linear(self) -> Motion {
            self.easing(Easing::Linear)
        }
    }

    fenced! {
        "Starts slowly and ends fast."; "use guirs::{Easing, Motion};\n\nassert_eq!(Motion::new(0.12).ease_in().easing, Easing::EaseIn);";
        #[must_use]
        pub fn ease_in(self) -> Motion {
            self.easing(Easing::EaseIn)
        }
    }

    fenced! {
        "Starts fast and settles slowly, as the built-in transitions do. The default."; "use guirs::{Easing, Motion};\n\nassert_eq!(Motion::new(0.12).ease_out().easing, Easing::EaseOut);";
        #[must_use]
        pub fn ease_out(self) -> Motion {
            self.easing(Easing::EaseOut)
        }
    }

    fenced! {
        "Starts and ends slowly."; "use guirs::{Easing, Motion};\n\nassert_eq!(Motion::new(0.2).ease_in_out().easing, Easing::EaseInOut);";
        #[must_use]
        pub fn ease_in_out(self) -> Motion {
            self.easing(Easing::EaseInOut)
        }
    }

    fenced! {
        "Follows the cubic Bézier curve from (0, 0) to (1, 1) through the control points\n(`x1`, `y1`) and (`x2`, `y2`). See [`Easing::CubicBezier`]."; "use guirs::{Easing, Motion};\n\nlet motion = Motion::new(0.18).cubic_bezier(0.4, 0.0, 0.2, 1.0);\nassert_eq!(motion.easing, Easing::CubicBezier(0.4, 0.0, 0.2, 1.0));";
        #[must_use]
        pub fn cubic_bezier(self, x1: f32, y1: f32, x2: f32, y2: f32) -> Motion {
            self.easing(Easing::CubicBezier(x1, y1, x2, y2))
        }
    }

    fenced! {
        "Sets the curve."; "use guirs::{Easing, Motion};\n\nlet curve = Easing::CubicBezier(0.2, 0.0, 0.0, 1.0);\nassert_eq!(Motion::new(0.18).easing(curve).easing, curve);";
        #[must_use]
        pub fn easing(mut self, easing: Easing) -> Motion {
            self.easing = easing;
            self
        }
    }
}

fenced! {
    "The curve a transition follows: the share of the way covered at each share of its time.\n\nThe presets are quadratic. [`Easing::EaseOut`] is the curve of the built-in transitions."; "use guirs::Easing;\n\nassert_eq!(Easing::Linear.at(0.25), 0.25);\nassert_eq!(Easing::EaseOut.at(0.5), 0.75);\nassert_eq!(Easing::EaseIn.at(0.5), 0.25);";
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[non_exhaustive]
    pub enum Easing {
        /// Constant speed.
        Linear,
        /// Starts slowly: `t²`.
        EaseIn,
        /// Settles slowly: `1 - (1 - t)²`.
        EaseOut,
        /// Starts and settles slowly: `EaseIn` for the first half, `EaseOut` for the second.
        EaseInOut,
        /// The cubic Bézier curve from (0, 0) to (1, 1) through the control points (`x1`, `y1`) and
        /// (`x2`, `y2`). The x values are kept within 0 to 1; a y outside that range overshoots.
        CubicBezier(f32, f32, f32, f32),
    }
}

impl Easing {
    /// Tailwind's `ease-in` curve: `cubic-bezier(0.4, 0, 1, 1)`.
    pub const TAILWIND_EASE_IN: Easing = Easing::CubicBezier(0.4, 0.0, 1.0, 1.0);
    /// Tailwind's `ease-out` curve: `cubic-bezier(0, 0, 0.2, 1)`.
    pub const TAILWIND_EASE_OUT: Easing = Easing::CubicBezier(0.0, 0.0, 0.2, 1.0);
    /// Tailwind's `ease-in-out` curve: `cubic-bezier(0.4, 0, 0.2, 1)`.
    pub const TAILWIND_EASE_IN_OUT: Easing = Easing::CubicBezier(0.4, 0.0, 0.2, 1.0);

    fenced! {
        "Returns the share of the way covered at `t`, the share of the time (0–1)."; "use guirs::Easing;\n\nlet standard = Easing::CubicBezier(0.4, 0.0, 0.2, 1.0);\nassert_eq!(standard.at(0.0), 0.0);\nassert!(standard.at(0.5) > 0.5);\nassert_eq!(standard.at(1.0), 1.0);";
        pub fn at(self, t: f32) -> f32 {
            let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
            match self {
                Easing::Linear => t,
                Easing::EaseIn => t * t,
                Easing::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
                Easing::EaseInOut if t < 0.5 => 2.0 * t * t,
                Easing::EaseInOut => 1.0 - 2.0 * (1.0 - t) * (1.0 - t),
                Easing::CubicBezier(x1, y1, x2, y2) => {
                    let x1 = if x1.is_nan() { 0.0 } else { x1.clamp(0.0, 1.0) };
                    let x2 = if x2.is_nan() { 0.0 } else { x2.clamp(0.0, 1.0) };
                    bezier(y1, y2, bezier_param(x1, x2, t))
                }
            }
        }
    }
}

/// One coordinate of the curve at parameter `s`, with end points 0 and 1.
fn bezier(c1: f32, c2: f32, s: f32) -> f32 {
    let r = 1.0 - s;
    3.0 * r * r * s * c1 + 3.0 * r * s * s * c2 + s * s * s
}

/// The parameter where the curve's x is `x`. The x coordinate never decreases with x1 and x2
/// within 0 to 1, so bisection always finds it; Newton's method gets there first when the slope
/// allows.
fn bezier_param(x1: f32, x2: f32, x: f32) -> f32 {
    let mut s = x;
    for _ in 0..8 {
        let error = bezier(x1, x2, s) - x;
        if error.abs() < 1e-6 {
            return s;
        }
        let r = 1.0 - s;
        let slope = 3.0 * r * r * x1 + 6.0 * r * s * (x2 - x1) + 3.0 * s * s * (1.0 - x2);
        if slope.abs() < 1e-6 {
            break;
        }
        s -= error / slope;
        if !(0.0..=1.0).contains(&s) {
            break;
        }
    }
    let (mut low, mut high) = (0.0, 1.0);
    s = x;
    for _ in 0..32 {
        let found = bezier(x1, x2, s);
        if (found - x).abs() < 1e-6 {
            break;
        }
        if found < x {
            low = s;
        } else {
            high = s;
        }
        s = (low + high) / 2.0;
    }
    s
}

#[cfg(test)]
mod tests;
