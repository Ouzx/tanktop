//! Every way the net says no, and the one way it says yes.

use tanktop::machine::Proc;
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
