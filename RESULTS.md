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
