use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::data::{AnimalId, CropId, ItemId};

/// A simple stack-based inventory / storage container.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Inventory {
    pub items: BTreeMap<ItemId, u32>,
}

impl Inventory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn count(&self, item: ItemId) -> u32 {
        *self.items.get(&item).unwrap_or(&0)
    }

    pub fn add(&mut self, item: ItemId, qty: u32) {
        if qty == 0 {
            return;
        }
        *self.items.entry(item).or_insert(0) += qty;
    }

    pub fn remove(&mut self, item: ItemId, qty: u32) -> bool {
        let have = self.count(item);
        if have < qty {
            return false;
        }
        if have == qty {
            self.items.remove(&item);
        } else {
            self.items.insert(item, have - qty);
        }
        true
    }

    pub fn total(&self) -> u32 {
        self.items.values().sum()
    }

    pub fn is_empty(&self) -> bool {
        self.items.values().all(|q| *q == 0)
    }

    pub fn produce(&self) -> Vec<(ItemId, u32)> {
        self.items
            .iter()
            .filter(|(item, qty)| item.is_produce() && **qty > 0)
            .map(|(item, qty)| (*item, *qty))
            .collect()
    }

    pub fn seeds(&self) -> Vec<(ItemId, u32)> {
        self.items
            .iter()
            .filter(|(item, qty)| item.is_seed() && **qty > 0)
            .map(|(item, qty)| (*item, *qty))
            .collect()
    }

    /// Adds up to `qty`, respecting a remaining capacity. Returns how many fit.
    pub fn add_limited(&mut self, item: ItemId, qty: u32, remaining_capacity: u32) -> u32 {
        let added = qty.min(remaining_capacity);
        self.add(item, added);
        added
    }

    /// Removes and returns everything, keeping the map allocated.
    pub fn take_all(&mut self) -> Vec<(ItemId, u32)> {
        let items: Vec<_> = self.items.iter().map(|(i, q)| (*i, *q)).collect();
        self.items.clear();
        items
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopAction {
    Seed(CropId),
    Animal(AnimalId),
    TruckUpgrade,
    CanUpgrade,
}

#[derive(Clone, Debug)]
pub struct ShopEntry {
    pub action: ShopAction,
    pub name: String,
    pub description: String,
    pub price: u32,
    /// Already owned / maxed out.
    pub sold_out: bool,
}

impl ShopEntry {
    pub fn affordable(&self, money: u32) -> bool {
        !self.sold_out && money >= self.price
    }
}
