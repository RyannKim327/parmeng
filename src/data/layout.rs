use super::TileRect;

/// A building drawn by the renderer. Its footprint is solid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingKind {
    Barn,
    Shop,
    Market,
    Well,
}

#[derive(Clone, Copy, Debug)]
pub struct BuildingDef {
    pub kind: BuildingKind,
    pub rect: TileRect,
}

/// Farm interior bounds (inclusive tile coordinates).
pub const FARM_MIN_X: i32 = 8;
pub const FARM_MAX_X: i32 = 34;
pub const FARM_MIN_Y: i32 = 8;
pub const FARM_MAX_Y: i32 = 34;

/// Fence ring around the farm.
pub const FENCE_MIN_X: i32 = FARM_MIN_X - 1;
pub const FENCE_MAX_X: i32 = FARM_MAX_X + 1;
pub const FENCE_MIN_Y: i32 = FARM_MIN_Y - 1;
pub const FENCE_MAX_Y: i32 = FARM_MAX_Y + 1;

/// The farm gate is three tiles wide so a vehicle can drive through.
pub const GATE_MIN_X: i32 = 20;
pub const GATE_MAX_X: i32 = 22;
pub const GATE_Y: i32 = FENCE_MAX_Y;
/// Centre of the gate, in tile coordinates.
pub const GATE_POINT: (f32, f32) = (21.0, 35.0);

/// Top-left tile of the crop plot grid; each plot is 2x2 tiles with a 1 tile gap.
pub const PLOT_ORIGIN: (i32, i32) = (11, 12);
pub const PLOT_STRIDE: i32 = 3;
pub const PLOT_SIZE: i32 = 2;

/// Animal pen interior (inclusive), with a fenced ring around it.
pub const PEN_MIN_X: i32 = 29;
pub const PEN_MAX_X: i32 = 33;
pub const PEN_MIN_Y: i32 = 12;
pub const PEN_MAX_Y: i32 = 20;
/// Gap in the pen fence so the player can walk in.
pub const PEN_GAP: (i32, i32) = (28, 16);

pub const BUILDINGS: [BuildingDef; 4] = [
    BuildingDef {
        kind: BuildingKind::Barn,
        rect: TileRect::new(10, 27, 5, 5),
    },
    BuildingDef {
        kind: BuildingKind::Shop,
        rect: TileRect::new(25, 37, 7, 5),
    },
    BuildingDef {
        kind: BuildingKind::Well,
        rect: TileRect::new(16, 37, 2, 2),
    },
    BuildingDef {
        kind: BuildingKind::Market,
        rect: TileRect::new(47, 34, 10, 7),
    },
];

/// Interaction points, in tile coordinates. `tile_center` adds the half tile.
pub const STORAGE_POINT: (f32, f32) = (12.0, 32.0);
pub const SHOP_POINT: (f32, f32) = (28.0, 42.0);
pub const WELL_POINT: (f32, f32) = (17.0, 39.0);
pub const MARKET_POINT: (f32, f32) = (51.0, 42.0);

/// Player start (inside the farm, near the gate).
pub const PLAYER_START: (f32, f32) = (21.0, 32.0);
/// Starter pickup, parked on the road outside the gate.
pub const VEHICLE_START: (f32, f32) = (24.0, 44.0);

pub const PEN_CENTER: (f32, f32) = (31.0, 16.0);
