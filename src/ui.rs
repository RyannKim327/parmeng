//! Screen-space HUD and modal interfaces.

use macroquad::prelude::*;

use crate::animals::effects_at;
use crate::config::BACKPACK_SLOTS;
use crate::data::{CropId, ItemId};
use crate::economy::ShopAction;
use crate::game::{Game, Overlay, Target};
use crate::input::{HOTBAR_SLOTS, InputState, SelectedTool};
use crate::sprites::Assets;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}

fn c_text() -> Color {
    rgb(242, 236, 216)
}
fn c_muted() -> Color {
    rgb(178, 170, 150)
}
fn c_gold() -> Color {
    rgb(244, 208, 104)
}
fn c_green() -> Color {
    rgb(154, 214, 146)
}
fn c_red() -> Color {
    rgb(234, 138, 124)
}
fn c_blue() -> Color {
    rgb(146, 196, 240)
}
fn c_panel() -> Color {
    rgba(26, 30, 42, 242)
}
fn c_panel_light() -> Color {
    rgba(42, 47, 64, 240)
}
fn c_border() -> Color {
    rgba(208, 182, 120, 230)
}
fn c_shadow() -> Color {
    rgba(0, 0, 0, 120)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UiAction {
    Shop(ShopAction),
    Deposit,
    LoadTruck,
    UnloadTruck,
    SellOne(ItemId),
    SellAll,
    ConfirmSell,
    CancelSell,
    Close,
    Hotbar(usize),
    PickBackpackSlot(usize),
    ClearHand,
}

// ---------------------------------------------------------------------------
// Layout helpers (shared by drawing and input)
// ---------------------------------------------------------------------------

fn panel_rect(screen: Vec2) -> Rect {
    let w = (screen.x - 80.0).min(900.0);
    let h = (screen.y - 64.0).min(610.0);
    Rect::new((screen.x - w) * 0.5, (screen.y - h) * 0.5, w, h)
}

fn close_button(panel: Rect) -> Rect {
    Rect::new(
        panel.x + panel.w - 112.0,
        panel.y + panel.h - 42.0,
        96.0,
        28.0,
    )
}

fn shop_cells(screen: Vec2, count: usize) -> Vec<Rect> {
    let panel = panel_rect(screen);
    let cols = 2;
    let rows = count.div_ceil(cols);
    let top = panel.y + 76.0;
    let bottom = panel.y + panel.h - 52.0;
    let usable_w = panel.w - 48.0;
    let cw = (usable_w - 16.0) / cols as f32;
    let ch = (bottom - top) / rows.max(1) as f32;
    let mut cells = Vec::with_capacity(count);
    for i in 0..count {
        let col = i % cols;
        let row = i / cols;
        cells.push(Rect::new(
            panel.x + 16.0 + col as f32 * (cw + 16.0),
            top + row as f32 * ch + 3.0,
            cw,
            ch - 6.0,
        ));
    }
    cells
}

fn buy_button(cell: Rect) -> Rect {
    Rect::new(cell.x + cell.w - 82.0, cell.y + cell.h - 30.0, 72.0, 24.0)
}

fn storage_columns(panel: Rect) -> [Rect; 3] {
    let top = panel.y + 82.0;
    let height = panel.h - 168.0;
    let cw = (panel.w - 64.0) / 3.0;
    [
        Rect::new(panel.x + 16.0, top, cw, height),
        Rect::new(panel.x + 32.0 + cw, top, cw, height),
        Rect::new(panel.x + 48.0 + cw * 2.0, top, cw, height),
    ]
}

fn backpack_slot_rects(col: Rect) -> Vec<Rect> {
    let cols = 4;
    let rows = BACKPACK_SLOTS.div_ceil(cols);
    let pad_x = 12.0;
    let gap = 6.0;
    let top = col.y + 38.0;
    let max_w = (col.w - pad_x * 2.0 - gap * (cols - 1) as f32) / cols as f32;
    let max_h = (col.h - 110.0 - gap * (rows - 1) as f32) / rows as f32;
    let size = max_w.min(max_h).max(28.0);
    let grid_w = size * cols as f32 + gap * (cols - 1) as f32;
    let start_x = col.x + (col.w - grid_w) * 0.5;
    let mut out = Vec::with_capacity(BACKPACK_SLOTS);
    for i in 0..BACKPACK_SLOTS {
        let c = i % cols;
        let r = i / cols;
        out.push(Rect::new(
            start_x + c as f32 * (size + gap),
            top + r as f32 * (size + gap),
            size,
            size,
        ));
    }
    out
}

fn clear_hand_button(col: Rect) -> Rect {
    Rect::new(col.x + 12.0, col.y + col.h - 34.0, col.w - 24.0, 24.0)
}

fn storage_buttons(panel: Rect) -> Vec<(Rect, UiAction)> {
    let y = panel.y + panel.h - 42.0;
    vec![
        (Rect::new(panel.x + 16.0, y, 178.0, 28.0), UiAction::Deposit),
        (
            Rect::new(panel.x + 202.0, y, 150.0, 28.0),
            UiAction::LoadTruck,
        ),
        (
            Rect::new(panel.x + 360.0, y, 156.0, 28.0),
            UiAction::UnloadTruck,
        ),
        (close_button(panel), UiAction::Close),
    ]
}

fn market_list_rect(panel: Rect) -> Rect {
    Rect::new(
        panel.x + 16.0,
        panel.y + 82.0,
        panel.w * 0.6 - 20.0,
        panel.h - 142.0,
    )
}

fn market_row_rect(panel: Rect, index: usize) -> Rect {
    let list = market_list_rect(panel);
    Rect::new(list.x, list.y + index as f32 * 36.0, list.w, 32.0)
}

fn sell_button(row: Rect) -> Rect {
    Rect::new(row.x + row.w - 86.0, row.y + 3.0, 82.0, 24.0)
}

fn market_buttons(panel: Rect) -> Vec<(Rect, UiAction)> {
    vec![
        (
            Rect::new(panel.x + panel.w - 216.0, panel.y + 96.0, 200.0, 38.0),
            UiAction::SellAll,
        ),
        (close_button(panel), UiAction::Close),
    ]
}

fn confirm_rect(screen: Vec2) -> Rect {
    Rect::new(screen.x * 0.5 - 210.0, screen.y * 0.5 - 100.0, 420.0, 200.0)
}

fn confirm_buttons(screen: Vec2) -> Vec<(Rect, UiAction)> {
    let r = confirm_rect(screen);
    vec![
        (
            Rect::new(r.x + 40.0, r.y + r.h - 58.0, 150.0, 34.0),
            UiAction::ConfirmSell,
        ),
        (
            Rect::new(r.x + r.w - 190.0, r.y + r.h - 58.0, 150.0, 34.0),
            UiAction::CancelSell,
        ),
    ]
}

fn hotbar_rect(screen: Vec2, index: usize) -> Rect {
    let slot = 58.0;
    let gap = 6.0;
    let total = HOTBAR_SLOTS as f32 * slot + (HOTBAR_SLOTS - 1) as f32 * gap;
    let x = (screen.x - total) * 0.5 + index as f32 * (slot + gap);
    Rect::new(x, screen.y - 82.0, slot, slot)
}

fn buttons(game: &Game, screen: Vec2) -> Vec<(Rect, UiAction)> {
    let panel = panel_rect(screen);
    match game.ui.overlay {
        Overlay::None => (0..HOTBAR_SLOTS)
            .map(|i| (hotbar_rect(screen, i), UiAction::Hotbar(i)))
            .collect(),
        Overlay::Shop => {
            let entries = game.shop_entries();
            shop_cells(screen, entries.len())
                .into_iter()
                .zip(entries)
                .map(|(cell, entry)| (buy_button(cell), UiAction::Shop(entry.action)))
                .collect()
        }
        Overlay::Storage => storage_buttons(panel),
        Overlay::Market => {
            if game.ui.pending_sell_all {
                confirm_buttons(screen)
            } else {
                let mut out: Vec<(Rect, UiAction)> = game
                    .market_items()
                    .iter()
                    .enumerate()
                    .map(|(i, (item, _))| {
                        (
                            sell_button(market_row_rect(panel, i)),
                            UiAction::SellOne(*item),
                        )
                    })
                    .collect();
                out.extend(market_buttons(panel));
                out
            }
        }
        Overlay::Inventory => {
            let cols = storage_columns(panel);
            let mut out: Vec<(Rect, UiAction)> = backpack_slot_rects(cols[0])
                .into_iter()
                .enumerate()
                .map(|(i, r)| (r, UiAction::PickBackpackSlot(i)))
                .collect();
            out.push((clear_hand_button(cols[0]), UiAction::ClearHand));
            out.push((close_button(panel), UiAction::Close));
            out
        }
        Overlay::Help => vec![(close_button(panel), UiAction::Close)],
    }
}

// ---------------------------------------------------------------------------
// Input
// ---------------------------------------------------------------------------

pub fn handle_input(game: &mut Game, input: &InputState) {
    let screen = vec2(screen_width(), screen_height());

    if input.toggle_inventory {
        match game.ui.overlay {
            Overlay::Inventory => game.close_overlay(),
            Overlay::None => game.ui.overlay = Overlay::Inventory,
            _ => {}
        }
    }
    if input.toggle_help {
        match game.ui.overlay {
            Overlay::Help => game.close_overlay(),
            Overlay::None => game.ui.overlay = Overlay::Help,
            _ => {}
        }
    }
    if input.close && game.ui.overlay != Overlay::None {
        game.close_overlay();
        return;
    }

    if !input.click {
        return;
    }
    if game.ui.pending_sell_all {
        for (rect, action) in confirm_buttons(screen) {
            if rect.contains(input.mouse) {
                execute(game, action);
                return;
            }
        }
        return;
    }
    for (rect, action) in buttons(game, screen) {
        if rect.contains(input.mouse) {
            execute(game, action);
            return;
        }
    }
}

fn execute(game: &mut Game, action: UiAction) {
    match action {
        UiAction::Shop(action) => game.apply_shop_action(action),
        UiAction::Deposit => {
            game.deposit_all_produce();
        }
        UiAction::LoadTruck => {
            game.load_truck_from_storage();
        }
        UiAction::UnloadTruck => {
            game.unload_truck_to_storage();
        }
        UiAction::SellOne(item) => {
            game.sell_one(item);
        }
        UiAction::SellAll => {
            if game.market_items().is_empty() {
                game.toast("The truck cargo is empty.", (220, 190, 160));
            } else {
                game.ui.pending_sell_all = true;
            }
        }
        UiAction::ConfirmSell => {
            game.sell_all();
        }
        UiAction::CancelSell => {
            game.ui.pending_sell_all = false;
        }
        UiAction::Close => game.close_overlay(),
        UiAction::Hotbar(i) => {
            let slot = i.min(HOTBAR_SLOTS - 1);
            if slot == HOTBAR_SLOTS - 1
                && game.ui.hotbar == slot
                && game.active_feed_crop().is_none()
            {
                game.ui.overlay = Overlay::Inventory;
            } else {
                game.ui.hotbar = slot;
            }
        }
        UiAction::PickBackpackSlot(slot) => {
            let items: Vec<(ItemId, u32)> = game
                .inventory
                .items
                .iter()
                .filter(|(_, q)| **q > 0)
                .map(|(i, q)| (*i, *q))
                .collect();
            if let Some((item, _)) = items.get(slot).copied() {
                if item.is_produce() {
                    if game.active_feed_crop() == Some(item) {
                        game.select_feed_crop(None);
                        game.toast("Cleared Backpack slot 9.", (200, 195, 170));
                    } else {
                        game.select_feed_crop(Some(item));
                        game.toast(
                            format!("Selected {} in slot 9 for feeding.", item.name()),
                            (170, 224, 150),
                        );
                    }
                } else if let Some(crop) = item.crop() {
                    game.ui.hotbar = 2 + crop.index();
                    game.toast(format!("Selected {}.", item.name()), (200, 220, 170));
                }
            }
        }
        UiAction::ClearHand => {
            game.select_feed_crop(None);
        }
    }
}

// ---------------------------------------------------------------------------
// Drawing entry point
// ---------------------------------------------------------------------------

pub fn draw(game: &Game, assets: &Assets) {
    let screen = vec2(screen_width(), screen_height());
    draw_top_bars(game, screen);
    draw_hotbar(game, screen);

    if game.ui.overlay == Overlay::None {
        draw_prompt(game, screen);
        draw_context_panel(game, assets, screen);
    } else {
        draw_overlay(game, assets, screen);
    }

    draw_toasts(game, screen);
}

fn draw_top_bars(game: &Game, screen: Vec2) {
    let panel = Rect::new(
        16.0,
        16.0,
        286.0,
        if game.vehicle.owned { 108.0 } else { 84.0 },
    );
    panel_box(panel, false);
    draw_text(
        format!("${}", game.money),
        panel.x + 16.0,
        panel.y + 30.0,
        26.0,
        c_gold(),
    );
    draw_text(
        game.clock.label(),
        panel.x + 16.0,
        panel.y + 56.0,
        17.0,
        c_text(),
    );
    if game.vehicle.owned {
        draw_text(
            format!(
                "{}  {}/{} cargo",
                game.vehicle.name(),
                game.vehicle.cargo_used(),
                game.vehicle.capacity()
            ),
            panel.x + 16.0,
            panel.y + 80.0,
            14.0,
            c_muted(),
        );
    }
    if game.player.in_vehicle {
        draw_text(
            "DRIVING — Q to exit",
            panel.x + 16.0,
            panel.y + 98.0,
            13.0,
            c_blue(),
        );
    }

    let hint = "F1 help · F5 save · F9 load";
    let width = measure_text(hint, None, 15, 1.0).width;
    draw_text(
        hint,
        screen.x - width - 18.0,
        30.0,
        15.0,
        rgba(242, 236, 216, 190),
    );
}

fn draw_hotbar(game: &Game, screen: Vec2) {
    for i in 0..HOTBAR_SLOTS {
        let rect = hotbar_rect(screen, i);
        let selected = i == game.ui.hotbar;
        let bg = if selected {
            rgb(58, 64, 82)
        } else {
            rgba(32, 36, 48, 220)
        };
        draw_rectangle(rect.x + 2.0, rect.y + 3.0, rect.w, rect.h, c_shadow());
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if selected { 3.0 } else { 2.0 },
            if selected {
                c_gold()
            } else {
                rgba(160, 152, 126, 180)
            },
        );

        draw_text(
            format!("{}", i + 1),
            rect.x + 5.0,
            rect.y + 14.0,
            12.0,
            c_muted(),
        );

        let tool = SelectedTool::from_slot(i);
        let icon = Rect::new(rect.x + 16.0, rect.y + 17.0, 26.0, 26.0);
        draw_tool_icon(tool, icon, game);

        match tool {
            SelectedTool::Hoe => {
                draw_text("Hoe", rect.x + 12.0, rect.y + 54.0, 11.0, c_muted());
            }
            SelectedTool::WateringCan => {
                draw_text(
                    format!("{}/{}", game.can.water, game.can.capacity),
                    rect.x + 8.0,
                    rect.y + 54.0,
                    11.0,
                    c_blue(),
                );
            }
            SelectedTool::Seed(crop) => {
                let count = game.inventory.count(ItemId::seed_for(crop));
                draw_text(
                    format!("×{count}"),
                    rect.x + 32.0,
                    rect.y + 54.0,
                    12.0,
                    if count > 0 { c_text() } else { c_red() },
                );
            }
            SelectedTool::Backpack => {
                if let Some(item) = game.active_feed_crop() {
                    let count = game.inventory.count(item);
                    draw_text(
                        format!("×{count}"),
                        rect.x + 32.0,
                        rect.y + 54.0,
                        12.0,
                        c_green(),
                    );
                } else {
                    draw_text("Bag", rect.x + 17.0, rect.y + 54.0, 11.0, c_muted());
                }
            }
        }
    }

    // Selected item label.
    let label = game.selected_label();
    let width = measure_text(&label, None, 16, 1.0).width;
    let y = screen.y - 112.0;
    draw_rectangle(
        screen.x * 0.5 - width * 0.5 - 12.0,
        y - 18.0,
        width + 24.0,
        26.0,
        rgba(26, 30, 42, 220),
    );
    draw_text(&label, screen.x * 0.5 - width * 0.5, y, 16.0, c_text());
}

