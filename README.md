# Advent of Code

Solutions in Rust, organised as a single Cargo workspace.

```text
.
|-- 2024
|   |-- 01                      # one package per day, named aoc-<year>-<day>
|       |-- Cargo.toml
|       |-- input
|       |   |-- actual.txt      # input from your personal account
|       |   `-- example.txt     # example input
|       `-- src
|           `-- main.rs
|   |-- 02
|   |-- ...
|   `-- ...
|-- 2025
|   |-- 01
|   |-- 02
|   |-- ...
|   `-- ...
|-- ...
|-- Cargo.lock
|-- Cargo.toml
|-- aoc                         # shared helpers
`-- README.md

```

## AI disclaimer

I solve the Advent of Code for learning more about Rust and problem solving, during this proces I use AI as follows:

1. Solve the problem in a way.
    - I think about the algorithm, not AI.
    - I only let AI help me with syntax when I get stuck, not logic.
2. When solved correctly, evaluate with AI.
    - Is my code clean?
    - Could I do something better in a more Rust idiomatic way?
    - Was my solution a good one? Is there a better solution?

## Run all tests

```bash
cargo test
```

Each day has an `example` and an `actual` test that check the answers. Add `--release` to speed up the slow days.

## Run or test a single day

```bash
cargo run  -p aoc-2025-11    # print the results
cargo test -p aoc-2025-11    # run that day's tests
```

These work from anywhere in the repo. Inside a day's folder, a plain `cargo run` / `cargo test` is enough.

`cargo run` also prints how long each answer took. For meaningful timings, use an optimised build:

```bash
cargo run --release
```

Debug builds are unoptimised and can be many times slower.

## Conventions

- Create different functions for part 1 and part 2, don't create a single function returning both.
- Everything is created in-house, with the exception of:
    - Everything in `std`.
    - Cryptographic functionality.
    - Linear programming algorithms.
