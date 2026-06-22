# Counting Rooms – Two Algorithms in Rust

## Overview

Solves the Counting Rooms problem using two different approaches:
1. **Queue‑based BFS** – explores rooms level by level using a queue.
2. **Stack‑based DFS** – explores rooms depth‑first using a stack.

The goal is to count the number of connected floor cells (rooms) in a grid.

---

## Algorithms

### 1. Queue‑based BFS (`scan_rooms_queue`)

Uses a queue to explore each room level by level. When a floor cell is found, a BFS is started to mark all connected floor cells as visited.

**Time:** O(n·m) – visits each cell once  
**Space:** O(n·m) – visited matrix

### 2. Stack‑based DFS (`scan_rooms_stack`)

Uses a stack to explore each room depth‑first. When a floor cell is found, a DFS is started to mark all connected floor cells as visited.

**Time:** O(n·m) – visits each cell once  
**Space:** O(n·m) – visited matrix

---

## Benchmark

The benchmark runs both algorithms on **all CSES test cases**. It reads each `.in` file from `tests/inout/`, measures execution time for both algorithms, and prints a comparison table.

```bash
cargo run --release --bin bench
```

**Results (n·m = 1,000,000):**

| n·m | Queue (ms) | Stack (ms) | Diff (ms) |
|-----|------------|------------|-----------|
| 1,000,000 | 34.68 | 49.02 | –14.34 |
| 1,000,000 | 67.05 | 61.04 | +6.01 |

Queue is significantly faster in some cases (up to 14 ms difference), while Stack is only slightly faster in others (up to 6 ms difference). The performance depends on the grid structure.

---

## Why Queue vs Stack Performance Varies

### 1. Data Structure Overhead

- **Queue (BFS)** uses `VecDeque`, which requires `push_back` and `pop_front` operations. This has more overhead than a simple `Vec` stack.
- **Stack (DFS)** uses a `Vec`, which only needs `push` and `pop`. These are faster operations.

### 2. Grid Structure

The performance difference depends on the shape of the rooms:

- **Open, connected rooms**: Queue (BFS) spreads evenly and can be significantly faster. My benchmark shows cases where Queue was up to 14 ms faster than Stack.
- **Many small, disconnected rooms**: Stack (DFS) is slightly faster because it avoids the overhead of `VecDeque`. However, the difference is much smaller (1–5 ms).

### 3. Benchmark Asymmetry

The benchmark results show that:

- **Queue can be MUCH faster** (up to 14 ms difference) on certain grids.
- **Stack is only slightly faster** (up to 6 ms difference) on other grids.

This suggests that `VecDeque` overhead can be high for certain grid patterns, while `Vec` remains consistently efficient.

**Conclusion:** Neither algorithm is consistently faster. Performance depends on the grid structure. Queue can be much faster on open grids, while Stack has a small advantage on grids with many small rooms. Both are correct and efficient.

---

## How to Run

### Run the main program
```bash
cargo run
```

### Run the benchmark
```bash
cargo run --release --bin bench
```

### Run tests
```bash
cargo test
```
