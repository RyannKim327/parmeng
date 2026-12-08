use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PestKind {
    Crow,
    Rat,
    Robber,
}

/// A pest or robber raiding the farm.
/// When `kind == PestKind::Robber` and `target_plot` is `Some`, the robber is
/// actively trying to steal that plot's crop when `timer` reaches zero.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pest {
    pub pos: [f32; 2],
    pub timer: f32,
    pub kind: PestKind,
    #[serde(default)]
    pub target_plot: Option<usize>,
}

impl Pest {
    pub fn new(pos: [f32; 2], kind: PestKind) -> Self {
        Self {
            pos,
            timer: crate::config::PEST_VISIBLE_SECS,
            kind,
            target_plot: None,
        }
    }

    pub fn new_pest_raid(pos: [f32; 2], kind: PestKind, plot_index: usize) -> Self {
        Self {
            pos,
            timer: crate::config::PEST_RAID_SECS,
            kind,
            target_plot: Some(plot_index),
        }
    }

    pub fn new_robber(pos: [f32; 2], plot_index: usize) -> Self {
        Self {
            pos,
            timer: crate::config::ROBBER_HEIST_SECS,
            kind: PestKind::Robber,
            target_plot: Some(plot_index),
        }
    }
}
