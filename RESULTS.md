# recognition-cert 0.1.0 — RESULTS

## 0. The pre-registered kills (FROZEN, never re-tuned)

These kills were written in the task brief, before this crate existed, before
the event was run, and before a line of the implementation was written. The
test suite implements them verbatim. None of them was adjusted after any
result below was seen.

1. **A forged claim class MUST be refused.** The certificate may not name a
   class its own evidence does not support.
2. **A frozen control that also developed MUST be refused.** If the control
   holds concepts, nothing distinguishes the developing mind from the blank
   one, and the recognition is not justified.
3. **An N6 cross-model over-claim MUST be refused.** N6 is unverified; this
   certificate is a within-architecture certificate.
4. **A missing or tampered integrity digest MUST be refused**, before any
   content is believed.
5. **The genuine pinned event MUST verify as `VoiceRecognized`**, with the
   frozen control firing.

**Kill status: NOT TRIGGERED.** All five clauses hold, and each is enforced by
a named test (§5).

## 1. What this crate is

A recognition certificate for one recognition event, packaged so that anyone
can check it without the machine that produced it.

The certificate names the event (the niche, the seed, the lengths), states the
**claim class** the event earned, and carries the measurements the class was
derived from. The verifier re-derives the class from the measurements; the
verdict stored in the certificate is checked against the re-derived one,
never believed.

The vocabulary is closed and has three members:

| class | what it means |
|---|---|
| `VoiceRecognized` | the niche reproduces the understanding, and the mind's way of choosing names what it learned |
| `GenericPreference` | the mind chose, but not in a way that names what it learned |
| `InsufficientEvidence` | too little was observed to say |

The frozen control is the point of the certificate. A blank mind that is never
allowed to learn holds nothing; a certificate that only said "the mind
learned" would be worth little. The certificate that also carries a control
which **stays empty** is what makes the claim specific to the developing
mind.

## 2. Composition, not duplication

No third-party dependencies. `Cargo.lock` holds exactly **twelve** packages,
all ours:

| package | version | what it contributes here |
|---|---|---|
| first-life | 0.1.1 | the recognition event: plant twice in the niche, compare against the frozen blank control |
| honest-core | 0.1.2 | the SHA-256 record digest and the closed refusal vocabulary (accept / refuse-with-a-named-reason / inconclusive / could-not-look) |
| determinism-cert | 0.1.3 | the JSON model and canonical emitter, the claim classes, the per-device verdict re-derivation, the certificate envelope, base64, SHA-256 |
| receipt-ledger | 0.1.0 | the chain of session records whose root the reconstitution arm measures |
| dianoia | 0.2.0 | (via first-life) the mind and the worlds it lives in |
| dianoia-core / dianoia-host / dianoia-worlds | 0.2.0 | (via dianoia) sessions, worlds, and the integer mind |
| weight-journal | 0.1.2 | (via receipt-ledger) the hybrid logical clock on each receipt |
| plato-room-core / chess-core | 0.1.0 | (via dianoia-worlds) the world definitions |
| recognition-cert | 0.1.0 | this crate |

Nothing that first-life, determinism-cert or honest-core already does is
re-implemented here. This crate adds: the closed recognition vocabulary and
the rule that derives it, the frozen control's discriminating rule, the
integrity digest over the whole document, the two-number rate, and the pinned
measurement.

## 3. The certificate document

Schema `recognition-cert/1`, canonical JSON, 6,593 bytes for the pinned
event, with:

- `schema`, `scope` (`within-architecture`) and `n6_cross_model` (`false`);
- `event`: the world, the seed, the sessions, the evals, the plantings;
- `claim`: the class, the scope, the fixture kind;
- `rates`: `trained_concepts`, `frozen_concepts`, and
  `concept_referential_steps` as a numerator/denominator pair;
- `arms`: the `reconstitution` arm (a `determinism-cert/2` envelope over
  two plantings, one chain root) and the `frozen_control` arm (an envelope
  over the frozen mind measured twice, plus the control envelope that
  measures the frozen mind against the developing mind);
- `verdict`: the class, the reconstitution flag, the voice flag, the control
  flag;
- `provenance`: the crate, the world, the seed and the notes;
- `integrity`: a domain-separated SHA-256 over the canonical bytes of
  everything else.

## 4. The measured event

[measured] In the `bandit` niche, seed 1, 20 training sessions, 8 frozen
episodes, mind planted twice:

