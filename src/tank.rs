//! The tank: who swims in it, and how everything in it moves. It never draws, and never reads the machine.

use crate::chance::Chance;
use crate::machine::{Proc, Reading};

/// Cells of water each cell of fish gets, so the tank stays calm on a busy machine.
const WATER_PER_FISH: usize = 5;

/// What a fish looks like. Memory decides, so a leak grows from a fry to a whale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Species {
    /// A zombie gave its memory back when it died: only bones are left.
    Bones,
    Fry,
    Minnow,
    Perch,
    Angel,
    Tuna,
    Whale,
}

impl Species {
    pub fn of(proc: &Proc) -> Self {
        if proc.zombie {
            return Self::Bones;
        }
        match proc.bytes >> 20 {
            0..16 => Self::Fry,
            16..64 => Self::Minnow,
            // Two of a size, told apart by name, so the middle of the tank isn't all alike.
            64..256 if proc.name.len().is_multiple_of(2) => Self::Angel,
            64..256 => Self::Perch,
            256..1024 => Self::Tuna,
            _ => Self::Whale,
        }
    }

    /// Swimming right, every line as wide as the first. `~` is water that shows through.
    pub fn art(self) -> &'static [&'static str] {
        match self {
            // Belly up: its fins point at the surface.
            Self::Bones => &["~~v~~v~~~", ">-+++-(x>"],
            Self::Fry => &["><>"],
            Self::Minnow => &["><((°>"],
            Self::Perch => &["~~~_/|__~~", "|\\.' )) °.", "|/'.__)).'"],
            Self::Angel => &[
                "~~~~/|~~~",
                "~~_/ |_~~",
                ">< ||  °>",
                "~~‾\\ |‾~~",
                "~~~~\\|~~~",
            ],
            Self::Tuna => &[
                "~~~~~~~__/|__~~~~~",
                "|\\~_.-'      '-._~",
                "| >   ))) ))   ° >",
                "|/~‾'-.__  __.-'‾~",
                "~~~~~~~~~\\|~~~~~~~",
            ],
            Self::Whale => &[
                "~~~~~~~~~~~~____________~~~~~",
                "|\\_/|~~_.--'            '-.~~",
                " \\  '-'                    \\~",
                "~'-.              _      °  |",
                "~~~~'-._   _      \\\\  _____/~",
                "~~~~~~~~'''-'------\\\\'~~~~~~~",
            ],
        }
    }

    pub fn size(self) -> (f32, f32) {
        let art = self.art();
        (art[0].chars().count() as f32, art.len() as f32)
    }
}

/// The same fish swimming left: its line backwards, each slanted sign turned round.
pub fn mirrored(line: &str) -> String {
    let turned = |c| match c {
        '<' => '>',
        '>' => '<',
        '(' => ')',
        ')' => '(',
        '/' => '\\',
        '\\' => '/',
        c => c,
    };
    line.chars().rev().map(turned).collect()
}

pub struct Fish {
    pub proc: Proc,
    pub species: Species,
    /// Its top left corner, in cells of water.
    pub x: f32,
    pub y: f32,
    pub right: bool,
    /// The depth it bobs around.
    home: f32,
    phase: f32,
}

impl Fish {
    /// Cells a second. The root lets 5% of a core show, and 100% not blur.
    pub fn speed(&self) -> f32 {
        0.6 + 12.0 * (self.proc.cpu / 100.0).clamp(0.0, 1.0).sqrt()
    }

    fn glide(&mut self, dt: f32, time: f32, width: f32, height: f32) {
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
    /// How deep the net is, while there is one.
    pub net: Option<f32>,
    /// What the bottom line says, before anything of the picked fish.
    pub word: Option<String>,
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
            net: None,
            word: None,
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

    /// Fits the fish to a new reading: who is still here keeps swimming, who is gone is gone.
    pub fn stock(&mut self, reading: Reading) {
        self.total = reading.procs.len();
        self.load = reading.load.clamp(0.0, 1.0);
        let mut before = std::mem::take(&mut self.fish);
        for proc in self.chosen(reading.procs, &before) {
            let species = Species::of(&proc);
            let known = before
                .iter()
                .position(|f| (f.proc.pid, f.proc.start) == (proc.pid, proc.start));
            let fish = match known {
                Some(at) => Fish {
                    proc,
                    species,
                    ..before.swap_remove(at)
                },
                None => self.newcomer(proc, species),
            };
            self.fish.push(fish);
        }
    }

    /// The processes that get a fish: the heaviest and busiest, as many as the water holds.
    fn chosen(&self, mut procs: Vec<Proc>, before: &[Fish]) -> Vec<Proc> {
        let weight = |p: &Proc| {
            let here = before.iter().any(|f| f.proc.pid == p.pid);
            let picked = self.picked == Some((p.pid, p.start));
            let weight = (p.bytes >> 20) as f32 + p.cpu * 10.0;
            // Who already swims stays, unless the other is much heavier: no fish blinks in and out.
            let weight = if here { weight * 1.5 + 5.0 } else { weight };
            // A zombie weighs nothing and is worth seeing.
            let weight = if p.zombie { f32::MAX } else { weight };
            if picked { f32::INFINITY } else { weight }
        };
        procs.sort_by(|a, b| weight(b).total_cmp(&weight(a)).then(a.pid.cmp(&b.pid)));
        let mut room = (self.width * self.height) as usize / WATER_PER_FISH;
        procs.retain(|p| {
            let (long, tall) = Species::of(p).size();
            let cells = (long * tall) as usize;
            let fits = cells <= room;
            room -= if fits { cells } else { 0 };
            fits
        });
        procs
    }

    /// A new fish at the emptiest of a few places, so they spread through the depths.
    fn newcomer(&mut self, proc: Proc, species: Species) -> Fish {
        let (long, tall) = species.size();
        let (wall, floor) = (self.width - long, self.height - tall);
        let mut place = || {
            let chance = &mut self.chance;
            (chance.below(wall.max(0.0)), chance.below(floor.max(0.0)))
        };
        let places: [(f32, f32); 12] = std::array::from_fn(|_| place());
        let crowd = |(x, y): (f32, f32)| -> f32 {
            let shared = |f: &Fish| {
                let (l, t) = f.species.size();
                let rows = ((y + tall).min(f.y + t) - y.max(f.y)).max(0.0);
                let columns = ((x + long).min(f.x + l) - x.max(f.x)).max(0.0);
                rows * (columns + 2.0)
            };
            self.fish.iter().map(shared).sum()
        };
        let (x, y) = places
            .into_iter()
            .min_by(|a, b| crowd(*a).total_cmp(&crowd(*b)))
            .unwrap_or_default();
        Fish {
            proc,
            species,
            x,
            y,
            right: self.chance.below(1.0) < 0.5,
            home: y,
            phase: self.chance.below(6.0),
        }
    }

    /// Everything moves on by `dt` seconds.
    pub fn swim(&mut self, dt: f32) {
        self.time += dt;
        self.sink_net(dt);
        let netted = self.net.and(self.picked);
        for fish in &mut self.fish {
            if netted == Some((fish.proc.pid, fish.proc.start)) {
                continue;
            }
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

    /// Lets the net in at the surface, over the picked fish.
    pub fn cast(&mut self) {
        self.net = self.picked().map(|_| 0.0);
    }

    /// The net goes down till it holds the fish, which waits for it.
    fn sink_net(&mut self, dt: f32) {
        let depth = self.picked().map(|f| f.y);
        self.net = self
            .net
            .zip(depth)
            .map(|(net, depth)| (net + 14.0 * dt).min(depth));
    }
}
