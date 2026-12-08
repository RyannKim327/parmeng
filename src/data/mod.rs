//! Static, data-driven definitions. Adding a crop, animal, item or vehicle
//! should normally only require touching this module.

pub mod animals;
pub mod crops;
pub mod items;
pub mod layout;
pub mod vehicles;

pub use animals::{AnimalDef, AnimalId, Passive};
pub use crops::{CROPS, CropDef, CropId};
pub use items::ItemId;
pub use layout::{BUILDINGS, BuildingKind};
pub use vehicles::VehicleKind;

/// Axis-aligned rectangle in tile coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl TileRect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, tx: i32, ty: i32) -> bool {
        tx >= self.x && tx < self.x + self.w && ty >= self.y && ty < self.y + self.h
    }

    pub fn center_tiles(&self) -> (f32, f32) {
        (
            self.x as f32 + self.w as f32 * 0.5,
            self.y as f32 + self.h as f32 * 0.5,
        )
    }
}
