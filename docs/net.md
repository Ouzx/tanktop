# The net

```tree
Legend: ① must read
The net: a drop on the picked fish that can end its process
└── 1. ① Judge it ... by a reading taken now, not by the fish on the screen
    ├── It's pid 1 → never #`if target.pid == 1`
    ├── It's tanktop, or a parent of it → never #`if family.any(`
    ├── It's gone → nothing to catch #`let Some(proc) = find(target.pid)`
    ├── Its pid is another process's now → never #`if proc.start != target.start`
    ├── It's another user's, or nobody knows whose → never #`if mine.is_none()`
    ├── Nobody said yes yet → ask first #`if !yes`
    └── All clear, and a yes → send #`Verdict::Send`
```

## Judge it

All of it is `src/net.rs#judge`: one function, no signal in it, so a test can try every no. It walks from tanktop up through its parents, so the shell and the terminal it runs in are safe too. Whose a process is comes from `src/machine.rs#Proc`.
