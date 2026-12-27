# plato-tile-priority

A three-level deadband priority queue for tiles: P0 (rocks — negative
space, safety) always before P1 (channels), P1 always before P2
(optimise), FIFO within a level unless urgency sorting is requested.
Starvation of P2 under steady P0/P1 load is the design, not a bug.

```toml
[dependencies]
plato-tile-priority = "0.1.1"
```

## Why it exists

In what order should tile work be done when some of it is about hazards
and the rest is improvement? The deadband protocol answers: hazards
first, channels next, optimisation only when nothing above it is
pending. This crate is that ordering as a queue. It is not a scheduler
(no time, no preemption, no fairness/aging), not a heap (three FIFO
vectors), and it stores tile-shaped records (`id`, `question`,
`answer`, `domain`) rather than the `Tile` type of
[plato-tile-core](https://github.com/SuperInstance/plato-tile-core).
Earlier documentation cited a "72 crates" framework count; stale,
removed.

## Theory

Levels are ordered `P0 < P1 < P2` (`Priority` derives `Ord` in that
order; `Default` is P2). `dequeue()` returns the oldest tile of the
highest non-empty level, ignoring urgency. `dequeue_urgent()` returns,
within the highest non-empty level, the tile with greatest `urgency`,
ties broken by insertion sequence — so `peek()` (oldest of highest
level) does not necessarily predict `dequeue_urgent()`. A `p0_active`
flag mirrors "P0 queue non-empty" and additionally gates P2: while it
is set, P2 tiles are not dequeued even if P0 and P1 are momentarily
empty at the call. Regression history: `drain_level(P0)` once failed to
clear that flag, stranding every P2 tile forever; `reprioritize` out of
P0 had the same defect. Both are fixed and pinned. Other pinned
semantics: duplicate ids are allowed and `reprioritize(id, _)` moves
the first match (searching P0, then P1, then P2), to the back of its
new level, counting even a same-level move; `drain_level` returns a
whole level in FIFO order but does not update dequeue statistics;
statistics count dequeues by level, reprioritizations, and P2 skips
(only `dequeue_urgent` increments `skipped_p2`). Costs: `dequeue` is
O(level size) (`Vec::remove(0)`), `dequeue_urgent` O(level size),
`enqueue` amortised O(1).

## Worked example

Enqueue P2, then P0, then P1: dequeue order is P0, P1, P2 regardless
of arrival order. Draining P0 by hand must not strand the P2 tile.

```rust
use plato_tile_priority::{Priority, TilePriorityQueue};

let mut q = TilePriorityQueue::new();
q.enqueue("opt", "q", "a", Priority::P2, 0, "d");
q.enqueue("rock", "q", "a", Priority::P0, 0, "d");
q.enqueue("chan", "q", "a", Priority::P1, 0, "d");
assert_eq!(q.dequeue().unwrap().id, "rock");
assert_eq!(q.dequeue().unwrap().id, "chan");
assert_eq!(q.dequeue().unwrap().id, "opt");

// Regression: drain_level(P0) releases P2.
let mut q = TilePriorityQueue::new();
q.enqueue("opt", "q", "a", Priority::P2, 0, "d");
q.enqueue("rock", "q", "a", Priority::P0, 0, "d");
assert_eq!(q.drain_level(Priority::P0).len(), 1);
assert_eq!(q.dequeue().unwrap().id, "opt");
```

## API guide

`TilePriorityQueue::new()` / `Default`; `enqueue(id, question, answer,
priority, urgency, domain)`, `enqueue_batch(&[(String, String, String,
Priority, u32, String)])`; `dequeue()`, `dequeue_urgent()`, `peek()`;
`reprioritize(id, new_priority) -> bool`; `drain_level(priority) ->
Vec<PrioritizedTile>`; `sizes() -> (usize, usize, usize)`, `len()`,
`is_empty()`, `has_p0/p1/p2()`; `stats() -> &QueueStats`. No `Result`;
empty dequeue is `None`, unknown reprioritize id is `false`.

## Honest limitations

- P2 starves under sustained P0/P1 arrivals; there is no aging.
- O(n) dequeue; unsuitable as a large general-purpose priority queue.
- Records are tile-shaped strings, not `plato_tile_core::Tile`;
  conversion is the caller's job.
- Statistics undercount `drain_level` removals (documented above).

## Not this? Look next

- Need the tile type, scoring, and storage? Use
  [plato-tile-core](https://github.com/SuperInstance/plato-tile-core) —
  its `priority()`/`deadband_boost()` assign levels this queue orders.
- Need duplicate refusal before enqueueing? Use
  [plato-tile-dedup](https://github.com/SuperInstance/plato-tile-dedup).
- Need timed/fair scheduling? Use a scheduler; deadband order is
  deliberately unfair.

## Goes with

Recipe: tile arrives → plato-tile-core `priority()` assigns P0/P1/P2 →
enqueue here → workers `dequeue_urgent` → results cached in
[plato-tile-cache](https://github.com/SuperInstance/plato-tile-cache).
Handoff types: `Priority` level, `u32` urgency, `PrioritizedTile`
records out.

## Help improve / expand

- Back each level with a `VecDeque`; invariant: identical dequeue
  order on existing tests, O(1) `dequeue`.
- Count `drain_level` removals in statistics behind a new field;
  done when stats reconcile: enqueued = dequeued + drained + len.
- A sequence where P2 is dequeued while P0 is non-empty, or stranded
  after P0 empties, falsifies the theory — submit it.

## References

- Kleinrock, L. (1975). *Queueing Systems, Vol. 1: Theory*. Wiley.
  (Strict priority queueing and starvation.)

MIT. Zero dependencies.
