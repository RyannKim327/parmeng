use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};

use crate::config::*;
use crate::data::TileRect;
use crate::data::crops::{PLOT_COLS, PLOT_ROWS};
use crate::data::layout::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TileKind {
    Grass,
    Dirt,
    Road,
    Soil,
    Fence,
    Gate,
    Building,
}

impl TileKind {
    pub fn is_solid(self, gate_open: bool) -> bool {
        match self {
            TileKind::Fence | TileKind::Building => true,
            TileKind::Gate => !gate_open,
            _ => false,
        }
    }

    pub fn is_fence_like(self) -> bool {
        matches!(self, TileKind::Fence | TileKind::Gate)
    }
}

/// The static-ish tile world. Only the gate state changes at runtime.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct World {
    pub tiles: Vec<TileKind>,
    pub gate_open: bool,
}

impl World {
    pub fn new() -> Self {
        let mut world = Self {
            tiles: vec![TileKind::Grass; (MAP_W * MAP_H) as usize],
            gate_open: false,
        };
        world.build_layout();
        world
    }

    fn build_layout(&mut self) {
        // Outside walkable plaza around the well and shop.
        for y in 36..=42 {
            for x in 13..=33 {
                self.set(x, y, TileKind::Dirt);
            }
        }
        // Road: vertical spur from the gate, then the main east-west road.
        for y in 36..=46 {
            for x in 20..=22 {
                self.set(x, y, TileKind::Road);
            }
        }
        for y in 43..=45 {
            for x in 4..=59 {
                self.set(x, y, TileKind::Road);
            }
        }
        // Marketplace plaza.
        for y in 41..=42 {
            for x in 44..=58 {
                self.set(x, y, TileKind::Dirt);
            }
        }
        // A tidy path from the gate up through the farm.
        for y in 22..=FARM_MAX_Y {
            for x in 20..=22 {
                self.set(x, y, TileKind::Dirt);
            }
        }

        // Crop beds.
        for row in 0..PLOT_ROWS {
            for col in 0..PLOT_COLS {
                let x0 = PLOT_ORIGIN.0 + col as i32 * PLOT_STRIDE;
                let y0 = PLOT_ORIGIN.1 + row as i32 * PLOT_STRIDE;
                for dy in 0..PLOT_SIZE {
                    for dx in 0..PLOT_SIZE {
                        self.set(x0 + dx, y0 + dy, TileKind::Soil);
                    }
                }
            }
        }

        // Farm fence ring, with the gate replacing one tile.
        for x in FENCE_MIN_X..=FENCE_MAX_X {
            self.set(x, FENCE_MIN_Y, TileKind::Fence);
            self.set(x, FENCE_MAX_Y, TileKind::Fence);
        }
        for y in FENCE_MIN_Y..=FENCE_MAX_Y {
            self.set(FENCE_MIN_X, y, TileKind::Fence);
            self.set(FENCE_MAX_X, y, TileKind::Fence);
        }
        for x in GATE_MIN_X..=GATE_MAX_X {
            self.set(x, GATE_Y, TileKind::Gate);
        }

        // Animal pen fence ring, with one gap for the player.
        for x in 28..=34 {
            self.set(x, 11, TileKind::Fence);
            self.set(x, 21, TileKind::Fence);
        }
        for y in 11..=21 {
            self.set(28, y, TileKind::Fence);
            self.set(34, y, TileKind::Fence);
        }
        self.set(PEN_GAP.0, PEN_GAP.1, TileKind::Grass);

        // Building footprints are solid.
        for building in BUILDINGS {
            self.fill_rect(building.rect, TileKind::Building);
        }
    }

    fn fill_rect(&mut self, rect: TileRect, kind: TileKind) {
        for y in rect.y..rect.y + rect.h {
            for x in rect.x..rect.x + rect.w {
                self.set(x, y, kind);
            }
        }
    }

    fn set(&mut self, x: i32, y: i32, kind: TileKind) {
        if self.in_bounds(x, y) {
            let index = self.index(x, y);
            self.tiles[index] = kind;
        }
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < MAP_W && y < MAP_H
    }

