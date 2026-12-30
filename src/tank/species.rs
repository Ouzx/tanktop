//! What each fish looks like, and which one a process gets.

use crate::machine::Proc;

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
