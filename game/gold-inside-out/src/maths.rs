//! Curves and angles that come out the same on every computer.
//!
//! The system's own `sin`,
//! `exp` and so on may differ in the last digit from one machine to the
//! next.
//! The rules of the game must not,
//! so they use these,
//! which are built into the program.
//! `tests/repeat.rs` checks that the rules use nothing else.
use bevy::math::ops;

pub trait Same: Copy {
    fn sine(self) -> f32;
    fn cosine(self) -> f32;
    fn tangent(self) -> f32;
    fn arctan(self) -> f32;
    /// Angle of the point (x,
    /// self).
    fn arctan2(self, x: f32) -> f32;
    fn expo(self) -> f32;
    fn power(self, n: f32) -> f32;
}
impl Same for f32 {
    fn sine(self) -> f32 {
        ops::sin(self)
    }
    fn cosine(self) -> f32 {
        ops::cos(self)
    }
    fn tangent(self) -> f32 {
        ops::tan(self)
    }
    fn arctan(self) -> f32 {
        ops::atan(self)
    }
    fn arctan2(self, x: f32) -> f32 {
        ops::atan2(self, x)
    }
    fn expo(self) -> f32 {
        ops::exp(self)
    }
    fn power(self, n: f32) -> f32 {
        ops::powf(self, n)
    }
}
