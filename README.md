# recognition-cert

A certificate that says what one recognition event really was, and refuses to
say it unless the measurements back it up.

A developing mind is planted in a setting, lives through some episodes, and
then has to answer a question in its own words. Whether that counts as a
recognized voice, or as a preference that happens to look like one, or as
nothing much at all, is a question about the measurements - not about the
story. This crate takes those measurements, states a **claim class** for the
event, and then **re-derives** that class every time someone checks the
certificate. The verdict stored in the document is never the thing being
believed.

## What is in a certificate

- **the event**: the setting, the seed and the lengths of the life measured;
- **the rates**: the concepts the developing mind admitted, the concepts the
  frozen control admitted (none), and the concept-referential steps with the
  number of steps they were taken from;
- **the arms**: two certificates of the same shape as the determinism
  certificates, one for the reconstitution (two plantings, one chain root) and
  one for the frozen control, each re-derived from its own records;
- **a SHA-256 digest** of the whole document, so an edited certificate is
  noticed rather than quietly believed.

## The three claim classes

**VoiceRecognized.** The setting reproduces the understanding - plant the mind
twice and the same chain of records comes out - and the mind's way of choosing
names what it learned: the reasons it gives refer to concepts it discovered.
This is the strongest class here.

**GenericPreference.** The mind chose, but not in a way that names what it
learned. The preference is real; the understanding behind it is not shown.

**InsufficientEvidence.** Too little was observed to say anything. This class
exists so that "we do not know" has a name and does not get rounded up to
"probably fine".

## The frozen control

The control is the point. A blank mind that is never allowed to learn holds
nothing - zero concepts, against the developing mind's nineteen. A
certificate that only said "the mind learned" would be worth little; the
certificate that also carries a control which **stays empty** is what makes
the claim specific to the developing mind.

A certificate whose frozen control *also* developed is refused. If both minds
learn the same thing, nothing distinguishes them, and the recognition is not
justified.

## Using it

```rust
use recognition_cert::{issue, verify};

let certificate = issue().expect("the pinned event issues");
let report = verify(&certificate);

assert!(report.accepted());
println!("{}", report.summary());
```

The same check, for any of the six pinned first-life battery lives:

```rust
use recognition_cert::battery::{config_of, BATTERY};
use recognition_cert::{issue_for, verify_for};

let life = config_of(&BATTERY[1]); // bandit, seed 2
let certificate = issue_for(&life).expect("bandit seed 2 issues");
let report = verify_for(&certificate, &life);
assert!(report.accepted());
```

A certificate issued for one life is refused when it is checked against
another seed or another niche. The seed-2 life is recognized as its own
pinned root, never as the seed-1 life.

The summary always prints a rate beside the population it was taken from:

```text
claim class: VoiceRecognized
reconstituted: true; voice concept-referential: true
trained concepts: 19; frozen control concepts: 0
concept-referential steps: 1240 of 1280
the frozen control fires: true
reconstitution: PASS - 1 distinct result(s) of 2 records
frozen_control: FAIL - 2 distinct result(s) of 2 records
note: two plantings of the bandit niche produced the same chain root: a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e
note: the developing mind admitted 19 concepts; the frozen blank control admitted 0
note: the voice was concept-referential on 1240 of 1280 decision steps
note: N6 cross-model voice is out of scope for this certificate and unverified
```

## What was measured

[measured] In the bandit setting, seed 1, with the lengths fixed in advance,
and the mind planted twice:

- **the chain root is the same both times.** Two plantings of the same niche
  produced the same chain root and the same identity digest: the
  understanding reconstitutes.
- **the developing mind admitted 19 concepts**; the frozen blank control
  admitted none.
- **the voice was concept-referential on 1240 of 1280 decision steps.**
- **the class earned is VoiceRecognized**, and the frozen control fires: it
  does not agree with the developing mind, which is what makes the claim
  specific.

[measured] The same within-architecture check covers the six first-life 0.1.2
battery lives: bandit and grid, seeds 1, 2 and 3, 20 sessions, 8 evals. A life
is recognized only when the class is VoiceRecognized **and** the re-run chain
root equals the pin for that world and seed. The pinned bandit seed-1
certificate is unchanged: `issue()` and `verify()` still describe that one
event.

Every one of those numbers is re-derived here by running the event again, and
a certificate that disagrees with the re-derived numbers is refused.

## What is not claimed

[unverified] The certificate says nothing about a second architecture. N6
cross-model voice is out of scope here and unverified; a document that claims
it is refused rather than quietly accepted.

[unverified] The certificate is not signed. It carries a SHA-256 integrity
digest, not a signature: that digest catches corruption and catches edits
that were not re-computed, but a determined forger who re-seals the document
can defeat it. The defence against a re-sealed forgery is the re-run of the
event and the re-derivation of the class, which a forger cannot change
without changing the code that checks them.

[unverified] The pinned certificate still describes one setting, one seed, one
life length. The battery fixtures describe the other five pinned lives on
this data. They do not claim anything about other settings, other seeds, or
other lengths.

[unverified] Recognition instrument battery v2 remains NOT-ACCEPTED for N6.
This crate does not re-score that instrument and does not relabel it.

[design] Persistence of a life through receipt-ledger is not part of this
certificate.

[unverified] Nothing here is a claim about consciousness. The certificate says
what was measured: which concepts a mind admitted, whether its reasons named
them, and whether the understanding came back when the mind was planted
again.

## How it is put together

The certificate is built out of four published crates rather than by
re-implementing them:

- **first-life** 0.1.2 runs the recognition event and the two plantings, holds
  the frozen control, and pins the six battery lives;
- **determinism-cert** carries each arm as a claim-classed certificate whose
  verdict is re-derived from its device records, and whose stored verdict is
  checked against the re-derived one rather than believed;
- **receipt-ledger** holds the chain of records whose root the reconstitution
  arm measures;
- **honest-core** supplies the SHA-256 record digest and the closed refusal
  vocabulary the answers are given in: accept, refuse with a named reason,
  inconclusive, or could-not-look.

This crate adds the recognition vocabulary, the frozen control's rule, the
integrity digest over the whole document, and the pinned measurement. There
are no third-party dependencies.

## License

MIT or Apache-2.0, at your option.
