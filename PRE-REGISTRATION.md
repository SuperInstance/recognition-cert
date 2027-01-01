# PRE-REGISTRATION — recognition-cert 0.1.2 multi-seed battery follow-on

Frozen before the first test run of this patch.
Worktree: `/home/proart/tmp/wt-grok7-recog`
Branch: `grok/grok7-recog-refine-20270101`
Source of truth: published crates.io tarball `recognition-cert` 0.1.1, checksum `ffd5ff659b7f2daa6611f897fce58e9285bf7056f76828ece88c6ac3243bc5ae`. Reserved files `Cargo.toml.orig` and `.cargo_vcs_info.json` were excluded from the worktree copy.
Composed organ: published `first-life` 0.1.2, checksum `16a44972a2c9bf9d0c3c83b42e5f0ea7754cb7dd542494814d487381b3b78b5e`. Its `data/battery.tsv` pins the six roots below.
This file is not edited after the sha256 below is recorded. Kill text is never retuned.

Evidence labels: `[measured]` observed on this machine; `[design]` a choice, not an observation; `[inferred]` a reading of sources, not a run.

## Scope frozen here

Additive within-architecture recognition fixtures over the six first-life 0.1.2 battery lives.

- niches: `bandit`, `grid`
- seeds: `1`, `2`, `3`
- sessions: `20`
- evals: `8`
- denominator: 6 lives = 3 seeds × 2 niches

`bandit` seed `1` remains the pinned certificate event. `issue()` and `verify()` stay that path, so the 0.1.1 suite can re-fire.

Published roots, copied from first-life 0.1.2 `data/battery.tsv` before any recognition-cert test of this patch:

| world | seed | root |
|---|---|---|
| bandit | 1 | `a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e` |
| bandit | 2 | `7ee7c24a0725495154339d8a1c200cd9fb02aea00b2ae15368aa79a91641e515` |
| bandit | 3 | `7d4c792c226c88a7635c47d7b7269b3b3068ace5900c502806a8143a7c37bc05` |
| grid | 1 | `e6eb34103b89dc9f4fb7b5360f33462fcc8a4eb58a385c24a76d6bdbff321e9b` |
| grid | 2 | `a80c7f57c2ad9c6a0b1b99913f9530ab5b61e1d31b978319a8f5ef838dafc6df` |
| grid | 3 | `3e9b8149c029c433ceb379c461dd1bcb0e88fa9832fd41994fb84ecf6e9060e2` |

A battery life counts as recognized only when both hold:

- `first_life::recognize` returns `VoiceRecognized`, reconstituted, and frozen concepts 0
- the re-run chain root equals the pinned root for that world and seed

Root match alone is not recognition. `VoiceRecognized` with a different root is not recognition.

Out of scope:

- N6 cross-model recognition. Stays research. A document that claims it stays refused.
- Recognition instrument battery v2. It remains NOT-ACCEPTED. This patch does not re-score it and does not relabel it.
- Persistence / receipt-ledger wire export. Optional in the task. Not in this patch. `[design]`
- crates.io publish. Root publishes.

## Published baseline facts recorded before the first test

- recognition-cert 0.1.1 depends on first-life 0.1.1, honest-core 0.1.2, determinism-cert 0.1.3, receipt-ledger 0.1.0. rust-version 1.77.
- Published lockfile version is 3.
- Published RESULTS report 24 tests: 3 unit, 19 integration, 2 doctests.
- Pinned bandit seed-1 root `a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e`; concepts 19; frozen 0; concept-referential 1240/1280; class VoiceRecognized.
- `issue()` writes event fields `world`, `seed`, `sessions`, `evals`, `plantings`. The 0.1.1 `verify()` does not compare those stored fields with the re-run life.
- Source hashes:
  - src/certificate.rs `cd73f51fd640768a2349ad18da92f31b55f74f27c33c0498d90661db6d6cdc51`
  - src/golden.rs `52e10f55eba18b9ce785f55244ee3a61f72992b656958d5e258420ca23b37174`
  - src/lib.rs `2d80f9f57cd7832aabf371d94fc62a4bcf793972c43531576734e5a5dfae4f7b`
  - src/verdict.rs `89c439f5c012a8f918acc8b79dea275f6807b2132523aaaa6cc1e1a5ed4bf1de`
  - tests/certificate.rs `98e21fcb1604b6e0ff5022f361cd8a99eed74ea2228545d839e4d65dd6051441`

## Pre-registered kills

A miss is disclosed with both numbers. Thresholds, seeds, niches, and pinned roots are not retuned after measurement.

### K1. Existing 0.1.1 suite and goldens re-fire identically

- `cargo test --locked` on stable
- `cargo +1.77.0 test --locked`

Pass token: the original named tests pass, including `the_pinned_event_verifies_as_a_recognized_voice` and `the_pinned_measurement_is_the_measured_one`. Golden pins stay the values listed above. `tests/certificate.rs` and `src/golden.rs` stay byte-identical to the published 0.1.1 files. A moved golden is a finding.

Also required:

- `cargo +1.101.0 clippy --all-targets -- -D warnings`
- `cargo fmt --check`

If 0.1.1 has fmt or clippy drift, repair behavior-preservingly and disclose.

Lock procedure: published lock is v3. If a later cargo writes v4, move the lock aside, resolve fresh with MSRV cargo, keep v3 for publish. Committed lock stays v3 because MSRV 1.77 is below 1.78.

### K2. Each battery life recognized with its pinned root

For each of the 6 frozen fixtures, run recognition and a life. Pass token: `VoiceRecognized`, reconstituted, frozen concepts 0, and chain root equal to the pinned root. Print `battery_recognized n/6`. A life that misses either half is a finding. The fixture list is not changed to drop a failing life.

### K3. Wrong-seed life refused

Three refusals, frozen here:

1. The pinned bandit seed-1 certificate, resealed with `event.seed` changed to 2, is refused by `verify()`. It is not accepted as the seed-1 life.
2. `verify_for` of the genuine seed-1 certificate against bandit seed 2 is refused.
3. Bandit seed 2 is recognized as its own pinned root, and that root is not the seed-1 root. The seed-2 life is not accepted as the seed-1 life.

Pass token: `wrong_seed_refused 3/3`. A silent accept is a finding.

Also required, printed separately: niche mismatch. The genuine bandit seed-1 certificate verified against grid seed 1 is refused. Pass token: `wrong_niche_refused 1/1`.

## Blast radius frozen here

Named consumer: `life-replay-cert` 0.1.1, tarball checksum `7c516165bcd669c7dac6c0296e64ffc2357d4a5637b67b142ff4fc26b9d5d36c`.

`life-replay-cert` does not depend on `recognition-cert`. It depends on `first-life` `0.1.1`. This patch composes `first-life` 0.1.2. Re-gate a scratch copy under `/home/proart/tmp/grok7-recog-blast/` with:

```toml
[patch.crates-io]
first-life = { path = "published first-life 0.1.2 extract or registry 0.1.2" }
```

Print the consumer `cargo test` count with its denominator. Resolved `first-life` must be 0.1.2.

crates.io reverse dependencies of `recognition-cert` 0.1.1: none recorded at freeze time. That limit is disclosed.

## What this freeze does not authorize

- Changing the bandit seed-1 golden pins.
- Dropping a battery fixture after seeing its recognition result.
- Relabelling instrument battery v2 as accepted.
- N6 cross-model recognition.
- Publishing to crates.io.
- Pushing `main`, force-pushing, or deleting.
