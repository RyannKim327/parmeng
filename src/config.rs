//! Global, tunable prototype constants.
//!
//! Anything a designer is likely to tweak lives here rather than being
//! buried in gameplay code.

pub const TILE: f32 = 32.0;
pub const MAP_W: i32 = 64;
pub const MAP_H: i32 = 48;

/// Camera zoom in screen pixels per world pixel.
pub const CAMERA_ZOOM: f32 = 2.0;
/// How quickly the camera catches up to its target (per second).
pub const CAMERA_LERP: f32 = 8.0;

/// Runtime zoom override, used by small displays and `PARMBEL_ZOOM` screenshots.
pub fn camera_zoom() -> f32 {
    use std::sync::OnceLock;
    static ZOOM: OnceLock<f32> = OnceLock::new();
    *ZOOM.get_or_init(|| {
        std::env::var("PARMBEL_ZOOM")
            .ok()
            .and_then(|value| value.parse::<f32>().ok())
            .filter(|zoom| *zoom > 0.1)
            .unwrap_or(CAMERA_ZOOM)
    })
}

pub const PLAYER_SPEED: f32 = 118.0;
pub const PLAYER_RADIUS: f32 = 9.0;

pub const INTERACT_RADIUS: f32 = 62.0;
/// The market insists the truck is parked close to the buyer.
pub const MARKET_VEHICLE_RADIUS: f32 = 190.0;

pub const START_MONEY: u32 = 100;

pub const CAN_START_CAPACITY: u32 = 10;
pub const CAN_WATER_PER_USE: u32 = 1;
pub const CAN_UPGRADE_AMOUNT: u32 = 5;
pub const CAN_UPGRADE_BASE_PRICE: u32 = 150;

/// Unwatered crops keep growing at this fraction of normal speed.
pub const DRY_GROWTH_RATE: f32 = 0.25;
/// Multiples of `water_secs` spent dry before a crop loses value or withers.
pub const DRY_STRESS_MULTIPLIER: f32 = 1.25;
pub const DRY_WITHER_MULTIPLIER: f32 = 3.0;
pub const WILTED_PRICE_DIVISOR: u32 = 2;

/// Real seconds for one in-game day.
pub const DAY_LENGTH_SECS: f32 = 300.0;
pub const START_HOUR: f32 = 8.0;

pub const SAVE_FILE: &str = "parmbel_save.json";
pub const SAVE_VERSION: u32 = 1;

pub const MAX_ANIMALS: usize = 8;
pub const MAX_PLOT_STAGE: usize = 4;
pub const BACKPACK_SLOTS: usize = 16;

/// A pet activates an animal's passive for this random window (1-5 minutes).
pub const ANIMAL_PASSIVE_MIN_SECS: f32 = 60.0;
pub const ANIMAL_PASSIVE_MAX_SECS: f32 = 300.0;
/// Animals get hungry over time; empty in roughly four minutes without feed.
pub const ANIMAL_HUNGER_DRAIN_PER_SEC: f32 = 1.0 / 240.0;
pub const ANIMAL_HUNGER_PER_FEED: f32 = 0.45;
/// At or below this hunger the owner is prompted to feed the animal.
pub const ANIMAL_FEED_THRESHOLD: f32 = 0.65;

/// Autosave cadence in real seconds.
pub const AUTOSAVE_SECS: f32 = 60.0;

/// Pest raids happen in this real-time window.
pub const PEST_MIN_SECS: f32 = 35.0;
pub const PEST_MAX_SECS: f32 = 75.0;
pub const PEST_DAMAGE_FRACTION: f32 = 0.30;
pub const PEST_VISIBLE_SECS: f32 = 3.5;
/// Seconds before an unstopped crow or rat nibbles a crop.
pub const PEST_RAID_SECS: f32 = 4.5;

/// Crop robbers go after whole plants, not just a nibble.
pub const ROBBER_MIN_SECS: f32 = 90.0;
pub const ROBBER_MAX_SECS: f32 = 180.0;
/// Seconds before an unguarded robber finishes stealing a crop.
pub const ROBBER_HEIST_SECS: f32 = 7.0;
