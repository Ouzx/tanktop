//! Bubbles: the load of the whole machine, rising.

use super::Tank;

pub struct Bubble {
    pub x: f32,
    pub y: f32,
    phase: f32,
}

impl Tank {
    /// Bubbles go up and pop at the surface; a busier machine lets out more.
    pub(super) fn rise(&mut self, dt: f32) {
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
}
