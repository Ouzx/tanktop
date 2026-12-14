# Drawing the tank

```tree
Legend: ① must read
Drawing the tank: from the back to the front, each over the last
├── The water ................ darker with depth, light from above
├── The sand and the weeds ... weeds bend more the higher they get
├── The fish ................. big ones first, so no small one is lost behind them
│   └── One name → one colour
├── The bottom line
│   ├── Else → how many of all swim
│   ├── Too narrow for both → the keys go first #`if usize::from(end)`
│   └── ① Control signs in a name → left out
└── No colour ................ env#NO_COLOR is set → the same signs, no paint
```

All of it is in `src/draw.rs`, drawn into a buffer: a test draws one with no terminal and compares it with `src/draw.rs#draw`'s last picture.

## The water

`src/draw.rs#water`, waves on the top row.

## The sand and the weeds

`src/draw.rs#sand` takes two rows. `src/draw.rs#weeds` draws what `src/tank.rs#Weed` says, as tall as `src/tank.rs#resize` let it grow.

## The fish

`src/draw.rs#fish`. A `~` in a drawing is water that shows through.

## The bottom line

`src/draw.rs#line`.

## Control signs in a name

A process picks its own name, so a name can hold escape codes that would write to your terminal. `src/draw.rs#line` hands it to ratatui's `set_stringn`, which leaves control signs out. Never print a name any other way.

## No colour

`src/main.rs#run` reads it once, `src/draw.rs#ink` leaves the paint off.
