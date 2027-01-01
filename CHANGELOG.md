# Changelog

## 0.1.2

- Compose first-life 0.1.2 and add within-architecture recognition fixtures
  for the six pinned battery lives (bandit and grid, seeds 1, 2 and 3).
- `issue()` and `verify()` stay the pinned bandit seed-1 path, so the 0.1.1
  suite re-fires.
- `issue_for` and `verify_for` issue and check one battery life. A wrong-seed
  or wrong-niche life is refused, never recognized as another life.
- `verify()` now refuses a resealed document whose stored event is not the
  pinned bandit seed-1 life.
- N6 cross-model recognition stays research. Instrument battery v2 remains
  NOT-ACCEPTED.
- Persistence through receipt-ledger is not in this patch.

## 0.1.1

- Published within-architecture recognition certificate for the pinned
  bandit seed-1 event.
