# Rust cheat sheet — the 90% you need for Advent of Code

Everything here is stock std. Version: Rust 1.95, edition 2024.

---

## 1. Variables, mutability, types

```rust
let x = 5;              // immutable, type inferred (i32)
let mut y = 5;          // mutable
y += 1;

let z: u64 = 42;        // explicit type
let f = 3.5_f64;
let c = 'A';            // char = one unicode scalar
let s = "hello";        // &str  (borrowed string slice)
let owned = String::from("hello");   // String (heap, growable)
```

Integers: `i8 i16 i32 i64 i128 isize` (signed), `u8 u16 u32 u64 u128 usize` (unsigned).
`usize` is the index/`len()` type — use it for Vec indices. On 64-bit they're all 8 bytes unless noted.

Casting is explicit with `as`:

```rust
let n: i64 = 42;
let u = n as u64;
let back = u as i32;
let byte = b'A' as char;        // u8 -> char
let digit = '7' as u8 - b'0';   // char -> u8 digit value: 7
```

Shadowing is allowed and idiomatic — `let x = x + 1;` on the same line as a previous `x`.

Constants: `const MAX: usize = 1000;`  — computed at compile time.

---

## 2. Printing and formatting

```rust
println!("{} and {}", a, b);        // Display
println!("{:?}", v);                // Debug (Vec, HashMap, tuples, structs with derive)
println!("{:#?}", v);               // pretty Debug
println!("{:>5}|{:<5}|{:^5}", 1, 2, 3);   // right/left/center, width 5
println!("{:05}", 42);              // zero padded -> 00042
println!("{:.3}", 3.14159);         // 3.142
println!("{x}");                    // inline captured variables (edition 2021+)
eprintln!("to stderr");
print!("no newline");
```

Reverse, min, max, sum, product, count, sort, binary search, chained:

```rust
v.iter().rev()
v.iter().max()          // -> Option<&T>
v.iter().sum::<i64>()
v.iter().count()
v.sort()
v.sort_unstable()
v.sort_by(|a, b| b.cmp(a))          // descending
v.iter().position(|&x| x == target) // -> Option<usize>
```

---

## 3. Functions

```rust
fn add(a: i64, b: i64) -> i64 {
    a + b            // last expression is the return value, no semicolon
}

fn no_return() {}    // returns ()
```

---

## 4. Strings vs &str

`String` = owned, growable. `&str` = a borrowed view. A function should usually take `&str`:

```rust
fn parse(input: &str) -> Vec<i64> { ... }

let s: String = fs::read_to_string("input.txt")?;
parse(&s);            // &String coerces to &str
```

### Conversion

```rust
let s = "42".to_string();
let n: i64 = "42".parse().unwrap();
let n: i64 = "-3".trim().parse::<i64>()?;
let s2 = n.to_string();
let c: Vec<char> = s.chars().collect();
let bytes = s.as_bytes();        // &[u8]
```

### Common string ops

```rust
s.len()                     // bytes, not chars
s.chars().count()           // chars
s.trim() / trim_start() / trim_end()
s.split(',').collect::<Vec<_>>()      // -> Vec<&str>
s.split_whitespace()
s.split('\n')
s.lines()                   // splits on \n, strips trailing \r
s.lines().filter(|l| !l.is_empty())
s.contains("abc")
s.starts_with('x') / s.ends_with('x')
s.replace("a", "b")
s.to_uppercase() / to_lowercase()
s.chars().next()            // Option<char>
s.as_bytes()[0]             // u8, panics if empty
s.chars().rev().collect::<String>()
s.push('c') / s.push_str("ab")
s.repeat(3)
s.chars().all(|c| c.is_ascii_digit())
```

Number/char helpers: `c.is_ascii_digit()`, `c.is_alphabetic()`, `c.is_alphanumeric()`,
`c.is_whitespace()`, `c.is_uppercase()`, `c.to_digit(10)` -> `Option<u32>`.

---

## 5. Control flow

```rust
if x > 0 { ... } else if x == 0 { ... } else { ... }

// if as an expression
let label = if x > 0 { "pos" } else { "neg" };

// loops
loop { break; }                 // infinite, `break value;` returns a value
while x < 10 { x += 1; }
for i in 0..10 { }              // 0..=9
for i in 0..=10 { }             // inclusive 0..=10
for (i, item) in v.iter().enumerate() { }

// labelled loops (handy in BFS)
'outer: for y in 0..h {
    for x in 0..w {
        if done(x, y) { break 'outer; }
    }
}
```

