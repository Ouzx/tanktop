//! Who gets a fish, and where a new one starts.

use super::{Fish, Species, Tank};
use crate::machine::{Proc, Reading};

/// Cells of water each cell of fish gets, so the tank stays calm on a busy machine.
const WATER_PER_FISH: usize = 5;

impl Tank {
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
}
