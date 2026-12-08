use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};

use crate::config::{DRY_GROWTH_RATE, DRY_STRESS_MULTIPLIER, DRY_WITHER_MULTIPLIER};
use crate::data::CropId;
use crate::data::items::ItemId;
use crate::rng::Rng;
use crate::world::plot_center;

/// One independent 2x2-tile crop bed.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plot {
    pub col: usize,
    pub row: usize,
    pub crop: Option<CropId>,
    /// Seconds of watered-equivalent growth accumulated.
    pub growth: f32,
    pub tilled: bool,
    /// Seconds of moisture left. Growth slows down at zero.
    pub water_remaining: f32,
    /// Consecutive seconds spent dry while growing.
    #[serde(default)]
    pub dry_secs: f32,
    /// True once prolonged drought has degraded this crop's harvest value.
    #[serde(default)]
    pub stressed: bool,
    /// True if neglected so long that the plant withered and died.
    #[serde(default)]
    pub withered: bool,
}

impl Plot {
    pub fn new(col: usize, row: usize) -> Self {
        Self {
            col,
            row,
            crop: None,
            growth: 0.0,
            tilled: false,
            water_remaining: 0.0,
            dry_secs: 0.0,
            stressed: false,
            withered: false,
        }
    }

    pub fn center(&self) -> Vec2 {
        plot_center(self.col, self.row)
    }

    pub fn progress(&self) -> f32 {
        match self.crop {
            Some(crop) => (self.growth / crop.def().grow_secs).clamp(0.0, 1.0),
            None => 0.0,
        }
    }

    pub fn is_mature(&self) -> bool {
        if self.withered {
            return false;
        }
        match self.crop {
            Some(crop) => crop.def().is_mature(self.growth),
            None => false,
        }
    }

    pub fn is_watered(&self) -> bool {
        self.water_remaining > 0.0
    }

    pub fn stress_threshold(&self) -> f32 {
        self.crop
            .map(|c| c.def().water_secs * DRY_STRESS_MULTIPLIER)
            .unwrap_or(0.0)
    }

    pub fn wither_threshold(&self) -> f32 {
        self.crop
            .map(|c| c.def().water_secs * DRY_WITHER_MULTIPLIER)
            .unwrap_or(0.0)
    }

    pub fn stage(&self) -> Option<usize> {
        self.crop.map(|crop| crop.def().stage(self.progress()))
    }

