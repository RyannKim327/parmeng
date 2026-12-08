use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dir {
    North,
    South,
    East,
    West,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::North, Dir::South, Dir::East, Dir::West];

    pub const fn index(self) -> usize {
        match self {
            Dir::North => 0,
            Dir::South => 1,
            Dir::East => 2,
            Dir::West => 3,
        }
    }

    /// True when the sprite faces left/right.
    pub const fn is_horizontal(self) -> bool {
        matches!(self, Dir::East | Dir::West)
    }
}

/// One frame of player input, decoupled from macroquad so gameplay is testable.
#[derive(Clone, Debug, Default)]
pub struct InputState {
    pub move_dir: Vec2,
    pub interact: bool,
    pub exit_vehicle: bool,
    pub select_hotbar: Option<usize>,
    pub hotbar_delta: i32,
    pub toggle_inventory: bool,
    pub toggle_help: bool,
    pub close: bool,
    pub save: bool,
    pub load: bool,
    pub mouse: Vec2,
    pub click: bool,
    pub wheel: f32,
}

impl InputState {
    pub fn none() -> Self {
        Self::default()
    }

    pub fn read() -> Self {
        let mut move_dir = Vec2::ZERO;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            move_dir.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            move_dir.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            move_dir.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            move_dir.x += 1.0;
        }

        let mut select_hotbar = None;
        let digits = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
            KeyCode::Key9,
        ];
        for (i, key) in digits.iter().enumerate() {
            if is_key_pressed(*key) {
                select_hotbar = Some(i);
            }
        }

        let wheel = mouse_wheel().1;
        let mouse = Vec2::from(mouse_position());

        Self {
            move_dir,
            interact: is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Space),
            exit_vehicle: is_key_pressed(KeyCode::Q),
            select_hotbar,
            hotbar_delta: if wheel.abs() > 0.0 {
                if wheel > 0.0 { -1 } else { 1 }
            } else {
                0
            },
            toggle_inventory: is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::I),
            toggle_help: is_key_pressed(KeyCode::F1),
            close: is_key_pressed(KeyCode::Escape),
            save: is_key_pressed(KeyCode::F5),
            load: is_key_pressed(KeyCode::F9),
            mouse,
            click: is_mouse_button_pressed(MouseButton::Left),
            wheel,
        }
    }
}

pub const HOTBAR_SLOTS: usize = 3 + crate::data::CROPS.len();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectedTool {
    Hoe,
    WateringCan,
    Seed(crate::data::CropId),
    Backpack,
}

impl SelectedTool {
    pub fn from_slot(slot: usize) -> Self {
        match slot {
            0 => SelectedTool::Hoe,
            1 => SelectedTool::WateringCan,
            n if n < 2 + crate::data::CROPS.len() => {
                let crops = crate::data::CropId::ALL;
                SelectedTool::Seed(crops[n - 2])
            }
            _ => SelectedTool::Backpack,
        }
    }
}
