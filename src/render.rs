//! World rendering: ground, fences, buildings, sorted entities and lighting.

use macroquad::prelude::*;

use crate::config::*;
use crate::data::layout::*;
use crate::data::{BUILDINGS, BuildingKind, VehicleKind};
use crate::game::{Game, Target};
use crate::sprites::Assets;
use crate::world::{TileKind, tile_center};

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}

struct View {
    camera: Camera2D,
    target: Vec2,
}

fn make_view(game: &Game, screen: Vec2) -> View {
    let zoom = camera_zoom();
    let half = screen * 0.5 / zoom;
    let world = vec2(MAP_W as f32 * TILE, MAP_H as f32 * TILE);
    let desired = game.ui.camera;

    let target = vec2(
        if world.x <= half.x * 2.0 {
            world.x * 0.5
        } else {
            desired.x.clamp(half.x, world.x - half.x)
        },
        if world.y <= half.y * 2.0 {
            world.y * 0.5
        } else {
            desired.y.clamp(half.y, world.y - half.y)
        },
    );

    let camera = Camera2D {
        target,
        zoom: vec2(2.0 * zoom / screen.x, 2.0 * zoom / screen.y),
        ..Default::default()
    };
    View { camera, target }
}

pub fn draw(game: &Game, assets: &Assets) {
    let screen = vec2(screen_width(), screen_height());
    let view = make_view(game, screen);

    set_camera(&view.camera);
    draw_ground(game, &view, screen);
    draw_buildings_flat(game);
    draw_plots(game);
    draw_entities(game, assets);
    draw_target_highlight(game);
    set_default_camera();

    draw_night(game, &view, screen);
    crate::ui::draw(game, assets);
}

// ---------------------------------------------------------------------------
// Ground
// ---------------------------------------------------------------------------

fn draw_ground(game: &Game, view: &View, screen: Vec2) {
    let half = screen * 0.5 / camera_zoom();
    let min_x = (((view.target.x - half.x) / TILE).floor() as i32 - 1).clamp(0, MAP_W - 1);
    let max_x = (((view.target.x + half.x) / TILE).ceil() as i32 + 1).clamp(0, MAP_W - 1);
    let min_y = (((view.target.y - half.y) / TILE).floor() as i32 - 1).clamp(0, MAP_H - 1);
    let max_y = (((view.target.y + half.y) / TILE).ceil() as i32 + 1).clamp(0, MAP_H - 1);

    for ty in min_y..=max_y {
        for tx in min_x..=max_x {
            draw_base_tile(game, tx, ty);
        }
    }

    // Fences and gates sit above the ground.
    for ty in min_y..=max_y {
        for tx in min_x..=max_x {
            let kind = game.world.tile(tx, ty);
            if kind == TileKind::Fence {
                draw_fence(game, tx, ty);
            } else if kind == TileKind::Gate {
                draw_gate_tile(game, tx, ty);
            }
        }
    }
}

