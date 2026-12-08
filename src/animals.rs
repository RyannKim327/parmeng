use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};

use crate::config::*;
use crate::data::layout::{
    FARM_MAX_X, FARM_MAX_Y, FARM_MIN_X, FARM_MIN_Y, PEN_MAX_X, PEN_MAX_Y, PEN_MIN_X, PEN_MIN_Y,
};
use crate::data::{AnimalId, Passive};
use crate::rng::Rng;
use crate::world::World;

const ANIMAL_RADIUS: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PetOutcome {
    /// Passive just activated for a random 1-5 minute window.
    Activated(f32),
    /// Passive was already active; happiness increased without re-triggering.
    AlreadyActive(f32),
    /// Animal is out of food and must be fed before its passive can work.
    Starving,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnimalState {
    Idle,
    Grazing,
    Walking,
    Sleeping,
    Chasing,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Animal {
    pub id: AnimalId,
    pub pos: [f32; 2],
    pub target: [f32; 2],
    pub state: AnimalState,
    pub timer: f32,
    pub anim_time: f32,
    pub facing_left: bool,
    /// 0..1, raised by petting. Purely flavour for now.
    pub happiness: f32,
    /// Seconds left on the passive activated by petting. Zero means idle.
    #[serde(default)]
    pub passive_timer: f32,
    /// 0..1; animals must be fed crops to keep their passive working.
    #[serde(default = "default_hunger")]
    pub hunger: f32,
}

fn default_hunger() -> f32 {
    1.0
}

impl Animal {
    pub fn new(id: AnimalId, pos: Vec2) -> Self {
        Self {
            id,
            pos: [pos.x, pos.y],
            target: [pos.x, pos.y],
            state: AnimalState::Idle,
            timer: 1.5,
            anim_time: 0.0,
            facing_left: false,
            happiness: 0.6,
            passive_timer: 0.0,
            hunger: 1.0,
        }
    }

    pub fn vec(&self) -> Vec2 {
        Vec2::from(self.pos)
    }

    pub fn def(&self) -> &'static crate::data::AnimalDef {
        self.id.def()
    }

    /// Advances animation, farm-wide wandering/chasing, hunger, and passive timer.
    /// Returns `true` on the tick when hunger drops to zero.
    pub fn update(&mut self, dt: f32, world: &World, rng: &mut Rng) -> bool {
        self.anim_time += dt;
        self.timer -= dt;
        let def = self.def();

        if self.state != AnimalState::Chasing && self.timer <= 0.0 {
            match self.state {
                AnimalState::Walking => {
                    self.state = AnimalState::Idle;
                    self.timer = rng.range(0.7, 2.0);
                }
                _ => {
                    if rng.chance(0.65) {
                        let (min, max) = farm_bounds();
                        let mut chosen = None;
                        for _ in 0..8 {
                            let tx = rng.range(min.x, max.x);
                            let ty = rng.range(min.y, max.y);
                            let cand = Vec2::new(tx, ty);
                            if !world.aabb_solid(cand, ANIMAL_RADIUS) {
                                chosen = Some([tx, ty]);
                                break;
                            }
                        }
                        if let Some(target) = chosen {
                            self.target = target;
                            self.state = AnimalState::Walking;
                            self.timer = rng.range(2.5, 6.0);
                        } else {
                            self.state = AnimalState::Idle;
                            self.timer = rng.range(1.0, 2.5);
                        }
                    } else {
                        self.state = match rng.usize(3) {
                            0 => AnimalState::Grazing,
                            1 => AnimalState::Sleeping,
                            _ => AnimalState::Idle,
                        };
                        self.timer = rng.range(2.0, 4.5);
                    }
                }
            }
        }

        if matches!(self.state, AnimalState::Walking | AnimalState::Chasing) {
            let current = self.vec();
            let target = Vec2::from(self.target);
            let delta = target - current;
            let stop_dist = if self.state == AnimalState::Chasing {
                4.0
            } else {
                2.0
            };
            if delta.length() > stop_dist {
                let speed = if self.state == AnimalState::Chasing {
                    (def.speed * 3.5).max(120.0)
                } else {
                    def.speed
                };
                let step = delta.normalize() * speed * dt;
                let step = if step.length() > delta.length() {
                    delta
                } else {
                    step
                };
                let mut next = current;
                world.move_box(&mut next, step, ANIMAL_RADIUS);
                let (min, max) = farm_bounds();
                next.x = next.x.clamp(min.x, max.x);
                next.y = next.y.clamp(min.y, max.y);
                self.facing_left = step.x < -0.01 || (step.x.abs() < 0.01 && self.facing_left);
                let moved = next.distance(current);
                self.pos = [next.x, next.y];
                if self.state == AnimalState::Walking && moved < step.length() * 0.2 {
                    self.state = AnimalState::Idle;
                    self.timer = rng.range(0.5, 1.5);
                }
            } else if self.state == AnimalState::Walking {
                self.state = AnimalState::Grazing;
                self.timer = rng.range(1.0, 3.0);
            }
        }

        let prev_hunger = self.hunger;
        self.happiness = (self.happiness + dt * 0.001).min(1.0);
        self.hunger = (self.hunger - ANIMAL_HUNGER_DRAIN_PER_SEC * dt).max(0.0);
        self.passive_timer = (self.passive_timer - dt).max(0.0);
        if self.hunger <= 0.0 {
            self.passive_timer = 0.0;
        }
        prev_hunger > 0.0 && self.hunger <= 0.0
    }

    /// Petting always raises happiness. Once the passive is triggered for a
    /// random 1-5 minute window, further pets do not re-trigger or stack it.
    pub fn pet(&mut self, rng: &mut Rng) -> PetOutcome {
        self.happiness = (self.happiness + 0.1).min(1.0);
        if self.hunger <= 0.0 {
            self.passive_timer = 0.0;
            return PetOutcome::Starving;
        }
        if self.passive_timer > 0.0 {
            return PetOutcome::AlreadyActive(self.passive_timer);
        }
        let duration = rng.range(ANIMAL_PASSIVE_MIN_SECS, ANIMAL_PASSIVE_MAX_SECS);
        self.passive_timer = duration;
        PetOutcome::Activated(duration)
    }

    pub fn feed(&mut self, amount: f32) {
        self.hunger = (self.hunger + amount).clamp(0.0, 1.0);
    }

    pub fn is_passive_active(&self) -> bool {
        self.passive_timer > 0.0 && self.hunger > 0.0
    }

    pub fn is_hungry(&self) -> bool {
        self.hunger < ANIMAL_FEED_THRESHOLD
    }

    pub fn ability_line(&self) -> String {
        let def = self.def();
        format!("{}: {}", def.ability_name(), def.ability_description())
    }
}

pub fn farm_bounds() -> (Vec2, Vec2) {
    (
        Vec2::new(
            FARM_MIN_X as f32 * TILE + 14.0,
            FARM_MIN_Y as f32 * TILE + 14.0,
        ),
        Vec2::new(
            (FARM_MAX_X + 1) as f32 * TILE - 14.0,
            (FARM_MAX_Y + 1) as f32 * TILE - 14.0,
        ),
    )
}

pub fn pen_bounds() -> (Vec2, Vec2) {
    (
        Vec2::new(
            PEN_MIN_X as f32 * TILE + 12.0,
            PEN_MIN_Y as f32 * TILE + 14.0,
        ),
        Vec2::new(
            (PEN_MAX_X + 1) as f32 * TILE - 12.0,
            (PEN_MAX_Y + 1) as f32 * TILE - 8.0,
        ),
    )
}

/// Aggregated animal bonuses for a world position. Crop and pest systems call
/// this instead of knowing about concrete animal types.
#[derive(Clone, Copy, Debug)]
pub struct PassiveEffects {
    /// Base 1.0; e.g. 1.15 with a nearby cow.
    pub growth_mult: f32,
    /// Base 0.0; e.g. 0.2 with a nearby carabao.
    pub yield_bonus: f32,
    /// 0..1 chance to block a pest raid entirely.
    pub guardian: f32,
    /// 0..1 chance a cat stops a pest.
    pub pest_control: f32,
    /// 0..1 chance a goat turns a harvest into a golden crop.
    pub mutation_chance: f32,
}

impl Default for PassiveEffects {
    fn default() -> Self {
        Self {
            growth_mult: 1.0,
            yield_bonus: 0.0,
            guardian: 0.0,
            pest_control: 0.0,
            mutation_chance: 0.0,
        }
    }
}

pub fn effects_at(animals: &[Animal], pos: Vec2) -> PassiveEffects {
    let mut effects = PassiveEffects::default();
    for animal in animals {
        if !animal.is_passive_active() {
            continue;
        }
        let def = animal.def();
        if animal.vec().distance(pos) > def.radius {
            continue;
        }
        match def.ability {
            Passive::SoilQuality { bonus } => {
                effects.yield_bonus = (effects.yield_bonus + bonus).min(0.5);
            }
            Passive::GrowthSpeed { bonus } => {
                effects.growth_mult = (effects.growth_mult + bonus).min(1.4);
            }
            Passive::Guardian { strength } => {
                effects.guardian = effects.guardian.max(strength.clamp(0.0, 1.0));
            }
            Passive::PestControl { chance } => {
                effects.pest_control = effects.pest_control.max(chance.clamp(0.0, 1.0));
            }
            Passive::Mutation { chance } => {
                effects.mutation_chance = (effects.mutation_chance + chance).min(0.75);
            }
        }
    }
    effects
}

/// Fixed spawn spots inside the pen keep initial animals from overlapping.
pub fn spawn_point(index: usize, rng: &mut Rng) -> Vec2 {
    let (min, max) = pen_bounds();
    let spots = [
        Vec2::new(min.x + 24.0, min.y + 30.0),
        Vec2::new(max.x - 40.0, min.y + 46.0),
        Vec2::new(min.x + 60.0, max.y - 24.0),
        Vec2::new(max.x - 24.0, max.y - 40.0),
        Vec2::new((min.x + max.x) * 0.5, (min.y + max.y) * 0.5),
        Vec2::new(min.x + 30.0, (min.y + max.y) * 0.5),
        Vec2::new(max.x - 30.0, (min.y + max.y) * 0.5),
        Vec2::new((min.x + max.x) * 0.5, max.y - 20.0),
    ];
    let base = spots[index % spots.len()];
    let jitter = Vec2::new(rng.range(-8.0, 8.0), rng.range(-6.0, 6.0));
    Vec2::new(
        (base.x + jitter.x).clamp(min.x, max.x),
        (base.y + jitter.y).clamp(min.y, max.y),
    )
}
