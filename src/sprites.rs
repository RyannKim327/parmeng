//! Procedural placeholder pixel art.
//!
//! All sprites are generated at startup so the prototype has no external asset
//! dependency while still using directional, animation-ready textures. Final
//! art can replace `Assets` without touching gameplay code.

use macroquad::prelude::*;

use crate::config::MAX_PLOT_STAGE;
use crate::data::{AnimalId, CropId, VehicleKind};
use crate::input::Dir;

type Rgb = (u8, u8, u8);

fn col(rgb: Rgb) -> Color {
    Color::from_rgba(rgb.0, rgb.1, rgb.2, 255)
}

const INK: Rgb = (52, 42, 48);
const SKIN: Rgb = (232, 190, 148);
const SKIN_SHADOW: Rgb = (196, 148, 112);
const HAIR: Rgb = (96, 62, 42);
const HAT: Rgb = (214, 178, 96);
const HAT_SHADOW: Rgb = (172, 134, 68);
const SHIRT: Rgb = (82, 138, 178);
const SHIRT_SHADOW: Rgb = (58, 106, 146);
const PANTS: Rgb = (74, 78, 110);
const BOOTS: Rgb = (82, 58, 40);
const SOIL: Rgb = (104, 68, 46);
const SOIL_DARK: Rgb = (78, 50, 36);

struct Canvas {
    img: Image,
    w: i32,
    h: i32,
}

impl Canvas {
    fn new(w: i32, h: i32) -> Self {
        Self {
            img: Image::gen_image_color(w as u16, h as u16, Color::from_rgba(0, 0, 0, 0)),
            w,
            h,
        }
    }

    fn px(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.img.set_pixel(x as u32, y as u32, color);
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.px(xx, yy, color);
            }
        }
    }

    fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.rect(x, y, w, 1, color);
        self.rect(x, y + h - 1, w, 1, color);
        self.rect(x, y, 1, h, color);
        self.rect(x + w - 1, y, 1, h, color);
    }

    fn boxed(&mut self, x: i32, y: i32, w: i32, h: i32, fill: Color, outline: Color) {
        self.rect(x, y, w, h, outline);
        self.rect(x + 1, y + 1, (w - 2).max(0), (h - 2).max(0), fill);
    }

    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, color: Color) {
        let min_x = (cx - rx).floor() as i32;
        let max_x = (cx + rx).ceil() as i32;
        let min_y = (cy - ry).floor() as i32;
        let max_y = (cy + ry).ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dx = (x as f32 + 0.5 - cx) / rx.max(0.01);
                let dy = (y as f32 + 0.5 - cy) / ry.max(0.01);
                if dx * dx + dy * dy <= 1.0 {
                    self.px(x, y, color);
                }
            }
        }
    }

    fn mirror_x(&mut self) {
        let w = self.img.width as usize;
        let h = self.img.height as usize;
        for y in 0..h {
            for x in 0..w / 2 {
                let a = (y * w + x) * 4;
                let b = (y * w + (w - 1 - x)) * 4;
                for k in 0..4 {
                    self.img.bytes.swap(a + k, b + k);
                }
            }
        }
    }

    fn texture(self) -> Texture2D {
        let texture = Texture2D::from_image(&self.img);
        texture.set_filter(FilterMode::Nearest);
        texture
    }
}

pub struct Assets {
    player: Vec<Texture2D>,
    crops: Vec<Texture2D>,
    animals: Vec<Texture2D>,
    vehicles: Vec<Texture2D>,
    pub crow: Texture2D,
    pub rat: Texture2D,
    pub robber: Texture2D,
}