    fn index(&self, x: i32, y: i32) -> usize {
        (y * MAP_W + x) as usize
    }

    pub fn tile(&self, x: i32, y: i32) -> TileKind {
        if self.in_bounds(x, y) {
            self.tiles[self.index(x, y)]
        } else {
            TileKind::Fence
        }
    }

    pub fn is_solid_tile(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_solid(self.gate_open)
    }

    /// True when the axis-aligned box around `pos` overlaps a solid tile.
    pub fn aabb_solid(&self, pos: Vec2, radius: f32) -> bool {
        let min_x = ((pos.x - radius) / TILE).floor() as i32;
        let max_x = ((pos.x + radius) / TILE).floor() as i32;
        let min_y = ((pos.y - radius) / TILE).floor() as i32;
        let max_y = ((pos.y + radius) / TILE).floor() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if self.is_solid_tile(x, y) {
                    return true;
                }
            }
        }
        false
    }

    /// Axis-separated movement so the player slides along walls.
    pub fn move_box(&self, pos: &mut Vec2, delta: Vec2, radius: f32) {
        let mut next = *pos;
        next.x += delta.x;
        if !self.aabb_solid(next, radius) {
            pos.x = next.x;
        }
        let mut next = *pos;
        next.y += delta.y;
        if !self.aabb_solid(next, radius) {
            pos.y = next.y;
        }
    }

    pub fn toggle_gate(&mut self) -> bool {
        self.gate_open = !self.gate_open;
        self.gate_open
    }

    /// Stable pseudo-random value used for cosmetic tile variation.
    pub fn tile_variation(&self, x: i32, y: i32) -> u32 {
        let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
        h ^= h >> 13;
        h = h.wrapping_mul(0xC2B2_AE35);
        h ^ (h >> 16)
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

/// In-game clock. Crop growth is real-time; this clock is purely cosmetic and
/// drives the day/night tint and animal mood.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameClock {
    pub day: u32,
    /// Seconds into the current day, `0..DAY_LENGTH_SECS`.
    pub time: f32,
}

impl GameClock {
    pub fn new() -> Self {
        Self {
            day: 1,
            time: DAY_LENGTH_SECS * START_HOUR / 24.0,
        }
    }

    pub fn advance(&mut self, dt: f32) {
        self.time += dt;
        while self.time >= DAY_LENGTH_SECS {
            self.time -= DAY_LENGTH_SECS;
            self.day += 1;
        }
    }

    pub fn hour(&self) -> f32 {
        self.time / DAY_LENGTH_SECS * 24.0
    }

    pub fn label(&self) -> String {
        let hour = self.hour();
        let whole = hour.floor() as u32 % 24;
        let minutes = ((hour - hour.floor()) * 60.0) as u32;
        format!("Day {}  {:02}:{:02}", self.day, whole, minutes)
    }

    /// 0.0 during the day, up to ~0.48 at deep night.
    pub fn night_alpha(&self) -> f32 {
        let h = self.hour();
        if (6.0..18.0).contains(&h) {
            0.0
        } else if (18.0..22.0).contains(&h) {
            (h - 18.0) / 4.0 * 0.48
        } else if (2.0..6.0).contains(&h) {
            (6.0 - h) / 4.0 * 0.48
        } else {
            0.48
        }
    }
}

impl Default for GameClock {
    fn default() -> Self {
        Self::new()
    }
}

pub fn tile_center(x: f32, y: f32) -> Vec2 {
    Vec2::new((x + 0.5) * TILE, (y + 0.5) * TILE)
}

pub fn plot_center(col: usize, row: usize) -> Vec2 {
    let x = PLOT_ORIGIN.0 + col as i32 * PLOT_STRIDE;
    let y = PLOT_ORIGIN.1 + row as i32 * PLOT_STRIDE;
    Vec2::new(
        (x as f32 + PLOT_SIZE as f32 * 0.5) * TILE,
        (y as f32 + PLOT_SIZE as f32 * 0.5) * TILE,
    )
}