`match` — exhaustive, no fallthrough:

```rust
match x {
    0 => println!("zero"),
    1..=9 => println!("digit"),
    n if n < 0 => println!("negative"),
    _ => println!("other"),
}

match ch {
    'a'..='z' => ...,
    '0'..='9' => ...,
    _ => ...,
}

match &cmd[..] {
    "up"    => ...,
    "down"  => ...,
    _       => ...,
}

match tuple {
    (0, y) => ...,
    (x, 0) => ...,
    (x, y) => ...,
}
```

---

## 6. Vec

```rust
let mut v: Vec<i64> = Vec::new();
let v = vec![1, 2, 3];
let v = vec![0; 10];            // ten zeros

v.push(4);
v.pop()                          // -> Option<i64>
v.len()
v.is_empty()
v[0]                             // panics if out of range
v.get(0)                         // -> Option<&i64>, safe
v.first() / v.last()             // -> Option<&T>
v.reverse()
v.contains(&3)
v.sort() / v.sort_unstable() / v.sort_by_key(|x| -x)
v.dedup()                        // removes *consecutive* dups, sort first
v.truncate(5)
v.extend([4, 5]);
v.insert(0, 9);
v.remove(0)                      // remove by index
v.iter().sum::<i64>()
```

### 2-D grid as a flat Vec

```rust
let w = 10;
let grid = vec![0u8; w * h];
let cell = grid[y * w + x];
grid[y * w + x] = b'#';

// or as Vec<Vec<char>>
let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
let grid: Vec<Vec<u8>>   = input.lines().map(|l| l.bytes().collect()).collect();
println!("{}", grid[y][x]);
```

---

## 7. HashMap / HashSet

```rust
use std::collections::{HashMap, HashSet, BTreeMap, VecDeque};

let mut counts: HashMap<char, i64> = HashMap::new();

*counts.entry(c).or_insert(0) += 1;            // the classic counting idiom
counts.get(&c)                                 // Option<&i64>
counts.get(&c).copied().unwrap_or(0)
counts.contains_key(&c)
counts.remove(&c)
counts.len()

for (k, v) in &counts { }                      // unordered

// iterate keys sorted
let mut keys: Vec<_> = counts.keys().collect();
keys.sort();

let mut seen: HashSet<(i64, i64)> = HashSet::new();
seen.insert((0, 0));                           // false if already there
if seen.insert(pos) { /* newly discovered */ }
seen.contains(&pos)
```

`BTreeMap`/`BTreeSet` keep keys sorted — same API, a bit slower.
Values can be tuples (`HashMap<(i64, i64), usize>`) or Vecs (`HashMap<u32, Vec<usize>>`).

---

## 8. Option and Result

```rust
let o: Option<i64> = Some(3);
let r: Result<i64, std::io::Error> = Ok(3);

o.unwrap()                       // panics on None
o.unwrap_or(0)
o.unwrap_or_default()
o.expect("msg")                  // panics with msg
o.is_some() / o.is_none()
o.map(|x| x * 2)                 // -> Option<i64>
o.and_then(|x| maybe(x))
o.filter(|&x| x > 0)
o.ok_or("error")                 // Option -> Result
if let Some(x) = o { }

let n = Some(5);
match n {
    Some(x) => println!("{x}"),
    None => println!("none"),
}

// Result
r?;                              // propagate, only inside fn returning Result
r.unwrap_or_else(|e| panic!("{e}"));
```

Quick-and-dirty for AoC is fine: `unwrap()` and `expect()` everywhere, and
`fn main() -> Result<(), Box<dyn std::error::Error>>` when you want `?` in main.

---

## 9. Iterators — the workhorse

Iterators are lazy; nothing runs until you consume them.

```rust
// adapters (return a new iterator)
.map(|x| x * 2)
.filter(|x| x % 2 == 0)
.enumerate()                     // (index, item)
.zip(other_iter)                 // (a, b) pairs
.rev()
.skip(n) / .take(n)
.step_by(2)
.chain(other)
.flat_map(|l| l.chars())         // map then flatten
.flatten()
.scan(0, |acc, x| { *acc += x; Some(*acc) })

// consumers (end the chain)
.collect::<Vec<_>>()
.collect::<HashMap<_, _>>()
.collect::<String>()
.count()
.sum::<i64>()
.product::<i64>()
.max() / .min()                  // Option<&T>
.min_by_key(|x| x.len())
.fold(0, |acc, x| acc + x)
.any(|x| x > 0) / .all(...) / .none(...)   // bool
.position(|x| *x == 3)           // Option<usize>
.find(|x| ...)                   // Option<&T>
.for_each(|x| ...)
```

