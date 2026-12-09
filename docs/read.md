# Reading the machine

```tree
Legend: ① must read
Reading the machine: what runs now, and how busy it is
├── This machine
│   ├── One process ... its pid and start, name, parent, memory and CPU
│   ├── A thread → no fish of its own
│   └── A process that ended → out of the next reading
└── How busy ... all cores together, from 0 to 1
```

All of it is in `src/machine.rs`: a `src/machine.rs#Machine` answers one call with a `src/machine.rs#Reading`.

## This machine

`src/machine.rs#Real` asks sysinfo. Nothing here needs to be root, and nothing is written.

## One process

`src/machine.rs#Proc`. The pid alone doesn't name a process, as the machine uses it again; the pid and the start together do.

## A thread

Linux lists threads as processes. `src/machine.rs#read` asks for a reading without them, or a browser would be a shoal.

## How busy

The number bubbles are made of. sysinfo needs two readings to tell, so the first one says 0.
