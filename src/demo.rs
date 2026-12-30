//! A made-up machine, so a video or a test never shows a real one's processes.

use crate::chance::Chance;
use crate::machine::{Machine, Proc, Reading};

const CORES: f32 = 8.0;

/// pid, parent, name, megabytes, usual CPU. A process with no memory is a zombie.
const CAST: [(u32, u32, &str, u64, f32); 18] = [
    (1, 0, "init", 14, 0.1),
    (212, 1, "clock", 6, 0.2),
    (340, 1, "network", 38, 1.0),
    (388, 1, "sound", 45, 3.0),
    (402, 1, "printer", 22, 0.0),
    (977, 1, "desktop", 420, 6.0),
    (1204, 977, "terminal", 96, 2.0),
    (1210, 1204, "shell", 9, 0.0),
    (1377, 1210, "tanktop", 11, 1.5),
    (1502, 977, "browser", 2350, 22.0),
    (1588, 1502, "browser-tab", 310, 9.0),
    (1590, 1502, "browser-tab", 180, 1.0),
    (1733, 977, "music", 130, 4.0),
    (1801, 977, "editor", 640, 12.0),
    (1850, 1801, "spellcheck", 72, 35.0),
    (2044, 1210, "compiler", 205, 97.0),
    (2101, 402, "print-job", 0, 0.0),
    (2102, 402, "print-job", 0, 0.0),
];

/// pid 1 and its children are the system's, but for the desktop: that and the rest are yours.
fn owner(pid: u32, parent: u32) -> &'static str {
    if parent < 2 && pid != 977 {
        "0"
    } else {
        "1000"
    }
}

pub struct Demo {
    procs: Vec<Proc>,
    chance: Chance,
}

impl Demo {
    pub fn new(seed: u64) -> Self {
        let procs = CAST.map(|(pid, parent, name, megabytes, cpu)| Proc {
            pid,
            start: 1_000 + u64::from(pid),
            parent: (parent > 0).then_some(parent),
            user: Some(owner(pid, parent).into()),
            name: name.into(),
            bytes: megabytes << 20,
            cpu,
            zombie: megabytes == 0,
        });
        Self {
            procs: procs.into(),
            chance: Chance::new(seed),
        }
    }
}

impl Machine for Demo {
    /// The same cast each time, each a little busier or calmer than usual.
    fn read(&mut self) -> Reading {
        let mut procs = self.procs.clone();
        for proc in &mut procs {
            proc.cpu *= 0.7 + self.chance.below(0.6);
        }
        let load = procs.iter().map(|p| p.cpu).sum::<f32>() / 100.0 / CORES;
        Reading { procs, load }
    }

    /// No process to end: the made-up one leaves the cast.
    fn term(&mut self, pid: u32) -> bool {
        let before = self.procs.len();
        self.procs.retain(|p| p.pid != pid);
        self.procs.len() < before
    }

    fn me(&self) -> u32 {
        1377
    }
}