fn draw_prompt(game: &Game, screen: Vec2) {
    let Some(prompt) = game.prompt_text() else {
        return;
    };
    let width = measure_text(&prompt, None, 18, 1.0).width;
    let y = screen.y - 146.0;
    draw_rectangle(
        screen.x * 0.5 - width * 0.5 - 16.0,
        y - 20.0,
        width + 32.0,
        30.0,
        rgba(20, 24, 34, 225),
    );
    draw_rectangle_lines(
        screen.x * 0.5 - width * 0.5 - 16.0,
        y - 20.0,
        width + 32.0,
        30.0,
        2.0,
        rgba(208, 182, 120, 180),
    );
    draw_text(&prompt, screen.x * 0.5 - width * 0.5, y, 18.0, c_gold());
}

fn draw_context_panel(game: &Game, assets: &Assets, screen: Vec2) {
    let panel_y = screen.y - 262.0;
    match game.ui.target {
        Some(Target::Plot(index)) => {
            let plot = &game.plots[index];
            let panel = Rect::new(16.0, panel_y, 336.0, 148.0);
            panel_box(panel, false);
            draw_text("CROP PLOT", panel.x + 14.0, panel.y + 22.0, 15.0, c_gold());

            let title = match plot.crop {
                Some(crop) => crop.def().name,
                None => {
                    if plot.tilled {
                        "Tilled soil"
                    } else {
                        "Untilled soil"
                    }
                }
            };
            draw_text(title, panel.x + 14.0, panel.y + 48.0, 20.0, c_text());

            if let Some(crop) = plot.crop {
                let stage = plot.visual_stage();
                let dest = vec2(44.0, 44.0);
                draw_texture_ex(
                    assets.crop(crop, stage),
                    panel.x + panel.w - 58.0,
                    panel.y + 30.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(dest),
                        ..Default::default()
                    },
                );

                draw_text(
                    format!("Stage: {}", plot.stage_name()),
                    panel.x + 14.0,
                    panel.y + 72.0,
                    15.0,
                    c_text(),
                );
                let (water, water_color) = if plot.withered {
                    (
                        "WITHERED — press E/Space to clear".to_string(),
                        c_red(),
                    )
                } else if plot.is_mature() {
                    if plot.stressed {
                        (
                            "Ready to harvest (Wilted — 50% value)".to_string(),
                            c_red(),
                        )
                    } else {
                        ("Ready to harvest".to_string(), c_gold())
                    }
                } else if plot.is_watered() {
                    (
                        format!("Watered: {:.0}s left", plot.water_remaining),
                        c_blue(),
                    )
                } else if plot.stressed {
                    let wither_left = (plot.wither_threshold() - plot.dry_secs).max(0.0);
                    (
                        format!("Wilting (50% value) · withers in {:.0}s", wither_left),
                        c_red(),
                    )
                } else {
                    let wilt_left = (plot.stress_threshold() - plot.dry_secs).max(0.0);
                    (
                        format!("Dry (25% growth) · wilts in {:.0}s", wilt_left),
                        c_gold(),
                    )
                };
                draw_text(&water, panel.x + 14.0, panel.y + 92.0, 14.0, water_color);
                if !plot.is_mature() && !plot.withered {
                    draw_text(
                        format!("Matures in {:.0}s of watered growth", plot.remaining_secs()),
                        panel.x + 14.0,
                        panel.y + 112.0,
                        13.0,
                        c_muted(),
                    );
                }
                let effects = effects_at(&game.animals, plot.center());
                if effects.growth_mult > 1.001
                    || effects.yield_bonus > 0.001
                    || effects.mutation_chance > 0.001
                {
                    let mut parts = Vec::new();
                    if effects.growth_mult > 1.001 {
                        parts.push(format!("growth ×{:.2}", effects.growth_mult));
                    }
                    if effects.yield_bonus > 0.001 {
                        parts.push(format!("yield +{:.0}%", effects.yield_bonus * 100.0));
                    }
                    if effects.mutation_chance > 0.001 {
                        parts.push(format!("mutation {:.0}%", effects.mutation_chance * 100.0));
                    }
                    draw_text(
                        format!("Animal: {}", parts.join(" · ")),
                        panel.x + 14.0,
                        panel.y + 132.0,
                        12.0,
                        c_green(),
                    );
                }
            } else {
                draw_text(
                    if plot.tilled {
                        "Select seeds in the hotbar, then press E/Space to plant."
                    } else {
                        "Select the hoe (1) and press E/Space to till the soil."
                    },
                    panel.x + 14.0,
                    panel.y + 76.0,
                    13.0,
                    c_muted(),
                );
            }
        }
        Some(Target::Animal(index)) => {
            let Some(animal) = game.animals.get(index) else {
                return;
            };
            let def = animal.def();
            let panel = Rect::new(16.0, panel_y - 10.0, 392.0, 158.0);
            panel_box(panel, false);
            draw_text("ANIMAL", panel.x + 14.0, panel.y + 22.0, 15.0, c_gold());
            draw_text(
                format!("{}  ·  {}", def.name, animal_state_name(animal.state)),
                panel.x + 14.0,
                panel.y + 46.0,
                19.0,
                c_text(),
            );
            draw_text(
                format!("{}: {}", def.ability_name(), def.ability_description()),
                panel.x + 14.0,
                panel.y + 68.0,
                13.0,
                c_green(),
            );
            let (passive_text, passive_color) = if animal.is_passive_active() {
                let secs = animal.passive_timer.ceil() as u32;
                (
                    format!("Passive: ACTIVE ({}m {:02}s left)", secs / 60, secs % 60),
                    c_green(),
                )
            } else if animal.hunger <= 0.0 {
                (
                    "Passive: INACTIVE (starving — feed crops!)".to_string(),
                    c_red(),
                )
            } else {
                (
                    "Passive: Ready — pet to trigger (1-5m)".to_string(),
                    c_gold(),
                )
            };
            draw_text(&passive_text, panel.x + 14.0, panel.y + 90.0, 13.0, passive_color);
            let hunger_color = if animal.hunger <= 0.0 {
                c_red()
            } else if animal.is_hungry() {
                c_gold()
            } else {
                c_muted()
            };
            draw_text(
                format!(
                    "Hunger: {:.0}%  ·  Happiness: {:.0}%",
                    animal.hunger * 100.0,
                    animal.happiness * 100.0
                ),
                panel.x + 14.0,
                panel.y + 112.0,
                14.0,
                hunger_color,
            );
            draw_text(
                "E/Space: pet (1-8) · feed chosen crop (slot 9 via Tab).",
                panel.x + 14.0,
                panel.y + 136.0,
                12.0,
                c_muted(),
            );
        }
        Some(Target::Pest(index)) => {
            let Some(pest) = game.pests.get(index) else {
                return;
            };
            let (header, name, hint) = match pest.kind {
                crate::pests::PestKind::Crow => (
                    "PEST",
                    "Crow",
                    "Press E or Space to shoo it away from your crops.",
                ),
                crate::pests::PestKind::Rat => (
                    "PEST",
                    "Rat",
                    "Press E or Space to shoo it away from your crops.",
                ),
                crate::pests::PestKind::Robber => (
                    "CROP ROBBER",
                    "Crop Robber",
                    "Press E or Space to chase it off before it steals!",
                ),
            };
            let panel = Rect::new(16.0, panel_y + 18.0, 360.0, 96.0);
            panel_box(panel, false);
            draw_text(header, panel.x + 14.0, panel.y + 22.0, 15.0, c_gold());
            draw_text(name, panel.x + 14.0, panel.y + 50.0, 20.0, c_red());
            draw_text(hint, panel.x + 14.0, panel.y + 76.0, 13.0, c_muted());
        }
        _ => {}
    }
}