impl Assets {
    pub fn load() -> Self {
        let mut player = Vec::new();
        for dir in Dir::ALL {
            for frame in 0..3 {
                player.push(player_sprite(dir, frame).texture());
            }
        }

        let mut crops = Vec::new();
        for crop in CropId::ALL {
            for stage in 0..=MAX_PLOT_STAGE {
                crops.push(crop_sprite(crop, stage).texture());
            }
        }

        let mut animals = Vec::new();
        for id in AnimalId::ALL {
            animals.push(animal_sprite(id).texture());
        }

        let mut vehicles = Vec::new();
        for kind in [VehicleKind::Pickup, VehicleKind::DeliveryTruck] {
            for dir in Dir::ALL {
                vehicles.push(vehicle_sprite(kind, dir).texture());
            }
        }

        Self {
            player,
            crops,
            animals,
            vehicles,
            crow: crow_sprite().texture(),
            rat: rat_sprite().texture(),
            robber: robber_sprite().texture(),
        }
    }

    pub fn player(&self, dir: Dir, frame: usize) -> &Texture2D {
        &self.player[dir.index() * 3 + frame.min(2)]
    }

    pub fn crop(&self, crop: CropId, stage: usize) -> &Texture2D {
        let stages = MAX_PLOT_STAGE + 1;
        &self.crops[crop.index() * stages + stage.min(MAX_PLOT_STAGE)]
    }

    pub fn animal(&self, id: AnimalId) -> &Texture2D {
        &self.animals[id.index()]
    }

    pub fn vehicle(&self, kind: VehicleKind, dir: Dir) -> &Texture2D {
        &self.vehicles[kind.index() * 4 + dir.index()]
    }
}

// ---------------------------------------------------------------------------
// Player: four directions, idle plus two walk frames.
// ---------------------------------------------------------------------------

fn player_sprite(dir: Dir, frame: usize) -> Canvas {
    let mut cv = Canvas::new(20, 30);
    let ink = col(INK);
    let skin = col(SKIN);
    let skin_shadow = col(SKIN_SHADOW);
    let hair = col(HAIR);
    let hat = col(HAT);
    let hat_shadow = col(HAT_SHADOW);
    let shirt = col(SHIRT);
    let shirt_shadow = col(SHIRT_SHADOW);
    let pants = col(PANTS);
    let boots = col(BOOTS);

    let (leg_l, leg_r, arm_l, arm_r) = match frame {
        1 => (-2, 2, 2, -2),
        2 => (2, -2, -2, 2),
        _ => (0, 0, 0, 0),
    };

    // Legs and boots.
    cv.boxed(5, 20 + leg_l, 4, 8, pants, ink);
    cv.boxed(11, 20 + leg_r, 4, 8, pants, ink);
    cv.rect(5, 26 + leg_l, 4, 2, boots);
    cv.rect(11, 26 + leg_r, 4, 2, boots);

    // Arms behind/in front of torso.
    cv.boxed(2, 13 + arm_l, 4, 7, shirt, ink);
    cv.boxed(14, 13 + arm_r, 4, 7, shirt, ink);
    cv.rect(3, 19 + arm_l, 2, 2, skin);
    cv.rect(15, 19 + arm_r, 2, 2, skin);

    // Torso.
    cv.boxed(5, 12, 10, 9, shirt, ink);
    cv.rect(6, 12, 1, 8, shirt_shadow);
    cv.rect(14, 13, 1, 7, shirt_shadow);

    // Head.
    cv.boxed(5, 3, 10, 10, skin, ink);

    // Direction-specific head details.
    match dir {
        Dir::South => {
            cv.rect(6, 3, 8, 3, hair);
            cv.rect(6, 7, 2, 5, hair);
            cv.rect(12, 7, 2, 5, hair);
            cv.rect(8, 9, 2, 2, ink);
            cv.rect(12, 9, 2, 2, ink);
            cv.rect(9, 11, 3, 1, skin_shadow);
        }
        Dir::North => {
            cv.rect(6, 4, 8, 8, hair);
            cv.rect(6, 9, 8, 1, col((120, 80, 52)));
            cv.rect(9, 11, 2, 1, skin_shadow);
        }
        Dir::East => {
            cv.rect(7, 3, 7, 5, hair);
            cv.rect(6, 5, 2, 6, hair);
            cv.rect(12, 9, 2, 2, ink);
            cv.rect(14, 10, 2, 2, skin_shadow);
        }
        Dir::West => {
            cv.rect(6, 3, 7, 5, hair);
            cv.rect(12, 5, 2, 6, hair);
            cv.rect(7, 9, 2, 2, ink);
            cv.rect(4, 10, 2, 2, skin_shadow);
        }
    }

    // Straw hat.
    cv.rect(3, 5, 14, 3, hat);
    cv.rect(3, 7, 14, 1, hat_shadow);
    cv.rect(5, 1, 10, 5, hat);
    cv.rect(5, 5, 10, 1, hat_shadow);
    cv.frame(3, 5, 14, 3, ink);
    cv.frame(5, 1, 10, 5, ink);

    cv
}

