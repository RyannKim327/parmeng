//! The central gameplay state and systems orchestration.
//!
//! Rendering lives in `render`, UI layout in `ui`. This module stays focused on
//! simulation and transactions so it can be unit tested headlessly.

use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};

use crate::animals::{self, Animal, AnimalState, PetOutcome};
use crate::config::*;
use crate::data::layout::*;
use crate::data::{AnimalId, CropId, ItemId, VehicleKind};
use crate::economy::{Inventory, ShopAction, ShopEntry};
use crate::farming::{Plot, WateringCan, create_plots};
use crate::input::{Dir, HOTBAR_SLOTS, InputState, SelectedTool};
use crate::pests::{Pest, PestKind};
use crate::player::Player;
use crate::rng::Rng;
use crate::vehicle::Vehicle;
use crate::world::{GameClock, World, tile_center};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Overlay {
    #[default]
    None,
    Shop,
    Storage,
    Market,
    Inventory,
    Help,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Plot(usize),
    Gate,
    Well,
    Shop,
    Storage,
    Market,
    Animal(usize),
    Vehicle,
    Pest(usize),
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub text: String,
    pub timer: f32,
    pub color: (u8, u8, u8),
}

impl Toast {
    pub fn new(text: impl Into<String>, color: (u8, u8, u8)) -> Self {
        Self {
            text: text.into(),
            timer: 4.2,
            color,
        }
    }
}

#[derive(Clone, Debug)]
pub struct UiState {
    pub overlay: Overlay,
    pub hotbar: usize,
    pub target: Option<Target>,
    /// Smoothed camera centre.
    pub camera: Vec2,
    pub pending_sell_all: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            overlay: Overlay::None,
            hotbar: 1,
            target: None,
            camera: Vec2::ZERO,
            pending_sell_all: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub version: u32,
    pub world: World,
    pub clock: GameClock,
    pub player: Player,
    pub plots: Vec<Plot>,
    pub animals: Vec<Animal>,
    pub vehicle: Vehicle,
    pub inventory: Inventory,
    pub storage: Inventory,
    pub money: u32,
    pub can: WateringCan,
    pub rng: Rng,
    pub pests: Vec<Pest>,
    #[serde(default = "default_pest_delay")]
    pub next_pest_in: f32,
    #[serde(default = "default_robber_delay")]
    pub next_robber_in: f32,
    #[serde(default)]
    pub held_crop: Option<ItemId>,
    #[serde(skip)]
    pub autosave_in: f32,
    #[serde(skip)]
    pub autosave_due: bool,
    #[serde(skip)]
    pub messages: Vec<Toast>,
    #[serde(skip)]
    pub ui: UiState,
}

fn default_pest_delay() -> f32 {
    60.0
}

fn default_robber_delay() -> f32 {
    120.0
}

fn crop_nutrition(item: ItemId) -> f32 {
    let base = match item.crop() {
        Some(CropId::Wheat) => ANIMAL_HUNGER_PER_FEED,
        Some(CropId::Carrot) => 0.60,
        Some(CropId::Potato) => 0.70,
        Some(CropId::Tomato) => 0.85,
        Some(CropId::Corn | CropId::Pumpkin) => 1.0,
        None => ANIMAL_HUNGER_PER_FEED,
    };
    if item.is_wilted() {
        (base * 0.65).max(0.25)
    } else {
        base
    }
}

fn format_duration(secs: f32) -> String {
    let total = secs.ceil().max(0.0) as u32;
    let mins = total / 60;
    let rem = total % 60;
    if mins > 0 {
        format!("{mins}m {rem:02}s")
    } else {
        format!("{rem}s")
    }
}

impl Game {
    pub fn new() -> Self {
        let mut rng = Rng::from_entropy();
        let mut inventory = Inventory::new();
        // A small starter pouch so the first loop is immediately playable.
        inventory.add(ItemId::WheatSeed, 4);

        let mut game = Self {
            version: SAVE_VERSION,
            world: World::new(),
            clock: GameClock::new(),
            player: Player::new(PLAYER_START.0, PLAYER_START.1),
            plots: create_plots(),
            animals: Vec::new(),
            vehicle: Vehicle::new(VehicleKind::Pickup, VEHICLE_START.0, VEHICLE_START.1, true),
            inventory,
            storage: Inventory::new(),
            money: START_MONEY,
            can: WateringCan::new(CAN_START_CAPACITY),
            rng: Rng::new(0),
            pests: Vec::new(),
            next_pest_in: 60.0,
            next_robber_in: 120.0,
            held_crop: None,
            autosave_in: AUTOSAVE_SECS,
            autosave_due: false,
            messages: Vec::new(),
            ui: UiState::default(),
        };
        game.next_pest_in = rng.range(PEST_MIN_SECS, PEST_MAX_SECS);
        game.next_robber_in = rng.range(ROBBER_MIN_SECS, ROBBER_MAX_SECS);
        game.rng = rng;
        game.ui.camera = game.player.vec();
        game.toast(
            "Welcome to Parmbel! Till a plot, plant wheat, water it, and harvest.",
            (236, 232, 200),
        );
        game
    }

