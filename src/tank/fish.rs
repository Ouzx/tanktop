//! One process's fish, and how it moves.

use super::Species;
use crate::machine::Proc;

pub struct Fish {
    pub proc: Proc,
    pub species: Species,
    /// Its top left corner, in cells of water.
    pub x: f32,
    pub y: f32,
    pub right: bool,
    /// The depth it bobs around.
    pub(super) home: f32,
    pub(super) phase: f32,
}

impl Fish {
    /// Cells a second. The root lets 5% of a core show, and 100% not blur.
    pub fn speed(&self) -> f32 {
        0.6 + 12.0 * (self.proc.cpu / 100.0).clamp(0.0, 1.0).sqrt()
    }

    pub(super) fn glide(&mut self, dt: f32, time: f32, width: f32, height: f32) {
        let (long, tall) = self.species.size();
        // A tank smaller than the fish still holds it, at its left and top.
        let (wall, floor) = ((width - long).max(0.0), (height - tall).max(0.0));
        if self.species == Species::Bones {
            self.y = (self.y - 1.5 * dt).clamp(0.0, floor);
            self.x = (self.x + (time * 0.4 + self.phase).sin() * 0.4 * dt).clamp(0.0, wall);
            return;
        }
        let step = self.speed() * dt;
        self.x += if self.right { step } else { -step };
        if self.x <= 0.0 {
            self.right = true;
        } else if self.x >= wall {
            self.right = false;
        }
        self.x = self.x.clamp(0.0, wall);
        self.y = (self.home + (time * 0.7 + self.phase).sin() * 0.7).clamp(0.0, floor);
    }
}
