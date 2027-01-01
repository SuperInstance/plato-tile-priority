use plato_tile_priority::{Priority, TilePriorityQueue};
#[test]
fn drain_and_reprioritize_release_p2() {
    // Regressions: p0_active stuck after drain_level(P0) / reprioritize out of P0.
    let mut q = TilePriorityQueue::new();
    q.enqueue("opt", "q", "a", Priority::P2, 0, "d");
    q.enqueue("rock", "q", "a", Priority::P0, 0, "d");
    q.drain_level(Priority::P0);
    assert_eq!(q.dequeue().unwrap().id, "opt");
    let mut q = TilePriorityQueue::new();
    q.enqueue("opt", "q", "a", Priority::P2, 0, "d");
    q.enqueue("rock", "q", "a", Priority::P0, 0, "d");
    assert!(q.reprioritize("rock", Priority::P1));
    assert_eq!(q.dequeue().unwrap().id, "rock");
    assert_eq!(q.dequeue().unwrap().id, "opt");
}
#[test]
fn urgent_within_level_fifo_tiebreak() {
    let mut q = TilePriorityQueue::new();
    q.enqueue("a", "q", "x", Priority::P1, 5, "d");
    q.enqueue("b", "q", "x", Priority::P1, 9, "d");
    q.enqueue("c", "q", "x", Priority::P1, 9, "d");
    assert_eq!(q.peek().unwrap().id, "a"); // peek is FIFO, not urgent
    assert_eq!(q.dequeue_urgent().unwrap().id, "b");
    assert_eq!(q.dequeue_urgent().unwrap().id, "c");
}
