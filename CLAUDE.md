# tanktop

`top` as an aquarium in the terminal. Rust, ratatui, crossterm, sysinfo.

- The flows under docs/ are tree docs: read the ones that name a file before changing it, write them through treefy's verbs in the same change, and run `treefy review` before committing.
- Before a commit: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- The tank never draws and never reads the machine; drawing never changes the tank. That's what lets a test look at a frame.
- A frame changed on purpose: `INSTA_UPDATE=always cargo test`, then read the snapshot's diff like any other.
- Never send a signal in a test but to a process the test started itself.
