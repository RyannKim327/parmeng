use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};

use crate::input::Dir;

/// Player state. Positions are stored as arrays so the whole struct is
/// trivially serialisable without pulling serde support into the maths types.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Player {
    pub pos: [f32; 2],
    pub dir: Dir,
    /// Animation clock, advanced while walking.
    pub anim_time: f32,
    /// Bumped each time the player enters a vehicle, so we can place them safely.
    pub in_vehicle: bool,
}

impl Player {
    pub fn new(tile_x: f32, tile_y: f32) -> Self {
        Self {
            pos: [
                (tile_x + 0.5) * crate::config::TILE,
                (tile_y + 0.5) * crate::config::TILE,
            ],
            dir: Dir::South,
            anim_time: 0.0,
            in_vehicle: false,
        }
    }

    pub fn vec(&self) -> Vec2 {
        Vec2::from(self.pos)
    }

    pub fn set_vec(&mut self, v: Vec2) {
        self.pos = [v.x, v.y];
    }

    pub fn update_facing(&mut self, movement: Vec2) {
        if movement.length_squared() < 0.0001 {
            return;
        }
        if movement.x.abs() > movement.y.abs() {
            self.dir = if movement.x > 0.0 {
                Dir::East
            } else {
                Dir::West
            };
        } else {
            self.dir = if movement.y > 0.0 {
                Dir::South
            } else {
                Dir::North
            };
        }
    }

    pub fn animate(&mut self, dt: f32, moving: bool) {
        if moving {
            self.anim_time += dt;
        } else {
            self.anim_time = 0.0;
        }
    }

    /// 0 = idle, 1 and 2 = alternating walk frames.
    pub fn frame(&self) -> usize {
        if self.anim_time <= 0.0 {
            0
        } else {
            let step = (self.anim_time * 7.0) as usize % 2;
            step + 1
        }
    }
}
