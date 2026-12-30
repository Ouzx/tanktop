# How fish swim

```tree
How fish swim: a reading comes in, the tank fits its fish to it, and they move
├── 1. Choose who swims ... the heaviest and busiest, as many as the water holds
│   ├── Who already swims → stays, unless another is much heavier #`if here {`
│   ├── The picked one → always stays #`if picked {`
│   ├── A zombie → always gets in, though it weighs nothing #`if p.zombie {`
│   └── No room → no fish, still counted #`let fits`
├── 2. Pick its shape ..... by memory
│   ├── Dead → bones #`if proc.zombie`
│   ├── Under 16 MB → a fry #`0..16 =>`
│   ├── Under 64 MB → a minnow #`16..64 =>`
│   ├── Under 256 MB → an angelfish or a perch, by its name #`64..256 if`
│   ├── Under 1 GB → a tuna #`256..1024 =>`
│   └── More → a whale #`_ => Self::Whale`
├── 3. Find it a place .... the emptiest of twelve
└── 4. Swim ............... fifteen times a second
    ├── CPU → speed, from a drift to twelve cells a second
    ├── The glass → it turns round #`if self.x <= 0.0`
    ├── A zombie → up to the surface, belly up #`if self.species == Species::Bones`
    ├── Bubbles → up, more of them the busier the machine
    └── Now and then → it turns for no reason #`if self.chance.below(1.0) < 0.05 * dt`
```

It starts in `src/tank/mod.rs`, with `src/tank/species.rs`, `src/tank/fish.rs`, `src/tank/school.rs`, `src/tank/bubbles.rs` beside it. A tank never reads the machine and never draws, so a test can make one, let it swim and look.

## Choose who swims

`src/tank/school.rs#stock` keeps the fish it knows, by pid and start, and `src/tank/school.rs#chosen` says who gets in. A cell of fish needs five of water: `src/tank/school.rs#WATER_PER_FISH`.

## Pick its shape

`src/tank/species.rs#of`, and the drawing of each in `src/tank/species.rs#art`. They all swim right; `src/tank/species.rs#mirrored` turns one round.

## Find it a place

`src/tank/school.rs#newcomer` tries twelve and keeps the one that shares the least water with the others.

## Swim

`src/tank/mod.rs#swim` moves everything, each fish by its own `src/tank/fish.rs#glide`.

## CPU

`src/tank/fish.rs#speed`. It goes by the root, so 5% of a core already shows. Past one full core nobody gets faster.

## Bubbles

`src/tank/bubbles.rs#rise`: eight a second at full load on 80 columns, one every three seconds at rest.