    /// Populate a visually rich farm for screenshots and manual smoke tests.
    /// This is only used by the `PARMBEL_DEMO` developer hook, never by a
    /// normal new game.
    pub fn demo_setup(&mut self) {
        for (i, plot) in self.plots.iter_mut().enumerate() {
            plot.tilled = true;
            let crop = CropId::ALL[i % CropId::ALL.len()];
            plot.plant(crop);
            plot.growth = crop.def().grow_secs * ((i % 5) as f32 / 5.0);
            plot.water_remaining = crop.def().water_secs;
        }

        for (i, id) in AnimalId::ALL.iter().enumerate() {
            let pos = animals::spawn_point(i, &mut self.rng);
            self.animals.push(Animal::new(*id, pos));
        }
        for animal in &mut self.animals {
            animal.passive_timer = ANIMAL_PASSIVE_MAX_SECS;
            animal.hunger = 1.0;
        }

        self.player
            .set_vec(macroquad::prelude::vec2(21.5 * TILE, 23.0 * TILE));
        self.player.in_vehicle = false;
        self.vehicle
            .set_vec(macroquad::prelude::vec2(21.5 * TILE, 33.5 * TILE));
        self.vehicle.facing = Dir::North;

        self.inventory.add(ItemId::Wheat, 4);
        self.inventory.add(ItemId::Pumpkin, 2);
        self.storage.add(ItemId::Carrot, 6);
        self.vehicle.add_cargo(ItemId::Tomato, 5);
        self.money = 420;
        self.clock.time = DAY_LENGTH_SECS * 10.0 / 24.0;
        self.ui.camera = self.player.vec();
        self.toast("Demo farm loaded for a visual smoke test.", (210, 230, 180));
    }

    // ------------------------------------------------------------------
    // Simulation
    // ------------------------------------------------------------------

    pub fn update(&mut self, dt: f32, input: &InputState) {
        let dt = dt.clamp(0.0, 0.1);
        self.tick_autosave(dt);
        self.clock.advance(dt);
        self.update_crops(dt);
        self.update_animals(dt);
        self.update_pests(dt);
        self.update_messages(dt);

        if self.ui.overlay != Overlay::None {
            self.ui.target = None;
            self.update_camera(dt);
            return;
        }

        if let Some(slot) = input.select_hotbar {
            self.ui.hotbar = slot.min(HOTBAR_SLOTS - 1);
        }
        if input.hotbar_delta != 0 {
            let next = (self.ui.hotbar as i32 + input.hotbar_delta).rem_euclid(HOTBAR_SLOTS as i32);
            self.ui.hotbar = next as usize;
        }

        if self.player.in_vehicle {
            self.drive(dt, input);
        } else {
            self.walk(dt, input);
        }
        if self.player.in_vehicle && input.exit_vehicle {
            self.exit_vehicle();
        }

        self.ui.target = self.find_target();
        if input.interact {
            self.interact();
        }
        self.update_camera(dt);
    }

    fn walk(&mut self, dt: f32, input: &InputState) {
        let len = input.move_dir.length();
        if len > 0.001 {
            let dir = input.move_dir / len;
            self.player.update_facing(dir);
            let mut pos = self.player.vec();
            self.world
                .move_box(&mut pos, dir * PLAYER_SPEED * dt, PLAYER_RADIUS);
            self.player.set_vec(pos);
            self.player.animate(dt, true);
        } else {
            self.player.animate(dt, false);
        }
    }

    fn drive(&mut self, dt: f32, input: &InputState) {
        let moved = self.vehicle.drive(&self.world, input.move_dir, dt);
        self.player.set_vec(self.vehicle.vec());
        if moved {
            self.player.dir = self.vehicle.facing;
        }
    }

    fn update_crops(&mut self, dt: f32) {
        let effects: Vec<_> = self
            .plots
            .iter()
            .map(|plot| animals::effects_at(&self.animals, plot.center()))
            .collect();
        let mut newly_stressed = Vec::new();
        let mut newly_withered = Vec::new();
        for (plot, effect) in self.plots.iter_mut().zip(effects) {
            let was_stressed = plot.stressed;
            let was_withered = plot.withered;
            plot.update(dt, effect.growth_mult);
            if let Some(crop) = plot.crop {
                if !was_withered && plot.withered {
                    newly_withered.push(crop.def().name);
                } else if !was_stressed && plot.stressed {
                    newly_stressed.push(crop.def().name);
                }
            }
        }
        for name in newly_stressed {
            self.toast(
                format!("{name} is wilting from lack of water — its value dropped!"),
                (236, 174, 108),
            );
        }
        for name in newly_withered {
            self.toast(
                format!("{name} withered from drought!"),
                (236, 118, 108),
            );
        }
    }

    fn tick_autosave(&mut self, dt: f32) {
        self.autosave_in -= dt;
        if self.autosave_in <= 0.0 {
            self.autosave_in += AUTOSAVE_SECS;
            if self.autosave_in <= 0.0 {
                self.autosave_in = AUTOSAVE_SECS;
            }
            self.autosave_due = true;
        }
    }

    pub fn take_autosave_due(&mut self) -> bool {
        let due = self.autosave_due;
        self.autosave_due = false;
        due
    }

    pub fn reset_autosave_timer(&mut self) {
        self.autosave_in = AUTOSAVE_SECS;
        self.autosave_due = false;
    }

    fn update_animals(&mut self, dt: f32) {
        let mut starved = Vec::new();
        for animal in &mut self.animals {
            let chase_target = if animal.is_passive_active() {
                let pos = animal.vec();
                let radius = animal.def().radius;
                match animal.id {
                    AnimalId::Dog => self
                        .pests
                        .iter()
                        .filter(|p| p.kind == PestKind::Robber)
                        .map(|p| (pos.distance(Vec2::from(p.pos)), p.pos))
                        .filter(|(d, _)| *d <= radius)
                        .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
                        .map(|(_, p)| p),
                    AnimalId::Cat => self
                        .pests
                        .iter()
                        .filter(|p| matches!(p.kind, PestKind::Crow | PestKind::Rat))
                        .map(|p| (pos.distance(Vec2::from(p.pos)), p.pos))
                        .filter(|(d, _)| *d <= radius)
                        .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
                        .map(|(_, p)| p),
                    _ => None,
                }
            } else {
                None
            };

            if let Some(target) = chase_target {
                animal.state = AnimalState::Chasing;
                animal.target = target;
            } else if animal.state == AnimalState::Chasing {
                animal.state = AnimalState::Idle;
                animal.timer = 0.5;
            }

            if animal.update(dt, &self.world, &mut self.rng) {
                starved.push(animal.def().name);
            }
        }
        for name in starved {
            self.toast(
                format!("Your {name} is starving! Feed it crops from your Backpack."),
                (236, 150, 118),
            );
        }
    }

