//! Urgent work that turns up later still goes first.
use plato_tile_priority::{Priority, TilePriorityQueue};

fn main() {
    let mut queue = TilePriorityQueue::new();
    for id in ["tidy logs", "faster chart"] {
        queue.enqueue(id, "", "", Priority::P2, 0, "upkeep");
    }
    queue.enqueue("find a way round", "", "", Priority::P1, 0, "route");

    let mut step = 0;
    while let Some(job) = queue.dequeue_urgent() {
        step += 1;
        println!("{step}. {} {}", job.priority, job.id);
        if step == 2 {
            println!("   (water in the bilge)");
            queue.enqueue("start the pump", "", "", Priority::P0, 5, "safety");
        }
    }
}
