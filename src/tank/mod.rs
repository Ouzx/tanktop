//! The tank: who swims in it, and how everything in it moves. It never draws, and never reads the machine.

mod fish;
mod school;
mod species;

pub use fish::Fish;
pub use species::{Species, mirrored};

use crate::chance::Chance;

pub struct Bubble {
    pub x: f32,
    pub y: f32,
    phase: f32,
}

pub struct Weed {
    pub x: f32,
    /// Cells above the sand.
    pub tall: f32,
    pub phase: f32,
}

pub struct Tank {
    /// The water's size in cells, without the surface, the floor and the line.
    pub width: f32,
    pub height: f32,
    pub time: f32,
    pub fish: Vec<Fish>,
    pub bubbles: Vec<Bubble>,
    pub weeds: Vec<Weed>,
    /// Every process there is, most of them without a fish.
    pub total: usize,
    load: f32,
    /// The picked fish's process, by pid and start.
    picked: Option<(u32, u64)>,
    chance: Chance,
}

impl Tank {
    pub fn new(seed: u64) -> Self {
        Self {
            width: 0.0,
            height: 0.0,
            time: 0.0,
            fish: Vec::new(),
            bubbles: Vec::new(),
            weeds: Vec::new(),
            total: 0,
            load: 0.0,
            picked: None,
            chance: Chance::new(seed),
        }
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        (self.width, self.height) = (width, height);
        let weeds = (width / 9.0) as usize;
        let chance = &mut self.chance;
        self.weeds = (0..weeds)
            .map(|_| Weed {
                x: chance.below(width),
                tall: 2.0 + chance.below((height * 0.4).min(9.0)),
                phase: chance.below(6.0),
            })
            .collect();
        self.bubbles.retain(|b| b.x < width && b.y < height);
    }

    /// Everything moves on by `dt` seconds.
    pub fn swim(&mut self, dt: f32) {
        self.time += dt;
        for fish in &mut self.fish {
            // Now and then one turns round for no reason, as fish do.
            if self.chance.below(1.0) < 0.05 * dt {
                fish.right = !fish.right;
            }
            fish.glide(dt, self.time, self.width, self.height);
        }
        self.rise(dt);
    }

    /// Bubbles go up and pop at the surface; a busier machine lets out more.
    fn rise(&mut self, dt: f32) {
        for bubble in &mut self.bubbles {
            bubble.y -= 3.0 * dt;
            bubble.x += (self.time * 2.0 + bubble.phase).sin() * dt;
        }
        self.bubbles.retain(|b| b.y >= 0.0);
        let a_second = (0.3 + 8.0 * self.load) * self.width / 80.0;
        if self.chance.below(1.0) < a_second * dt {
            self.bubbles.push(Bubble {
                x: self.chance.below(self.width),
                y: self.height - 1.0,
                phase: self.chance.below(6.0),
            });
        }
    }

    pub fn picked(&self) -> Option<&Fish> {
        self.fish
            .iter()
            .find(|f| self.picked == Some((f.proc.pid, f.proc.start)))
    }

    /// Picks the next fish, or the one before, from left to right as they swim now.
    pub fn pick(&mut self, forward: bool) {
        let mut row: Vec<&Fish> = self.fish.iter().collect();
        row.sort_by(|a, b| a.x.total_cmp(&b.x));
        if !forward {
            row.reverse();
        }
        let now = row
            .iter()
            .position(|f| self.picked == Some((f.proc.pid, f.proc.start)));
        let next = now.map_or(0, |at| (at + 1) % row.len());
        self.picked = row.get(next).map(|f| (f.proc.pid, f.proc.start));
    }
}
