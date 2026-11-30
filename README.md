# Advent of Code 2026 in Rust

One binary per day in `src/bin/dayNN.rs`, shared helpers in `src/lib.rs`,
puzzle inputs in `inputs/dayNN.txt` (not committed).

## Daily loop

```sh
scripts/new-day.sh            # create today's file and fetch the input
cargo test --bin day01        # run the example tests
cargo run --bin day01         # run against the real input
cargo run --release --bin day01   # same, optimised (for slow solutions)
```

`scripts/new-day.sh 3` scaffolds a specific day.

## Input download

Optional. Log in at adventofcode.com, copy the value of the `session` cookie
from the browser dev tools, and save it in `.aoc-session` (git-ignored).
Without it, paste the input into `inputs/dayNN.txt` by hand.

## Useful commands

```sh
cargo clippy        # lints that teach idiomatic Rust
cargo fmt           # format everything
rustup doc --std    # offline standard library docs
rustup doc --book   # offline copy of The Rust Programming Language
```
