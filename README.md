# tanktop

`top` as an aquarium: every process is a fish.

This project is a sample, made for the demos of [treefy](https://github.com/Ouzx/treefy). Its history and its pull requests are made for them too. The code is real and runs.

```text
---------~~~~~~~-----------~~~~~~~-----------~~~~~~~-----------~~~~~~~----------
             O  <><                    /|           v  v
                                     _/ |_       <x)-+++-<
            O                      >< ||  °>                     v  v
                                     ‾\ |‾                     >-+++-(x>
                                 |\    \|       ><>
                  O         O   _| \_O                         O
                              <°  || ><
                                ‾| /‾                                          o
                        o        |/
         o
                                              ____________         o        o
                                  |\_/|  _.--'            '-.
                                   \  '-'                    \          (
                                   '-.              _      °  |         (
                                      '-._   _      \\  _____/           )
                                          '''-'------\\'                 )
        (                        ><((°> <°))><(   )                      )
      . (       .                    (     (  (  )                       )
        (                      ) )   )     (  (  (                       )
        (                      ) )   )     (  (  (   .                   )
▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▃▃▃▃▃▃▃▂▂▂▂▂▂▂▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▁▂▂▂▂▂▂▂▂▂▂▂▂▂▂▂▃▃▃▃▂▂▂▂▂
..   . o        o .   ...   . o        o .   ...   . o        o .   ...   . o
 9 of 18 swim                              tab pick  n net  space pause  q quit
```

- **Memory makes a fish big**: from a fry of a few megabytes to a whale of a gigabyte and more.
- **CPU makes it fast.**
- **Bubbles rise with the load** of the whole machine.
- **Zombies float at the surface**, belly up, only bones: a dead process whose parent hasn't noticed.

A busy machine has more processes than a tank has room, so the heaviest and busiest get a fish.

## Run it

You need Rust 1.95 or newer.

```sh
cargo run --release
cargo run --release -- --demo   # made-up processes, nothing of this machine's
NO_COLOR=1 cargo run --release  # the same signs, no paint
```

A terminal with true colour looks best, at 80x24 or anything bigger.

| Key | What it does |
| --- | --- |
| tab, shift+tab | Pick the next fish, or the one before; the bottom line names it |
| n | Drop the net on the picked fish: after a `y`, its process gets SIGTERM. Never pid 1, tanktop and its parents, or another user's |
| space | Pause |
| q | Leave |

## How it works

[docs/index.md](docs/index.md) is the way in: each flow as a tree, each step with the code it stands for.

MIT, see [LICENSE](LICENSE).