// ---------------------------------------------------------------------------
// Crops
// ---------------------------------------------------------------------------

fn crop_sprite(crop: CropId, stage: usize) -> Canvas {
    let mut cv = Canvas::new(24, 24);
    let def = crop.def();
    let leaf = col(def.leaf);
    let leaf_dark = col((
        (def.leaf.0 as u16 * 2 / 3) as u8,
        (def.leaf.1 as u16 * 2 / 3) as u8,
        (def.leaf.2 as u16 * 2 / 3) as u8,
    ));
    let fruit = col(def.fruit);
    let fruit_light = col((
        (def.fruit.0 as u16 + 40).min(255) as u8,
        (def.fruit.1 as u16 + 40).min(255) as u8,
        (def.fruit.2 as u16 + 40).min(255) as u8,
    ));
    let ink = col(INK);
    let soil = col(SOIL);

    cv.ellipse(12.0, 21.0, 9.0, 2.5, soil);
    cv.ellipse(12.0, 22.0, 9.0, 1.6, col(SOIL_DARK));

    match stage {
        0 => {
            cv.rect(10, 20, 4, 2, col(SOIL_DARK));
            cv.rect(11, 19, 2, 2, fruit);
            cv.px(10, 18, fruit_light);
        }
        1 => {
            cv.rect(11, 15, 2, 6, leaf);
            cv.rect(7, 16, 4, 2, leaf);
            cv.rect(13, 17, 4, 2, leaf);
            cv.px(8, 15, leaf_dark);
        }
        2 => {
            cv.rect(11, 10, 2, 11, leaf);
            cv.rect(7, 13, 4, 2, leaf);
            cv.rect(13, 12, 4, 2, leaf);
            cv.rect(8, 8, 3, 2, leaf_dark);
            cv.rect(13, 9, 3, 2, leaf_dark);
            cv.rect(10, 15, 4, 2, leaf);
        }
        3 => {
            cv.rect(11, 7, 2, 14, leaf);
            cv.rect(6, 11, 5, 2, leaf);
            cv.rect(13, 10, 5, 2, leaf);
            cv.rect(7, 15, 4, 2, leaf);
            cv.rect(13, 15, 4, 2, leaf);
            cv.rect(8, 8, 3, 2, leaf_dark);
            // Small developing buds.
            cv.ellipse(8.0, 13.0, 2.0, 2.0, fruit);
            cv.ellipse(16.0, 13.0, 2.0, 2.0, fruit);
            cv.px(7, 13, fruit_light);
        }
        _ => mature_crop(&mut cv, crop, leaf, leaf_dark, fruit, fruit_light, ink),
    }

    cv
}

