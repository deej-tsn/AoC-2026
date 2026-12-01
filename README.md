# Advent of Code 2026 — Rust

A Cargo workspace with one binary crate per day. Solutions are left as empty stubs so you fill them in.

```
AoC-2026/
├── Cargo.toml          # workspace, lists all 12 day crates
├── CHEATSHEET.md       # basic Rust syntax reference
├── days/
│   ├── day01/
│   │   ├── Cargo.toml
│   │   ├── example.txt # the worked example from the puzzle page
│   │   ├── input.txt   # your real puzzle input
│   │   └── src/main.rs # <- your solution goes here
│   ├── day02/
│   └── ... day12/
```

## Daily loop

```sh
cd /Volumes/SSD/Programming/AoC-2026

# 1. paste the puzzle input
vim days/day03/input.txt

# 2. write the solution in days/day03/src/main.rs

# 3. run it
cargo run -p day03

# release speed (matters from roughly day 7 onwards)
cargo run -p day03 --release

# tests for everything
cargo test
```

`cargo run -p dayNN` works from the repo root. If you `cd` into a day folder, plain `cargo run` works there too.

## How each day stub is shaped

```rust
fn part1(input: &str) -> Option<u64> { ... }   // return Some(answer) when done
fn part2(input: &str) -> Option<u64> { ... }

fn main() {
    let input = load();                        // input.txt, else example.txt
    println!("day 03 part 1: {:?}", part1(&input));
    println!("day 03 part 2: {:?}", part2(&input));
}
```

Returning `Option<u64>` means an unsolved part just prints `None` instead of a wrong number. `load()`
resolves the file via `CARGO_MANIFEST_DIR`, so it works no matter where you run it from.

## Adding more days

Advent of Code runs 25 days. To add day 13:

```sh
mkdir -p days/day13/src
sed 's/day12/day13/g' days/day12/Cargo.toml > days/day13/Cargo.toml
sed 's/12/13/g' days/day12/src/main.rs > days/day13/src/main.rs
echo '# input' > days/day13/input.txt
echo '# example' > days/day13/example.txt
# then add "days/day13" to the members list in the root Cargo.toml
```

## Adding a crate (for shared helpers)

```sh
cargo new --lib utils
```

then add `"utils"` to `members` in the root `Cargo.toml` and
`utils = { path = "../../utils" }` to the day crates' `[dependencies]`.

## Notes

- `rust-toolchain.toml` pins the toolchain to stable, so `rustup` picks the same compiler
  on any machine (this one has 1.95.0, edition 2024).
- AoC asks people not to publish puzzle inputs. They're gitignored implicitly by being
  placeholders here — if you commit real inputs, keep the repo private.
- Useful crates when you don't feel like writing plumbing by hand: `regex`, `itertools`,
  `rayon` (day 20+ brute force), `grid` for 2D maps.