fn animal_state_name(state: crate::animals::AnimalState) -> &'static str {
    match state {
        crate::animals::AnimalState::Idle => "idle",
        crate::animals::AnimalState::Grazing => "grazing",
        crate::animals::AnimalState::Walking => "wandering",
        crate::animals::AnimalState::Sleeping => "sleeping",
        crate::animals::AnimalState::Chasing => "chasing!",
    }
}

// ---------------------------------------------------------------------------
// Overlays
// ---------------------------------------------------------------------------

fn draw_overlay(game: &Game, assets: &Assets, screen: Vec2) {
    draw_rectangle(0.0, 0.0, screen.x, screen.y, rgba(8, 10, 16, 172));
    let panel = panel_rect(screen);

    match game.ui.overlay {
        Overlay::Shop => draw_shop(game, panel),
        Overlay::Storage => draw_storage(game, panel),
        Overlay::Market => draw_market(game, panel, screen),
        Overlay::Inventory => draw_inventory(game, panel),
        Overlay::Help => draw_help(game, panel),
        Overlay::None => {}
    }
    let _ = assets;
}

fn draw_shop(game: &Game, panel: Rect) {
    panel_box(panel, true);
    draw_overlay_header(panel, "FARM SHOP", game.money);
    let entries = game.shop_entries();
    let cells = shop_cells(vec2(screen_width(), screen_height()), entries.len());
    let mouse = Vec2::from(mouse_position());

    for (entry, cell) in entries.iter().zip(cells) {
        draw_rectangle(cell.x, cell.y, cell.w, cell.h, rgba(42, 47, 64, 240));
        draw_rectangle_lines(
            cell.x,
            cell.y,
            cell.w,
            cell.h,
            1.0,
            rgba(120, 118, 108, 160),
        );

        draw_action_icon(
            entry.action,
            Rect::new(cell.x + 8.0, cell.y + 9.0, 28.0, 28.0),
        );
        draw_text(&entry.name, cell.x + 42.0, cell.y + 22.0, 16.0, c_text());
        let price_text = format!("${}", entry.price);
        let price_w = measure_text(&price_text, None, 15, 1.0).width;
        draw_text(
            &price_text,
            cell.x + cell.w - price_w - 10.0,
            cell.y + 22.0,
            15.0,
            if entry.affordable(game.money) {
                c_gold()
            } else {
                c_red()
            },
        );
        draw_text(
            &entry.description,
            cell.x + 42.0,
            cell.y + 40.0,
            12.0,
            c_muted(),
        );

        let buy = buy_button(cell);
        let enabled = !entry.sold_out;
        let hover = enabled && buy.contains(mouse);
        draw_button(
            buy,
            if entry.sold_out { "SOLD" } else { "BUY" },
            enabled,
            hover,
        );
    }

    draw_text(
        "Click BUY to purchase. Seeds are used from the hotbar.",
        panel.x + 16.0,
        panel.y + panel.h - 23.0,
        14.0,
        c_muted(),
    );
    draw_button(
        close_button(panel),
        "Close",
        true,
        close_button(panel).contains(mouse),
    );
}

