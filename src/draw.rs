//! Draws the tank into a buffer: the same tank gives the same picture.

use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier, Style};

use crate::tank::{Fish, Species, Tank, mirrored};

/// Rows that aren't water: the surface, two of sand and the line.
pub const AROUND: u16 = 4;

const TOP: [f32; 3] = [22.0, 104.0, 138.0];
const DEEP: [f32; 3] = [5.0, 26.0, 62.0];
const SAND: Color = Color::Rgb(214, 184, 122);
const GRAIN: Color = Color::Rgb(150, 122, 74);
const FOAM: Color = Color::Rgb(190, 230, 238);
const BONE: Color = Color::Rgb(226, 226, 214);
const SCALES: [Color; 6] = [
    Color::Rgb(255, 158, 84),
    Color::Rgb(255, 214, 102),
    Color::Rgb(255, 128, 128),
    Color::Rgb(142, 220, 172),
    Color::Rgb(196, 170, 255),
    Color::Rgb(126, 214, 255),
];

/// One frame. Without colour the same signs are drawn, and nothing else.
pub fn draw(buf: &mut Buffer, tank: &Tank, colour: bool) {
    let mut brush = Brush { buf, colour };
    brush.water(tank);
    brush.sand(tank);
    brush.weeds(tank);
    brush.bubbles(tank);
    let mut fish: Vec<&Fish> = tank.fish.iter().collect();
    // Big ones first, so a small one is never lost behind them.
    fish.sort_by_key(|f| std::cmp::Reverse(f.species.art().len()));
    for f in fish {
        brush.fish(f);
    }
    if let Some(f) = tank.picked() {
        brush.pick(f);
    }
    if let (Some(depth), Some(f)) = (tank.net, tank.picked()) {
        brush.net(f, depth);
    }
    brush.line(tank);
}

struct Brush<'a> {
    buf: &'a mut Buffer,
    colour: bool,
}

