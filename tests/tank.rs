//! How the tank behaves, with processes made up on the spot.

use tanktop::machine::{Proc, Reading};
use tanktop::tank::{Species, Tank, mirrored};

fn proc(pid: u32, megabytes: u64, cpu: f32) -> Proc {
    Proc {
        pid,
        start: 100,
        name: format!("p{pid}"),
        bytes: megabytes << 20,
        cpu,
        ..Proc::default()
    }
}

fn tank(procs: Vec<Proc>) -> Tank {
    let mut tank = Tank::new(1);
    tank.resize(80.0, 20.0);
    tank.stock(Reading { procs, load: 0.0 });
    tank
}

#[test]
fn memory_makes_a_fish_big() {
    let sizes = [4, 30, 100, 500, 5000].map(|mb| {
        let (long, tall) = Species::of(&proc(1, mb, 0.0)).size();
        long * tall
    });
    assert!(sizes.is_sorted_by(|a, b| a < b), "{sizes:?}");
}

#[test]
fn cpu_makes_a_fish_fast() {
    let tank = tank(vec![proc(1, 4, 0.0), proc(2, 4, 50.0), proc(3, 4, 800.0)]);
    let speed = |pid| {
        let fish = tank.fish.iter().find(|f| f.proc.pid == pid);
        fish.unwrap().speed()
    };
    assert!(speed(1) < speed(2) && speed(2) < speed(3));
    assert!(speed(3) < 13.0, "eight busy cores still don't blur");
}

#[test]
fn every_species_is_a_full_rectangle() {
    use Species::*;
    for species in [Bones, Fry, Minnow, Perch, Angel, Tuna, Whale] {
        let long = species.size().0 as usize;
        for line in species.art() {
            assert_eq!(line.chars().count(), long, "{species:?}: {line}");
        }
    }
    assert_eq!(mirrored("><((°>"), "<°))><");
}

#[test]
fn a_busy_machine_does_not_crowd_the_tank() {
    let tank = tank((1..400).map(|pid| proc(pid, 100, 0.0)).collect());
    assert_eq!(tank.total, 399);
    assert!((5..15).contains(&tank.fish.len()), "{}", tank.fish.len());
}

#[test]
fn fish_stay_in_the_water() {
    let mut tank = tank((1..9).map(|pid| proc(pid, 1 << pid, 90.0)).collect());
    for _ in 0..2000 {
        tank.swim(0.1);
        for fish in &tank.fish {
            let (long, tall) = fish.species.size();
            assert!(fish.x >= 0.0 && fish.x + long <= 80.0);
            assert!(fish.y >= 0.0 && fish.y + tall <= 20.0);
        }
    }
}

#[test]
fn who_stays_keeps_swimming_and_who_ends_is_gone() {
    let mut tank = tank(vec![proc(1, 40, 0.0), proc(2, 40, 0.0)]);
    let place = |t: &Tank, pid| {
        let fish = t.fish.iter().find(|f| f.proc.pid == pid);
        fish.map(|f| (f.x, f.y))
    };
    let before = place(&tank, 1);
    let procs = vec![proc(1, 41, 5.0)];
    tank.stock(Reading { procs, load: 0.0 });
    assert_eq!(place(&tank, 1), before);
    assert_eq!(place(&tank, 2), None);
}

#[test]
fn picking_goes_round_from_left_to_right() {
    let mut tank = tank((1..5).map(|pid| proc(pid, 4, 0.0)).collect());
    let mut seen = Vec::new();
    for _ in 0..4 {
        tank.pick(true);
        seen.push(tank.picked().unwrap().x);
    }
    assert!(seen.is_sorted());
    tank.pick(true);
    assert_eq!(tank.picked().unwrap().x, seen[0]);
    tank.pick(false);
    assert_eq!(tank.picked().unwrap().x, seen[3]);
}

#[test]
fn a_reused_pid_is_another_fish() {
    let mut tank = tank(vec![proc(7, 4, 0.0)]);
    tank.pick(true);
    let later = Proc {
        start: 200,
        ..proc(7, 4, 0.0)
    };
    let procs = vec![later];
    tank.stock(Reading { procs, load: 0.0 });
    assert!(tank.picked().is_none());
}

#[test]
fn an_empty_tank_has_nothing_to_pick() {
    let mut tank = tank(vec![]);
    tank.pick(true);
    assert!(tank.picked().is_none());
}

#[test]
fn bubbles_rise_with_the_load() {
    let after_a_minute = |load| {
        let mut tank = Tank::new(1);
        tank.resize(80.0, 20.0);
        let procs = vec![];
        tank.stock(Reading { procs, load });
        (0..900).for_each(|_| tank.swim(1.0 / 15.0));
        tank.bubbles.len()
    };
    assert!(after_a_minute(0.0) < after_a_minute(0.4));
    assert!(after_a_minute(0.4) < after_a_minute(1.0));
}

#[test]
fn a_zombie_floats_to_the_surface() {
    let dead = Proc {
        zombie: true,
        ..proc(5, 0, 0.0)
    };
    let mut tank = tank(vec![dead]);
    assert_eq!(tank.fish[0].species, Species::Bones);
    (0..300).for_each(|_| tank.swim(0.1));
    assert_eq!(tank.fish[0].y, 0.0);
}