`iter()` gives `&T`, `iter_mut()` gives `&mut T`, `into_iter()` gives owned `T`.

```rust
let words: Vec<&str> = input.split_whitespace().collect();
let nums: Vec<i64> = input.split_whitespace().map(|w| w.parse().unwrap()).collect();
let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
let total: i64 = nums.iter().sum();
let maxv: i64 = *nums.iter().max().unwrap();
let pairs: Vec<(i64, i64)> = nums.chunks_exact(2).map(|c| (c[0], c[1])).collect();
// NB: use chunks_exact(2), not chunks(2) — chunks() gives a short last chunk if len is odd
```

---

## 10. Tuples, arrays, slices

```rust
let t = (1, "two", 3.0);
t.0;                                     // 1
let (a, b, c) = t;                       // destructure
let t = (1, 2);
let (x, y) = t;                          // swap: (y, x)

let arr: [u8; 4] = [1, 2, 3, 4];         // fixed size, on the stack
let mut arr = [0u8; 1000];
arr.len()

fn f(s: &[i64]) { }                      // takes Vec or array
f(&nums);
```

---

## 11. Structs, enums, impl

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }
    fn manhattan(&self, other: &Point) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
}

let p = Point { x: 0, y: 0 };
let q = Point::new(3, 4);
let d = p.manhattan(&q);
let Point { x, y } = p;                  // destructure

// tuple struct
#[derive(Debug, Clone)]
struct Id(usize);

// enum with data — perfect for puzzle states
#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Add(i64),
    Mul,
    Nop,
}
match op {
    Op::Add(n) => total += n,
    Op::Mul    => {},
    Op::Nop    => {},
}

// Option-like custom enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Dir { Up, Down, Left, Right }

impl Dir {
    fn delta(self) -> (i64, i64) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
}
```

Derives you want by default: `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`.
`Hash` + `Eq` lets a struct be a `HashSet`/`HashMap` key.

`impl Default for T { fn default() -> Self { ... } }` gives you `.unwrap_or_default()`.

---

## 12. Traits and generics (light)

```rust
trait Metric {
    fn dist(&self) -> u64;
}

impl Metric for Point {
    fn dist(&self) -> u64 {
        (self.x.abs() + self.y.abs()) as u64
    }
}

// generic with bound
fn largest<T: PartialOrd>(items: &[T]) -> &T {
    let mut best = &items[0];
    for i in items { if i > best { best = i; } }
    best
}

// impl Trait in argument position
fn run(it: impl Iterator<Item = i64>) -> i64 { it.sum() }
```

---

## 13. Closures

```rust
let double = |x: i64| x * 2;
let add = |a: i64, b: i64| -> i64 { a + b };

let mut total = 0;
v.iter().for_each(|x| total += x);        // borrows total mutably

let key = |p: &Point| (p.x, p.y);          // closure for sort_by_key
points.sort_by_key(|p| p.x);
points.sort_by(|a, b| a.x.cmp(&b.x).then(a.y.cmp(&b.y)));
```

---

## 14. Ownership, borrowing, and the errors you'll hit

The three rules: every value has one owner; you can have many `&T` or one `&mut T`; values die
when the owner goes out of scope.

```rust
let s1 = String::from("hi");
let s2 = s1;               // moves; s1 is now invalid
let s3 = s1.clone();       // deep copy instead

fn takes(s: String) { }    // consumes
fn borrows(s: &String) { } // borrows
fn mutates(s: &mut String) { s.push('!'); }

let mut v = vec![1];
let r = &mut v;
r.push(2);                 // r's borrow ends here
println!("{v:?}");         // ...so v is usable again
```

Errors and their usual fix:

| compiler says | fix |
|---|---|
| `cannot move out of ... borrow` | borrow with `&` / `&mut`, or `.clone()` |
| `cannot borrow ... as mutable more than once` | shorten the borrow, split into two statements |
| `value used after move` | `.clone()`, or restructure to borrow |
| `temporary value dropped while borrowed` | bind it: `let x = ...;` on its own line |
| `type annotations needed` | `.collect::<Vec<_>>()`, `.sum::<i64>()` |
| `mismatched types i32/u64/i64` | `as i64` — Rust never converts numerics implicitly |
| `cannot index into a value of type &str` | use `.chars().nth(i)`, or collect to `Vec<char>` |
| `expected &str, found String` | pass `&s` |
| `no method named ... for &T` | you copied a `&T` where `T` was needed: deref with `*` |

Numeric gotchas: integer division truncates both ways (`-7 / 2 == -3`), overflow panics in debug
builds and wraps in `--release`. Use `i64`/`u64` for AoC totals, `checked_*`/`wrapping_*` when
the puzzle is explicit about it. `.abs()` on `i64::MIN` panics.

---

## 15. stdin / files

```rust
use std::fs;
let input = fs::read_to_string("input.txt").unwrap();
let input = fs::read_to_string("input.txt").expect("no input.txt");

