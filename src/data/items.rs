use serde::{Deserialize, Serialize};

use crate::config::WILTED_PRICE_DIVISOR;

use super::crops::CropId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ItemId {
    WheatSeed,
    CarrotSeed,
    PotatoSeed,
    TomatoSeed,
    CornSeed,
    PumpkinSeed,
    Wheat,
    Carrot,
    Potato,
    Tomato,
    Corn,
    Pumpkin,
    GoldenWheat,
    GoldenCarrot,
    GoldenPotato,
    GoldenTomato,
    GoldenCorn,
    GoldenPumpkin,
    WiltedWheat,
    WiltedCarrot,
    WiltedPotato,
    WiltedTomato,
    WiltedCorn,
    WiltedPumpkin,
}

impl ItemId {
    pub const ALL: [ItemId; 24] = [
        ItemId::WheatSeed,
        ItemId::CarrotSeed,
        ItemId::PotatoSeed,
        ItemId::TomatoSeed,
        ItemId::CornSeed,
        ItemId::PumpkinSeed,
        ItemId::Wheat,
        ItemId::Carrot,
        ItemId::Potato,
        ItemId::Tomato,
        ItemId::Corn,
        ItemId::Pumpkin,
        ItemId::GoldenWheat,
        ItemId::GoldenCarrot,
        ItemId::GoldenPotato,
        ItemId::GoldenTomato,
        ItemId::GoldenCorn,
        ItemId::GoldenPumpkin,
        ItemId::WiltedWheat,
        ItemId::WiltedCarrot,
        ItemId::WiltedPotato,
        ItemId::WiltedTomato,
        ItemId::WiltedCorn,
        ItemId::WiltedPumpkin,
    ];

    pub const fn seed_for(crop: CropId) -> Self {
        match crop {
            CropId::Wheat => ItemId::WheatSeed,
            CropId::Carrot => ItemId::CarrotSeed,
            CropId::Potato => ItemId::PotatoSeed,
            CropId::Tomato => ItemId::TomatoSeed,
            CropId::Corn => ItemId::CornSeed,
            CropId::Pumpkin => ItemId::PumpkinSeed,
        }
    }

    pub const fn produce_for(crop: CropId) -> Self {
        match crop {
            CropId::Wheat => ItemId::Wheat,
            CropId::Carrot => ItemId::Carrot,
            CropId::Potato => ItemId::Potato,
            CropId::Tomato => ItemId::Tomato,
            CropId::Corn => ItemId::Corn,
            CropId::Pumpkin => ItemId::Pumpkin,
        }
    }

    /// The higher-value variation produced by a goat-mutated harvest.
    pub const fn golden_for(crop: CropId) -> Self {
        match crop {
            CropId::Wheat => ItemId::GoldenWheat,
            CropId::Carrot => ItemId::GoldenCarrot,
            CropId::Potato => ItemId::GoldenPotato,
            CropId::Tomato => ItemId::GoldenTomato,
            CropId::Corn => ItemId::GoldenCorn,
            CropId::Pumpkin => ItemId::GoldenPumpkin,
        }
    }

    pub const fn is_golden(self) -> bool {
        matches!(
            self,
            ItemId::GoldenWheat
                | ItemId::GoldenCarrot
                | ItemId::GoldenPotato
                | ItemId::GoldenTomato
                | ItemId::GoldenCorn
                | ItemId::GoldenPumpkin
        )
    }

    /// Lower-value variation produced when a crop goes too long without water.
    pub const fn wilted_for(crop: CropId) -> Self {
        match crop {
            CropId::Wheat => ItemId::WiltedWheat,
            CropId::Carrot => ItemId::WiltedCarrot,
            CropId::Potato => ItemId::WiltedPotato,
            CropId::Tomato => ItemId::WiltedTomato,
            CropId::Corn => ItemId::WiltedCorn,
            CropId::Pumpkin => ItemId::WiltedPumpkin,
        }
    }

    pub const fn is_wilted(self) -> bool {
        matches!(
            self,
            ItemId::WiltedWheat
                | ItemId::WiltedCarrot
                | ItemId::WiltedPotato
                | ItemId::WiltedTomato
                | ItemId::WiltedCorn
                | ItemId::WiltedPumpkin
        )
    }

