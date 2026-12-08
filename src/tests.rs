//! Headless mechanic tests. Macroquad only supplies `Vec2` here, so the whole
//! gameplay simulation can be exercised without opening a window.

use macroquad::prelude::Vec2;

use crate::animals::{self, Animal, AnimalState, PetOutcome};
use crate::config::*;
use crate::data::layout::{
    FARM_MAX_X, FARM_MAX_Y, FARM_MIN_X, FARM_MIN_Y, GATE_MIN_X, GATE_POINT, GATE_Y, MARKET_POINT,
    PEN_MIN_X, STORAGE_POINT,
};
use crate::data::{AnimalId, CropId, ItemId, VehicleKind};
use crate::economy::ShopAction;
use crate::farming::{Plot, WateringCan};
use crate::game::{Game, Overlay};
use crate::input::{Dir, HOTBAR_SLOTS, InputState};
use crate::pests::PestKind;
use crate::rng::Rng;
use crate::world::{GameClock, World, tile_center};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.001
}

// ---------------------------------------------------------------------------
// Farming
// ---------------------------------------------------------------------------

#[test]
fn crop_grows_only_while_watered() {
    let mut plot = Plot::new(0, 0);
    assert!(plot.till());
    assert!(plot.plant(CropId::Wheat));
    assert!(!plot.is_watered());

    // Dry soil: no growth at all.
    plot.update(10.0, 1.0);
    assert_eq!(plot.growth, 0.0);

    plot.water();
    assert!(plot.is_watered());
    plot.update(5.0, 1.0);
    assert!(near(plot.growth, 5.0));
    assert!(near(
        plot.water_remaining,
        CropId::Wheat.def().water_secs - 5.0
    ));
}

#[test]
fn growth_stops_exactly_when_moisture_runs_out() {
    let mut plot = Plot::new(0, 0);
    plot.till();
    plot.plant(CropId::Wheat);
    plot.water();
    plot.water_remaining = 2.0;

    // Only two seconds of this five second frame were watered.
    plot.update(5.0, 1.0);
    assert!(near(plot.growth, 2.0));
    assert_eq!(plot.water_remaining, 0.0);

    plot.update(30.0, 1.0);
    assert!(near(plot.growth, 2.0), "dry growth must stay paused");
}

#[test]
fn one_crop_per_plot_and_watering_is_per_plot() {
    let mut a = Plot::new(0, 0);
    let mut b = Plot::new(1, 0);
    assert!(!a.plant(CropId::Wheat), "must till before planting");
    a.till();
    assert!(a.plant(CropId::Wheat));
    assert!(!a.plant(CropId::Carrot), "a plot holds exactly one crop");

    assert!(a.water());
    assert!(!b.is_watered(), "watering one plot must not touch another");
    assert!(!b.water(), "empty plots cannot be watered");
}

#[test]
fn harvest_clears_the_crop_and_applies_yield_bonus() {
    let mut rng = Rng::new(12345);
    let mut plot = Plot::new(0, 0);
    plot.till();
    plot.plant(CropId::Wheat);
    plot.growth = CropId::Wheat.def().grow_secs;
    assert!(plot.is_mature());

    let (item, qty) = plot
        .harvest(0.0, 0.0, &mut rng)
        .expect("mature crop harvests");
    assert_eq!(item, ItemId::Wheat);
    assert!(
        (CropId::Wheat.def().yield_min..=CropId::Wheat.def().yield_max).contains(&qty),
        "wheat yield {qty} should be inside 1..=3"
    );
    assert!(plot.crop.is_none());
    assert!(plot.tilled, "harvested beds stay tilled for replanting");

    // Same RNG seed with a 50% soil bonus boosts harvest yield.
    let mut base_plot = Plot::new(1, 0);
    base_plot.till();
    base_plot.plant(CropId::Tomato);
    base_plot.growth = CropId::Tomato.def().grow_secs;
    let (_, base_qty) = base_plot.harvest(0.0, 0.0, &mut Rng::new(777)).unwrap();

    let mut boosted = Plot::new(1, 0);
    boosted.till();
    boosted.plant(CropId::Tomato);
    boosted.growth = CropId::Tomato.def().grow_secs;
    let (_, boosted_qty) = boosted.harvest(0.5, 0.0, &mut Rng::new(777)).unwrap();
    assert!(boosted_qty > base_qty);
}

