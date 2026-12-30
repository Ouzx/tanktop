# Keys and time

```tree
Keys and time: a loop, fifteen times a second, till you leave
├── 1. Take the terminal's size ... a new one restocks the tank at once
├── 2. Let time pass
│   ├── A second and a half since the last reading → a new one #`if self.next_read <= 0.0`
│   └── Not paused → everything swims on #`if !self.paused`
├── 3. Draw ....................... what the tank looks like now ← see [[docs/draw]]
├── 4. Take the keys pressed since
│   ├── The net is asking ... any key but space and those that leave answers it #`code if self.asked.is_some()`
│   ├── tag#"key n" → the net, over the picked fish #`KeyCode::Char('n')`
│   ├── tag#"key tab" → the next fish, left to right #`KeyCode::Tab`
│   ├── tag#"key shift+tab" → the one before #`KeyCode::BackTab`
│   ├── tag#"key space" → pause, and on again #`KeyCode::Char(' ')`
│   └── tag#"key q" → leave #`KeyCode::Char('q')`
└── Something fails → the terminal is given back first, then the error is shown
```

`src/main.rs#run` is the loop and the only part that knows a terminal. `src/app.rs` is what it drives, so a test can press keys as well.

## Take the terminal's size

`src/app.rs#resize`. The water is what `src/draw.rs#AROUND` leaves.

## Let time pass

`src/app.rs#tick`, with the time the last frame really took.

## Draw

`src/main.rs#run` hands the frame to `src/draw.rs#draw`.

## Take the keys pressed since

`src/app.rs#press`. Escape and ctrl+c leave too, and the arrows pick like tab. `src/tank.rs#pick` says who is next.

## Something fails

`src/main.rs#main`.