fn draw_storage(game: &Game, panel: Rect) {
    panel_box(panel, true);
    draw_overlay_header(panel, "FARM STORAGE", game.money);
    let cols = storage_columns(panel);
    let mouse = Vec2::from(mouse_position());

    draw_item_column(
        cols[0],
        "BACKPACK",
        game.inventory.items.iter().map(|(i, q)| (*i, *q)).collect(),
        None,
    );
    draw_item_column(
        cols[1],
        "BARN STORAGE",
        game.storage.items.iter().map(|(i, q)| (*i, *q)).collect(),
        None,
    );
    draw_item_column(
        cols[2],
        &format!(
            "TRUCK  {}/{}",
            game.vehicle.cargo_used(),
            game.vehicle.capacity()
        ),
        game.vehicle
            .cargo
            .items
            .iter()
            .map(|(i, q)| (*i, *q))
            .collect(),
        None,
    );

    draw_text(
        "Harvest → store in barn → park truck beside barn → load → drive to market.",
        panel.x + 16.0,
        panel.y + panel.h - 54.0,
        13.0,
        c_muted(),
    );

    for (rect, action) in storage_buttons(panel) {
        let label = match action {
            UiAction::Deposit => "Deposit all crops",
            UiAction::LoadTruck => "Load truck",
            UiAction::UnloadTruck => "Unload truck",
            UiAction::Close => "Close",
            _ => "",
        };
        draw_button(rect, label, true, rect.contains(mouse));
    }
}

