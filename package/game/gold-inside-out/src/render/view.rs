//! The fixed camera above the valley:
//! between a bird's-eye view and looking ahead.
use crate::tuning as t;
use bevy::prelude::*;

/// Where the camera is and where it looks.
/// It never moves sideways.
#[derive(Resource, Clone, Copy, Debug)]
pub struct View {
    pub pos: Vec3,
    pub fwd: Vec3,
    pub up: Vec3,
    pub right: Vec3,
    /// Tangent of half the horizontal view angle.
    pub k: f32,
    /// Picture height divided by width.
    pub aspect: f32,
}

impl Default for View {
    fn default() -> Self {
        Self::at(0.0, 9.0 / 16.0)
    }
}

impl View {
    pub fn at(y: f32, aspect: f32) -> Self {
        let p = t::CAM_PITCH.to_radians();
        View {
            pos: Vec3::new(0.0, y, t::CAM_HEIGHT),
            fwd: Vec3::new(0.0, p.cos(), -p.sin()),
            up: Vec3::new(0.0, p.sin(), p.cos()),
            right: Vec3::X,
            k: (t::CAM_FOV.to_radians() * 0.5).tan(),
            aspect,
        }
    }
    /// Screen position, -1..1 on both axes,
    /// and distance along the view direction.
    pub fn project(&self, p: Vec3) -> (Vec2, f32) {
        let q = p - self.pos;
        let z = q.dot(self.fwd).max(0.01);
        (Vec2::new(q.dot(self.right) / (z * self.k), q.dot(self.up) / (z * self.k * self.aspect)), z)
    }
}
