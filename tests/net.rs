//! Every way the net says no, and the one way it says yes.

use std::cell::RefCell;
use std::rc::Rc;

use crossterm::event::KeyCode;
use tanktop::app::App;
use tanktop::machine::{Machine, Proc, Reading};
use tanktop::net::{Verdict, judge};

const ME: u32 = 30;

fn proc(pid: u32, parent: u32, user: &str) -> Proc {
    Proc {
        pid,
        start: 100,
        parent: Some(parent),
        user: Some(user.into()),
        name: format!("p{pid}"),
        bytes: 1 << 20,
        ..Proc::default()
    }
}

/// pid 1, a shell that runs tanktop, a process of mine and one of somebody else's.
fn procs() -> Vec<Proc> {
    vec![
        proc(1, 0, "0"),
        proc(20, 1, "me"),
        proc(ME, 20, "me"),
        proc(40, 1, "me"),
        proc(50, 1, "other"),
    ]
}

fn refused(target: &Proc, now: &[Proc]) -> bool {
    // A yes must not get past a no.
    [false, true]
        .iter()
        .all(|yes| matches!(judge(target, now, ME, *yes), Verdict::Refuse(_)))
}

#[test]
fn never_pid_1() {
    let root = vec![proc(1, 0, "me"), proc(ME, 1, "me")];
    assert!(refused(&root[0], &root));
}

#[test]
fn never_tanktop_or_a_parent_of_it() {
    assert!(refused(&proc(ME, 20, "me"), &procs()));
    assert!(refused(&proc(20, 1, "me"), &procs()));
}

#[test]
fn never_one_that_is_gone() {
    assert!(refused(&proc(41, 1, "me"), &procs()));
}

#[test]
fn never_a_pid_somebody_else_has_now() {
    let mut now = procs();
    now[3].start = 200;
    assert!(refused(&proc(40, 1, "me"), &now));
}

#[test]
fn never_another_users() {
    assert!(refused(&proc(50, 1, "other"), &procs()));
}

#[test]
fn never_when_nobody_knows_whose() {
    let mut now = procs();
    now.iter_mut().for_each(|p| p.user = None);
    assert!(refused(&proc(40, 1, "me"), &now));
}

#[test]
fn parents_in_a_circle_still_end() {
    let mut now = procs();
    now[1].parent = Some(ME);
    assert_eq!(judge(&now[3], &now, ME, false), Verdict::Ask);
}

#[test]
fn mine_is_asked_for_first() {
    let mine = proc(40, 1, "me");
    assert_eq!(judge(&mine, &procs(), ME, false), Verdict::Ask);
    assert_eq!(judge(&mine, &procs(), ME, true), Verdict::Send);
}

type Shared<T> = Rc<RefCell<T>>;

/// A machine that writes signals down and sends none.
#[derive(Clone)]
struct Fake {
    procs: Shared<Vec<Proc>>,
    sent: Shared<Vec<u32>>,
}

impl Machine for Fake {
    fn read(&mut self) -> Reading {
        let procs = self.procs.borrow().clone();
        Reading { procs, load: 0.0 }
    }

    fn term(&mut self, pid: u32) -> bool {
        self.sent.borrow_mut().push(pid);
        true
    }

    fn me(&self) -> u32 {
        ME
    }
}

/// An app with one fish picked, and the fake machine under it.
fn picked(pid: u32) -> (App, Fake) {
    let fake = Fake {
        procs: Rc::new(RefCell::new(procs())),
        sent: Rc::default(),
    };
    let mut app = App::new(Box::new(fake.clone()), 7);
    app.resize(80, 24);
    app.tick(0.0);
    while app.tank.picked().is_none_or(|f| f.proc.pid != pid) {
        press(&mut app, KeyCode::Tab);
    }
    (app, fake)
}

fn press(app: &mut App, key: KeyCode) {
    app.press(key.into());
}

#[test]
fn n_then_y_sends_one_signal() {
    let (mut app, fake) = picked(40);
    press(&mut app, KeyCode::Char('n'));
    assert!(app.tank.net.is_some() && fake.sent.borrow().is_empty());
    press(&mut app, KeyCode::Char('y'));
    assert_eq!(*fake.sent.borrow(), [40]);
    press(&mut app, KeyCode::Char('y'));
    assert_eq!(*fake.sent.borrow(), [40], "a second y answers nothing");
}

#[test]
fn any_other_key_is_a_no() {
    let keys = [KeyCode::Char('n'), KeyCode::Tab, KeyCode::Enter];
    for key in keys {
        let (mut app, fake) = picked(40);
        press(&mut app, KeyCode::Char('n'));
        press(&mut app, key);
        assert!(app.tank.net.is_none() && app.tank.word.is_none());
        assert!(fake.sent.borrow().is_empty());
    }
}

#[test]
fn a_refused_fish_gets_no_net_and_no_question() {
    for pid in [1, 20, ME, 50] {
        let (mut app, fake) = picked(pid);
        press(&mut app, KeyCode::Char('n'));
        assert!(app.tank.net.is_none() && app.tank.word.is_some());
        press(&mut app, KeyCode::Char('y'));
        assert!(fake.sent.borrow().is_empty());
    }
}

/// The machine moves on while the question waits, so the yes is judged by a new reading.
#[test]
fn a_pid_reused_while_it_asked_is_left_alone() {
    let (mut app, fake) = picked(40);
    press(&mut app, KeyCode::Char('n'));
    fake.procs.borrow_mut()[3].start = 200;
    press(&mut app, KeyCode::Char('y'));
    assert!(fake.sent.borrow().is_empty());
    assert!(app.tank.word.unwrap().contains("another process"));
}
