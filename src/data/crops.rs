use serde::{Deserialize, Serialize};

/// Number of crop plots on the farm.
pub const PLOT_COLS: usize = 5;
pub const PLOT_ROWS: usize = 4;

/// Normalised growth values at which the visual stage changes.
/// Stage 4 is the mature, harvestable artwork.
pub const STAGE_THRESHOLDS: [f32; 5] = [0.0, 0.18, 0.40, 0.65, 0.88];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CropId {
    Wheat,
    Carrot,
    Potato,
    Tomato,
    Corn,
    Pumpkin,
}

impl CropId {
    pub const ALL: [CropId; 6] = [
        CropId::Wheat,
        CropId::Carrot,
        CropId::Potato,
        CropId::Tomato,
        CropId::Corn,
        CropId::Pumpkin,
    ];

    pub const fn index(self) -> usize {
        match self {
            CropId::Wheat => 0,
            CropId::Carrot => 1,
            CropId::Potato => 2,
            CropId::Tomato => 3,
            CropId::Corn => 4,
            CropId::Pumpkin => 5,
        }
    }

    pub const fn def(self) -> &'static CropDef {
        &CROPS[self.index()]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CropDef {
    pub id: CropId,
    pub name: &'static str,
    pub seed_price: u32,
    /// Price for one harvested unit.
    pub sell_price: u32,
    /// Real seconds of *watered* growth required to mature.
    pub grow_secs: f32,
    /// Real seconds one watering lasts before the soil dries out.
    pub water_secs: f32,
    /// Minimum units produced by one harvest.
    pub yield_min: u32,
    /// Maximum units produced by one harvest.
    pub yield_max: u32,
    /// Multiplier applied to the sell price of a goat-mutated crop.
    pub mutant_multiplier: u32,
    /// Sprite colour of the mature produce.
    pub fruit: (u8, u8, u8),
    pub leaf: (u8, u8, u8),
}

impl CropDef {
    /// Visual stage 0..=4 for a normalised growth value.
    pub fn stage(&self, progress: f32) -> usize {
        let mut stage = 0;
        for (i, threshold) in STAGE_THRESHOLDS.iter().enumerate() {
            if progress >= *threshold {
                stage = i;
            }
        }
        stage
    }

    pub fn is_mature(&self, grown_secs: f32) -> bool {
        grown_secs >= self.grow_secs
    }
}

pub const CROPS: [CropDef; 6] = [
    CropDef {
        id: CropId::Wheat,
        name: "Wheat",
        seed_price: 12,
        sell_price: 18,
        grow_secs: 45.0,
        water_secs: 35.0,
        yield_min: 1,
        yield_max: 3,
        mutant_multiplier: 3,
        fruit: (224, 186, 66),
        leaf: (132, 170, 72),
    },
    CropDef {
        id: CropId::Carrot,
        name: "Carrot",
        seed_price: 35,
        sell_price: 60,
        grow_secs: 120.0,
        water_secs: 35.0,
        yield_min: 2,
        yield_max: 4,
        mutant_multiplier: 3,
        fruit: (232, 126, 44),
        leaf: (110, 168, 70),
    },
    CropDef {
        id: CropId::Potato,
        name: "Potato",
        seed_price: 80,
        sell_price: 140,
        grow_secs: 240.0,
        water_secs: 40.0,
        yield_min: 2,
        yield_max: 4,
        mutant_multiplier: 3,
        fruit: (198, 160, 100),
        leaf: (104, 154, 74),
    },
    CropDef {
        id: CropId::Tomato,
        name: "Tomato",
        seed_price: 400,
        sell_price: 500,
        grow_secs: 500.0,
        water_secs: 60.0,
        yield_min: 3,
        yield_max: 6,
        mutant_multiplier: 2,
        fruit: (214, 62, 52),
        leaf: (86, 146, 68),
    },
    CropDef {
        id: CropId::Corn,
        name: "Corn",
        seed_price: 500,
        sell_price: 750,
        grow_secs: 1000.0,
        water_secs: 55.0,
        yield_min: 4,
        yield_max: 8,
        mutant_multiplier: 2,
        fruit: (238, 202, 74),
        leaf: (96, 156, 64),
    },
    CropDef {
        id: CropId::Pumpkin,
        name: "Pumpkin",
        seed_price: 750,
        sell_price: 1000,
        grow_secs: 1800.0,
        water_secs: 60.0,
        yield_min: 4,
        yield_max: 8,
        mutant_multiplier: 2,
        fruit: (228, 132, 44),
        leaf: (88, 142, 60),
    },
];
