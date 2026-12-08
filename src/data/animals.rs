use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnimalId {
    Carabao,
    Cow,
    Dog,
    Cat,
    Goat,
}

impl AnimalId {
    pub const ALL: [AnimalId; 5] = [
        AnimalId::Carabao,
        AnimalId::Cow,
        AnimalId::Dog,
        AnimalId::Cat,
        AnimalId::Goat,
    ];

    pub const fn index(self) -> usize {
        match self {
            AnimalId::Carabao => 0,
            AnimalId::Cow => 1,
            AnimalId::Dog => 2,
            AnimalId::Cat => 3,
            AnimalId::Goat => 4,
        }
    }

    pub const fn def(self) -> &'static AnimalDef {
        &ANIMALS[self.index()]
    }
}

/// A reusable passive effect. Crop logic never checks animal types directly;
/// it asks the passive system for aggregated modifiers.
#[derive(Clone, Copy, Debug)]
pub enum Passive {
    /// Improves soil, increasing harvest yield on nearby plots.
    SoilQuality { bonus: f32 },
    /// Speeds up growth on nearby plots.
    GrowthSpeed { bonus: f32 },
    /// Scares away crop thieves that target nearby plots.
    Guardian { strength: f32 },
    /// Reduces the chance and impact of pests nearby.
    PestControl { chance: f32 },
    /// Occasionally turns a harvest into a higher-value golden crop.
    Mutation { chance: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct AnimalDef {
    pub id: AnimalId,
    pub name: &'static str,
    pub price: u32,
    pub ability: Passive,
    pub radius: f32,
    pub speed: f32,
    pub body: (u8, u8, u8),
    pub accent: (u8, u8, u8),
}

impl AnimalDef {
    pub fn ability_name(&self) -> &'static str {
        match self.ability {
            Passive::SoilQuality { .. } => "Soil Improvement",
            Passive::GrowthSpeed { .. } => "Growth Support",
            Passive::Guardian { .. } => "Farm Guardian",
            Passive::PestControl { .. } => "Pest Control",
            Passive::Mutation { .. } => "Crop Mutation",
        }
    }

    pub fn ability_description(&self) -> String {
        match self.ability {
            Passive::SoilQuality { bonus } => {
                format!(
                    "+{}% harvest yield for crops within {}m",
                    (bonus * 100.0).round(),
                    self.radius as i32 / 32
                )
            }
            Passive::GrowthSpeed { bonus } => {
                format!(
                    "+{}% growth speed for crops within {}m",
                    (bonus * 100.0).round(),
                    self.radius as i32 / 32
                )
            }
            Passive::Guardian { .. } => {
                format!(
                    "Chases crop robbers within {}m",
                    self.radius as i32 / 32
                )
            }
            Passive::PestControl { .. } => {
                format!(
                    "Chases pests within {}m",
                    self.radius as i32 / 32
                )
            }
            Passive::Mutation { chance } => {
                format!(
                    "{:.0}% chance for golden crops within {}m",
                    chance * 100.0,
                    self.radius as i32 / 32
                )
            }
        }
    }
}

pub const ANIMALS: [AnimalDef; 5] = [
    AnimalDef {
        id: AnimalId::Carabao,
        name: "Carabao",
        price: 950,
        ability: Passive::SoilQuality { bonus: 0.20 },
        radius: 260.0,
        speed: 18.0,
        body: (78, 82, 88),
        accent: (52, 56, 62),
    },
    AnimalDef {
        id: AnimalId::Cow,
        name: "Cow",
        price: 750,
        ability: Passive::GrowthSpeed { bonus: 0.15 },
        radius: 240.0,
        speed: 16.0,
        body: (236, 232, 220),
        accent: (58, 54, 52),
    },
    AnimalDef {
        id: AnimalId::Dog,
        name: "Dog",
        price: 550,
        ability: Passive::Guardian { strength: 1.0 },
        radius: 560.0,
        speed: 38.0,
        body: (166, 112, 62),
        accent: (96, 62, 34),
    },
    AnimalDef {
        id: AnimalId::Cat,
        name: "Cat",
        price: 350,
        ability: Passive::PestControl { chance: 1.0 },
        radius: 560.0,
        speed: 34.0,
        body: (198, 158, 112),
        accent: (108, 82, 58),
    },
    AnimalDef {
        id: AnimalId::Goat,
        name: "Goat",
        price: 1600,
        ability: Passive::Mutation { chance: 0.35 },
        radius: 250.0,
        speed: 20.0,
        body: (216, 212, 198),
        accent: (112, 100, 84),
    },
];