impl Brush<'_> {
    fn ink(&self, colour: Color) -> Style {
        if self.colour {
            Style::new().fg(colour)
        } else {
            Style::new()
        }
    }

    /// One sign at a place in the terminal; outside it, nothing.
    fn put(&mut self, x: i32, y: i32, sign: char, style: Style) {
        let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) else {
            return;
        };
        if let Some(cell) = self.buf.cell_mut((x, y)) {
            cell.set_char(sign).set_style(style);
        }
    }

    /// Darker with depth, with slow bands of light from above, and waves on top.
    fn water(&mut self, tank: &Tank) {
        let area = self.buf.area;
        for y in 0..area.height.saturating_sub(1) {
            let depth = f32::from(y) / f32::from(area.height);
            for x in 0..area.width {
                let slant = f32::from(x) * 0.12 + f32::from(y) * 0.3;
                let light = (slant + tank.time * 0.25).sin().max(0.0) * 16.0 * (1.0 - depth);
                let mix = |i: usize| (TOP[i] + (DEEP[i] - TOP[i]) * depth + light) as u8;
                if self.colour {
                    self.buf[(x, y)].set_bg(Color::Rgb(mix(0), mix(1), mix(2)));
                }
                if y == 0 {
                    let wave = (f32::from(x) * 0.35 + tank.time).sin();
                    let sign = if wave > 0.3 { '~' } else { '-' };
                    self.put(x.into(), 0, sign, self.ink(FOAM));
                }
            }
        }
    }

    /// Low dunes, then flat sand with a grain here and there.
    fn sand(&mut self, tank: &Tank) {
        const DUNE: [char; 4] = ['▁', '▂', '▃', '▄'];
        let top = tank.height as i32 + 1;
        for x in 0..tank.width as i32 {
            let hill = (x as f32 * 0.11).sin() + (x as f32 * 0.047).cos();
            let dune = DUNE[((hill + 2.0) as usize).min(3)];
            self.put(x, top, dune, self.ink(SAND));
            let grain = match x * x % 23 {
                0..3 => '.',
                3 => 'o',
                _ => ' ',
            };
            let flat = if self.colour {
                Style::new().fg(GRAIN).bg(SAND)
            } else {
                Style::new()
            };
            self.put(x, top + 1, grain, flat);
        }
    }

    /// Weeds bend more the higher they get.
    fn weeds(&mut self, tank: &Tank) {
        for weed in &tank.weeds {
            let tall = weed.tall as i32;
            for up in 0..tall {
                let bend = (tank.time * 0.8 + weed.phase + up as f32 * 0.5).sin();
                let x = weed.x + bend * (up as f32 * 0.2).min(1.2);
                let sign = if bend > 0.0 { ')' } else { '(' };
                let green = (90 + 90 * up / tall) as u8;
                let style = self.ink(Color::Rgb(40, green, 80));
                self.put(x as i32, tank.height as i32 - up, sign, style);
            }
        }
    }

    /// A bubble grows on its way up, as the water above it gets lighter.
    fn bubbles(&mut self, tank: &Tank) {
        for bubble in &tank.bubbles {
            let sign = match bubble.y / tank.height {
                deep if deep > 0.66 => '.',
                deep if deep > 0.33 => 'o',
                _ => 'O',
            };
            self.put(bubble.x as i32, bubble.y as i32 + 1, sign, self.ink(FOAM));
        }
    }

    /// Processes of one name share a colour, so a family is easy to spot.
    fn fish(&mut self, fish: &Fish) {
        let sum: usize = fish.proc.name.bytes().map(usize::from).sum();
        let scales = if fish.species == Species::Bones {
            self.ink(BONE)
        } else {
            self.ink(SCALES[sum % SCALES.len()])
        };
        for (row, line) in fish.species.art().iter().enumerate() {
            let line = if fish.right {
                (*line).to_string()
            } else {
                mirrored(line)
            };
            for (column, sign) in line.chars().enumerate() {
                let style = if sign == '°' { self.ink(FOAM) } else { scales };
                if sign != '~' {
                    let (x, y) = (fish.x as i32 + column as i32, fish.y as i32 + row as i32);
                    self.put(x, y + 1, sign, style);
                }
            }
        }
    }

    /// Two hooks around the picked fish, seen with colour and without.
    fn pick(&mut self, fish: &Fish) {
        let (long, tall) = fish.species.size();
        let y = fish.y as i32 + tall as i32 / 2 + 1;
        let style = self.ink(Color::White).add_modifier(Modifier::BOLD);
        self.put(fish.x as i32 - 2, y, '[', style);
        self.put(fish.x as i32 + long as i32 + 1, y, ']', style);
    }

    /// A line from the surface, and mesh over the fish as far as the net is down.
    fn net(&mut self, fish: &Fish, depth: f32) {
        let (long, tall) = fish.species.size();
        let (left, top) = (fish.x as i32 - 1, depth as i32 + 1);
        let style = self.ink(Color::White);
        for y in 0..top {
            self.put(left + long as i32 / 2 + 1, y, '|', style);
        }
        for row in 0..tall as i32 {
            for column in 0..long as i32 + 2 {
                // Two sets of slanted lines make diamonds, and the fish shows through them.
                if (column - row).rem_euclid(4) == 0 {
                    self.put(left + column, top + row, '\\', style);
                } else if (column + row) % 4 == 3 {
                    self.put(left + column, top + row, '/', style);
                }
            }
        }
    }

    /// The bottom line: the picked fish, and the keys when there is room for them.
    fn line(&mut self, tank: &Tank) {
        let area = self.buf.area;
        let Some(y) = area.height.checked_sub(1) else {
            return;
        };
        let style = if self.colour {
            Style::new().fg(FOAM).bg(Color::Rgb(8, 20, 40))
        } else {
            Style::new()
        };
        let shown = format!("{} of {} swim", tank.fish.len(), tank.total);
        let picked = || tank.picked().map(|f| named(f, tank));
        let said = tank.word.clone().or_else(picked).unwrap_or(shown);
        let left = format!(" {said}");
        let right = "tab pick  n net  space pause  q quit ".to_string();
        let width = usize::from(area.width);
        self.buf.set_stringn(0, y, " ".repeat(width), width, style);
        // set_stringn leaves control signs out, so a process can't name itself into our terminal.
        let (end, _) = self.buf.set_stringn(0, y, &left, width, style);
        if usize::from(end) + right.len() < width {
            let x = area.width - right.len() as u16;
            self.buf.set_stringn(x, y, right, width, style);
        }
    }
}

/// What the line says of a fish. A zombie has no memory or CPU to name, but a parent to blame.
fn named(fish: &Fish, tank: &Tank) -> String {
    let p = &fish.proc;
    if let (true, Some(pid)) = (p.zombie, p.parent) {
        let parent = tank.fish.iter().find(|f| f.proc.pid == pid);
        let name = parent.map_or(String::new(), |f| format!(" {}", f.proc.name));
        return format!(
            "{} {}  zombie: dead, waiting for its parent {pid}{name}",
            p.pid, p.name
        );
    }
    let size = match p.bytes >> 20 {
        mb @ 0..1024 => format!("{mb} MB"),
        mb => format!("{:.1} GB", mb as f32 / 1024.0),
    };
    format!("{} {}  {size}  {:.0}% CPU", p.pid, p.name, p.cpu)
}
