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

## Conventions

- Create different functions for part 1 and part 2, don't create a single function returning both.
- Everything is created in-house, with the exception of:
    - Everything in `std`.
    - Cryptographic functionality.
    - Linear programming algorithms.