#[test]
fn yield_qty_is_random_within_crop_range() {
    let mut rng = Rng::new(98765);
    let mut wheat_qtys = Vec::new();
    for _ in 0..40 {
        let mut plot = Plot::new(0, 0);
        plot.till();
        plot.plant(CropId::Wheat);
        plot.growth = CropId::Wheat.def().grow_secs;
        let (_, qty) = plot.harvest(0.0, 0.0, &mut rng).unwrap();
        assert!((1..=3).contains(&qty));
        wheat_qtys.push(qty);
    }
    assert!(wheat_qtys.contains(&1) && wheat_qtys.contains(&3));

    let mut tomato_qtys = Vec::new();
    for _ in 0..50 {
        let mut plot = Plot::new(0, 0);
        plot.till();
        plot.plant(CropId::Tomato);
        plot.growth = CropId::Tomato.def().grow_secs;
        let (_, qty) = plot.harvest(0.0, 0.0, &mut rng).unwrap();
        assert!((3..=6).contains(&qty));
        tomato_qtys.push(qty);
    }
    assert!(tomato_qtys.contains(&3) && tomato_qtys.contains(&6));
}

#[test]
fn watering_can_fills_consumes_and_upgrades() {
    let mut can = WateringCan::new(10);
    assert!(!can.is_empty());
    assert!(can.consume(4));
    assert_eq!(can.water, 6);
    can.fill();
    assert_eq!(can.water, 10);
    can.upgrade(5, 1);
    assert_eq!(can.capacity, 15);
    assert_eq!(can.water, 15);
    assert_eq!(can.upgrades, 1);
    assert!(!can.consume(99));
}

// ---------------------------------------------------------------------------
// Animals & passives
// ---------------------------------------------------------------------------

#[test]
fn animal_passives_aggregate_and_respect_radius() {
    let mut rng = Rng::new(42);
    let pos = Vec2::new(100.0, 100.0);
    let cow = Animal::new(AnimalId::Cow, pos);
    let carabao = Animal::new(AnimalId::Carabao, pos);
    let dog = Animal::new(AnimalId::Dog, pos);
    let cat = Animal::new(AnimalId::Cat, pos);
    let goat = Animal::new(AnimalId::Goat, pos);
    let mut nearby = vec![cow, carabao, dog, cat, goat];
    // Passives only apply after petting activates them.
    for animal in &mut nearby {
        assert!(matches!(animal.pet(&mut rng), PetOutcome::Activated(_)));
    }

    let effect = animals::effects_at(&nearby, pos + Vec2::new(30.0, 0.0));
    assert!(near(effect.growth_mult, 1.15));
    assert!(near(effect.yield_bonus, 0.20));
    assert!(near(effect.guardian, 1.0));
    assert!(near(effect.pest_control, 1.0));
    assert!(near(effect.mutation_chance, 0.35));

    let far = animals::effects_at(&nearby, pos + Vec2::new(600.0, 0.0));
    assert!(near(far.growth_mult, 1.0));
    assert_eq!(far.yield_bonus, 0.0);
    assert_eq!(far.guardian, 0.0);
    assert_eq!(far.pest_control, 0.0);
    assert_eq!(far.mutation_chance, 0.0);
}

#[test]
fn duplicate_growth_bonuses_stack_up_to_the_cap() {
    let mut rng = Rng::new(99);
    let pos = Vec2::new(0.0, 0.0);
    let mut cows = vec![
        Animal::new(AnimalId::Cow, pos),
        Animal::new(AnimalId::Cow, pos),
    ];
    for cow in &mut cows {
        cow.pet(&mut rng);
    }
    let effect = animals::effects_at(&cows, pos);
    assert!(near(effect.growth_mult, 1.30));

    let mut many: Vec<_> = (0..6).map(|_| Animal::new(AnimalId::Cow, pos)).collect();
    for cow in &mut many {
        cow.pet(&mut rng);
    }
    assert!(near(animals::effects_at(&many, pos).growth_mult, 1.4));
}

