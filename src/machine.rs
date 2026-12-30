//! What runs on this machine, as the tank needs it.

use sysinfo::{
    CpuRefreshKind, Error, Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, RefreshKind,
    Signal, System, UpdateKind,
};

/// One process at the moment it was read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Proc {
    pub pid: u32,
    /// Seconds since 1970. With the pid it names one process: a pid alone is used again.
    pub start: u64,
    pub parent: Option<u32>,
    /// Who runs it, or none when the machine won't say.
    pub user: Option<String>,
    pub name: String,
    pub bytes: u64,
    /// Percent of one core, so a busy process with threads goes past 100.
    pub cpu: f32,
    /// Dead, but its parent hasn't asked how it ended.
    pub zombie: bool,
}

pub struct Reading {
    pub procs: Vec<Proc>,
    /// How busy all the cores are together, 0 to 1.
    pub load: f32,
}

/// Where processes come from: this machine, or a made-up one.
pub trait Machine {
    fn read(&mut self) -> Reading;
    /// Asks a process to end (SIGTERM). False when it wasn't sent.
    fn term(&mut self, pid: u32) -> bool;
    /// The pid tanktop itself has there.
    fn me(&self) -> u32;
}

pub struct Real(System);

impl Real {
    /// Fails where sysinfo can't read the system at all.
    pub fn new() -> Result<Self, Error> {
        let cpu = CpuRefreshKind::nothing().with_usage();
        System::new_with_specifics(RefreshKind::nothing().with_cpu(cpu)).map(Self)
    }
}

impl Machine for Real {
    fn read(&mut self) -> Reading {
        self.0.refresh_cpu_usage();
        // Linux lists each thread as a process too: without them, one process is one fish.
        let what = ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory()
            .with_user(UpdateKind::Always)
            .without_tasks();
        self.0
            .refresh_processes_specifics(ProcessesToUpdate::All, true, what);
        let procs = self.0.processes().values().map(|p| Proc {
            pid: p.pid().as_u32(),
            start: p.start_time(),
            parent: p.parent().map(|pid| pid.as_u32()),
            user: p.user_id().map(|id| id.to_string()),
            name: p.name().to_string_lossy().into_owned(),
            bytes: p.memory(),
            cpu: p.cpu_usage(),
            zombie: p.status() == ProcessStatus::Zombie,
        });
        Reading {
            procs: procs.collect(),
            load: self.0.global_cpu_usage() / 100.0,
        }
    }

    fn term(&mut self, pid: u32) -> bool {
        let process = self.0.process(Pid::from_u32(pid));
        process.and_then(|p| p.kill_with(Signal::Term)) == Some(true)
    }

    fn me(&self) -> u32 {
        std::process::id()
    }
}
