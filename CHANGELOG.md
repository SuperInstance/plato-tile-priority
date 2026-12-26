# Changelog

## 0.2.0

- Fixed: after `reprioritize` or `drain_level` removed the last P0 tile, P2 tiles were never served again.
- Changed: a reprioritized tile keeps its place in insertion order, so `dequeue` and `dequeue_urgent` agree.
- Changed: `skipped_p2` now counts tiles served from P0/P1 while a P2 tile was waiting.