#[test]
fn petting_many_times_triggers_passive_once_for_random_1_to_5_minutes() {
    let mut rng = Rng::new(7);
    let mut cow = Animal::new(AnimalId::Cow, Vec2::ZERO);
    assert!(!cow.is_passive_active());

    let first_dur = match cow.pet(&mut rng) {
        PetOutcome::Activated(d) => d,
        other => panic!("expected activation, got {other:?}"),
    };
    assert!(
        (ANIMAL_PASSIVE_MIN_SECS..=ANIMAL_PASSIVE_MAX_SECS).contains(&first_dur),
        "passive duration {first_dur} must be in 60..=300s"
    );
    assert!(cow.is_passive_active());

    // Petting many times raises happiness without re-triggering or extending the timer.
    for _ in 0..8 {
        let outcome = cow.pet(&mut rng);
        assert_eq!(outcome, PetOutcome::AlreadyActive(first_dur));
        assert!(near(cow.passive_timer, first_dur));
    }
    assert!(near(cow.happiness, 1.0));

    // Once the timer expires, a new pet can trigger a fresh 1-5m window.
    cow.passive_timer = 0.0;
    assert!(!cow.is_passive_active());
    assert!(matches!(cow.pet(&mut rng), PetOutcome::Activated(_)));
}

#[test]
fn animals_must_be_fed_chosen_crops_from_backpack_to_keep_passive() {
    let mut game = Game::new();
    let world = World::new();
    let pos = game.player.vec();
    let mut cow = Animal::new(AnimalId::Cow, pos);
    cow.pet(&mut game.rng);
    assert!(cow.is_passive_active());

    // Draining hunger to zero disables the passive and blocks petting activation.
    cow.hunger = 0.001;
    let starved = cow.update(1.0, &world, &mut game.rng);
    assert!(starved);
    assert_eq!(cow.hunger, 0.0);
    assert!(!cow.is_passive_active());
    assert_eq!(cow.pet(&mut game.rng), PetOutcome::Starving);

    // Player chooses Carrot (instead of Wheat) in Backpack slot 9 to feed.
    game.animals.push(cow);
    game.inventory.add(ItemId::Wheat, 2);
    game.inventory.add(ItemId::Carrot, 1);
    game.next_pest_in = 999.0;
    game.next_robber_in = 999.0;

    assert!(game.active_feed_crop().is_none(), "slot 9 starts blank");
    game.select_feed_crop(Some(ItemId::Carrot));
    assert_eq!(game.ui.hotbar, HOTBAR_SLOTS - 1);
    assert_eq!(game.active_feed_crop(), Some(ItemId::Carrot));

    let interact = InputState {
        interact: true,
        ..InputState::none()
    };
    game.update(0.016, &interact);
    assert_eq!(game.inventory.count(ItemId::Carrot), 0);
    assert_eq!(
        game.inventory.count(ItemId::Wheat),
        2,
        "only the chosen Carrot should be fed"
    );
    assert!(
        game.active_feed_crop().is_none(),
        "slot 9 returns to blank once the chosen crop runs out"
    );
    assert!(game.animals[0].hunger > 0.5);
    assert!(
        !game.animals[0].is_passive_active(),
        "feeding restores hunger; petting activates passive"
    );

    // Next interaction pets it (slot 9 is now blank) and activates passive.
    game.update(0.016, &interact);
    assert!(game.animals[0].is_passive_active());
}

#[test]
fn goat_mutation_produces_higher_value_golden_crops() {
    let mut game = Game::new();
    let plot_pos = game.plots[0].center();
    game.plots[0].till();
    game.plots[0].plant(CropId::Wheat);
    game.plots[0].growth = CropId::Wheat.def().grow_secs;

    let mut goat = Animal::new(AnimalId::Goat, plot_pos);
    goat.pet(&mut game.rng);
    game.animals.push(goat);

    let effect = animals::effects_at(&game.animals, plot_pos);
    assert!(effect.mutation_chance > 0.0);

    // Deterministic check: 100% mutation chance produces a Golden crop worth mutant_multiplierx.
    let mut rng = Rng::new(11);
    let (item, _) = game.plots[0]
        .harvest(effect.yield_bonus, 1.0, &mut rng)
        .unwrap();
    assert_eq!(item, ItemId::GoldenWheat);
    assert!(item.is_golden());
    assert_eq!(
        item.sell_price(),
        ItemId::Wheat.sell_price() * CropId::Wheat.def().mutant_multiplier
    );
}