fn mature_crop(
    cv: &mut Canvas,
    crop: CropId,
    leaf: Color,
    leaf_dark: Color,
    fruit: Color,
    fruit_light: Color,
    ink: Color,
) {
    match crop {
        CropId::Wheat => {
            for (x, top) in [(7, 10), (12, 6), (17, 11)] {
                cv.rect(x, top, 2, 21 - top, leaf_dark);
                cv.rect(x - 1, top, 4, 5, fruit);
                cv.rect(x, top + 1, 2, 3, fruit_light);
                cv.px(x - 1, top + 5, fruit);
                cv.px(x + 2, top + 6, fruit);
            }
        }
        CropId::Carrot => {
            for (x, y) in [(8, 8), (12, 5), (16, 8), (10, 10), (14, 9)] {
                cv.rect(x, y, 2, 8, leaf);
                cv.rect(x - 1, y + 2, 1, 4, leaf_dark);
            }
            cv.rect(10, 16, 4, 2, fruit);
            cv.rect(11, 18, 2, 3, fruit);
            cv.rect(11, 21, 1, 1, fruit);
            cv.rect(10, 16, 1, 2, fruit_light);
            cv.px(13, 17, ink);
        }
        CropId::Potato => {
            cv.ellipse(12.0, 12.0, 8.0, 5.0, leaf);
            cv.ellipse(9.0, 10.0, 4.0, 3.0, leaf_dark);
            cv.ellipse(15.0, 11.0, 4.0, 3.0, leaf_dark);
            cv.ellipse(8.0, 19.0, 3.0, 2.0, fruit);
            cv.ellipse(14.0, 20.0, 3.0, 2.0, fruit);
            cv.ellipse(18.0, 18.0, 2.0, 2.0, fruit);
            cv.px(7, 18, fruit_light);
            cv.px(13, 19, fruit_light);
        }
        CropId::Tomato => {
            cv.rect(12, 7, 2, 15, leaf_dark);
            cv.rect(7, 10, 5, 2, leaf);
            cv.rect(13, 12, 5, 2, leaf);
            cv.rect(7, 16, 5, 2, leaf);
            for (x, y) in [(8.0, 13.0), (15.0, 15.0), (12.0, 8.0), (10.0, 18.0)] {
                cv.ellipse(x, y, 3.0, 3.0, fruit);
                cv.px(x as i32 - 1, y as i32 - 1, fruit_light);
            }
        }
        CropId::Corn => {
            cv.rect(12, 5, 2, 17, leaf_dark);
            cv.rect(6, 9, 6, 2, leaf);
            cv.rect(13, 7, 5, 2, leaf);
            cv.rect(5, 15, 7, 2, leaf);
            cv.ellipse(12.0, 13.0, 4.0, 6.0, fruit);
            cv.rect(10, 9, 1, 9, fruit_light);
            cv.rect(14, 10, 1, 7, fruit_light);
            cv.rect(9, 8, 2, 11, leaf);
            cv.rect(14, 8, 2, 11, leaf_dark);
            cv.rect(12, 4, 2, 2, leaf_dark);
        }
        CropId::Pumpkin => {
            cv.ellipse(12.0, 16.0, 9.0, 7.0, fruit);
            cv.ellipse(12.0, 16.0, 9.0, 7.0, fruit);
            cv.ellipse(7.0, 16.0, 3.0, 6.0, fruit_light);
            cv.ellipse(17.0, 16.0, 3.0, 6.0, fruit_light);
            cv.rect(11, 8, 3, 3, leaf_dark);
            cv.rect(6, 9, 4, 2, leaf);
            cv.rect(15, 9, 4, 2, leaf);
            cv.ellipse(11.0, 16.0, 9.0, 7.0, ink);
            cv.ellipse(12.0, 16.0, 9.0, 7.0, fruit);
            cv.ellipse(7.0, 16.0, 3.0, 6.0, fruit_light);
            cv.ellipse(17.0, 16.0, 3.0, 6.0, fruit_light);
            cv.rect(11, 8, 3, 3, leaf_dark);
        }
    }
}

// ---------------------------------------------------------------------------
// Animals
// ---------------------------------------------------------------------------