fn draw_market(game: &Game, panel: Rect, screen: Vec2) {
    panel_box(panel, true);
    draw_overlay_header(panel, "MARKETPLACE", game.money);
    let list = market_list_rect(panel);
    draw_text("TRUCK CARGO", list.x, list.y - 10.0, 15.0, c_gold());
    let items = game.market_items();
    let mouse = Vec2::from(mouse_position());

    if items.is_empty() {
        draw_text(
            "No produce in the truck. Harvest, store, and load the truck first.",
            list.x + 4.0,
            list.y + 28.0,
            14.0,
            c_muted(),
        );
    }
    for (i, (item, qty)) in items.iter().enumerate() {
        let row = market_row_rect(panel, i);
        draw_rectangle(row.x, row.y, row.w, row.h, rgba(42, 47, 64, 220));
        draw_item_icon(*item, Rect::new(row.x + 6.0, row.y + 6.0, 20.0, 20.0));
        draw_text(item.name(), row.x + 34.0, row.y + 21.0, 16.0, c_text());
        draw_text(
            format!("×{}  @ ${}", qty, game.market_price(*item)),
            row.x + 190.0,
            row.y + 21.0,
            14.0,
            c_muted(),
        );
        let sell = sell_button(row);
        draw_button(sell, "Sell 1", true, sell.contains(mouse));
    }

    let right_x = panel.x + panel.w * 0.6 + 8.0;
    draw_text("SALE TOTAL", right_x, list.y - 10.0, 15.0, c_gold());
    draw_text(
        format!("${}", game.market_total()),
        right_x,
        list.y + 36.0,
        34.0,
        c_gold(),
    );
    draw_text(
        format!(
            "Truck load: {}/{}",
            game.vehicle.cargo_used(),
            game.vehicle.capacity()
        ),
        right_x,
        list.y + 62.0,
        14.0,
        c_muted(),
    );
    draw_text(
        "Crops must be delivered by truck. The buyer pays the listed base price.",
        right_x,
        list.y + 86.0,
        13.0,
        c_muted(),
    );
    let button = market_buttons(panel)[0].0;
    draw_button(
        button,
        "Sell everything",
        !items.is_empty(),
        button.contains(mouse),
    );
    let close = close_button(panel);
    draw_button(close, "Close", true, close.contains(mouse));

    if game.ui.pending_sell_all {
        let rect = confirm_rect(screen);
        draw_rectangle(
            screen.x * 0.5 - rect.w * 0.5 - 6.0,
            rect.y - 6.0,
            rect.w + 12.0,
            rect.h + 12.0,
            c_shadow(),
        );
        panel_box(rect, true);
        draw_text(
            "Confirm sale?",
            rect.x + 24.0,
            rect.y + 36.0,
            24.0,
            c_gold(),
        );
        draw_text(
            format!(
                "Sell {} items for ${}?",
                game.market_items().iter().map(|(_, q)| *q).sum::<u32>(),
                game.market_total()
            ),
            rect.x + 24.0,
            rect.y + 72.0,
            18.0,
            c_text(),
        );
        draw_text(
            "This clears the truck cargo.",
            rect.x + 24.0,
            rect.y + 98.0,
            14.0,
            c_muted(),
        );
        for (button_rect, action) in confirm_buttons(screen) {
            let label = if action == UiAction::ConfirmSell {
                "Yes, sell"
            } else {
                "Cancel"
            };
            let color = button_rect.contains(mouse);
            draw_button(button_rect, label, true, color);
        }
    }
}