#[test]
fn dog_chases_robbers_and_cat_chases_pests() {
    // 1. Active dog chases off crop robbers from across the farm.
    let mut dog_game = Game::new();
    dog_game.plots[0].till();
    dog_game.plots[0].plant(CropId::Wheat);
    let plot_center = dog_game.plots[0].center();
    let mut dog = Animal::new(AnimalId::Dog, plot_center + Vec2::new(220.0, 0.0));
    dog.pet(&mut dog_game.rng);
    dog_game.animals.push(dog);
    dog_game.next_pest_in = 999.0;
    dog_game.next_robber_in = 0.01;
    dog_game.update(0.02, &InputState::none());
    assert_eq!(dog_game.pests.len(), 1);
    assert_eq!(dog_game.pests[0].kind, PestKind::Robber);

    // Dog sprints to chase the robber off before ROBBER_HEIST_SECS expires.
    for _ in 0..35 {
        dog_game.update(0.1, &InputState::none());
    }
    assert!(dog_game.pests.is_empty(), "dog should catch and chase the robber");
    assert_eq!(dog_game.plots[0].crop, Some(CropId::Wheat));

    // 2. Dog does NOT chase crows/rats; Cat chases pests!
    let mut cat_game = Game::new();
    cat_game.plots[0].till();
    cat_game.plots[0].plant(CropId::Wheat);
    cat_game.plots[0].growth = 5.0;
    let mut dog_only = Animal::new(AnimalId::Dog, plot_center + Vec2::new(100.0, 0.0));
    dog_only.pet(&mut cat_game.rng);
    cat_game.animals.push(dog_only);
    cat_game.next_pest_in = 0.01;
    cat_game.next_robber_in = 999.0;
    cat_game.update(0.02, &InputState::none());
    assert_eq!(cat_game.pests.len(), 1);
    assert_ne!(cat_game.animals[0].state, AnimalState::Chasing);

    // Add an active cat -> cat chases and stops the pest.
    let mut cat = Animal::new(AnimalId::Cat, plot_center + Vec2::new(180.0, 0.0));
    cat.pet(&mut cat_game.rng);
    cat_game.animals.push(cat);
    for _ in 0..30 {
        cat_game.update(0.1, &InputState::none());
    }
    assert!(cat_game.pests.is_empty(), "cat should chase and stop the pest");
    assert!(near(cat_game.plots[0].growth, 5.0));

    // 3. Unguarded crop: robber steals the plant if left alone.
    let mut unguarded = Game::new();
    unguarded.plots[0].till();
    unguarded.plots[0].plant(CropId::Carrot);
    unguarded.next_pest_in = 999.0;
    unguarded.next_robber_in = 0.01;
    unguarded.update(0.02, &InputState::none());
    assert_eq!(unguarded.pests.len(), 1);
    assert_eq!(unguarded.pests[0].kind, PestKind::Robber);

    for _ in 0..80 {
        unguarded.update(0.1, &InputState::none());
    }
    assert!(unguarded.plots[0].crop.is_none());
    assert!(unguarded.pests.is_empty());

    // 4. Player can chase a robber away before the heist completes.
    let mut chased = Game::new();
    chased.plots[0].till();
    chased.plots[0].plant(CropId::Potato);
    let plot_center = chased.plots[0].center();
    chased.player.set_vec(plot_center);
    chased.next_pest_in = 999.0;
    chased.next_robber_in = 0.01;
    chased.update(0.02, &InputState::none());
    assert_eq!(chased.pests.len(), 1);
    chased.update(
        0.016,
        &InputState {
            interact: true,
            ..InputState::none()
        },
    );
    assert!(chased.pests.is_empty());
    assert_eq!(chased.plots[0].crop, Some(CropId::Potato));
}

#[test]
fn animals_can_roam_the_entire_farm() {
    let world = World::new();
    let mut rng = Rng::new(31415);
    let mut cow = Animal::new(AnimalId::Cow, Vec2::new(31.0 * TILE, 16.0 * TILE));
    let mut left_pen = false;
    for _ in 0..1200 {
        cow.update(0.1, &world, &mut rng);
        let pos = cow.vec();
        assert!(
            pos.x >= FARM_MIN_X as f32 * TILE
                && pos.x <= (FARM_MAX_X + 1) as f32 * TILE
                && pos.y >= FARM_MIN_Y as f32 * TILE
                && pos.y <= (FARM_MAX_Y + 1) as f32 * TILE,
            "animal must stay inside the farm bounds"
        );
        if pos.x < PEN_MIN_X as f32 * TILE - 16.0 {
            left_pen = true;
        }
    }
    assert!(left_pen, "animals should be able to roam outside the pen onto the farm");
}

