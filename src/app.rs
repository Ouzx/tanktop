//! Keys and time go in, the tank changes. No terminal here, so a test can press keys too.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::draw::AROUND;
use crate::machine::Machine;
use crate::tank::Tank;

/// Seconds between two readings. Reading every process costs more than drawing them.
const EVERY: f32 = 1.5;

pub struct App {
    pub tank: Tank,
    pub done: bool,
    machine: Box<dyn Machine>,
    paused: bool,
    next_read: f32,
}

impl App {
    pub fn new(machine: Box<dyn Machine>, seed: u64) -> Self {
        Self {
            tank: Tank::new(seed),
            done: false,
            machine,
            paused: false,
            next_read: 0.0,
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
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => self.done = true,
            KeyCode::Char('q') | KeyCode::Esc => self.done = true,
            KeyCode::Char(' ') => self.paused = !self.paused,
            KeyCode::Char('r') => self.revive(),
            KeyCode::Tab | KeyCode::Right => self.tank.pick(true),
            KeyCode::BackTab | KeyCode::Left => self.tank.pick(false),
            _ => {}
        }
    }

    /// Sends the picked zombie back among the living.
    fn revive(&mut self) {
        if let Some(fish) = self.tank.picked().filter(|f| f.proc.zombie) {
            self.machine.revive(fish.proc.pid);
        }
    }
}