// stdin in one go
use std::io::Read;
let mut s = String::new();
std::io::stdin().read_to_string(&mut s).unwrap();

// line by line from stdin
use std::io::{self, BufRead};
for line in io::stdin().lock().lines() {
    let line = line.unwrap();
}
```

---

## 16. Sorting and searching

```rust
v.sort();                                     // ascending, needs Ord
v.sort_by_key(|&x| std::cmp::Reverse(x));     // descending
v.reverse();
v.binary_search(&target)                      // Result<usize, usize> — needs SORTED
v.sort_unstable();                            // faster, no allocation
words.sort_by(|a, b| a.len().cmp(&b.len()));
```

Priority queue (Dijkstra):

```rust
use std::collections::BinaryHeap;
let mut heap = BinaryHeap::new();      // max-heap
heap.push(5);
heap.pop();                            // Option<i64>

// min-heap: push reversed values
heap.push(std::cmp::Reverse(cost));
while let Some(std::cmp::Reverse(c)) = heap.pop() { }

// Dijkstra needs (dist, node) ordered by dist, smallest first:
let mut pq = BinaryHeap::new();
pq.push(std::cmp::Reverse((0i64, start)));
while let Some(std::cmp::Reverse((d, node))) = pq.pop() { }
```

---

## 17. Queues (BFS)

```rust
use std::collections::VecDeque;
let mut q = VecDeque::new();
q.push_back(start);
q.push_front(x);
while let Some(cur) = q.pop_front() { }
```

---

## 18. Handy patterns

```rust
// sum of digit chars
let sum: u32 = s.chars().filter_map(|c| c.to_digit(10)).sum();

// split into two halves
let (a, b) = s.split_at(s.len() / 2);

// parse "x=1,y=2" style
let nums: Vec<i64> = line
    .split(|c: char| !c.is_ascii_digit() && c != '-')
    .filter(|t| !t.is_empty())
    .map(|t| t.parse().unwrap())
    .collect();

// gcd / lcm: NOT in std, write it yourself (6 lines, memorise it)
fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 { let t = b; b = a % b; a = t; }
    a.abs()
}
let g = gcd(a, b);
let l = a / g * b;          // lcm, divide before multiplying to avoid overflow

// (de)modular arithmetic
let m = ((x % n) + n) % n;

// grid neighbours
const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
for (dx, dy) in DIRS {
    let (nx, ny) = (x + dx, y + dy);
    if (0..w).contains(&nx) && (0..h).contains(&ny) { }
}

// flat grid index <-> coords
let idx = y * w + x;
let (x, y) = (idx % w, idx / w);

// bit counting / bit tricks
let bits = x.count_ones();
let hi = 31 - x.leading_zeros();   // highest set bit index, for u32 (63 for u64)
let bit = (mask >> i) & 1;

// ranges as sets
let r = 3..=7;
r.contains(&5);

// chars <-> ascii codes
let b = ch as u8;
let ch = b as char;

// join
names.join(", ");

// infinite grid memo
let mut memo: HashMap<(i64, i64), u64> = HashMap::new();
```

---

## 19. Cargo commands

```sh
cargo run -p day03                  # debug (fast build, panics on overflow, slower run)
cargo run -p day03 --release        # optimised — use from day ~7 on
cargo build / cargo build --release
cargo test                          # run #[test] fns
cargo fmt                           # format
cargo clippy                        # lints
cargo check                         # type-check only, quickest feedback
cargo add regex                     # add a dependency
cargo clean
```

`dbg!(x)` prints `file:line x = value` and returns `x` — cheaper than a debugger.
`assert_eq!(part1(EXAMPLE), 42);` is the fastest way to know your parse is right.

---

## 20. Tests in a day crate

```rust
const EXAMPLE: &str = "....";

#[test]
fn example_parts() {
    assert_eq!(part1(EXAMPLE), Some(42));
}

#[test]
fn real_input_runs() {
    let input = load();
    let _ = part1(&input);
}
```

Run with `cargo test -p day03`.
