use tanktop::machine::{Machine, Real};

#[test]
fn this_test_is_a_process_too() {
    let reading = Real::new().unwrap().read();
    let me = reading.procs.iter().find(|p| p.pid == std::process::id());
    let me = me.expect("a reading holds the process that takes it");
    assert!(me.bytes > 0 && me.start > 0 && !me.zombie);
    assert!((0.0..=1.0).contains(&reading.load));
}

#[test]
fn a_child_has_its_parents_user() {
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    let reading = Real::new().unwrap().read();
    child.kill().unwrap();
    child.wait().unwrap();
    let user = |pid| {
        let proc = reading.procs.iter().find(|p| p.pid == pid);
        proc.expect("both run").user.clone()
    };
    assert!(user(std::process::id()).is_some());
    assert_eq!(user(child.id()), user(std::process::id()));
}