#[test]
fn pests_damage_an_unguarded_crop() {
    let mut game = Game::new();
    game.plots
        .iter_mut()
        .for_each(|plot| *plot = Plot::new(plot.col, plot.row));
    game.plots[0].till();
    game.plots[0].plant(CropId::Wheat);
    game.plots[0].growth = 10.0;
    game.plots[0].water_remaining = 0.0;

    game.next_pest_in = 0.01;
    game.next_robber_in = 999.0;
    game.update(0.02, &InputState::none());
    assert_eq!(game.pests.len(), 1, "a raid should leave a visible pest");

    // Advance past PEST_RAID_SECS so the unguarded pest nibbles the crop.
    for _ in 0..55 {
        game.update(0.1, &InputState::none());
    }
    assert!(
        game.plots[0].growth < 10.0,
        "pest damage sets the crop back"
    );
}

#[test]
fn owner_can_shoo_pests_by_interacting() {
    let mut game = Game::new();
    let pos = Vec2::new(400.0, 400.0);
    game.player.set_vec(pos);
    game.player.in_vehicle = false;
    game.pests.push(crate::pests::Pest::new(
        [pos.x, pos.y],
        crate::pests::PestKind::Crow,
    ));
    game.next_pest_in = 999.0;

    let input = InputState {
        interact: true,
        ..InputState::none()
    };
    game.update(0.016, &input);

    assert!(game.pests.is_empty(), "interacting should remove the pest");
    assert!(
        game.messages.iter().any(|m| m.text.contains("crow")),
        "the owner should be told the crow was shooed away"
    );
}

// ---------------------------------------------------------------------------
// Economy, storage and market
// ---------------------------------------------------------------------------

#[test]
fn inventory_stacks_removes_and_filters_produce() {
    let mut inventory = crate::economy::Inventory::new();
    inventory.add(ItemId::WheatSeed, 3);
    inventory.add(ItemId::Wheat, 2);
    inventory.add(ItemId::Wheat, 4);
    assert_eq!(inventory.count(ItemId::Wheat), 6);
    assert!(inventory.remove(ItemId::Wheat, 6));
    assert_eq!(inventory.count(ItemId::Wheat), 0);
    assert!(!inventory.remove(ItemId::Wheat, 1));

    inventory.add(ItemId::Carrot, 2);
    assert_eq!(inventory.produce(), vec![(ItemId::Carrot, 2)]);
    assert_eq!(inventory.seeds(), vec![(ItemId::WheatSeed, 3)]);
    assert!(inventory.take_all().len() == 2);
    assert!(inventory.is_empty());
}

#[test]
fn shop_purchases_deduct_money_and_deliver_goods() {
    let mut game = Game::new();
    game.money = 3_000;
    let money = game.money;
    game.apply_shop_action(ShopAction::Seed(CropId::Carrot));
    assert_eq!(game.money, money - CropId::Carrot.def().seed_price);
    assert_eq!(game.inventory.count(ItemId::CarrotSeed), 1);

    let money = game.money;
    game.apply_shop_action(ShopAction::Animal(AnimalId::Dog));
    assert_eq!(game.money, money - AnimalId::Dog.def().price);
    assert_eq!(game.animals.len(), 1);
    assert_eq!(game.animals[0].id, AnimalId::Dog);

    let money = game.money;
    game.apply_shop_action(ShopAction::Animal(AnimalId::Goat));
    assert_eq!(game.money, money - AnimalId::Goat.def().price);
    assert_eq!(game.animals.len(), 2);
    assert_eq!(game.animals[1].id, AnimalId::Goat);

    game.money = 0;
    let animals = game.animals.len();
    game.apply_shop_action(ShopAction::Animal(AnimalId::Cat));
    assert_eq!(game.animals.len(), animals, "cannot buy without money");
}

