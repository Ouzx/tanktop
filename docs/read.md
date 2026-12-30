# Reading the machine

```tree
Legend: ① must read
Reading the machine: what runs now, and how busy it is
├── This machine
│   ├── One process ... its pid and start, whose it is, name, parent, memory and CPU
│   ├── A thread → no fish of its own
│   └── A process that ended → out of the next reading
├── ① A made-up machine ... `--demo`, for videos and tests
│   ├── Its cast ... eighteen processes nobody runs
│   └── Its mood ... each a little busier or calmer every time
└── How busy .............. all cores together, from 0 to 1
```

This machine is in `src/machine.rs`, the made-up one in `src/demo.rs`. Both answer the same call, `src/machine.rs#Machine`, with a `src/machine.rs#Reading`.

## This machine

`src/machine.rs#Real` asks sysinfo. Nothing here needs to be root, and nothing is written.

## One process

`src/machine.rs#Proc`. The pid alone doesn't name a process, as the machine uses it again; the pid and the start together do.
Whose it is comes from the machine as well, or stays unknown.

## A thread

Linux lists threads as processes. `src/machine.rs#read` asks for a reading without them, or a browser would be a shoal.

## A made-up machine

`src/demo.rs#Demo` never asks the machine anything, so a video can't show what its maker runs. With `--demo`, `src/main.rs#main` never makes a real one.

## Its cast

`src/demo.rs#CAST`. A process with no memory is a zombie.
`src/demo.rs#owner` says whose each one is, and `src/demo.rs#new` hires them.

## Its mood

`src/demo.rs#read`, by the same seed as the fish.

## How busy

The number bubbles are made of. sysinfo needs two readings to tell, so the first one says 0.
