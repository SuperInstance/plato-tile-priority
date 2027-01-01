//! Random operations checked against a plain list model (fixed seed).
use plato_tile_priority::{Priority, TilePriorityQueue};

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

const LEVELS: [Priority; 3] = [Priority::P0, Priority::P1, Priority::P2];

#[test]
fn moving_the_last_p0_down_does_not_block_p2() {
    let mut q = TilePriorityQueue::new();
    q.enqueue("a", "q", "a", Priority::P0, 0, "d");
    q.enqueue("b", "q", "a", Priority::P2, 0, "d");
    assert!(q.reprioritize("a", Priority::P2));
    assert_eq!(q.dequeue().map(|t| t.id), Some("a".to_string()));
    assert_eq!(q.dequeue().map(|t| t.id), Some("b".to_string()));
}

#[test]
fn draining_p0_does_not_block_p2() {
    let mut q = TilePriorityQueue::new();
    q.enqueue("a", "q", "a", Priority::P0, 0, "d");
    q.enqueue("b", "q", "a", Priority::P2, 0, "d");
    assert_eq!(q.drain_level(Priority::P0).len(), 1);
    assert_eq!(q.peek().map(|t| t.id.clone()), Some("b".to_string()));
    assert_eq!(q.dequeue().map(|t| t.id), Some("b".to_string()));
}

#[test]
fn random_operations_match_model() {
    let mut rng = Rng(0x5eed);
    for _ in 0..3000 {
        let mut q = TilePriorityQueue::new();
        // (sequence, level, urgency)
        let mut model: Vec<(u64, usize, u32)> = Vec::new();
        let mut seq = 0u64;
        let mut skipped = 0u64;
        for _ in 0..40 {
            match rng.next(6) {
                0 | 1 => {
                    let (level, urgency) = (rng.next(3) as usize, rng.next(3) as u32);
                    q.enqueue(&seq.to_string(), "q", "a", LEVELS[level], urgency, "d");
                    model.push((seq, level, urgency));
                    seq += 1;
                }
                op @ (2 | 3) => {
                    let urgent = op == 3;
                    let want = model
                        .iter()
                        .copied()
                        .min_by_key(|&(s, l, u)| (l, if urgent { u32::MAX - u } else { 0 }, s));
                    let got = if urgent {
                        q.dequeue_urgent()
                    } else {
                        q.dequeue()
                    };
                    assert_eq!(got.map(|t| t.sequence), want.map(|w| w.0));
                    if let Some(w) = want {
                        model.retain(|m| m.0 != w.0);
                        if w.1 < 2 && model.iter().any(|m| m.1 == 2) {
                            skipped += 1;
                        }
                    }
                }
                4 => {
                    let id = rng.next(seq.max(1));
                    let level = rng.next(3) as usize;
                    let found = model.iter_mut().find(|m| m.0 == id);
                    assert_eq!(
                        q.reprioritize(&id.to_string(), LEVELS[level]),
                        found.is_some()
                    );
                    if let Some(m) = found {
                        m.1 = level;
                    }
                }
                _ => {
                    let level = rng.next(3) as usize;
                    let mut want: Vec<u64> =
                        model.iter().filter(|m| m.1 == level).map(|m| m.0).collect();
                    want.sort_unstable();
                    let got: Vec<u64> = q
                        .drain_level(LEVELS[level])
                        .iter()
                        .map(|t| t.sequence)
                        .collect();
                    assert_eq!(got, want);
                    model.retain(|m| m.1 != level);
                }
            }
            assert_eq!(q.len(), model.len());
            assert_eq!(q.stats().skipped_p2, skipped);
        }
    }
}
