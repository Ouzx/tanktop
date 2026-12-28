# tanktop

```tree
Legend: ① must read
tanktop: top as an aquarium, every process a fish
├── 1. Read the machine ................ what runs, every second and a half → [[docs/read]]
├── 2. Move the fish ................... memory makes them big, CPU makes them fast → [[docs/swim]]
├── 3. Draw the tank ................... the same tank, the same picture → [[docs/draw]]
├── 4. Take the keys ................... and let time pass → [[docs/keys]]
├── 5. ① Judge what the net may take ... before anything can be sent → [[docs/net]]
└── The checks ......................... the same three for every change
    ├── lint .... formatted, and nothing Clippy minds
    ├── test .... frames drawn off screen, with processes made up on the spot
    └── build ... the program people run
```

The parts are in `src/lib.rs`, the way in is `src/main.rs`, the crates in `Cargo.toml`. Whatever is left to luck, where a fish starts or when one turns, comes from `src/chance.rs`: one seed, one tank.

## The checks

`.github/workflows/ci.yml`, on every pull request and on main.