    fn update_pests(&mut self, dt: f32) {
        let mut stolen_plots = Vec::new();
        let mut nibbled_plots = Vec::new();
        let mut chased_indices = Vec::new();
        let mut chased_msgs: Vec<String> = Vec::new();

        for (i, pest) in self.pests.iter_mut().enumerate() {
            let pest_pos = Vec2::from(pest.pos);
            let caught_by = match pest.kind {
                PestKind::Robber => self.animals.iter().find(|a| {
                    a.id == AnimalId::Dog && a.is_passive_active() && a.vec().distance(pest_pos) <= 28.0
                }),
                PestKind::Crow | PestKind::Rat => self.animals.iter().find(|a| {
                    a.id == AnimalId::Cat && a.is_passive_active() && a.vec().distance(pest_pos) <= 28.0
                }),
            };
            if let Some(chaser) = caught_by {
                chased_indices.push(i);
                let msg = match (chaser.id, pest.kind) {
                    (AnimalId::Dog, PestKind::Robber) => {
                        "Your dog chased off a crop robber!".to_string()
                    }
                    (AnimalId::Cat, PestKind::Crow) => "Your cat chased the crow away!".to_string(),
                    (AnimalId::Cat, PestKind::Rat) => "Your cat chased the rat away!".to_string(),
                    _ => "An animal chased off a pest!".to_string(),
                };
                chased_msgs.push(msg);
                continue;
            }

            pest.timer -= dt;
            if pest.timer <= 0.0
                && let Some(plot_idx) = pest.target_plot
            {
                match pest.kind {
                    PestKind::Robber => stolen_plots.push(plot_idx),
                    PestKind::Crow | PestKind::Rat => nibbled_plots.push(plot_idx),
                }
            }
        }

        for idx in chased_indices.into_iter().rev() {
            self.pests.remove(idx);
        }
        for msg in chased_msgs {
            self.toast(msg, (150, 220, 150));
        }

        for plot_idx in stolen_plots {
            if let Some(plot) = self.plots.get_mut(plot_idx)
                && let Some(crop) = plot.crop.take()
            {
                plot.growth = 0.0;
                plot.water_remaining = 0.0;
                plot.tilled = true;
                self.toast(
                    format!("A crop robber stole your {}!", crop.def().name),
                    (236, 130, 110),
                );
            }
        }

        for plot_idx in nibbled_plots {
            if let Some(plot) = self.plots.get_mut(plot_idx)
                && let Some(crop) = plot.crop
                && !plot.is_mature()
            {
                plot.pest_damage(PEST_DAMAGE_FRACTION);
                self.toast(
                    format!("Pests nibbled your {}!", crop.def().name),
                    (236, 146, 120),
                );
            }
        }

        self.pests.retain(|pest| pest.timer > 0.0);

        self.next_pest_in -= dt;
        if self.next_pest_in <= 0.0 {
            self.next_pest_in = self.rng.range(PEST_MIN_SECS, PEST_MAX_SECS);
            self.try_pest_raid();
        }

        self.next_robber_in -= dt;
        if self.next_robber_in <= 0.0 {
            self.next_robber_in = self.rng.range(ROBBER_MIN_SECS, ROBBER_MAX_SECS);
            self.try_crop_robber();
        }
    }