    pub fn stage_name(&self) -> &'static str {
        if self.crop.is_none() {
            return "Empty";
        }
        if self.withered {
            return "Withered";
        }
        if self.is_mature() {
            return if self.stressed {
                "Mature (Wilted)"
            } else {
                "Mature"
            };
        }
        match self.stage().unwrap_or(0) {
            0 => "Seed",
            1 => "Sprout",
            2 => "Young Plant",
            3 => "Developing",
            _ => "Mature",
        }
    }

    pub fn remaining_secs(&self) -> f32 {
        match self.crop {
            Some(crop) if !self.withered => (crop.def().grow_secs - self.growth).max(0.0),
            _ => 0.0,
        }
    }

    /// Advance growth. Watered crops grow at full speed; dry crops grow at
    /// `DRY_GROWTH_RATE`, and prolonged drought stresses value or withers them.
    pub fn update(&mut self, dt: f32, growth_mult: f32) {
        let Some(crop) = self.crop else {
            return;
        };
        if self.withered || self.is_mature() {
            self.water_remaining = (self.water_remaining - dt).max(0.0);
            return;
        }

        let watered = self.water_remaining.min(dt);
        let dry = (dt - watered).max(0.0);
        self.water_remaining = (self.water_remaining - dt).max(0.0);
        let mult = growth_mult.max(0.0);

        if watered > 0.0 {
            self.growth = (self.growth + watered * mult).min(crop.def().grow_secs);
        }
        if dry > 0.0 && !self.is_mature() {
            self.growth =
                (self.growth + dry * DRY_GROWTH_RATE * mult).min(crop.def().grow_secs);
            if !self.is_mature() {
                self.dry_secs += dry;
                if self.dry_secs >= self.wither_threshold() {
                    self.withered = true;
                    self.stressed = true;
                } else if self.dry_secs >= self.stress_threshold() {
                    self.stressed = true;
                }
            }
        }
    }

    pub fn till(&mut self) -> bool {
        if self.crop.is_none() && !self.tilled {
            self.tilled = true;
            true
        } else {
            false
        }
    }

    pub fn plant(&mut self, crop: CropId) -> bool {
        if self.tilled && self.crop.is_none() {
            self.crop = Some(crop);
            self.growth = 0.0;
            self.water_remaining = 0.0;
            self.dry_secs = 0.0;
            self.stressed = false;
            self.withered = false;
            true
        } else {
            false
        }
    }

    /// Applies one watering. Resets dry streak so the crop won't wither.
    pub fn water(&mut self) -> bool {
        match self.crop {
            Some(crop) if !self.withered && !self.is_mature() => {
                self.water_remaining = crop.def().water_secs;
                self.dry_secs = 0.0;
                true
            }
            _ => false,
        }
    }

    /// Removes a dead withered plant, leaving the bed tilled for replanting.
    pub fn clear_withered(&mut self) -> Option<CropId> {
        if !self.withered {
            return None;
        }
        let crop = self.crop.take();
        self.growth = 0.0;
        self.water_remaining = 0.0;
        self.dry_secs = 0.0;
        self.stressed = false;
        self.withered = false;
        self.tilled = true;
        crop
    }

    /// Harvest a mature crop. Stressed crops yield lower-value `Wilted`
    /// produce and cannot mutate into Golden crops.
    pub fn harvest(
        &mut self,
        yield_mult: f32,
        mutation_chance: f32,
        rng: &mut Rng,
    ) -> Option<(ItemId, u32)> {
        if !self.is_mature() || self.withered {
            return None;
        }
        let crop = self.crop?;
        let def = crop.def();
        let base = rng.range_u32(def.yield_min, def.yield_max);
        let qty = (base as f32 * (1.0 + yield_mult.max(0.0)))
            .round()
            .max(1.0) as u32;
        let item = if self.stressed {
            ItemId::wilted_for(crop)
        } else if mutation_chance > 0.0 && rng.chance(mutation_chance.clamp(0.0, 1.0)) {
            ItemId::golden_for(crop)
        } else {
            ItemId::produce_for(crop)
        };
        self.crop = None;
        self.growth = 0.0;
        self.water_remaining = 0.0;
        self.dry_secs = 0.0;
        self.stressed = false;
        self.withered = false;
        // Harvesting leaves the bed tilled and ready to replant.
        self.tilled = true;
        Some((item, qty))
    }

    /// Pests nibble at a growing crop, setting it back.
    pub fn pest_damage(&mut self, fraction: f32) {
        if self.crop.is_some() && !self.is_mature() {
            self.growth *= (1.0 - fraction).clamp(0.0, 1.0);
        }
    }

    pub fn visual_stage(&self) -> usize {
        self.stage().unwrap_or(0)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WateringCan {
    pub water: u32,
    pub capacity: u32,
    pub upgrades: u32,
}

impl WateringCan {
    pub fn new(capacity: u32) -> Self {
        Self {
            water: capacity,
            capacity,
            upgrades: 0,
        }
    }

    pub fn fill(&mut self) {
        self.water = self.capacity;
    }

    pub fn is_empty(&self) -> bool {
        self.water == 0
    }

    pub fn consume(&mut self, amount: u32) -> bool {
        if self.water >= amount {
            self.water -= amount;
            true
        } else {
            false
        }
    }

    pub fn upgrade(&mut self, amount: u32, new_level: u32) {
        self.capacity += amount;
        self.upgrades = new_level;
        self.water = self.capacity;
    }
}

pub fn create_plots() -> Vec<Plot> {
    use crate::data::crops::{PLOT_COLS, PLOT_ROWS};
    let mut plots = Vec::with_capacity(PLOT_COLS * PLOT_ROWS);
    for row in 0..PLOT_ROWS {
        for col in 0..PLOT_COLS {
            plots.push(Plot::new(col, row));
        }
    }
    plots
}
