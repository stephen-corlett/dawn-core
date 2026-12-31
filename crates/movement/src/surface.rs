use bevy::prelude::*;
use std::sync::Arc;

/// What movement needs to know about the ground it walks on. The game supplies this,
/// so movement knows nothing about how the world is built. The client and server must
/// use the same surface, or prediction will constantly disagree with the server.
pub trait WalkSurface: Send + Sync + 'static {
    /// How high the ground is at a point on the XZ plane.
    fn ground_height(&self, at: Vec2) -> f32;

    /// Moves a circle on the XZ plane out of anything solid, and returns its new center. Low
    /// solids count too, as they would for something that can't step up.
    fn push_out(&self, at: Vec2, radius: f32) -> Vec2;

    /// [`WalkSurface::push_out`] for a body that gets over any low solid whose top is no higher
    /// than `reach`.
    fn push_out_over(&self, at: Vec2, radius: f32, _reach: f32) -> Vec2 {
        self.push_out(at, radius)
    }

    /// How high a body stands at a point: the ground, or a low solid under it whose top is within
    /// `step` of its `feet`. Its support falls by `step` across the body's radius past the edge,
    /// so that feet ramp up to a top, and nothing has to push sideways a body that lands there.
    fn footing(&self, at: Vec2, _radius: f32, _feet: f32, _step: f32) -> f32 {
        self.ground_height(at)
    }
}

/// The surface players walk on, shared by everything that needs it.
#[derive(Resource, Clone)]
pub struct Surface(pub Arc<dyn WalkSurface>);

/// Level ground at height zero with nothing on it.
pub struct FlatSurface;

impl WalkSurface for FlatSurface {
    fn ground_height(&self, _at: Vec2) -> f32 {
        0.0
    }

    fn push_out(&self, at: Vec2, _radius: f32) -> Vec2 {
        at
    }
}