    fn try_pest_raid(&mut self) {
        let candidates: Vec<usize> = self
            .plots
            .iter()
            .enumerate()
            .filter(|(i, plot)| {
                plot.crop.is_some()
                    && !plot.is_mature()
                    && !self.pests.iter().any(|pest| {
                        matches!(pest.kind, PestKind::Crow | PestKind::Rat)
                            && pest.target_plot == Some(*i)
                    })
            })
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            return;
        }
        let index = candidates[self.rng.usize(candidates.len())];
        let center = self.plots[index].center();
        let kind = if self.rng.chance(0.5) {
            PestKind::Crow
        } else {
            PestKind::Rat
        };
        let pest_name = match kind {
            PestKind::Crow => "crow",
            PestKind::Rat => "rat",
            PestKind::Robber => "pest",
        };
        self.pests
            .push(Pest::new_pest_raid([center.x, center.y - 20.0], kind, index));
        if let Some(crop) = self.plots[index].crop {
            self.toast(
                format!(
                    "A {pest_name} is raiding your {}! Cat or E/Space can chase it off!",
                    crop.def().name
                ),
                (236, 146, 120),
            );
        }
    }

    /// A crop robber targets an entire plant. Active dogs chase robbers off
    /// across the farm; otherwise the owner can chase them off before the heist finishes.
    fn try_crop_robber(&mut self) {
        let candidates: Vec<usize> = self
            .plots
            .iter()
            .enumerate()
            .filter(|(i, plot)| {
                plot.crop.is_some()
                    && !self
                        .pests
                        .iter()
                        .any(|pest| pest.kind == PestKind::Robber && pest.target_plot == Some(*i))
            })
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            return;
        }
        let index = candidates[self.rng.usize(candidates.len())];
        let center = self.plots[index].center();
        self.pests
            .push(Pest::new_robber([center.x, center.y - 20.0], index));
        if let Some(crop) = self.plots[index].crop {
            self.toast(
                format!(
                    "A crop robber is after your {}! Dog or E/Space can chase them off!",
                    crop.def().name
                ),
                (236, 130, 110),
            );
        }
    }

    fn update_messages(&mut self, dt: f32) {
        for message in &mut self.messages {
            message.timer -= dt;
        }
        self.messages.retain(|message| message.timer > 0.0);
    }

    fn update_camera(&mut self, dt: f32) {
        let target = self.active_pos();
        let t = 1.0 - (-CAMERA_LERP * dt).exp();
        self.ui.camera += (target - self.ui.camera) * t;
    }

    // ------------------------------------------------------------------
    // Targets & interaction
    // ------------------------------------------------------------------

    pub fn active_pos(&self) -> Vec2 {
        if self.player.in_vehicle {
            self.vehicle.vec()
        } else {
            self.player.vec()
        }
    }

    fn find_target(&self) -> Option<Target> {
        let from = self.active_pos();
        let mut candidates: Vec<(f32, Target)> = Vec::new();

        if self.player.in_vehicle {
            Self::consider(
                &mut candidates,
                from,
                tile_center(GATE_POINT.0, GATE_POINT.1),
                INTERACT_RADIUS + 18.0,
                Target::Gate,
            );
            Self::consider(
                &mut candidates,
                from,
                tile_center(MARKET_POINT.0, MARKET_POINT.1),
                INTERACT_RADIUS + 22.0,
                Target::Market,
            );
            return candidates
                .into_iter()
                .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
                .map(|(_, target)| target);
        }

        for (i, plot) in self.plots.iter().enumerate() {
            Self::consider(
                &mut candidates,
                from,
                plot.center(),
                INTERACT_RADIUS,
                Target::Plot(i),
            );
        }
        for (i, animal) in self.animals.iter().enumerate() {
            Self::consider(
                &mut candidates,
                from,
                animal.vec(),
                INTERACT_RADIUS,
                Target::Animal(i),
            );
        }
        for (i, pest) in self.pests.iter().enumerate() {
            let distance = from.distance(Vec2::from(pest.pos));
            if distance <= INTERACT_RADIUS {
                // Slightly bias pests/robbers over the plot beneath them so
                // players can chase them away without pixel-perfect positioning.
                candidates.push((distance - 25.0, Target::Pest(i)));
            }
        }
        Self::consider(
            &mut candidates,
            from,
            tile_center(GATE_POINT.0, GATE_POINT.1),
            INTERACT_RADIUS,
            Target::Gate,
        );
        Self::consider(
            &mut candidates,
            from,
            tile_center(WELL_POINT.0, WELL_POINT.1),
            INTERACT_RADIUS,
            Target::Well,
        );
        Self::consider(
            &mut candidates,
            from,
            tile_center(SHOP_POINT.0, SHOP_POINT.1),
            INTERACT_RADIUS,
            Target::Shop,
        );
        Self::consider(
            &mut candidates,
            from,
            tile_center(STORAGE_POINT.0, STORAGE_POINT.1),
            INTERACT_RADIUS,
            Target::Storage,
        );
        Self::consider(
            &mut candidates,
            from,
            tile_center(MARKET_POINT.0, MARKET_POINT.1),
            INTERACT_RADIUS,
            Target::Market,
        );
        if self.vehicle.owned {
            Self::consider(
                &mut candidates,
                from,
                self.vehicle.vec(),
                INTERACT_RADIUS,
                Target::Vehicle,
            );
        }

        candidates
            .into_iter()
            .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(_, target)| target)
    }

    fn consider(
        candidates: &mut Vec<(f32, Target)>,
        from: Vec2,
        to: Vec2,
        radius: f32,
        target: Target,
    ) {
        let distance = from.distance(to);
        if distance <= radius {
            candidates.push((distance, target));
        }
    }

    fn interact(&mut self) {
        let Some(target) = self.ui.target else {
            if self.player.in_vehicle {
                self.toast("Press Q to get out of the truck.", (210, 220, 170));
            } else {
                self.toast("Nothing to interact with here.", (210, 200, 170));
            }
            return;
        };

        if self.player.in_vehicle {
            match self.ui.target {
                Some(Target::Market) => self.open_market(),
                Some(Target::Gate) => self.toggle_gate(),
                _ => {}
            }
            return;
        }

        match target {
            Target::Plot(index) => self.interact_plot(index),
            Target::Gate => self.toggle_gate(),
            Target::Well => self.refill_can(),
            Target::Shop => {
                self.ui.overlay = Overlay::Shop;
                self.ui.pending_sell_all = false;
            }
            Target::Storage => {
                self.ui.overlay = Overlay::Storage;
                self.ui.pending_sell_all = false;
            }
            Target::Market => self.open_market(),
            Target::Animal(index) => self.interact_animal(index),
            Target::Vehicle => self.enter_vehicle(),
            Target::Pest(index) => self.remove_pest(index),
        }
    }

    fn interact_plot(&mut self, index: usize) {
        let tool = self.selected_tool();
        let center = self.plots[index].center();

        if self.plots[index].withered {
            if let Some(crop) = self.plots[index].clear_withered() {
                self.toast(
                    format!("Cleared withered {}.", crop.def().name),
                    (200, 170, 130),
                );
            }
            return;
        }

        if self.plots[index].is_mature() {
            let effect = animals::effects_at(&self.animals, center);
            let harvested = self.plots[index].harvest(
                effect.yield_bonus,
                effect.mutation_chance,
                &mut self.rng,
            );
            if let Some((item, qty)) = harvested {
                self.inventory.add(item, qty);
                if item.is_golden() {
                    self.toast(
                        format!("Goat mutation! {} ×{}", item.name(), qty),
                        (248, 210, 96),
                    );
                } else if item.is_wilted() {
                    self.toast(
                        format!("Harvested {} ×{} (reduced value from drought)", item.name(), qty),
                        (230, 168, 118),
                    );
                } else {
                    self.toast(
                        format!("Harvested {} ×{}", item.name(), qty),
                        (235, 220, 130),
                    );
                }
            }
            return;
        }

        match tool {
            SelectedTool::Hoe => {
                if self.plots[index].till() {
                    self.toast("Soil tilled. Select seeds to plant.", (200, 170, 120));
                } else if self.plots[index].crop.is_some() {
                    self.toast("Something is already growing here.", (220, 190, 150));
                } else {
                    self.toast("This plot is already tilled.", (200, 190, 160));
                }
            }
            SelectedTool::Seed(crop) => {
                if !self.plots[index].tilled {
                    self.toast("Till the soil with the hoe first.", (230, 190, 140));
                    return;
                }
                if self.plots[index].crop.is_some() {
                    self.toast("This plot already has a crop.", (230, 190, 140));
                    return;
                }
                let item = ItemId::seed_for(crop);
                if self.inventory.remove(item, 1) {
                    self.plots[index].plant(crop);
                    self.toast(
                        format!("Planted {}. Water it to start growth.", crop.def().name),
                        (170, 220, 150),
                    );
                } else {
                    self.toast(
                        format!("No {} left. Buy some at the shop.", item.name()),
                        (235, 150, 130),
                    );
                }
            }
            SelectedTool::WateringCan => {
                if self.plots[index].crop.is_none() {
                    self.toast("There is nothing to water here.", (200, 200, 180));
                    return;
                }
                if self.plots[index].is_mature() {
                    self.toast("This crop is ready to harvest.", (235, 220, 130));
                    return;
                }
                if self.can.is_empty() {
                    self.toast(
                        "Watering can is empty. Refill it at the well outside the fence.",
                        (150, 190, 235),
                    );
                    return;
                }
                if self.plots[index].is_watered() {
                    self.toast("This plot is already watered.", (150, 190, 235));
                    return;
                }
                if self.plots[index].water() {
                    self.can.consume(CAN_WATER_PER_USE);
                    self.toast(
                        format!(
                            "Watered plot. Can: {}/{}",
                            self.can.water, self.can.capacity
                        ),
                        (150, 200, 245),
                    );
                }
            }
            SelectedTool::Backpack => {
                self.toast(
                    "Select Hoe (1), Watering Can (2), or Seeds (3-8) to work plots.",
                    (210, 200, 170),
                );
            }
        }
    }

    fn toggle_gate(&mut self) {
        let open = self.world.toggle_gate();
        self.toast(
            if open { "Gate opened." } else { "Gate closed." },
            (220, 200, 150),
        );
    }

    fn refill_can(&mut self) {
        if self.can.water >= self.can.capacity {
            self.toast("The watering can is already full.", (150, 200, 245));
            return;
        }
        self.can.fill();
        self.toast(
            format!(
                "Watering can filled: {}/{}",
                self.can.water, self.can.capacity
            ),
            (150, 210, 250),
        );
    }

    pub fn active_feed_crop(&self) -> Option<ItemId> {
        self.held_crop
            .filter(|item| item.is_produce() && self.inventory.count(*item) > 0)
    }

    pub fn select_feed_crop(&mut self, item: Option<ItemId>) {
        match item {
            Some(item) if item.is_produce() && self.inventory.count(item) > 0 => {
                self.held_crop = Some(item);
                self.ui.hotbar = HOTBAR_SLOTS - 1;
            }
            _ => {
                self.held_crop = None;
            }
        }
    }

    fn interact_animal(&mut self, index: usize) {
        let Some(animal) = self.animals.get(index) else {
            return;
        };
        let wants_feed = self.selected_tool() == SelectedTool::Backpack;
        if wants_feed {
            if let Some(food) = self.active_feed_crop() {
                if animal.hunger < 0.99 {
                    self.inventory.remove(food, 1);
                    if self.inventory.count(food) == 0 {
                        self.held_crop = None;
                    }
                    let nutrition = crop_nutrition(food);
                    let animal = &mut self.animals[index];
                    animal.feed(nutrition);
                    let name = animal.def().name;
                    let pct = (animal.hunger * 100.0).round() as u32;
                    self.toast(
                        format!("Fed {name} 1 {} (hunger {pct}%).", food.name()),
                        (170, 224, 150),
                    );
                    return;
                }
            } else if animal.is_hungry() {
                let name = animal.def().name;
                if animal.hunger <= 0.0 {
                    self.toast(
                        format!(
                            "{name} is starving! Open Backpack (Tab) to choose a crop to feed."
                        ),
                        (236, 150, 120),
                    );
                    return;
                }
            }
        }

        let Some(animal) = self.animals.get_mut(index) else {
            return;
        };
        let def = animal.def();
        match animal.pet(&mut self.rng) {
            PetOutcome::Activated(secs) => {
                self.toast(
                    format!(
                        "{}: {} active for {}! ({})",
                        def.name,
                        def.ability_name(),
                        format_duration(secs),
                        def.ability_description()
                    ),
                    (215, 230, 165),
                );
            }
            PetOutcome::AlreadyActive(rem) => {
                self.toast(
                    format!(
                        "Petted {}! {} active ({} left).",
                        def.name,
                        def.ability_name(),
                        format_duration(rem)
                    ),
                    (215, 220, 170),
                );
            }
            PetOutcome::Starving => {
                self.toast(
                    format!(
                        "{} is starving! Choose a crop in Backpack (Tab) to feed via slot 9.",
                        def.name
                    ),
                    (236, 150, 120),
                );
            }
        }
    }

    fn remove_pest(&mut self, index: usize) {
        if index >= self.pests.len() {
            return;
        }
        let pest = self.pests.remove(index);
        let msg = match pest.kind {
            PestKind::Crow => "Shooed the crow away.",
            PestKind::Rat => "Shooed the rat away.",
            PestKind::Robber => "Chased the crop robber away!",
        };
        self.toast(msg, (200, 225, 165));
    }

    fn enter_vehicle(&mut self) {
        if !self.vehicle.owned {
            self.toast("You do not own a vehicle yet.", (230, 160, 130));
            return;
        }
        self.player.in_vehicle = true;
        self.player.set_vec(self.vehicle.vec());
        self.player.dir = self.vehicle.facing;
        self.toast("Entered the truck. Press Q to get out.", (210, 220, 170));
    }

    fn exit_vehicle(&mut self) {
        let base = self.vehicle.vec();
        let radius = self.vehicle.radius() + PLAYER_RADIUS + 8.0;
        let offsets = [
            Vec2::new(0.0, radius),
            Vec2::new(0.0, -radius),
            Vec2::new(radius, 0.0),
            Vec2::new(-radius, 0.0),
            Vec2::new(radius * 0.7, radius * 0.7),
            Vec2::new(-radius * 0.7, radius * 0.7),
            Vec2::new(radius * 0.7, -radius * 0.7),
            Vec2::new(-radius * 0.7, -radius * 0.7),
        ];
        for offset in offsets {
            let candidate = base + offset;
            if !self.world.aabb_solid(candidate, PLAYER_RADIUS) {
                self.player.set_vec(candidate);
                self.player.in_vehicle = false;
                self.toast("Got out of the truck.", (210, 220, 170));
                return;
            }
        }
        self.toast("No room to get out here.", (230, 160, 130));
    }

    fn open_market(&mut self) {
        let distance = self
            .vehicle
            .vec()
            .distance(tile_center(MARKET_POINT.0, MARKET_POINT.1));
        if distance > MARKET_VEHICLE_RADIUS {
            self.toast(
                "Park your truck next to the market buyer before selling.",
                (230, 170, 140),
            );
            return;
        }
        self.ui.overlay = Overlay::Market;
        self.ui.pending_sell_all = false;
    }

    // ------------------------------------------------------------------
    // Hotbar
    // ------------------------------------------------------------------

    pub fn selected_tool(&self) -> SelectedTool {
        SelectedTool::from_slot(self.ui.hotbar)
    }

    pub fn selected_label(&self) -> String {
        match self.selected_tool() {
            SelectedTool::Hoe => "Hoe".to_string(),
            SelectedTool::WateringCan => {
                format!("Watering Can {}/{}", self.can.water, self.can.capacity)
            }
            SelectedTool::Seed(crop) => {
                let item = ItemId::seed_for(crop);
                format!("{} ×{}", item.name(), self.inventory.count(item))
            }
            SelectedTool::Backpack => match self.active_feed_crop() {
                Some(item) => format!("Backpack: {} ×{}", item.name(), self.inventory.count(item)),
                None => "Backpack Slot (empty — Tab to choose crop)".to_string(),
            },
        }
    }

    pub fn prompt_text(&self) -> Option<String> {
        if self.player.in_vehicle {
            let Some(target) = self.ui.target else {
                return Some("[Q] Exit truck".to_string());
            };
            return match target {
                Target::Market => Some("[E/Space] Sell products at market".to_string()),
                Target::Gate => Some(format!(
                    "[E/Space] {} gate",
                    if self.world.gate_open {
                        "Close"
                    } else {
                        "Open"
                    }
                )),
                _ => Some("[Q] Exit truck".to_string()),
            };
        }
        if let Some(target) = self.ui.target {
            return match target {
                Target::Plot(index) => {
                    let plot = &self.plots[index];
                    if plot.withered {
                        let crop = plot.crop.map(|c| c.def().name).unwrap_or("crop");
                        Some(format!("[E/Space] Clear withered {crop}"))
                    } else if plot.is_mature() {
                        let crop = plot.crop.map(|c| c.def().name).unwrap_or("crop");
                        Some(format!("[E/Space] Harvest {crop}"))
                    } else if plot.crop.is_none() && !plot.tilled {
                        Some("[E/Space] Till soil (Hoe)".to_string())
                    } else if plot.crop.is_none() {
                        Some("[E/Space] Plant seeds".to_string())
                    } else if !plot.is_watered() {
                        Some("[E/Space] Water this plot".to_string())
                    } else {
                        Some("[E/Space] Inspect plot".to_string())
                    }
                }
                Target::Gate => Some(format!(
                    "[E/Space] {} gate",
                    if self.world.gate_open {
                        "Close"
                    } else {
                        "Open"
                    }
                )),
                Target::Well => Some("[E/Space] Refill watering can".to_string()),
                Target::Shop => Some("[E/Space] Browse the farm shop".to_string()),
                Target::Storage => Some("[E/Space] Open farm storage".to_string()),
                Target::Market => {
                    let distance = self
                        .vehicle
                        .vec()
                        .distance(tile_center(MARKET_POINT.0, MARKET_POINT.1));
                    if distance <= MARKET_VEHICLE_RADIUS {
                        Some("[E/Space] Sell products from truck".to_string())
                    } else {
                        Some("[E/Space] Park your truck here to sell".to_string())
                    }
                }
                Target::Animal(index) => {
                    let Some(animal) = self.animals.get(index) else {
                        return Some("[E/Space] Pet animal".to_string());
                    };
                    let name = animal.def().name;
                    if self.selected_tool() == SelectedTool::Backpack {
                        if let Some(food) = self.active_feed_crop() {
                            if animal.hunger < 0.99 {
                                return Some(format!("[E/Space] Feed {name} 1 {}", food.name()));
                            }
                            return Some(format!("[E/Space] Pet {name} (full)"));
                        }
                        if animal.hunger <= 0.0 {
                            return Some(format!(
                                "[E/Space] {name} needs food (Tab: choose crop)"
                            ));
                        }
                        return Some(format!("[E/Space] Pet {name} (Tab: choose crop)"));
                    }
                    if animal.hunger <= 0.0 {
                        Some(format!("[E/Space] Pet {name} (starving — feed via Tab+9)"))
                    } else if !animal.is_passive_active() {
                        Some(format!("[E/Space] Pet {name} (activate passive)"))
                    } else if animal.is_hungry() {
                        Some(format!("[E/Space] Pet {name} (hungry — Tab+9 to feed)"))
                    } else {
                        Some(format!("[E/Space] Pet {name}"))
                    }
                }
                Target::Vehicle => Some(format!("[E/Space] Enter the {}", self.vehicle.name())),
                Target::Pest(index) => {
                    let action = self
                        .pests
                        .get(index)
                        .map(|pest| match pest.kind {
                            PestKind::Crow => "Shoo the crow away",
                            PestKind::Rat => "Shoo the rat away",
                            PestKind::Robber => "Chase the crop robber away",
                        })
                        .unwrap_or("Shoo pest away");
                    Some(format!("[E/Space] {action}"))
                }
            };
        }
        None
    }

    pub fn toggle_inventory(&mut self) {
        self.ui.overlay = if self.ui.overlay == Overlay::Inventory {
            Overlay::None
        } else {
            Overlay::Inventory
        };
        self.ui.pending_sell_all = false;
    }

    pub fn toggle_help(&mut self) {
        self.ui.overlay = if self.ui.overlay == Overlay::Help {
            Overlay::None
        } else {
            Overlay::Help
        };
        self.ui.pending_sell_all = false;
    }

    pub fn close_overlay(&mut self) {
        self.ui.overlay = Overlay::None;
        self.ui.pending_sell_all = false;
    }

    // ------------------------------------------------------------------
    // Shop
    // ------------------------------------------------------------------

    pub fn shop_entries(&self) -> Vec<ShopEntry> {
        let mut entries = Vec::new();

        for crop in CropId::ALL {
            let def = crop.def();
            entries.push(ShopEntry {
                action: ShopAction::Seed(crop),
                name: format!("{} Seeds", def.name),
                description: format!(
                    "{}s · ${} · {}-{} yield",
                    def.grow_secs as u32, def.sell_price, def.yield_min, def.yield_max
                ),
                price: def.seed_price,
                sold_out: false,
            });
        }

        for id in AnimalId::ALL {
            let def = id.def();
            entries.push(ShopEntry {
                action: ShopAction::Animal(id),
                name: def.name.to_string(),
                description: def.ability_description(),
                price: def.price,
                sold_out: self.animals.len() >= MAX_ANIMALS,
            });
        }

        let truck_price = VehicleKind::DeliveryTruck.def().price;
        entries.push(ShopEntry {
            action: ShopAction::TruckUpgrade,
            name: "Delivery Truck".to_string(),
            description: "Upgrade to 80 cargo slots · slower but roomy".to_string(),
            price: truck_price,
            sold_out: self.vehicle.kind == VehicleKind::DeliveryTruck,
        });

        let can_price = CAN_UPGRADE_BASE_PRICE * (self.can.upgrades + 1);
        entries.push(ShopEntry {
            action: ShopAction::CanUpgrade,
            name: "Watering Can Upgrade".to_string(),
            description: format!("+{} water capacity", CAN_UPGRADE_AMOUNT),
            price: can_price,
            sold_out: self.can.upgrades >= 5,
        });

        entries
    }

    pub fn apply_shop_action(&mut self, action: ShopAction) {
        let entries = self.shop_entries();
        let Some(entry) = entries.iter().find(|entry| entry.action == action) else {
            return;
        };
        if entry.sold_out {
            self.toast("That item is not available.", (220, 190, 150));
            return;
        }
        if self.money < entry.price {
            self.toast(
                format!("Not enough money (need {}).", entry.price),
                (235, 150, 130),
            );
            return;
        }
        let price = entry.price;

        match action {
            ShopAction::Seed(crop) => {
                self.money -= price;
                let item = ItemId::seed_for(crop);
                self.inventory.add(item, 1);
                self.toast(
                    format!("Bought {} for {}.", item.name(), price),
                    (200, 225, 160),
                );
            }
            ShopAction::Animal(id) => {
                if self.animals.len() >= MAX_ANIMALS {
                    self.toast("The pen is full.", (230, 190, 140));
                    return;
                }
                self.money -= price;
                let index = self.animals.len();
                let pos = animals::spawn_point(index, &mut self.rng);
                self.animals.push(Animal::new(id, pos));
                self.toast(
                    format!(
                        "Bought a {}. {}",
                        id.def().name,
                        id.def().ability_description()
                    ),
                    (200, 225, 160),
                );
            }
            ShopAction::TruckUpgrade => {
                self.money -= price;
                self.vehicle.upgrade(VehicleKind::DeliveryTruck);
                self.toast("Delivery truck unlocked! 80 cargo slots.", (200, 225, 160));
            }
            ShopAction::CanUpgrade => {
                self.money -= price;
                let level = self.can.upgrades + 1;
                self.can.upgrade(CAN_UPGRADE_AMOUNT, level);
                self.toast(
                    format!("Watering can upgraded to {}.", self.can.capacity),
                    (200, 225, 160),
                );
            }
        }
    }

    // ------------------------------------------------------------------
    // Storage
    // ------------------------------------------------------------------

    pub fn deposit_all_produce(&mut self) -> u32 {
        let produce = self.inventory.produce();
        let mut moved = 0;
        for (item, qty) in produce {
            if self.inventory.remove(item, qty) {
                self.storage.add(item, qty);
                moved += qty;
            }
        }
        if moved > 0 {
            if self.held_crop.is_some_and(|item| self.inventory.count(item) == 0) {
                self.held_crop = None;
            }
            self.toast(
                format!("Stored {moved} harvested items in the barn."),
                (210, 225, 170),
            );
        } else {
            self.toast("You have no harvested crops to store.", (220, 200, 160));
        }
        moved
    }

    pub fn load_truck_from_storage(&mut self) -> u32 {
        let barn = tile_center(STORAGE_POINT.0, STORAGE_POINT.1);
        if self.vehicle.vec().distance(barn) > 260.0 {
            self.toast(
                "Park the truck beside the barn before loading.",
                (235, 170, 140),
            );
            return 0;
        }
        let mut moved = 0;
        for (item, qty) in self.storage.produce() {
            if self.vehicle.cargo_remaining() == 0 {
                break;
            }
            let added = self.vehicle.add_cargo(item, qty);
            if added > 0 {
                self.storage.remove(item, added);
                moved += added;
            }
        }
        if moved > 0 {
            self.toast(
                format!(
                    "Loaded {moved} items into the truck ({}/{}).",
                    self.vehicle.cargo_used(),
                    self.vehicle.capacity()
                ),
                (210, 225, 170),
            );
        } else {
            self.toast("Nothing to load (or the truck is full).", (220, 200, 160));
        }
        moved
    }

    pub fn unload_truck_to_storage(&mut self) -> u32 {
        let barn = tile_center(STORAGE_POINT.0, STORAGE_POINT.1);
        if self.vehicle.vec().distance(barn) > 260.0 {
            self.toast(
                "Park the truck beside the barn before unloading.",
                (235, 170, 140),
            );
            return 0;
        }
        let cargo = self.vehicle.cargo.take_all();
        let mut moved = 0;
        for (item, qty) in cargo {
            self.storage.add(item, qty);
            moved += qty;
        }
        if moved > 0 {
            self.toast(
                format!("Unloaded {moved} items into the barn."),
                (210, 225, 170),
            );
        }
        moved
    }

    // ------------------------------------------------------------------
    // Marketplace
    // ------------------------------------------------------------------

    pub fn market_items(&self) -> Vec<(ItemId, u32)> {
        self.vehicle.cargo.produce()
    }

    pub fn market_price(&self, item: ItemId) -> u32 {
        item.sell_price()
    }

    pub fn market_total(&self) -> u32 {
        self.market_items()
            .iter()
            .map(|(item, qty)| self.market_price(*item) * *qty)
            .sum()
    }

    pub fn sell_one(&mut self, item: ItemId) -> u32 {
        if self.vehicle.remove_cargo(item, 1) {
            let price = self.market_price(item);
            self.money += price;
            self.toast(
                format!("Sold 1 {} for ${}.", item.name(), price),
                (235, 225, 140),
            );
            price
        } else {
            self.toast("That item is not in the truck.", (220, 190, 160));
            0
        }
    }

    pub fn sell_all(&mut self) -> u32 {
        let items = self.market_items();
        if items.is_empty() {
            self.toast("The truck cargo is empty.", (220, 190, 160));
            return 0;
        }
        let mut total = 0;
        let mut count = 0;
        for (item, qty) in items {
            if self.vehicle.remove_cargo(item, qty) {
                total += self.market_price(item) * qty;
                count += qty;
            }
        }
        self.money += total;
        self.ui.pending_sell_all = false;
        self.toast(format!("Sold {count} items for ${total}."), (240, 225, 130));
        total
    }

    // ------------------------------------------------------------------
    // Messages
    // ------------------------------------------------------------------

    pub fn toast(&mut self, text: impl Into<String>, color: (u8, u8, u8)) {
        self.messages.push(Toast::new(text, color));
        if self.messages.len() > 6 {
            self.messages.remove(0);
        }
    }

    // ------------------------------------------------------------------
    // Save / load
    // ------------------------------------------------------------------

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|err| err.to_string())
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let mut game: Self = serde_json::from_str(text).map_err(|err| err.to_string())?;
        game.ui = UiState::default();
        game.ui.camera = game.active_pos();
        game.messages.clear();
        if game.next_pest_in <= 0.0 {
            game.next_pest_in = default_pest_delay();
        }
        if game.next_robber_in <= 0.0 {
            game.next_robber_in = default_robber_delay();
        }
        game.autosave_in = AUTOSAVE_SECS;
        game.autosave_due = false;
        Ok(game)
    }

    pub fn save(&self) -> Result<(), String> {
        let text = self.to_json()?;
        std::fs::write(SAVE_FILE, text).map_err(|err| err.to_string())
    }

    pub fn load() -> Result<Self, String> {
        let text = std::fs::read_to_string(SAVE_FILE).map_err(|err| err.to_string())?;
        Self::from_json(&text)
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience for the renderer: the direction index used by sprite sheets.
pub fn dir_index(dir: Dir) -> usize {
    dir.index()
}