fn draw_base_tile(game: &Game, tx: i32, ty: i32) {
    let kind = game.world.tile(tx, ty);
    let x = tx as f32 * TILE;
    let y = ty as f32 * TILE;
    let variation = game.world.tile_variation(tx, ty);

    match kind {
        TileKind::Grass | TileKind::Fence | TileKind::Gate => {
            let shade = (variation % 3) as i32;
            let base = match shade {
                0 => rgb(102, 160, 82),
                1 => rgb(108, 168, 88),
                _ => rgb(96, 154, 78),
            };
            draw_rectangle(x, y, TILE, TILE, base);
            // Grass tufts.
            if variation.is_multiple_of(5) {
                let gx = x + 6.0 + (variation % 16) as f32;
                let gy = y + 8.0 + ((variation >> 4) % 16) as f32;
                draw_rectangle(gx, gy, 2.0, 4.0, rgb(74, 126, 62));
                draw_rectangle(gx + 4.0, gy + 1.0, 2.0, 3.0, rgb(74, 126, 62));
            }
            if variation.is_multiple_of(43) {
                let fx = x + 8.0 + ((variation >> 3) % 16) as f32;
                let fy = y + 10.0 + ((variation >> 7) % 12) as f32;
                draw_rectangle(fx, fy, 2.0, 2.0, rgb(242, 226, 130));
                draw_rectangle(fx + 3.0, fy + 2.0, 2.0, 2.0, rgb(236, 232, 220));
            }
        }
        TileKind::Dirt => {
            draw_rectangle(x, y, TILE, TILE, rgb(178, 140, 98));
            if variation.is_multiple_of(4) {
                draw_rectangle(
                    x + 6.0 + (variation % 12) as f32,
                    y + 6.0 + ((variation >> 5) % 12) as f32,
                    3.0,
                    2.0,
                    rgb(154, 118, 80),
                );
            }
        }
        TileKind::Road => {
            draw_rectangle(x, y, TILE, TILE, rgb(126, 124, 120));
            if variation.is_multiple_of(7) {
                draw_rectangle(
                    x + 4.0 + (variation % 18) as f32,
                    y + 5.0 + ((variation >> 4) % 18) as f32,
                    3.0,
                    2.0,
                    rgb(106, 104, 100),
                );
            }
            // Soft verges.
            if game.world.tile(tx, ty - 1) != TileKind::Road {
                draw_rectangle(x, y, TILE, 3.0, rgb(104, 102, 98));
            }
            if game.world.tile(tx, ty + 1) != TileKind::Road {
                draw_rectangle(x, y + TILE - 3.0, TILE, 3.0, rgb(104, 102, 98));
            }
            if game.world.tile(tx - 1, ty) != TileKind::Road {
                draw_rectangle(x, y, 3.0, TILE, rgb(104, 102, 98));
            }
            if game.world.tile(tx + 1, ty) != TileKind::Road {
                draw_rectangle(x + TILE - 3.0, y, 3.0, TILE, rgb(104, 102, 98));
            }
            // Dashed centre lines.
            if ty == 44 && tx % 3 == 0 {
                draw_rectangle(x + 8.0, y + 15.0, 16.0, 2.0, rgb(214, 198, 128));
            }
            if tx == 21 && ty % 3 == 0 {
                draw_rectangle(x + 15.0, y + 8.0, 2.0, 16.0, rgb(214, 198, 128));
            }
        }
        TileKind::Soil => {
            draw_rectangle(x, y, TILE, TILE, rgb(116, 80, 54));
        }
        TileKind::Building => {
            draw_rectangle(x, y, TILE, TILE, rgb(168, 132, 94));
        }
    }
}

fn is_fence_like(game: &Game, tx: i32, ty: i32) -> bool {
    game.world.tile(tx, ty).is_fence_like()
}

fn draw_fence(game: &Game, tx: i32, ty: i32) {
    let x = tx as f32 * TILE;
    let y = ty as f32 * TILE;
    let cx = x + TILE * 0.5;
    let cy = y + TILE * 0.5;
    let wood = rgb(168, 124, 78);
    let dark = rgb(112, 78, 46);
    let light = rgb(198, 154, 102);

    let left = is_fence_like(game, tx - 1, ty);
    let right = is_fence_like(game, tx + 1, ty);
    let up = is_fence_like(game, tx, ty - 1);
    let down = is_fence_like(game, tx, ty + 1);

    // Rails first (behind the post).
    if left || right {
        draw_rectangle(x, cy - 8.0, TILE, 4.0, dark);
        draw_rectangle(x, cy - 7.0, TILE, 2.0, wood);
        draw_rectangle(x, cy + 2.0, TILE, 4.0, dark);
        draw_rectangle(x, cy + 3.0, TILE, 2.0, wood);
    }
    if up || down {
        draw_rectangle(cx - 8.0, y, 4.0, TILE, dark);
        draw_rectangle(cx - 7.0, y, 2.0, TILE, wood);
        draw_rectangle(cx + 2.0, y, 4.0, TILE, dark);
        draw_rectangle(cx + 3.0, y, 2.0, TILE, wood);
    }
    if !left && !right && !up && !down {
        draw_rectangle(x + 4.0, cy - 2.0, TILE - 8.0, 4.0, dark);
    }

    // Post.
    draw_rectangle(cx - 5.0, cy - 10.0, 10.0, 20.0, dark);
    draw_rectangle(cx - 4.0, cy - 9.0, 8.0, 18.0, wood);
    draw_rectangle(cx - 3.0, cy - 8.0, 3.0, 16.0, light);
}

