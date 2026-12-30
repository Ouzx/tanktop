//! Keys and time go in, the tank changes. No terminal here, so a test can press keys too.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::draw::AROUND;
use crate::machine::{Machine, Proc};
use crate::net::{Verdict, judge};
use crate::tank::Tank;

/// Seconds between two readings. Reading every process costs more than drawing them.
const EVERY: f32 = 1.5;

pub struct App {
    pub tank: Tank,
    pub done: bool,
    machine: Box<dyn Machine>,
    paused: bool,
    next_read: f32,
    /// The process under the net, while its question waits for a yes.
    asked: Option<Proc>,
}

impl App {
    pub fn new(machine: Box<dyn Machine>, seed: u64) -> Self {
        Self {
            tank: Tank::new(seed),
            done: false,
            machine,
            paused: false,
            next_read: 0.0,
            asked: None,
        }
    }

    /// Takes the terminal's size. A new one restocks at once, as the water holds more fish or fewer.
    pub fn resize(&mut self, width: u16, height: u16) {
        let (width, height) = (f32::from(width), f32::from(height.saturating_sub(AROUND)));
        if (width, height) != (self.tank.width, self.tank.height) {
            self.tank.resize(width, height);
            self.next_read = 0.0;
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.next_read -= dt;
        if self.next_read <= 0.0 {
            self.tank.stock(self.machine.read());
            self.next_read = EVERY;
        }
        if !self.paused {
            self.tank.swim(dt);
        }
    }

    pub fn press(&mut self, key: KeyEvent) {
        if self.asked.is_none() {
            self.tank.word = None;
        }
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => self.done = true,
            KeyCode::Char('q') | KeyCode::Esc => self.done = true,
            KeyCode::Char(' ') => self.paused = !self.paused,
            code if self.asked.is_some() => self.answer(code == KeyCode::Char('y')),
            KeyCode::Char('n') => self.cast(),
            KeyCode::Tab | KeyCode::Right => self.tank.pick(true),
            KeyCode::BackTab | KeyCode::Left => self.tank.pick(false),
            _ => {}
        }
    }

    /// Drops the net on the picked fish and asks, unless the judge refuses.
    fn cast(&mut self) {
        let Some(target) = self.tank.picked().map(|f| f.proc.clone()) else {
            self.tank.word = Some("Pick a fish first, with tab.".into());
            return;
        };
        let word = match judge(
            &target,
            &self.machine.read().procs,
            self.machine.me(),
            false,
        ) {
            Verdict::Refuse(why) => why.into(),
            _ => {
                self.paused = false;
                self.tank.cast();
                let question = format!("End {} {}? y ends it (SIGTERM)", target.pid, target.name);
                self.asked = Some(target);
                question
            }
        };
        self.tank.word = Some(word);
    }

    /// Any answer lifts the net. After a yes the judge looks again: the machine moved on meanwhile.
    fn answer(&mut self, yes: bool) {
        self.tank.net = None;
        self.tank.word = None;
        let Some(target) = self.asked.take().filter(|_| yes) else {
            return;
        };
        let word = match judge(&target, &self.machine.read().procs, self.machine.me(), true) {
            Verdict::Refuse(why) => why.into(),
            Verdict::Ask => return,
            Verdict::Send if self.machine.term(target.pid) => {
                self.next_read = 0.0;
                format!("SIGTERM sent to {} {}.", target.pid, target.name)
            }
            Verdict::Send => format!("{} {} didn't take the signal.", target.pid, target.name),
        };
        self.tank.word = Some(word);
    }
}