fn draw_inventory(game: &Game, panel: Rect) {
    panel_box(panel, true);
    draw_overlay_header(panel, "INVENTORY & CARGO", game.money);
    let cols = storage_columns(panel);
    draw_backpack_grid(game, cols[0]);
    draw_item_column(
        cols[1],
        "BARN STORAGE",
        game.storage.items.iter().map(|(i, q)| (*i, *q)).collect(),
        None,
    );
    draw_item_column(
        cols[2],
        &format!(
            "TRUCK  {}/{}",
            game.vehicle.cargo_used(),
            game.vehicle.capacity()
        ),
        game.vehicle
            .cargo
            .items
            .iter()
            .map(|(i, q)| (*i, *q))
            .collect(),
        None,
    );

    draw_text(
        format!(
            "Equipped: {}   ·   Watering can {}/{}",
            game.selected_label(),
            game.can.water,
            game.can.capacity
        ),
        panel.x + 16.0,
        panel.y + panel.h - 52.0,
        14.0,
        c_text(),
    );
    let mouse = Vec2::from(mouse_position());
    let close = close_button(panel);
    draw_button(close, "Close", true, close.contains(mouse));
}

fn draw_backpack_grid(game: &Game, rect: Rect) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, rgba(20, 24, 34, 190));
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.0,
        rgba(120, 118, 108, 140),
    );
    draw_text(
        &format!("BACKPACK ({BACKPACK_SLOTS} SLOTS)"),
        rect.x + 10.0,
        rect.y + 22.0,
        15.0,
        c_gold(),
    );

    let items: Vec<(ItemId, u32)> = game
        .inventory
        .items
        .iter()
        .filter(|(_, q)| **q > 0)
        .map(|(i, q)| (*i, *q))
        .collect();
    let slots = backpack_slot_rects(rect);
    let mouse = Vec2::from(mouse_position());
    let held = game.active_feed_crop();
    let mut hovered_text: Option<String> = None;

    for (i, slot) in slots.iter().enumerate() {
        let hovered = slot.contains(mouse);
        if let Some((item, qty)) = items.get(i).copied() {
            let active = held == Some(item);
            let bg = if active {
                rgb(64, 74, 96)
            } else if hovered {
                rgb(52, 58, 76)
            } else {
                rgb(36, 40, 54)
            };
            draw_rectangle(slot.x, slot.y, slot.w, slot.h, bg);
            draw_rectangle_lines(
                slot.x,
                slot.y,
                slot.w,
                slot.h,
                if active { 2.0 } else { 1.0 },
                if active {
                    c_gold()
                } else {
                    rgba(140, 134, 118, 180)
                },
            );
            let pad = (slot.w * 0.22).max(6.0);
            draw_item_icon(
                item,
                Rect::new(
                    slot.x + pad,
                    slot.y + pad * 0.7,
                    slot.w - pad * 2.0,
                    slot.h - pad * 2.0,
                ),
            );
            let qty_text = format!("×{qty}");
            let qw = measure_text(&qty_text, None, 11, 1.0).width;
            draw_text(
                &qty_text,
                slot.x + slot.w - qw - 3.0,
                slot.y + slot.h - 4.0,
                11.0,
                c_text(),
            );
            if hovered {
                hovered_text = Some(if item.is_produce() {
                    format!("{} · click to hold in slot 9", item.name())
                } else {
                    format!("{} · click to equip seed", item.name())
                });
            }
        } else {
            // Blank backpack slot.
            draw_rectangle(slot.x, slot.y, slot.w, slot.h, rgba(16, 19, 28, 220));
            draw_rectangle_lines(
                slot.x,
                slot.y,
                slot.w,
                slot.h,
                1.0,
                rgba(86, 84, 78, 130),
            );
            if hovered {
                hovered_text = Some("Empty slot".to_string());
            }
        }
    }

    let hint = hovered_text.as_deref().unwrap_or(
        if held.is_some() {
            "Slot 9 holds chosen crop for feeding."
        } else {
            "Click a crop to hold in slot 9 to feed."
        },
    );
    draw_text(
        hint,
        rect.x + 12.0,
        rect.y + rect.h - 44.0,
        12.0,
        c_muted(),
    );

    let clear_btn = clear_hand_button(rect);
    draw_button(
        clear_btn,
        "Clear slot 9",
        held.is_some(),
        held.is_some() && clear_btn.contains(mouse),
    );
}

