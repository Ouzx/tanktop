//! Whole frames, drawn off screen. `INSTA_UPDATE=always cargo test` writes them again.

use ratatui::{Terminal, backend::TestBackend};
use tanktop::app::App;
use tanktop::demo::Demo;
use tanktop::draw::draw;
use tanktop::machine::{Machine, Proc, Reading};

struct Three;

impl Machine for Three {
    fn read(&mut self) -> Reading {
        let proc = |pid, name: &str, megabytes: u64, cpu| Proc {
            pid,
            start: 1,
            name: name.into(),
            bytes: megabytes << 20,
            cpu,
            ..Proc::default()
        };
        let procs = vec![
            proc(10, "whale", 4000, 5.0),
            proc(11, "fry", 2, 60.0),
            proc(12, "\x1b]0;mine\x07", 40, 0.0),
        ];
        Reading { procs, load: 0.2 }
    }

    fn term(&mut self, _: u32) -> bool {
        false
    }

    fn me(&self) -> u32 {
        10
    }
}

fn frame(app: &mut App, width: u16, height: u16, colour: bool) -> Terminal<TestBackend> {
    app.resize(width, height);
    (0..150).for_each(|_| app.tick(1.0 / 15.0));
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| draw(frame.buffer_mut(), &app.tank, colour))
        .unwrap();
    terminal
}

#[test]
fn three_fish() {
    let mut app = App::new(Box::new(Three), 7);
    insta::assert_snapshot!(frame(&mut app, 80, 24, true).backend());
}

#[test]
fn no_colour_draws_the_same_signs() {
    let mut frames = [true, false].map(|colour| {
        let mut app = App::new(Box::new(Three), 7);
        frame(&mut app, 80, 24, colour).backend().buffer().clone()
    });
    let plain = frames[1].content.iter();
    assert!(
        plain
            .clone()
            .all(|c| c.style().fg == frames[1].content[0].style().fg)
    );
    for buffer in &mut frames {
        buffer.set_style(buffer.area, ratatui::style::Style::reset());
    }
    assert_eq!(frames[0], frames[1]);
}

#[test]
fn a_tiny_terminal_is_no_reason_to_panic() {
    for (width, height) in [(1, 1), (3, 2), (10, 5), (300, 4)] {
        frame(&mut App::new(Box::new(Three), 7), width, height, true);
    }
}

/// A process picks its own name, so it must not write its own escape codes.
#[test]
fn a_name_cannot_write_to_the_terminal() {
    let mut app = App::new(Box::new(Three), 7);
    app.resize(80, 24);
    app.tick(0.0);
    while app.tank.picked().is_none_or(|f| f.proc.pid != 12) {
        app.tank.pick(true);
    }
    let terminal = frame(&mut app, 80, 24, true);
    let cells = &terminal.backend().buffer().content;
    assert!(cells.iter().all(|c| !c.symbol().contains(char::is_control)));
}

#[test]
fn the_demo_at_80x24() {
    let mut app = App::new(Box::new(Demo::new(7)), 7);
    insta::assert_snapshot!(frame(&mut app, 80, 24, true).backend());
}

#[test]
fn the_demo_at_200x50() {
    let mut app = App::new(Box::new(Demo::new(7)), 7);
    insta::assert_snapshot!(frame(&mut app, 200, 50, true).backend());
}

#[test]
fn the_line_names_who_should_bury_a_zombie() {
    let mut app = App::new(Box::new(Demo::new(7)), 7);
    app.resize(80, 24);
    app.tick(0.0);
    while app.tank.picked().is_none_or(|f| !f.proc.zombie) {
        app.tank.pick(true);
    }
    let terminal = frame(&mut app, 80, 24, true);
    let text = terminal.backend().to_string();
    assert!(text.contains("print-job  zombie: dead, waiting for its parent 402"));
}
