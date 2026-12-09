use tanktop::machine::{Machine, Real};

#[test]
fn this_test_is_a_process_too() {
    let reading = Real::new().unwrap().read();
    let me = reading.procs.iter().find(|p| p.pid == std::process::id());
    let me = me.expect("a reading holds the process that takes it");
    assert!(me.bytes > 0 && me.start > 0 && !me.zombie);
    assert!((0.0..=1.0).contains(&reading.load));
}