fn draw_help(game: &Game, panel: Rect) {
    panel_box(panel, true);
    draw_overlay_header(panel, "HOW TO PLAY", game.money);
    let x = panel.x + 24.0;
    let mut y = panel.y + 88.0;
    let lines = [
        ("WASD / Arrows", "Move (four-directional character)"),
        (
            "E / Space",
            "Interact: till, plant, water, harvest, feed/pet, chase pests",
        ),
        ("Q", "Exit the truck while driving"),
        (
            "1-9 / Mouse wheel",
            "Select hoe, can, seeds, or Backpack hand slot (9)",
        ),
        ("Tab / I", "Backpack (blank slots — click crop to feed), barn & truck"),
        ("F5 / F9", "Save / load parmbel_save.json (autosaves every 1 min)"),
        ("F1", "Toggle this help"),
    ];
    for (keys, desc) in lines {
        draw_text(keys, x, y, 17.0, c_gold());
        draw_text(desc, x + 190.0, y, 16.0, c_text());
        y += 28.0;
    }
    y += 6.0;
    draw_text("MVP LOOP", x, y, 17.0, c_gold());
    y += 24.0;
    let objectives = [
        "1. Buy seeds at the shop outside the farm gate.",
        "2. Till a plot with the hoe, plant seeds, then water (refill at well).",
        "3. Harvest, store in the barn, load the truck, and sell at market.",
        "4. Animals roam the farm: pet for 1-5m passive; choose crops in Tab for slot 9 to feed.",
        "5. Dog chases crop robbers, Cat chases pests, Goat mutates Golden crops!",
    ];
    for line in objectives {
        draw_text(line, x, y, 15.0, c_text());
        y += 24.0;
    }
    let mouse = Vec2::from(mouse_position());
    let close = close_button(panel);
    draw_button(close, "Close", true, close.contains(mouse));
}

// ---------------------------------------------------------------------------
// Small drawing primitives
// ---------------------------------------------------------------------------

fn panel_box(rect: Rect, strong: bool) {
    draw_rectangle(rect.x + 7.0, rect.y + 9.0, rect.w, rect.h, c_shadow());
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if strong { c_panel() } else { c_panel_light() },
    );
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, c_border());
    draw_rectangle_lines(
        rect.x + 4.0,
        rect.y + 4.0,
        rect.w - 8.0,
        rect.h - 8.0,
        1.0,
        rgba(208, 182, 120, 70),
    );
}

fn draw_overlay_header(panel: Rect, title: &str, money: u32) {
    draw_text(title, panel.x + 18.0, panel.y + 34.0, 26.0, c_gold());
    let money_text = format!("${money}");
    let width = measure_text(&money_text, None, 22, 1.0).width;
    draw_text(
        &money_text,
        panel.x + panel.w - width - 20.0,
        panel.y + 33.0,
        22.0,
        c_gold(),
    );
    draw_text(
        "ESC to close",
        panel.x + panel.w - 132.0,
        panel.y + 54.0,
        12.0,
        c_muted(),
    );
}

fn draw_button(rect: Rect, label: &str, enabled: bool, hovered: bool) {
    let bg = if !enabled {
        rgba(52, 54, 64, 220)
    } else if hovered {
        rgb(104, 126, 156)
    } else {
        rgb(66, 82, 108)
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.5,
        if enabled {
            c_border()
        } else {
            rgba(120, 120, 120, 120)
        },
    );
    let size = 14;
    let width = measure_text(label, None, size, 1.0).width;
    draw_text(
        label,
        rect.x + (rect.w - width) * 0.5,
        rect.y + rect.h * 0.5 + 5.0,
        size as f32,
        if enabled { c_text() } else { c_muted() },
    );
}

fn draw_tool_icon(tool: SelectedTool, rect: Rect, game: &Game) {
    match tool {
        SelectedTool::Hoe => {
            draw_line(
                rect.x + 4.0,
                rect.y + rect.h - 4.0,
                rect.x + rect.w - 6.0,
                rect.y + 5.0,
                3.0,
                rgb(158, 112, 68),
            );
            draw_rectangle(
                rect.x + rect.w - 12.0,
                rect.y + 2.0,
                10.0,
                6.0,
                rgb(190, 196, 204),
            );
            draw_rectangle(
                rect.x + rect.w - 12.0,
                rect.y + 2.0,
                10.0,
                2.0,
                rgb(226, 230, 236),
            );
        }
        SelectedTool::WateringCan => {
            let water = if game.can.is_empty() { 0.35 } else { 0.9 };
            draw_rectangle(rect.x + 4.0, rect.y + 8.0, 15.0, 13.0, rgb(92, 148, 196));
            draw_rectangle(rect.x + 4.0, rect.y + 8.0, 15.0, 4.0, rgb(136, 190, 230));
            draw_line(
                rect.x + 19.0,
                rect.y + 10.0,
                rect.x + 26.0,
                rect.y + 5.0,
                3.0,
                rgb(92, 148, 196),
            );
            draw_line(
                rect.x + 6.0,
                rect.y + 8.0,
                rect.x + 14.0,
                rect.y + 3.0,
                2.0,
                rgb(200, 210, 220),
            );
            // Water level.
            draw_rectangle(
                rect.x + 6.0,
                rect.y + 20.0 - 10.0 * water,
                11.0,
                9.0 * water,
                rgba(150, 210, 245, 120),
            );
        }
        SelectedTool::Seed(crop) => {
            draw_seed_packet(crop, rect);
        }
        SelectedTool::Backpack => {
            if let Some(item) = game.active_feed_crop() {
                draw_item_icon(item, rect);
            } else {
                draw_rectangle_lines(
                    rect.x + 2.0,
                    rect.y + 2.0,
                    rect.w - 4.0,
                    rect.h - 4.0,
                    1.5,
                    rgba(140, 134, 118, 120),
                );
            }
        }
    }
}

