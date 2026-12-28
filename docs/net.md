# The net

```tree
Legend: ① must read
The net: a drop on the picked fish that can end its process
├── 1. Drop it ......... tag#"key n", over the picked fish: judge it, then ask
│   ├── Nothing is picked → says so #`let Some(target) = self.tank.picked()`
│   └── Refused → says why, no net #`Verdict::Refuse(why)`
├── 2. ① Judge it ...... by a reading taken now, not by the fish on the screen
│   ├── It's pid 1 → never #`if target.pid == 1`
│   ├── It's tanktop, or a parent of it → never #`if family.any(`
│   ├── It's gone → nothing to catch #`let Some(proc) = find(target.pid)`
│   ├── Its pid is another process's now → never #`if proc.start != target.start`
│   ├── It's another user's, or nobody knows whose → never #`if mine.is_none()`
│   ├── Nobody said yes yet → ask first #`if !yes`
│   └── All clear, and a yes → send #`Verdict::Send`
├── 3. The net falls ... the fish waits for it
├── 4. ① The answer
│   ├── Yes, tag#"key y" → judge it again, then SIGTERM #`Verdict::Send if`
│   │     the machine moved on while the question waited
│   └── Any key that doesn't pause or quit → the net comes up, nothing sent #`let Some(target) = self.asked.take()`
└── 5. ① SIGTERM ....... asks it to end, never forces it
    ├── This machine → a signal to that one process
    └── The made-up one → the fish leaves, nothing is sent
```

## Drop it

`src/app.rs#cast`.

## Judge it

All of it is `src/net.rs#judge`: one function, no signal in it, so a test can try every no. It walks from tanktop up through its parents, so the shell and the terminal it runs in are safe too. Whose a process is comes from `src/machine.rs#Proc`.
Which one is tanktop, `src/machine.rs#me` and `src/demo.rs#me` say.

## The net falls

`src/tank.rs#sink_net`, drawn by `src/draw.rs#net`.

## The answer

`src/app.rs#answer`.

## This machine

`src/machine.rs#term`.

## The made-up one

`src/demo.rs#term`.