#[test]
fn truck_upgrade_and_can_upgrade_work() {
    let mut game = Game::new();
    game.money = 5_000;
    game.apply_shop_action(ShopAction::TruckUpgrade);
    assert_eq!(game.vehicle.kind, VehicleKind::DeliveryTruck);
    assert_eq!(game.vehicle.capacity(), 80);

    let capacity = game.can.capacity;
    game.apply_shop_action(ShopAction::CanUpgrade);
    assert_eq!(game.can.capacity, capacity + CAN_UPGRADE_AMOUNT);
    assert_eq!(game.can.water, game.can.capacity);
}

#[test]
fn storage_deposit_and_truck_loading_requires_proximity() {
    let mut game = Game::new();
    game.inventory.add(ItemId::Wheat, 5);
    assert_eq!(game.deposit_all_produce(), 5);
    assert_eq!(game.storage.count(ItemId::Wheat), 5);
    assert_eq!(game.inventory.count(ItemId::Wheat), 0);

    // Far away: loading must be refused.
    game.vehicle.set_vec(Vec2::new(0.0, 0.0));
    assert_eq!(game.load_truck_from_storage(), 0);
    assert_eq!(game.storage.count(ItemId::Wheat), 5);

    // Beside the barn: cargo moves into the truck.
    let barn = tile_center(STORAGE_POINT.0, STORAGE_POINT.1);
    game.vehicle.set_vec(barn + Vec2::new(20.0, 0.0));
    assert_eq!(game.load_truck_from_storage(), 5);
    assert_eq!(game.storage.count(ItemId::Wheat), 0);
    assert_eq!(game.vehicle.cargo.count(ItemId::Wheat), 5);

    // And back again.
    assert_eq!(game.unload_truck_to_storage(), 5);
    assert_eq!(game.storage.count(ItemId::Wheat), 5);
    assert_eq!(game.vehicle.cargo.count(ItemId::Wheat), 0);
}

#[test]
fn vehicle_cargo_respects_capacity() {
    let mut game = Game::new();
    let capacity = game.vehicle.capacity();
    let added = game.vehicle.add_cargo(ItemId::Wheat, capacity + 50);
    assert_eq!(added, capacity);
    assert_eq!(game.vehicle.cargo_remaining(), 0);
    assert_eq!(game.vehicle.add_cargo(ItemId::Wheat, 4), 0);
}

#[test]
fn market_sales_use_truck_cargo_only() {
    let mut game = Game::new();
    game.inventory.add(ItemId::Wheat, 4);
    game.vehicle.add_cargo(ItemId::Wheat, 2);
    assert_eq!(game.market_items(), vec![(ItemId::Wheat, 2)]);

    let money = game.money;
    let total = game.sell_all();
    assert_eq!(total, ItemId::Wheat.sell_price() * 2);
    assert_eq!(game.money, money + total);
    assert!(game.market_items().is_empty());
    assert_eq!(
        game.inventory.count(ItemId::Wheat),
        4,
        "backpack is untouched"
    );
}

// ---------------------------------------------------------------------------
// World, gate and clock
// ---------------------------------------------------------------------------

#[test]
fn gate_blocks_and_then_allows_passage() {
    let mut world = World::new();
    assert!(!world.gate_open);
    assert!(world.is_solid_tile(GATE_MIN_X, GATE_Y));

    let start = Vec2::new((GATE_MIN_X + 1) as f32 * TILE, GATE_Y as f32 * TILE - 12.0);
    let mut blocked = start;
    for _ in 0..10 {
        world.move_box(&mut blocked, Vec2::new(0.0, 20.0), 9.0);
    }
    assert!(blocked.y <= start.y, "closed gate must block movement");

    world.toggle_gate();
    assert!(world.gate_open);
    assert!(!world.is_solid_tile(GATE_MIN_X, GATE_Y));
    let mut open = start;
    for _ in 0..10 {
        world.move_box(&mut open, Vec2::new(0.0, 20.0), 9.0);
    }
    assert!(open.y > start.y, "open gate must allow movement");
}

#[test]
fn fence_ring_is_solid_and_gate_centre_is_correct() {
    let world = World::new();
    assert!(world.is_solid_tile(
        crate::data::layout::FENCE_MIN_X,
        crate::data::layout::FENCE_MIN_Y
    ));
    assert!(!world.is_solid_tile(GATE_MIN_X + 1, GATE_Y + 1));
    let centre = tile_center(GATE_POINT.0, GATE_POINT.1);
    assert_eq!(centre, Vec2::new(21.5 * TILE, 35.5 * TILE));
}

