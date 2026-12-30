//! Who the net may take. Read this before anything else that ends a process.

use crate::machine::Proc;

#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// Never, and why, for the bottom line.
    Refuse(&'static str),
    /// Allowed, once somebody says yes.
    Ask,
    Send,
}

/// Judges the picked process by a reading taken right now, not by the fish on the screen.
/// `me` is tanktop's own pid in that reading.
pub fn judge(target: &Proc, now: &[Proc], me: u32, yes: bool) -> Verdict {
    let find = |pid: u32| now.iter().find(|p| p.pid == pid);
    if target.pid == 1 {
        return Verdict::Refuse("pid 1 holds everything up. The net stays dry.");
    }
    // From tanktop up through its parents. A reading isn't one instant, so a loop in it must end.
    let mut family = std::iter::successors(find(me), |p| p.parent.and_then(find)).take(now.len());
    if family.any(|p| p.pid == target.pid) {
        return Verdict::Refuse("That's tanktop, or what it runs in. No fishing at home.");
    }
    let Some(proc) = find(target.pid) else {
        return Verdict::Refuse("That one is already gone.");
    };
    if proc.start != target.start {
        return Verdict::Refuse("That pid belongs to another process now.");
    }
    let mine = find(me).and_then(|p| p.user.as_ref());
    if mine.is_none() || proc.user.as_ref() != mine {
        return Verdict::Refuse("Another user's fish. Not yours to catch.");
    }
    if !yes {
        return Verdict::Ask;
    }
    Verdict::Send
}