| what | measured |
|---|---|
| the chain root, both plantings | `a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e` (identical) |
| the identity digest, before training | `a0d182b15229e52934631bf518c34d13fb8047340354008e42f6c9c8d505d7d7` |
| the identity digest, after training | `41a07f868a12a227b3fe406c14b794a51c6c0bebdf20e559593e1f097cc64431` (identical) |
| concepts, developing mind | 19 |
| concepts, frozen blank control | 0 |
| concept-referential steps | 1240 of 1280 decision steps |
| reward, blank mind on the frozen episodes | -142 |
| reward, developing mind on the same episodes | 230 |
| receipts on one life's chain | 20 |
| the class earned | `VoiceRecognized` |

The reconstitution arm re-derives `PASS` (one distinct result of two
records). The frozen control's own envelope re-derives `PASS` (the frozen
mind reads zero twice). The control envelope re-derives `FAIL` (the frozen
mind and the developing mind do not agree), which is what makes the claim
specific: **the frozen control fires**.

[measured] Every one of those numbers is re-derived here by running the event
again. A certificate that disagrees with the re-derived numbers is refused,
and so is one that disagrees with the pinned measurement.

## 5. The kills, and where each one fires

| # | kill | refusal | test |
|---|---|---|---|
| 1 | forged claim class | `REFUSE-UNCERTIFIED-CLAIM` | `a_forged_claim_class_is_refused` |
| 1b | doctored stored verdict | `REFUSE-INCONSISTENT` | `a_doctored_verdict_is_refused` |
| 2 | frozen control also developed (the stored count) | `REFUSE-UNCERTIFIED-CLAIM` | `a_frozen_control_that_also_developed_is_refused` |
| 2b | forged control that stops discriminating (the re-issued envelope) | `REFUSE-UNCERTIFIED-CLAIM` | `a_forged_control_that_stops_discriminating_is_refused` |
| 3 | N6 cross-model over-claim | `REFUSE-UNCERTIFIED-CLAIM` | `an_n6_cross_model_claim_is_refused` |
| 4 | missing integrity digest | `REFUSE-MALFORMED` | `a_certificate_without_an_integrity_digest_is_refused` |
| 4b | tampered integrity digest | `REFUSE-MALFORMED` | `a_tampered_integrity_digest_is_refused` |
| 4c | altered document, digest not re-sealed | `REFUSE-MALFORMED` | `an_altered_certificate_fails_its_integrity_digest` |
| 5 | the genuine pinned event | `ACCEPT` | `the_pinned_event_verifies_as_a_recognized_voice` |

Each kill is checked on the refusal **kind**, not only on "it was refused",
so a kill cannot pass by being caught by the wrong rule.

The verification order is fixed: the integrity digest is checked **first**, so
an altered document is refused before any of its contents are read; then the
scope (N6); then the event is re-run and the class re-derived from the raw
evidence; then the stored class, rates and verdict are compared with the
re-derived ones; then the two envelopes are re-derived by determinism-cert;
then the pinned measurement is checked.

## 6. The gates

All gates run in `.research-cache/rnd/recognition-cert` with
`TMPDIR=/home/proart/tmp`:

| gate | command | result |
|---|---|---|
| tests | `cargo test` | **24 passed, 0 failed** — 3 unit, 19 integration, 2 doctests (the README compiles and runs) |
| lints | `cargo clippy --all-targets -- -D warnings` | **clean** |
| format | `cargo fmt --check` | **clean** (after `cargo fmt`) |
| packaging | `Cargo.toml` | `publish = false`, `rust-version = "1.77"`, `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, standalone `[workspace]` |
| MSRV | `cargo +1.77.0 build --offline`, `cargo +1.77.0 test --offline` | **builds, and all 24 tests pass, under rustc 1.77.0** (the declared MSRV) |

MSRV 1.77 is inherited, not chosen: first-life 0.1.1 and dianoia 0.2.0 both
declare `rust-version = "1.77"`, and no published dependency of this crate
declares more (honest-core 0.1.2 and receipt-ledger 0.1.0 declare 1.70,
determinism-cert 0.1.3 declares 1.75).

## 7. What is not claimed

[unverified] Nothing about a second architecture. N6 cross-model voice is out
of scope here and unverified; a document that claims it is refused rather
than quietly accepted.

[unverified] The certificate is not signed. It carries a SHA-256 integrity
digest, not a signature: that catches corruption and catches edits that were
not re-sealed, but a determined forger who re-seals can defeat it. The
defence against a re-sealed forgery is the re-run of the event and the
re-derivation of the class, which a forger cannot change without changing
the code that checks them.

[unverified] One niche, one seed, one life length. The certificate describes
this event on this data. It does not claim anything about other niches, other
seeds, or other lengths.

[unverified] Nothing here is a claim about consciousness. The certificate
says what was measured: which concepts a mind admitted, whether its reasons
named them, and whether the understanding came back when the mind was planted
again.

---

# recognition-cert 0.1.2 — RESULTS

PRE-REGISTRATION sha256, frozen before the first test of this patch and still
matching: `4c8118dadc8f46ddc7c0023ee496e8ebd6e6d646efca86484b6364cfdbf5755e`.

## 8. What 0.1.2 adds

Additive within-architecture recognition fixtures over the six published
first-life 0.1.2 battery lives. `issue()` and `verify()` stay the pinned
bandit seed-1 path. `issue_for` and `verify_for` issue and check one of the
six lives. A life is recognized only when the class is `VoiceRecognized` and
the re-run chain root equals the pin for that world and seed.

N6 cross-model recognition stays research. A document that claims it stays
refused. Recognition instrument battery v2 remains NOT-ACCEPTED. Persistence
through receipt-ledger is not in this patch. `[design]`

Composition: first-life `=0.1.2`, honest-core `=0.1.2`, determinism-cert
`=0.1.3`, receipt-ledger `=0.1.0`. first-life 0.1.2 itself pulls
receipt-ledger 0.2.0, so the lock holds both ledger versions. The committed
lockfile is version 3.

## 9. The battery, measured

[measured] Each of the six lives issued, verified as `VoiceRecognized`,
reconstituted, frozen control 0, and matched its published root:

| world | seed | root | concepts | concept-referential |
|---|---|---|---|---|
| bandit | 1 | `a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e` | 19 | 1240/1280 |
| bandit | 2 | `7ee7c24a0725495154339d8a1c200cd9fb02aea00b2ae15368aa79a91641e515` | 19 | 1238/1280 |
| bandit | 3 | `7d4c792c226c88a7635c47d7b7269b3b3068ace5900c502806a8143a7c37bc05` | 19 | 1239/1280 |
| grid | 1 | `e6eb34103b89dc9f4fb7b5360f33462fcc8a4eb58a385c24a76d6bdbff321e9b` | 21 | 74/153 |
| grid | 2 | `a80c7f57c2ad9c6a0b1b99913f9530ab5b61e1d31b978319a8f5ef838dafc6df` | 16 | 69/122 |
| grid | 3 | `3e9b8149c029c433ceb379c461dd1bcb0e88fa9832fd41994fb84ecf6e9060e2` | 18 | 75/121 |

Printed `battery_recognized 6/6` on stable and on 1.77.0.

## 10. The 0.1.2 kills

Kill text was frozen and not retuned.

- **K1 original suite and goldens: HOLD.** The original named tests re-fired:
  3 unit, 19 integration, and the original doctests. `src/golden.rs` sha256
  stayed `52e10f55eba18b9ce785f55244ee3a61f72992b656958d5e258420ca23b37174`.
  `tests/certificate.rs` sha256 stayed
  `98e21fcb1604b6e0ff5022f361cd8a99eed74ea2228545d839e4d65dd6051441`.
  Bandit seed-1 pins stayed 19 concepts, frozen 0, 1240/1280, root
  `a07e1d71…`.
- **K2 battery recognized: HOLD.** `battery_recognized 6/6`.
- **K3 wrong-seed refused: HOLD.** `wrong_seed_refused 3/3`. The resealed
  seed-2 document was refused by `verify()`. `verify_for` of the seed-1
  certificate against bandit seed 2 was refused. Bandit seed 2 was recognized
  as its own root, and that root is not the seed-1 root. Niche mismatch:
  `wrong_niche_refused 1/1`.

## 11. The 0.1.2 gates

| gate | result |
|---|---|
| `cargo test --locked` stable | **29/29** — 3 unit, 4 battery, 19 certificate, 3 doctests |
| `cargo +1.77.0 test --locked` | **29/29** |
| `cargo +1.101.0 clippy --all-targets --locked -- -D warnings` | clean |
| `cargo fmt --check` | clean |

The original 0.1.1 suite was 24/24. The five added tests are the four battery
tests and the second README doctest.

## 12. What 0.1.2 does not claim

[unverified] N6 cross-model voice. Out of scope and unverified.

[unverified] Recognition instrument battery v2. It remains NOT-ACCEPTED.

[design] Persistence of a life image. Not in this patch.

[unverified] Nothing here is a claim about consciousness.