fn draw_gate_tile(game: &Game, tx: i32, ty: i32) {
    let x = tx as f32 * TILE;
    let y = ty as f32 * TILE;
    let wood = rgb(186, 142, 92);
    let dark = rgb(112, 78, 46);
    let metal = rgb(196, 176, 120);

    if ty == GATE_Y {
        // Threshold.
        draw_rectangle(x, y + TILE - 6.0, TILE, 4.0, rgb(148, 120, 84));
    }

    if game.world.gate_open {
        // Swing the panel inward along the left jamb.
        draw_rectangle(x + 3.0, y + 4.0, 5.0, TILE - 8.0, dark);
        draw_rectangle(x + 4.0, y + 5.0, 3.0, TILE - 10.0, wood);
        draw_rectangle(x + 4.0, y + 8.0, 3.0, 3.0, metal);
        draw_rectangle(x + 4.0, y + TILE - 14.0, 3.0, 3.0, metal);
    } else {
        // Closed five-bar gate spanning the tile.
        draw_rectangle(x, y + 10.0, TILE, 4.0, dark);
        draw_rectangle(x, y + 11.0, TILE, 2.0, wood);
        draw_rectangle(x, y + TILE - 12.0, TILE, 4.0, dark);
        draw_rectangle(x, y + TILE - 11.0, TILE, 2.0, wood);
        for px in (2..TILE as i32 - 2).step_by(7) {
            draw_rectangle(x + px as f32, y + 8.0, 3.0, TILE - 14.0, dark);
            draw_rectangle(x + px as f32 + 1.0, y + 9.0, 1.0, TILE - 16.0, wood);
        }
        // Diagonal brace.
        draw_line(
            x + 3.0,
            y + 12.0,
            x + TILE - 3.0,
            y + TILE - 12.0,
            2.0,
            metal,
        );
    }
}

// ---------------------------------------------------------------------------
// Plots
// ---------------------------------------------------------------------------

fn plot_rect(center: Vec2) -> Rect {
    Rect::new(center.x - 30.0, center.y - 27.0, 60.0, 56.0)
}