fn animal_sprite(id: AnimalId) -> Canvas {
    let def = id.def();
    let mut cv = Canvas::new(38, 28);
    let body = col(def.body);
    let accent = col(def.accent);
    let ink = col(INK);
    let light = col((245, 242, 232));
    let eye = col(INK);

    match id {
        AnimalId::Cow | AnimalId::Carabao => {
            let bulky = id == AnimalId::Carabao;
            let body_rx = if bulky { 13.0 } else { 11.0 };
            let body_ry = if bulky { 8.0 } else { 6.5 };
            let cx = 17.0;
            let cy = 13.0;
            // Legs.
            for x in [7, 13, 21, 27] {
                cv.rect(x, 18, 3, 7, ink);
                cv.rect(x, 18, 3, 5, accent);
                cv.rect(x, 23, 3, 2, ink);
            }
            // Tail.
            cv.rect(2, 10, 2, 7, accent);
            cv.rect(4, 9, 2, 2, accent);
            // Body.
            cv.ellipse(cx, cy, body_rx + 1.0, body_ry + 1.0, ink);
            cv.ellipse(cx, cy, body_rx, body_ry, body);
            if !bulky {
                cv.ellipse(12.0, 11.0, 3.0, 2.5, accent);
                cv.ellipse(21.0, 15.0, 4.0, 2.5, accent);
                cv.ellipse(17.0, 9.0, 2.0, 1.5, accent);
            }
            // Head.
            let hx = if bulky { 31.0 } else { 30.0 };
            cv.ellipse(hx, 10.0, 6.0, 5.0, ink);
            cv.ellipse(hx, 10.0, 5.0, 4.0, body);
            // Muzzle.
            cv.ellipse(hx + 3.0, 12.0, 2.5, 2.0, accent);
            cv.px(hx as i32 + 3, 12, eye);
            // Eye and ear.
            cv.px(hx as i32 - 1, 9, eye);
            cv.px(hx as i32 - 2, 9, eye);
            cv.rect(hx as i32 - 5, 5, 3, 2, accent);
            // Horns.
            if bulky {
                cv.rect(hx as i32 - 5, 4, 4, 1, light);
                cv.rect(hx as i32 - 6, 3, 2, 2, light);
                cv.rect(hx as i32 + 3, 4, 4, 1, light);
                cv.rect(hx as i32 + 6, 3, 2, 2, light);
            } else {
                cv.rect(hx as i32 - 3, 4, 2, 2, light);
                cv.rect(hx as i32 + 2, 4, 2, 2, light);
            }
            // Udder (cow only).
            if !bulky {
                cv.ellipse(15.0, 19.5, 3.0, 2.0, col((236, 168, 172)));
            }
        }
        AnimalId::Dog => {
            for x in [7, 12, 21, 25] {
                cv.rect(x, 19, 3, 6, ink);
                cv.rect(x, 19, 3, 4, accent);
            }
            cv.rect(2, 9, 2, 6, accent);
            cv.rect(4, 8, 3, 2, accent);
            cv.ellipse(16.0, 16.0, 9.0, 5.0, ink);
            cv.ellipse(16.0, 16.0, 8.0, 4.0, body);
            cv.ellipse(28.0, 12.0, 6.0, 5.0, ink);
            cv.ellipse(28.0, 12.0, 5.0, 4.0, body);
            cv.ellipse(31.0, 14.0, 3.0, 2.0, accent);
            cv.rect(25, 6, 3, 4, accent);
            cv.rect(29, 6, 3, 4, accent);
            cv.px(30, 11, eye);
            cv.px(29, 11, eye);
            cv.px(33, 13, eye);
        }
        AnimalId::Cat => {
            for x in [9, 13, 21, 24] {
                cv.rect(x, 20, 2, 4, ink);
                cv.rect(x, 20, 2, 3, accent);
            }
            cv.rect(2, 10, 2, 5, accent);
            cv.rect(3, 8, 3, 2, accent);
            cv.ellipse(16.0, 18.0, 7.0, 4.0, ink);
            cv.ellipse(16.0, 18.0, 6.0, 3.0, body);
            cv.ellipse(27.0, 15.0, 5.0, 4.0, ink);
            cv.ellipse(27.0, 15.0, 4.0, 3.0, body);
            // Ears.
            cv.rect(23, 9, 2, 3, accent);
            cv.rect(29, 9, 2, 3, accent);
            cv.px(29, 14, eye);
            cv.px(28, 14, eye);
            // Stripes and whiskers.
            cv.rect(13, 16, 4, 1, accent);
            cv.rect(18, 17, 4, 1, accent);
            cv.rect(30, 16, 3, 1, col((240, 238, 228)));
        }
        AnimalId::Goat => {
            for x in [8, 13, 21, 25] {
                cv.rect(x, 18, 2, 6, ink);
                cv.rect(x, 18, 2, 4, accent);
            }
            // Short upturned tail.
            cv.rect(5, 10, 2, 4, body);
            cv.rect(4, 9, 2, 2, accent);
            // Body.
            cv.ellipse(16.0, 14.0, 9.0, 5.5, ink);
            cv.ellipse(16.0, 14.0, 8.0, 4.5, body);
            // Head & muzzle.
            cv.ellipse(28.0, 11.0, 5.5, 4.5, ink);
            cv.ellipse(28.0, 11.0, 4.5, 3.5, body);
            cv.ellipse(31.0, 12.0, 2.0, 1.5, accent);
            // Beard / goatee.
            cv.rect(29, 15, 2, 3, accent);
            cv.px(30, 18, accent);
            // Horns and ear.
            cv.rect(25, 4, 2, 3, accent);
            cv.rect(23, 3, 2, 2, accent);
            cv.rect(29, 4, 2, 3, accent);
            cv.rect(31, 3, 2, 2, accent);
            cv.rect(23, 9, 3, 2, accent);
            cv.px(30, 10, eye);
        }
    }

    cv
}

