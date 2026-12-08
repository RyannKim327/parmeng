//! Parmbel — a cozy 2D top-down pixel-art farm prototype.
//!
//! Engine: macroquad (OpenGL). See AGENT.md for the full design brief.
//! All simulation and presentation systems live in the `parmbel` library so
//! they can be tested without opening a window.

use macroquad::prelude::*;

use parmbel::{
    config,
    game::{Game, Overlay},
    input::InputState,
    render,
    sprites::Assets,
    ui,
};

fn window_conf() -> Conf {
    Conf {
        window_title: "Parmbel - Pixel Farm Life".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        high_dpi: false,
        sample_count: 1,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let assets = Assets::load();
    let mut game = Game::new();

    // Developer hooks: `PARMBEL_DEMO=1` populates the farm, `PARMBEL_OVERLAY`
    // opens a panel, and `PARMBEL_SHOT=path.png` captures a frame and exits.
    if std::env::var("PARMBEL_DEMO").is_ok() {
        game.demo_setup();
    }
    if let Ok(name) = std::env::var("PARMBEL_OVERLAY") {
        game.ui.overlay = match name.as_str() {
            "shop" => Overlay::Shop,
            "storage" => Overlay::Storage,
            "market" => Overlay::Market,
            "inventory" => Overlay::Inventory,
            "help" => Overlay::Help,
            _ => Overlay::None,
        };
    }
    let shot_path = std::env::var("PARMBEL_SHOT").ok();
    let mut shot_timer = 0.0f32;

    loop {
        let dt = get_frame_time();
        let input = InputState::read();

        if input.save {
            match game.save() {
                Ok(()) => {
                    game.reset_autosave_timer();
                    game.toast(format!("Saved to {}.", config::SAVE_FILE), (170, 224, 150));
                }
                Err(err) => game.toast(format!("Save failed: {err}"), (235, 140, 120)),
            }
        }
        if input.load {
            match Game::load() {
                Ok(mut loaded) => {
                    loaded.ui.camera = loaded.active_pos();
                    loaded.reset_autosave_timer();
                    game = loaded;
                    game.toast("Save loaded.", (170, 224, 150));
                }
                Err(err) => game.toast(format!("Load failed: {err}"), (235, 140, 120)),
            }
        }

        ui::handle_input(&mut game, &input);
        game.update(dt, &input);
        if game.take_autosave_due() {
            match game.save() {
                Ok(()) => game.toast("Autosaved.", (170, 224, 150)),
                Err(err) => game.toast(format!("Autosave failed: {err}"), (235, 140, 120)),
            }
        }
        render::draw(&game, &assets);

        if let Some(path) = &shot_path {
            shot_timer += dt;
            if shot_timer >= 0.8 {
                get_screen_data().export_png(path);
                break;
            }
        }

        next_frame().await;
    }
}