#[test]
fn day_night_alpha_follows_the_clock() {
    let mut clock = GameClock::new();
    clock.time = DAY_LENGTH_SECS * 12.0 / 24.0;
    assert_eq!(clock.night_alpha(), 0.0);
    clock.time = DAY_LENGTH_SECS * 0.0;
    assert!(clock.night_alpha() > 0.4);
    clock.time = DAY_LENGTH_SECS * 20.0 / 24.0;
    assert!(clock.night_alpha() > 0.0 && clock.night_alpha() < 0.5);
}

// ---------------------------------------------------------------------------
// Save / load and vehicles
// ---------------------------------------------------------------------------

#[test]
fn save_round_trip_preserves_gameplay_state() {
    let mut game = Game::new();
    game.money = 777;
    game.player.set_vec(Vec2::new(500.0, 600.0));
    game.plots[0].till();
    game.plots[0].plant(CropId::Corn);
    game.plots[0].growth = 12.5;
    game.plots[0].water_remaining = 9.0;
    game.vehicle.add_cargo(ItemId::Wheat, 3);
    game.animals
        .push(Animal::new(AnimalId::Cow, Vec2::new(100.0, 100.0)));
    game.clock.day = 4;

    let json = game.to_json().expect("serialise");
    let loaded = Game::from_json(&json).expect("deserialise");

    assert_eq!(loaded.money, 777);
    assert_eq!(loaded.plots[0].crop, Some(CropId::Corn));
    assert!(near(loaded.plots[0].growth, 12.5));
    assert!(near(loaded.plots[0].water_remaining, 9.0));
    assert_eq!(loaded.vehicle.cargo.count(ItemId::Wheat), 3);
    assert_eq!(loaded.animals.len(), 1);
    assert_eq!(loaded.clock.day, 4);
    assert_eq!(loaded.ui.overlay, Overlay::None);
    assert!(loaded.messages.is_empty());
}

#[test]
fn vehicle_drives_directionally_and_stops_at_solid_tiles() {
    let world = World::new();
    let mut vehicle = crate::vehicle::Vehicle::new(VehicleKind::Pickup, 10.0, 10.0, true);
    let start = vehicle.vec();
    vehicle.drive(&world, Vec2::new(1.0, 0.0), 0.1);
    assert!(vehicle.vec().x > start.x);
    assert_eq!(vehicle.facing, Dir::East);
    vehicle.drive(&world, Vec2::new(0.0, -1.0), 0.1);
    assert_eq!(vehicle.facing, Dir::North);

    // Drive north into the farm's top fence for a long time; the box must stay
    // inside the world rather than tunnelling through.
    for _ in 0..200 {
        vehicle.drive(&world, Vec2::new(0.0, -1.0), 0.05);
    }
    let pos = vehicle.vec();
    assert!(world.in_bounds((pos.x / TILE) as i32, (pos.y / TILE) as i32));
}

#[test]
fn q_exits_the_vehicle() {
    let mut game = Game::new();
    game.player.in_vehicle = true;
    game.player.set_vec(game.vehicle.vec());

    let input = InputState {
        exit_vehicle: true,
        ..InputState::none()
    };
    game.update(0.016, &input);

    assert!(!game.player.in_vehicle, "Q should get the driver out");
}

#[test]
fn market_point_is_outside_the_farm_fence() {
    assert!(MARKET_POINT.0 > crate::data::layout::FENCE_MAX_X as f32);
    assert!(MARKET_POINT.1 > crate::data::layout::FENCE_MAX_Y as f32);
}

#[test]
fn autosave_triggers_every_minute() {
    let mut game = Game::new();
    assert!(!game.take_autosave_due());

    // 59.9s is not yet due.
    for _ in 0..599 {
        game.update(0.1, &InputState::none());
    }
    assert!(!game.take_autosave_due());

    // Crossing 60.0s marks autosave due once until consumed.
    game.update(0.1, &InputState::none());
    game.update(0.1, &InputState::none());
    assert!(game.take_autosave_due());
    assert!(!game.take_autosave_due());
}