fn robber_sprite() -> Canvas {
    let mut cv = Canvas::new(20, 24);
    let ink = col(INK);
    let cloak = col((58, 54, 72));
    let cloak_dark = col((38, 36, 48));
    let mask = col((28, 28, 34));
    let skin = col(SKIN);
    let sack = col((176, 138, 82));
    let sack_dark = col((134, 100, 58));

    // Boots.
    cv.rect(6, 19, 3, 4, ink);
    cv.rect(11, 19, 3, 4, ink);
    // Dark cloak torso.
    cv.boxed(5, 10, 10, 10, cloak, ink);
    cv.rect(6, 11, 2, 8, cloak_dark);
    // Loot sack over shoulder.
    cv.ellipse(4.0, 13.0, 3.5, 4.5, sack_dark);
    cv.ellipse(4.0, 12.0, 2.5, 3.5, sack);
    // Head & beanie + bandit mask.
    cv.boxed(6, 3, 8, 8, skin, ink);
    cv.rect(6, 2, 8, 3, cloak_dark);
    cv.rect(6, 5, 8, 3, mask);
    cv.px(8, 6, col((244, 232, 200)));
    cv.px(12, 6, col((244, 232, 200)));
    cv
}

fn crow_sprite() -> Canvas {
    let mut cv = Canvas::new(16, 14);
    let ink = col((34, 34, 42));
    let wing = col((64, 64, 82));
    let beak = col((220, 160, 60));
    cv.ellipse(8.0, 8.0, 5.0, 3.5, ink);
    cv.ellipse(5.0, 6.0, 3.0, 2.0, wing);
    cv.ellipse(11.0, 6.0, 2.5, 2.0, ink);
    cv.rect(13, 6, 2, 1, beak);
    cv.px(11, 6, col((240, 220, 180)));
    cv.rect(7, 11, 1, 2, beak);
    cv.rect(10, 11, 1, 2, beak);
    cv
}

fn rat_sprite() -> Canvas {
    let mut cv = Canvas::new(16, 12);
    let fur = col((122, 112, 108));
    let light = col((166, 154, 148));
    let ink = col(INK);
    cv.ellipse(7.0, 7.0, 5.0, 3.0, fur);
    cv.ellipse(4.0, 6.0, 2.0, 1.5, light);
    cv.ellipse(12.0, 6.0, 3.0, 2.5, fur);
    cv.ellipse(12.0, 7.0, 2.0, 1.5, light);
    cv.px(13, 5, ink);
    cv.rect(2, 6, 3, 1, light);
    cv.rect(7, 9, 1, 2, ink);
    cv.rect(9, 9, 1, 2, ink);
    cv
}

// ---------------------------------------------------------------------------
// Vehicles: genuinely different front, rear and side views.
// ---------------------------------------------------------------------------