fn draw_plots(game: &Game) {
    for plot in &game.plots {
        let center = plot.center();
        let rect = plot_rect(center);

        draw_rectangle(
            rect.x - 4.0,
            rect.y - 4.0,
            rect.w + 8.0,
            rect.h + 8.0,
            rgb(94, 64, 42),
        );
        draw_rectangle(
            rect.x - 2.0,
            rect.y - 2.0,
            rect.w + 4.0,
            rect.h + 4.0,
            rgb(148, 108, 70),
        );

        let soil = if plot.is_watered() {
            rgb(88, 58, 40)
        } else if plot.tilled {
            rgb(132, 92, 60)
        } else {
            rgb(122, 96, 66)
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, soil);

        if plot.tilled {
            for i in 0..4 {
                let fy = rect.y + 8.0 + i as f32 * 13.0;
                draw_rectangle(rect.x + 5.0, fy, rect.w - 10.0, 3.0, rgb(100, 66, 44));
                draw_rectangle(
                    rect.x + 5.0,
                    fy + 3.0,
                    rect.w - 10.0,
                    1.0,
                    rgb(152, 108, 72),
                );
            }
        } else {
            // Untilled: a few weeds.
            for (wx, wy) in [(8.0, 12.0), (38.0, 20.0), (20.0, 38.0)] {
                draw_rectangle(rect.x + wx, rect.y + wy, 2.0, 6.0, rgb(84, 132, 66));
                draw_rectangle(
                    rect.x + wx + 3.0,
                    rect.y + wy + 2.0,
                    2.0,
                    4.0,
                    rgb(84, 132, 66),
                );
            }
        }

        if plot.is_watered() {
            // A damp sheen.
            draw_rectangle(
                rect.x + 4.0,
                rect.y + 4.0,
                rect.w - 8.0,
                2.0,
                rgba(130, 176, 210, 70),
            );
        }

        if plot.withered {
            draw_line(
                center.x - 24.0,
                center.y - 24.0,
                center.x - 16.0,
                center.y - 16.0,
                2.0,
                rgb(196, 86, 76),
            );
            draw_line(
                center.x - 16.0,
                center.y - 24.0,
                center.x - 24.0,
                center.y - 16.0,
                2.0,
                rgb(196, 86, 76),
            );
        } else if plot.is_mature() {
            let pulse = (get_time() * 3.0).sin() * 0.5 + 0.5;
            draw_circle(
                center.x,
                center.y - 24.0,
                3.0,
                rgba(255, 236, 150, (150.0 + pulse * 100.0) as u8),
            );
        } else if plot.crop.is_some() && !plot.is_watered() {
            let dry_color = if plot.stressed {
                rgb(234, 118, 86)
            } else {
                rgb(228, 210, 160)
            };
            draw_circle(center.x - 20.0, center.y - 20.0, 3.0, dry_color);
            draw_rectangle(
                center.x - 22.0,
                center.y - 17.0,
                4.0,
                8.0,
                dry_color,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Buildings (flat pass draws shadows and bases; sorted pass draws facades)
// ---------------------------------------------------------------------------

fn draw_buildings_flat(_game: &Game) {
    for building in BUILDINGS {
        let rect = building_px(building.rect);
        draw_ellipse(
            rect.x + rect.w * 0.5 + 8.0,
            rect.y + rect.h - 6.0,
            rect.w * 0.5,
            16.0,
            0.0,
            rgba(40, 30, 30, 70),
        );
    }
}

fn building_px(rect: crate::data::TileRect) -> Rect {
    Rect::new(
        rect.x as f32 * TILE,
        rect.y as f32 * TILE,
        rect.w as f32 * TILE,
        rect.h as f32 * TILE,
    )
}

fn draw_building(kind: BuildingKind) {
    let def = BUILDINGS
        .iter()
        .find(|b| b.kind == kind)
        .expect("building exists");
    let r = building_px(def.rect);
    match kind {
        BuildingKind::Barn => draw_barn(r),
        BuildingKind::Shop => draw_shop(r),
        BuildingKind::Market => draw_market(r),
        BuildingKind::Well => draw_well(r),
    }
}

fn draw_barn(r: Rect) {
    let wall = rgb(154, 78, 58);
    let wall_dark = rgb(120, 58, 44);
    let roof = rgb(92, 54, 48);
    let roof_light = rgb(118, 72, 62);
    let door = rgb(84, 50, 38);
    let cream = rgb(232, 220, 186);

    draw_rectangle(r.x, r.y, r.w, r.h * 0.62, roof);
    draw_rectangle(
        r.x + 8.0,
        r.y + 8.0,
        r.w - 16.0,
        r.h * 0.62 - 14.0,
        roof_light,
    );
    draw_rectangle(r.x, r.y + r.h * 0.58, r.w, r.h * 0.42, wall);
    draw_rectangle(r.x, r.y + r.h * 0.58, r.w, 6.0, wall_dark);
    // Beams.
    for i in 0..4 {
        let bx = r.x + 18.0 + i as f32 * (r.w - 36.0) / 3.0;
        draw_rectangle(bx, r.y + r.h * 0.6, 5.0, r.h * 0.4, wall_dark);
    }
    draw_rectangle(r.x + 6.0, r.y + r.h * 0.6, 5.0, r.h * 0.4, wall_dark);
    draw_rectangle(r.x + r.w - 11.0, r.y + r.h * 0.6, 5.0, r.h * 0.4, wall_dark);
    // Door.
    draw_rectangle(
        r.x + r.w * 0.5 - 22.0,
        r.y + r.h * 0.68,
        44.0,
        r.h * 0.32,
        door,
    );
    draw_line(
        r.x + r.w * 0.5,
        r.y + r.h * 0.68,
        r.x + r.w * 0.5,
        r.y + r.h,
        2.0,
        wall_dark,
    );
    // Sign.
    draw_rectangle(r.x + r.w * 0.5 - 34.0, r.y + r.h * 0.63, 68.0, 20.0, cream);
    draw_text(
        "BARN",
        r.x + r.w * 0.5 - 22.0,
        r.y + r.h * 0.63 + 16.0,
        18.0,
        rgb(92, 54, 48),
    );
}

fn draw_shop(r: Rect) {
    let wall = rgb(214, 182, 126);
    let wall_dark = rgb(176, 142, 92);
    let roof = rgb(120, 88, 62);
    let awning_a = rgb(92, 138, 184);
    let awning_b = rgb(238, 226, 200);
    let cream = rgb(246, 232, 198);

    draw_rectangle(r.x, r.y, r.w, r.h * 0.55, roof);
    draw_rectangle(
        r.x + 8.0,
        r.y + 8.0,
        r.w - 16.0,
        r.h * 0.55 - 12.0,
        rgb(146, 108, 74),
    );
    draw_rectangle(r.x, r.y + r.h * 0.52, r.w, r.h * 0.48, wall);
    draw_rectangle(r.x, r.y + r.h * 0.52, r.w, 5.0, wall_dark);
    // Striped awning.
    let stripe_w = r.w / 10.0;
    for i in 0..10 {
        let c = if i % 2 == 0 { awning_a } else { awning_b };
        draw_rectangle(
            r.x + i as f32 * stripe_w,
            r.y + r.h * 0.47,
            stripe_w,
            r.h * 0.16,
            c,
        );
    }
    draw_rectangle(r.x, r.y + r.h * 0.63, r.w, 4.0, wall_dark);
    // Counter and door.
    draw_rectangle(
        r.x + 16.0,
        r.y + r.h * 0.7,
        r.w * 0.36,
        r.h * 0.24,
        wall_dark,
    );
    draw_rectangle(r.x + 16.0, r.y + r.h * 0.7, r.w * 0.36, 6.0, cream);
    draw_rectangle(
        r.x + r.w * 0.62,
        r.y + r.h * 0.68,
        r.w * 0.26,
        r.h * 0.32,
        rgb(120, 88, 62),
    );
    // Sign.
    draw_rectangle(r.x + r.w * 0.5 - 40.0, r.y + r.h * 0.56, 80.0, 24.0, cream);
    draw_text(
        "SHOP",
        r.x + r.w * 0.5 - 24.0,
        r.y + r.h * 0.56 + 19.0,
        20.0,
        rgb(68, 104, 140),
    );
    // Seed sacks.
    draw_circle(r.x + 24.0, r.y + r.h * 0.86, 9.0, rgb(196, 160, 82));
    draw_circle(r.x + 40.0, r.y + r.h * 0.9, 7.0, rgb(176, 142, 72));
}

fn draw_market(r: Rect) {
    let wood = rgb(154, 112, 72);
    let wood_dark = rgb(108, 76, 46);
    let cream = rgb(242, 228, 198);
    let red = rgb(190, 86, 74);
    let green = rgb(96, 148, 108);

    // Two stalls side by side.
    for (i, stripe) in [red, green].iter().enumerate() {
        let sx = r.x + 14.0 + i as f32 * r.w * 0.5;
        let sw = r.w * 0.5 - 22.0;
        draw_rectangle(sx, r.y + r.h * 0.28, sw, r.h * 0.62, wood);
        draw_rectangle(sx, r.y + r.h * 0.28, sw, 6.0, wood_dark);
        // Awning.
        let count = 5;
        for s in 0..count {
            let c = if s % 2 == 0 { *stripe } else { cream };
            draw_rectangle(
                sx + s as f32 * sw / count as f32,
                r.y + r.h * 0.16,
                sw / count as f32,
                r.h * 0.18,
                c,
            );
        }
        draw_rectangle(sx, r.y + r.h * 0.34, sw, 4.0, wood_dark);
        // Counter and crates.
        draw_rectangle(sx + 6.0, r.y + r.h * 0.62, sw - 12.0, 10.0, cream);
        draw_rectangle(sx + 10.0, r.y + r.h * 0.74, 22.0, 18.0, rgb(184, 140, 78));
        draw_rectangle(sx + 38.0, r.y + r.h * 0.76, 18.0, 16.0, rgb(168, 126, 70));
        draw_circle(sx + 21.0, r.y + r.h * 0.72, 5.0, stripe_mix(*stripe));
        draw_circle(sx + 47.0, r.y + r.h * 0.74, 4.0, rgb(230, 196, 96));
    }
    // Sign.
    draw_rectangle(r.x + r.w * 0.5 - 58.0, r.y + r.h * 0.02, 116.0, 26.0, cream);
    draw_text(
        "MARKET",
        r.x + r.w * 0.5 - 44.0,
        r.y + r.h * 0.02 + 20.0,
        20.0,
        rgb(150, 70, 62),
    );
}

fn stripe_mix(c: Color) -> Color {
    Color::new(
        (c.r + 0.4).min(1.0),
        (c.g + 0.35).min(1.0),
        (c.b + 0.25).min(1.0),
        1.0,
    )
}

fn draw_well(r: Rect) {
    let cx = r.x + r.w * 0.5;
    let cy = r.y + r.h * 0.6;
    let stone = rgb(146, 144, 138);
    let stone_dark = rgb(102, 100, 96);
    let wood = rgb(154, 112, 70);
    let wood_dark = rgb(108, 76, 46);
    let water = rgb(92, 154, 196);

    draw_circle(cx + 6.0, cy + 8.0, 27.0, rgba(40, 30, 30, 80));
    draw_circle(cx, cy, 26.0, stone_dark);
    draw_circle(cx, cy, 23.0, stone);
    draw_circle(cx, cy, 16.0, rgb(70, 78, 84));
    draw_circle(cx, cy - 1.0, 13.0, water);
    draw_circle(cx - 4.0, cy - 4.0, 4.0, rgba(190, 226, 246, 160));

    // Posts and roof.
    draw_rectangle(cx - 24.0, cy - 44.0, 6.0, 38.0, wood_dark);
    draw_rectangle(cx + 18.0, cy - 44.0, 6.0, 38.0, wood_dark);
    draw_rectangle(cx - 22.0, cy - 42.0, 3.0, 32.0, wood);
    draw_rectangle(cx + 20.0, cy - 42.0, 3.0, 32.0, wood);
    draw_rectangle(cx - 34.0, cy - 56.0, 68.0, 14.0, wood_dark);
    draw_rectangle(cx - 30.0, cy - 54.0, 60.0, 9.0, wood);
    // Bucket.
    draw_rectangle(cx - 5.0, cy - 26.0, 10.0, 9.0, wood);
    draw_line(cx, cy - 26.0, cx, cy - 36.0, 2.0, wood_dark);
}

// ---------------------------------------------------------------------------
// Sorted entities
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Layer {
    Crop(usize),
    Animal(usize),
    Player,
    Vehicle,
    Building(usize),
    Buyer,
    Pest(usize),
}

fn draw_entities(game: &Game, assets: &Assets) {
    let mut layers: Vec<(f32, Layer)> = Vec::new();

    for (i, plot) in game.plots.iter().enumerate() {
        if plot.crop.is_some() {
            layers.push((plot.center().y + 18.0, Layer::Crop(i)));
        }
    }
    for (i, animal) in game.animals.iter().enumerate() {
        layers.push((animal.vec().y + 10.0, Layer::Animal(i)));
    }
    if !game.player.in_vehicle {
        layers.push((game.player.vec().y + 6.0, Layer::Player));
    }
    if game.vehicle.owned {
        layers.push((game.vehicle.vec().y + 10.0, Layer::Vehicle));
    }
    for (i, building) in BUILDINGS.iter().enumerate() {
        layers.push((
            (building.rect.y + building.rect.h) as f32 * TILE,
            Layer::Building(i),
        ));
    }
    layers.push((
        tile_center(MARKET_POINT.0, MARKET_POINT.1).y + 6.0,
        Layer::Buyer,
    ));
    for (i, pest) in game.pests.iter().enumerate() {
        layers.push((pest.pos[1] + 6.0, Layer::Pest(i)));
    }

    layers.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    for (_, layer) in layers {
        match layer {
            Layer::Crop(i) => draw_crop(game, assets, i),
            Layer::Animal(i) => draw_animal(game, assets, i),
            Layer::Player => draw_player(game, assets),
            Layer::Vehicle => draw_vehicle(game, assets),
            Layer::Building(i) => draw_building(BUILDINGS[i].kind),
            Layer::Buyer => draw_buyer(assets),
            Layer::Pest(i) => draw_pest(game, assets, i),
        }
    }
}

fn draw_crop(game: &Game, assets: &Assets, index: usize) {
    let plot = &game.plots[index];
    let Some(crop) = plot.crop else {
        return;
    };
    let center = plot.center();
    let dest = if plot.withered {
        vec2(48.0, 36.0)
    } else {
        vec2(50.0, 50.0)
    };
    let tint = if plot.withered {
        rgb(112, 92, 74)
    } else if plot.stressed {
        rgb(206, 182, 130)
    } else if plot.is_watered() || plot.is_mature() {
        WHITE
    } else {
        rgb(226, 212, 186)
    };
    draw_texture_ex(
        assets.crop(crop, plot.visual_stage()),
        center.x - dest.x * 0.5,
        center.y - dest.y * if plot.withered { 0.52 } else { 0.66 },
        tint,
        DrawTextureParams {
            dest_size: Some(dest),
            ..Default::default()
        },
    );
}

fn draw_animal(game: &Game, assets: &Assets, index: usize) {
    let animal = &game.animals[index];
    let pos = animal.vec();
    let bob_speed = if animal.state == crate::animals::AnimalState::Chasing {
        12.0
    } else {
        5.0
    };
    let bob = (animal.anim_time * bob_speed).sin()
        * match animal.state {
            crate::animals::AnimalState::Chasing => 2.5,
            crate::animals::AnimalState::Walking => 1.5,
            _ => 0.5,
        };
    draw_ellipse(pos.x, pos.y + 6.0, 28.0, 8.0, 0.0, rgba(40, 30, 30, 70));
    let dest = vec2(50.0, 37.0);
    draw_texture_ex(
        assets.animal(animal.id),
        pos.x - dest.x * 0.5,
        pos.y - dest.y + 8.0 + bob,
        WHITE,
        DrawTextureParams {
            dest_size: Some(dest),
            flip_x: animal.facing_left,
            ..Default::default()
        },
    );
    // Little sleep bubble.
    if animal.state == crate::animals::AnimalState::Sleeping {
        let t = ((get_time() * 1.5).sin() * 0.5 + 0.5) as f32;
        draw_circle(
            pos.x + 20.0,
            pos.y - 26.0 - t * 3.0,
            4.0,
            rgba(240, 238, 228, 180),
        );
    }
    // Active passive sparkle.
    if animal.is_passive_active() {
        let pulse = ((get_time() * 4.0).sin() * 0.5 + 0.5) as f32;
        draw_circle(
            pos.x - 16.0,
            pos.y - 24.0,
            2.5 + pulse * 1.0,
            rgba(154, 224, 138, 200),
        );
    }
    // Hunger alert badge.
    if animal.is_hungry() {
        let color = if animal.hunger <= 0.0 {
            rgb(234, 96, 86)
        } else {
            rgb(236, 174, 84)
        };
        draw_circle(pos.x, pos.y - 30.0, 4.5, rgba(24, 24, 30, 200));
        draw_rectangle(pos.x - 1.0, pos.y - 33.5, 2.0, 4.5, color);
        draw_rectangle(pos.x - 1.0, pos.y - 28.0, 2.0, 1.5, color);
    }
}

fn draw_player(game: &Game, assets: &Assets) {
    let pos = game.player.vec();
    draw_ellipse(pos.x, pos.y + 2.0, 22.0, 7.0, 0.0, rgba(40, 30, 30, 80));
    let dest = vec2(28.0, 42.0);
    draw_texture_ex(
        assets.player(game.player.dir, game.player.frame()),
        pos.x - dest.x * 0.5,
        pos.y - dest.y + 6.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(dest),
            ..Default::default()
        },
    );
}

fn draw_vehicle(game: &Game, assets: &Assets) {
    let pos = game.vehicle.vec();
    let dest = match game.vehicle.kind {
        VehicleKind::Pickup => vec2(62.0, 44.0),
        VehicleKind::DeliveryTruck => vec2(72.0, 50.0),
    };
    draw_ellipse(
        pos.x + 4.0,
        pos.y + 14.0,
        dest.x * 0.55,
        10.0,
        0.0,
        rgba(35, 28, 28, 90),
    );
    draw_texture_ex(
        assets.vehicle(game.vehicle.kind, game.vehicle.facing),
        pos.x - dest.x * 0.5,
        pos.y - dest.y + 16.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(dest),
            ..Default::default()
        },
    );
}

fn draw_buyer(assets: &Assets) {
    let pos = tile_center(MARKET_POINT.0, MARKET_POINT.1);
    draw_ellipse(pos.x, pos.y + 2.0, 20.0, 6.0, 0.0, rgba(40, 30, 30, 80));
    let dest = vec2(26.0, 40.0);
    draw_texture_ex(
        assets.player(crate::input::Dir::South, 0),
        pos.x - dest.x * 0.5,
        pos.y - dest.y + 6.0,
        rgb(240, 214, 170),
        DrawTextureParams {
            dest_size: Some(dest),
            ..Default::default()
        },
    );
    draw_text(
        "BUYER",
        pos.x - 24.0,
        pos.y - 40.0,
        14.0,
        rgb(250, 236, 196),
    );
}

fn draw_pest(game: &Game, assets: &Assets, index: usize) {
    let pest = &game.pests[index];
    let pos = Vec2::from(pest.pos);
    let bob = ((get_time() * 8.0).sin() * 2.0) as f32;
    let (tex, dest) = match pest.kind {
        crate::pests::PestKind::Crow => (&assets.crow, vec2(22.0, 20.0)),
        crate::pests::PestKind::Rat => (&assets.rat, vec2(22.0, 20.0)),
        crate::pests::PestKind::Robber => (&assets.robber, vec2(26.0, 30.0)),
    };
    draw_texture_ex(
        tex,
        pos.x - dest.x * 0.5,
        pos.y - dest.y * 0.5 + bob,
        WHITE,
        DrawTextureParams {
            dest_size: Some(dest),
            ..Default::default()
        },
    );
    if pest.target_plot.is_some() {
        let pulse = ((get_time() * 7.0).sin() * 0.5 + 0.5) as f32;
        let badge = if pest.kind == crate::pests::PestKind::Robber {
            rgba(220, 64, 58, (160.0 + pulse * 90.0) as u8)
        } else {
            rgba(232, 148, 56, (160.0 + pulse * 90.0) as u8)
        };
        draw_circle(pos.x, pos.y - dest.y * 0.5 - 6.0, 5.0, badge);
        draw_rectangle(pos.x - 1.0, pos.y - dest.y * 0.5 - 9.5, 2.0, 4.5, WHITE);
        draw_rectangle(pos.x - 1.0, pos.y - dest.y * 0.5 - 4.0, 2.0, 1.5, WHITE);
    }
}

// ---------------------------------------------------------------------------
// Highlights
// ---------------------------------------------------------------------------

fn draw_target_highlight(game: &Game) {
    let Some(target) = game.ui.target else {
        return;
    };
    let pulse = (get_time() * 4.0).sin() * 0.5 + 0.5;
    let color = rgba(250, 220, 120, (120.0 + pulse * 100.0) as u8);
    match target {
        Target::Plot(index) => {
            let center = game.plots[index].center();
            let rect = plot_rect(center);
            draw_rectangle_lines(
                rect.x - 4.0,
                rect.y - 4.0,
                rect.w + 8.0,
                rect.h + 8.0,
                3.0,
                color,
            );
        }
        Target::Gate => {
            draw_rectangle_lines(
                GATE_MIN_X as f32 * TILE,
                GATE_Y as f32 * TILE,
                (GATE_MAX_X - GATE_MIN_X + 1) as f32 * TILE,
                TILE,
                3.0,
                color,
            );
        }
        Target::Well => {
            let p = tile_center(WELL_POINT.0, WELL_POINT.1);
            draw_circle_lines(p.x, p.y - 8.0, 42.0, 3.0, color);
        }
        Target::Shop => {
            let p = tile_center(SHOP_POINT.0, SHOP_POINT.1);
            draw_circle_lines(p.x, p.y - 10.0, 40.0, 3.0, color);
        }
        Target::Storage => {
            let p = tile_center(STORAGE_POINT.0, STORAGE_POINT.1);
            draw_circle_lines(p.x, p.y - 10.0, 38.0, 3.0, color);
        }
        Target::Market => {
            let p = tile_center(MARKET_POINT.0, MARKET_POINT.1);
            draw_circle_lines(p.x, p.y - 10.0, 42.0, 3.0, color);
        }
        Target::Animal(index) => {
            if let Some(animal) = game.animals.get(index) {
                let p = animal.vec();
                draw_ellipse_lines(p.x, p.y + 4.0, 28.0, 10.0, 0.0, 3.0, color);
            }
        }
        Target::Vehicle => {
            let p = game.vehicle.vec();
            draw_rectangle_lines(p.x - 34.0, p.y - 24.0, 68.0, 48.0, 3.0, color);
        }
        Target::Pest(index) => {
            if let Some(pest) = game.pests.get(index) {
                let p = Vec2::from(pest.pos);
                draw_circle_lines(p.x, p.y, 20.0, 3.0, color);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Night tint and lantern glow
// ---------------------------------------------------------------------------

fn project(p: Vec2, view: &View, screen: Vec2) -> Vec2 {
    (p - view.target) * camera_zoom() + screen * 0.5
}

fn draw_night(game: &Game, view: &View, screen: Vec2) {
    let alpha = game.clock.night_alpha();
    if alpha <= 0.01 {
        return;
    }
    draw_rectangle(
        0.0,
        0.0,
        screen.x,
        screen.y,
        rgba(18, 26, 58, (alpha * 255.0) as u8),
    );

    let glow_alpha = (alpha * 90.0) as u8;
    let lights = [
        tile_center(WELL_POINT.0, WELL_POINT.1),
        tile_center(SHOP_POINT.0, SHOP_POINT.1),
        tile_center(MARKET_POINT.0, MARKET_POINT.1),
        tile_center(STORAGE_POINT.0, STORAGE_POINT.1),
    ];
    for light in lights {
        let screen_pos = project(light, view, screen);
        draw_circle(
            screen_pos.x,
            screen_pos.y,
            120.0,
            rgba(255, 196, 110, glow_alpha / 2),
        );
        draw_circle(
            screen_pos.x,
            screen_pos.y,
            70.0,
            rgba(255, 210, 130, glow_alpha),
        );
    }
}