    pub const fn crop(self) -> Option<CropId> {
        match self {
            ItemId::WheatSeed | ItemId::Wheat | ItemId::GoldenWheat | ItemId::WiltedWheat => {
                Some(CropId::Wheat)
            }
            ItemId::CarrotSeed | ItemId::Carrot | ItemId::GoldenCarrot | ItemId::WiltedCarrot => {
                Some(CropId::Carrot)
            }
            ItemId::PotatoSeed | ItemId::Potato | ItemId::GoldenPotato | ItemId::WiltedPotato => {
                Some(CropId::Potato)
            }
            ItemId::TomatoSeed | ItemId::Tomato | ItemId::GoldenTomato | ItemId::WiltedTomato => {
                Some(CropId::Tomato)
            }
            ItemId::CornSeed | ItemId::Corn | ItemId::GoldenCorn | ItemId::WiltedCorn => {
                Some(CropId::Corn)
            }
            ItemId::PumpkinSeed
            | ItemId::Pumpkin
            | ItemId::GoldenPumpkin
            | ItemId::WiltedPumpkin => Some(CropId::Pumpkin),
        }
    }

    pub const fn is_seed(self) -> bool {
        matches!(
            self,
            ItemId::WheatSeed
                | ItemId::CarrotSeed
                | ItemId::PotatoSeed
                | ItemId::TomatoSeed
                | ItemId::CornSeed
                | ItemId::PumpkinSeed
        )
    }

    pub const fn is_produce(self) -> bool {
        !self.is_seed()
    }

    pub fn name(self) -> String {
        let crop = self.crop().expect("every item belongs to a crop");
        if self.is_seed() {
            format!("{} Seeds", crop.def().name)
        } else if self.is_golden() {
            format!("Golden {}", crop.def().name)
        } else if self.is_wilted() {
            format!("Wilted {}", crop.def().name)
        } else {
            crop.def().name.to_string()
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            ItemId::WheatSeed => "WS",
            ItemId::CarrotSeed => "CS",
            ItemId::PotatoSeed => "PS",
            ItemId::TomatoSeed => "TS",
            ItemId::CornSeed => "KS",
            ItemId::PumpkinSeed => "US",
            ItemId::Wheat => "W",
            ItemId::Carrot => "C",
            ItemId::Potato => "P",
            ItemId::Tomato => "T",
            ItemId::Corn => "K",
            ItemId::Pumpkin => "U",
            ItemId::GoldenWheat => "GW",
            ItemId::GoldenCarrot => "GC",
            ItemId::GoldenPotato => "GP",
            ItemId::GoldenTomato => "GT",
            ItemId::GoldenCorn => "GK",
            ItemId::GoldenPumpkin => "GU",
            ItemId::WiltedWheat => "WW",
            ItemId::WiltedCarrot => "WC",
            ItemId::WiltedPotato => "WP",
            ItemId::WiltedTomato => "WT",
            ItemId::WiltedCorn => "WK",
            ItemId::WiltedPumpkin => "WU",
        }
    }

    pub fn icon_color(self) -> (u8, u8, u8) {
        if self.is_golden() {
            return (248, 208, 84);
        }
        let def = self.crop().expect("crop item").def();
        if self.is_wilted() {
            let (r, g, b) = def.fruit;
            return (r / 2 + 30, g / 2 + 24, b / 2 + 12);
        }
        if self.is_seed() {
            // Seed packets are a muted version of the produce colour.
            let (r, g, b) = def.fruit;
            (r / 2 + 40, g / 2 + 40, b / 2 + 35)
        } else {
            def.fruit
        }
    }

    pub fn sell_price(self) -> u32 {
        if self.is_produce() {
            let crop = self.crop().expect("produce");
            let def = crop.def();
            if self.is_golden() {
                def.sell_price * def.mutant_multiplier
            } else if self.is_wilted() {
                (def.sell_price / WILTED_PRICE_DIVISOR).max(1)
            } else {
                def.sell_price
            }
        } else {
            0
        }
    }

    pub fn seed_price(self) -> u32 {
        if self.is_seed() {
            self.crop().expect("seed").def().seed_price
        } else {
            0
        }
    }
}