fn draw_seed_packet(crop: CropId, rect: Rect) {
    let def = crop.def();
    draw_rectangle(
        rect.x + 3.0,
        rect.y + 4.0,
        rect.w - 6.0,
        rect.h - 4.0,
        rgb(
            def.fruit.0 / 2 + 50,
            def.fruit.1 / 2 + 50,
            def.fruit.2 / 2 + 42,
        ),
    );
    draw_rectangle_lines(
        rect.x + 3.0,
        rect.y + 4.0,
        rect.w - 6.0,
        rect.h - 4.0,
        1.0,
        rgb(42, 34, 38),
    );
    draw_rectangle(
        rect.x + 3.0,
        rect.y + 4.0,
        rect.w - 6.0,
        5.0,
        rgba(240, 228, 190, 190),
    );
    draw_circle(
        rect.x + rect.w * 0.5,
        rect.y + rect.h * 0.62,
        5.0,
        rgb(def.fruit.0, def.fruit.1, def.fruit.2),
    );
    let label = ItemId::seed_for(crop).short_label();
    let width = measure_text(label, None, 9, 1.0).width;
    draw_text(
        label,
        rect.x + (rect.w - width) * 0.5,
        rect.y + rect.h - 3.0,
        9.0,
        rgb(40, 32, 36),
    );
}

fn draw_action_icon(action: ShopAction, rect: Rect) {
    match action {
        ShopAction::Seed(crop) => draw_seed_packet(crop, rect),
        ShopAction::Animal(id) => {
            let def = id.def();
            draw_circle(
                rect.x + rect.w * 0.5,
                rect.y + rect.h * 0.58,
                rect.w * 0.34,
                rgb(def.body.0, def.body.1, def.body.2),
            );
            draw_circle(
                rect.x + rect.w * 0.5 + 4.0,
                rect.y + rect.h * 0.42,
                rect.w * 0.18,
                rgb(def.accent.0, def.accent.1, def.accent.2),
            );
        }
        ShopAction::TruckUpgrade => {
            draw_rectangle(
                rect.x + 2.0,
                rect.y + 10.0,
                rect.w - 4.0,
                11.0,
                rgb(78, 118, 158),
            );
            draw_rectangle(
                rect.x + rect.w - 12.0,
                rect.y + 5.0,
                10.0,
                9.0,
                rgb(78, 118, 158),
            );
            draw_circle(rect.x + 8.0, rect.y + 23.0, 3.0, rgb(44, 44, 48));
            draw_circle(rect.x + rect.w - 8.0, rect.y + 23.0, 3.0, rgb(44, 44, 48));
        }
        ShopAction::CanUpgrade => {
            draw_rectangle(rect.x + 5.0, rect.y + 8.0, 16.0, 15.0, rgb(92, 148, 196));
            draw_line(
                rect.x + 21.0,
                rect.y + 10.0,
                rect.x + 27.0,
                rect.y + 5.0,
                3.0,
                rgb(92, 148, 196),
            );
            draw_rectangle(rect.x + 7.0, rect.y + 8.0, 12.0, 4.0, rgb(146, 200, 236));
        }
    }
}

fn draw_item_column(rect: Rect, title: &str, items: Vec<(ItemId, u32)>, empty: Option<&str>) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, rgba(20, 24, 34, 190));
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.0,
        rgba(120, 118, 108, 140),
    );
    draw_text(title, rect.x + 10.0, rect.y + 22.0, 15.0, c_gold());

    let mut y = rect.y + 44.0;
    if items.is_empty() {
        draw_text(empty.unwrap_or("Empty"), rect.x + 12.0, y, 14.0, c_muted());
    }
    for (item, qty) in items {
        if y > rect.y + rect.h - 10.0 {
            draw_text("…", rect.x + 12.0, y, 16.0, c_muted());
            break;
        }
        draw_item_icon(item, Rect::new(rect.x + 8.0, y - 13.0, 18.0, 18.0));
        draw_text(item.name(), rect.x + 32.0, y, 14.0, c_text());
        let qty_text = format!("×{qty}");
        let width = measure_text(&qty_text, None, 14, 1.0).width;
        draw_text(
            &qty_text,
            rect.x + rect.w - width - 10.0,
            y,
            14.0,
            c_muted(),
        );
        y += 23.0;
    }
}

fn draw_item_icon(item: ItemId, rect: Rect) {
    let (r, g, b) = item.icon_color();
    if item.is_seed() {
        draw_rectangle(
            rect.x + 2.0,
            rect.y + 2.0,
            rect.w - 4.0,
            rect.h - 4.0,
            rgb(r, g, b),
        );
        draw_rectangle_lines(
            rect.x + 2.0,
            rect.y + 2.0,
            rect.w - 4.0,
            rect.h - 4.0,
            1.0,
            rgb(42, 34, 38),
        );
        draw_rectangle(
            rect.x + 2.0,
            rect.y + 2.0,
            rect.w - 4.0,
            3.0,
            rgba(240, 226, 190, 180),
        );
        let label = item.short_label();
        let width = measure_text(label, None, 9, 1.0).width;
        draw_text(
            label,
            rect.x + (rect.w - width) * 0.5,
            rect.y + rect.h - 3.0,
            9.0,
            rgb(36, 30, 34),
        );
    } else {
        if item.is_golden() {
            draw_circle(
                rect.x + rect.w * 0.5,
                rect.y + rect.h * 0.5,
                rect.w * 0.45,
                rgb(255, 232, 118),
            );
        }
        draw_circle(
            rect.x + rect.w * 0.5,
            rect.y + rect.h * 0.5,
            rect.w * 0.4,
            rgb(r, g, b),
        );
        draw_circle(
            rect.x + rect.w * 0.4,
            rect.y + rect.h * 0.38,
            rect.w * 0.12,
            rgba(255, 255, 240, 190),
        );
    }
}

fn draw_toasts(game: &Game, screen: Vec2) {
    let mut y = screen.y - 132.0;
    for toast in game.messages.iter().rev().take(5) {
        let size = 15;
        let width = measure_text(&toast.text, None, size, 1.0).width;
        let w = (width + 24.0).min(screen.x - 40.0);
        let x = screen.x - w - 16.0;
        let alpha = (toast.timer.min(1.0) * 220.0) as u8;
        draw_rectangle(x, y - 17.0, w, 26.0, rgba(20, 24, 34, alpha.min(225)));
        draw_rectangle_lines(x, y - 17.0, w, 26.0, 1.0, rgba(208, 182, 120, alpha / 2));
        draw_text(
            &toast.text,
            x + 12.0,
            y,
            size as f32,
            rgba(toast.color.0, toast.color.1, toast.color.2, alpha.max(140)),
        );
        y -= 30.0;
    }
}