fn vehicle_sprite(kind: VehicleKind, dir: Dir) -> Canvas {
    let def = kind.def();
    let body = col(def.body);
    let accent = col(def.accent);
    let ink = col(INK);
    let glass = col((150, 200, 214));
    let glass_dark = col((92, 138, 158));
    let light = col((246, 228, 150));

    let mut cv = Canvas::new(48, 34);

    match dir {
        Dir::East | Dir::West => {
            let truck = kind == VehicleKind::DeliveryTruck;
            // Wheels.
            for x in [8, 33] {
                cv.ellipse((x + 4) as f32, 27.0, 5.0, 4.5, ink);
                cv.ellipse((x + 4) as f32, 27.0, 2.5, 2.0, col((120, 120, 128)));
            }
            if truck {
                // Cargo box.
                cv.boxed(3, 6, 26, 18, body, ink);
                cv.rect(5, 8, 22, 2, accent);
                cv.rect(5, 20, 22, 2, accent);
                cv.rect(8, 11, 16, 7, accent);
                cv.rect(10, 12, 12, 1, light);
                // Cab.
                cv.boxed(28, 8, 16, 16, body, ink);
                cv.rect(30, 10, 11, 7, glass);
                cv.rect(30, 10, 11, 2, glass_dark);
                cv.rect(31, 18, 2, 1, light);
                cv.rect(44, 15, 1, 3, light);
                cv.rect(31, 24, 10, 2, accent);
            } else {
                // Bed.
                cv.boxed(3, 11, 20, 13, body, ink);
                cv.rect(5, 13, 16, 3, accent);
                cv.rect(5, 17, 16, 4, accent);
                cv.rect(6, 16, 14, 1, ink);
                // Cab.
                cv.boxed(22, 7, 22, 17, body, ink);
                cv.rect(25, 9, 11, 7, glass);
                cv.rect(25, 9, 11, 2, glass_dark);
                cv.rect(37, 11, 4, 5, glass_dark);
                cv.rect(43, 14, 1, 3, light);
                cv.rect(24, 22, 12, 2, accent);
            }
            // Headlight + bumper toward the front (east).
            cv.rect(45, 19, 2, 3, light);
            cv.rect(44, 24, 3, 2, ink);
            if dir == Dir::West {
                cv.mirror_x();
            }
        }
        Dir::North => {
            // Looking at the back of the vehicle.
            let truck = kind == VehicleKind::DeliveryTruck;
            // Wheels poking out.
            cv.rect(7, 24, 7, 5, ink);
            cv.rect(34, 24, 7, 5, ink);
            let (x, w) = if truck { (10, 28) } else { (12, 24) };
            cv.boxed(x, 5, w, 22, body, ink);
            cv.rect(x + 2, 8, w - 4, 6, glass_dark);
            cv.rect(x + 2, 16, w - 4, 3, accent);
            if truck {
                cv.rect(x + 3, 20, w - 6, 4, accent);
            } else {
                cv.rect(x + 3, 20, w - 6, 3, accent);
                cv.rect(x + 3, 23, w - 6, 1, ink);
            }
            cv.rect(x + 2, 26, 3, 2, light);
            cv.rect(x + w - 5, 26, 3, 2, light);
        }
        Dir::South => {
            // Looking at the front of the vehicle.
            let truck = kind == VehicleKind::DeliveryTruck;
            cv.rect(7, 24, 7, 5, ink);
            cv.rect(34, 24, 7, 5, ink);
            let (x, w) = if truck { (10, 28) } else { (12, 24) };
            cv.boxed(x, 5, w, 22, body, ink);
            cv.rect(x + 2, 8, w - 4, 7, glass);
            cv.rect(x + 2, 8, w - 4, 2, glass_dark);
            // Grille and headlights.
            cv.rect(x + 3, 17, w - 6, 5, accent);
            for gx in (x + 4..x + w - 4).step_by(3) {
                cv.rect(gx, 18, 1, 3, ink);
            }
            cv.rect(x + 2, 23, 4, 2, light);
            cv.rect(x + w - 6, 23, 4, 2, light);
            cv.rect(x + 3, 25, w - 6, 2, ink);
        }
    }

    cv
}
