use std::time::{Duration, Instant};

use clap::Parser;
use color_eyre::eyre::Result;
use crossterm::event;
use tanktop::demo::Demo;
use tanktop::machine::{Machine, Real};
use tanktop::{app::App, draw};

/// Fifteen frames a second: smooth enough for fish, cheap enough for a `top`.
const FRAME: Duration = Duration::from_millis(66);

/// top as an aquarium: every process is a fish.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Swim made-up processes; never look at this machine's
    #[arg(long)]
    demo: bool,

    /// Where the fish start and how they wander: the same seed, the same tank
    #[arg(long, default_value_t = 7)]
    seed: u64,
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let args = Args::parse();
    let machine: Box<dyn Machine> = if args.demo {
        Box::new(Demo::new(args.seed))
    } else {
        Box::new(Real::new()?)
    };
    let app = App::new(machine, args.seed);
    let mut terminal = ratatui::try_init()?;
    let end = run(&mut terminal, app);
    // The terminal is given back whatever happened, then the error is shown.
    ratatui::try_restore()?;
    end
}

fn run(terminal: &mut ratatui::DefaultTerminal, mut app: App) -> Result<()> {
    // https://no-color.org: set and not empty, whatever it says.
    let colour = std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
    let mut last = Instant::now();
    while !app.done {
        let size = terminal.size()?;
        app.resize(size.width, size.height);
        app.tick(last.elapsed().as_secs_f32());
        last = Instant::now();
        terminal.draw(|frame| draw::draw(frame.buffer_mut(), &app.tank, colour))?;
        while event::poll(FRAME.saturating_sub(last.elapsed()))? {
            if let Some(key) = event::read()?.as_key_press_event() {
                app.press(key);
            }
        }
    }
    Ok(())
}
