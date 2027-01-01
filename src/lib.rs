//! # recognition-cert
//!
//! A certificate for one recognition event.
//!
//! A developing mind is planted in a setting, lives through some episodes,
//! and is then asked a question it has to answer in its own words. The
//! certificate records what that event actually was, and **re-derives** it
//! every time someone checks: the verdict stored in the document is compared
//! with the one computed from the measurements, never believed.
//!
//! Three things are checked, in this order:
//!
//! - the **integrity digest** first, so an edited document is refused before
//!   any of its contents are read;
//! - the **scope**, which is one architecture. A document that claims N6
//!   cross-model voice is refused outright, because N6 is unverified;
//! - the **event**, re-run from scratch, with the class re-derived from the
//!   raw measurements and compared with the stored one.
//!
//! ## The closed vocabulary
//!
//! A recognition event is one of three things, and no others:
//!
//! - **VoiceRecognized** — the setting reproduces the understanding, and the
//!   mind's way of choosing names what it learned;
//! - **GenericPreference** — the mind chose, but not in a way that names
//!   what it learned;
//! - **InsufficientEvidence** — too little was observed to say.
//!
//! ## The frozen control
//!
//! The control is the point. A blank mind that is never allowed to learn
//! holds nothing: zero concepts, against the developing mind's nineteen.
//! A certificate that only said "the mind learned" would be worth little. The
//! certificate that also carries a control which **stays empty** is what
//! makes the claim specific to the developing mind. A certificate whose
//! control also developed is refused, because then nothing distinguishes the
//! two.
//!
//! ## What this does not do
//!
//! - It does not claim anything about a second architecture. N6 cross-model
//!   voice is out of scope here and unverified; a document that claims it is
//!   refused.
//! - It does not authenticate the issuer. The certificate carries a SHA-256
//!   integrity digest, not a signature: the digest catches corruption and
//!   catches edits that were not re-sealed, but a determined forger who
//!   re-seals can defeat it. The defence against a re-sealed forgery is the
//!   re-run of the event and the re-derivation of the class.
//! - It makes no consciousness claim. It says what was measured.
//!
//! ```rust
//! use recognition_cert::{issue, verify};
//!
//! let certificate = issue().expect("the pinned event issues");
//! let report = verify(&certificate);
//! assert!(report.accepted());
//! assert_eq!(report.claim_class().map(|c| c.as_str()), Some("VoiceRecognized"));
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod battery;
pub mod certificate;
pub mod golden;
pub mod verdict;

pub use battery::{fixture_for, BatteryFixture, BATTERY};
pub use certificate::{issue, issue_for, parse, seal, verify, verify_for, Report};
pub use golden::{
    CLAIM_CLASS, CONCEPT_REFERENTIAL_STEPS, FROZEN_CONCEPTS, LIFE_ROOT, TOTAL_STEPS,
    TRAINED_CONCEPTS,
};
pub use verdict::{ArmDerivation, ClaimClass, Derivation, Rate};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
