use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};

use crate::config::*;
use crate::data::VehicleKind;
use crate::economy::Inventory;
use crate::input::Dir;
use crate::world::World;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vehicle {
    pub kind: VehicleKind,
    pub owned: bool,
    pub pos: [f32; 2],
    pub facing: Dir,
    pub anim_time: f32,
    pub cargo: Inventory,
}

impl Vehicle {
    pub fn new(kind: VehicleKind, tile_x: f32, tile_y: f32, owned: bool) -> Self {
        Self {
            kind,
            owned,
            pos: [(tile_x + 0.5) * TILE, (tile_y + 0.5) * TILE],
            facing: Dir::South,
            anim_time: 0.0,
            cargo: Inventory::new(),
        }
    }

    pub fn vec(&self) -> Vec2 {
        Vec2::from(self.pos)
    }

    pub fn set_vec(&mut self, v: Vec2) {
        self.pos = [v.x, v.y];
    }

    pub fn capacity(&self) -> u32 {
        self.kind.def().capacity
    }

    pub fn speed(&self) -> f32 {
        self.kind.def().speed
    }

    pub fn name(&self) -> &'static str {
        self.kind.def().name
    }

    pub fn radius(&self) -> f32 {
        match self.kind {
            VehicleKind::Pickup => 16.0,
            VehicleKind::DeliveryTruck => 21.0,
        }
    }

    pub fn cargo_used(&self) -> u32 {
        self.cargo.total()
    }

    pub fn cargo_remaining(&self) -> u32 {
        self.capacity().saturating_sub(self.cargo_used())
    }

    pub fn add_cargo(&mut self, item: crate::data::ItemId, qty: u32) -> u32 {
        self.cargo.add_limited(item, qty, self.cargo_remaining())
    }

    pub fn remove_cargo(&mut self, item: crate::data::ItemId, qty: u32) -> bool {
        self.cargo.remove(item, qty)
    }

    pub fn drive(&mut self, world: &World, movement: Vec2, dt: f32) -> bool {
        let len = movement.length();
        if len < 0.001 {
            self.anim_time = 0.0;
            return false;
        }
        let dir = movement / len;
        self.facing = if dir.x.abs() > dir.y.abs() {
            if dir.x > 0.0 { Dir::East } else { Dir::West }
        } else if dir.y > 0.0 {
            Dir::South
        } else {
            Dir::North
        };
        let mut pos = self.vec();
        world.move_box(&mut pos, dir * self.speed() * dt, self.radius());
        self.set_vec(pos);
        self.anim_time += dt;
        true
    }

    pub fn upgrade(&mut self, kind: VehicleKind) {
        self.kind = kind;
    }
}
