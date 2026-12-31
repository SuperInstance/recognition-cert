//! The closed recognition vocabulary, the two-number rate, and the
//! re-derived verdict.
//!
//! The vocabulary has three members and no others. A recognition event that
//! cannot be classified is `InsufficientEvidence`, not a new word.

use honest_core::{Cert, Value};

use first_life::ClaimClass as LifeClaimClass;

/// The claim class a recognition event earns from its evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClaimClass {
    /// The niche reproduces the understanding and the voice names discovered
    /// concepts.
    VoiceRecognized,
    /// The mind chose, but not with a concept-referential voice.
    GenericPreference,
    /// Too little evidence to classify.
    InsufficientEvidence,
}

impl ClaimClass {
    /// The wire name of the class.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::VoiceRecognized => "VoiceRecognized",
            Self::GenericPreference => "GenericPreference",
            Self::InsufficientEvidence => "InsufficientEvidence",
        }
    }

    /// Derive the class from the raw evidence of one event.
    ///
    /// This is the rule the certificate is judged by: an event is a
    /// recognized voice when the niche reproduces it, the voice names
    /// discovered concepts, and the frozen control stayed empty. It is
    /// computed here from the measurements, so the class stored in a
    /// certificate is never the thing being believed.
    pub fn derive(
        reconstituted: bool,
        voice_concept_referential: bool,
        frozen_concepts: usize,
        total_steps: usize,
    ) -> Self {
        if total_steps == 0 {
            Self::InsufficientEvidence
        } else if reconstituted && voice_concept_referential && frozen_concepts == 0 {
            Self::VoiceRecognized
        } else {
            Self::GenericPreference
        }
    }
}

impl From<LifeClaimClass> for ClaimClass {
    fn from(class: LifeClaimClass) -> Self {
        match class {
            LifeClaimClass::VoiceRecognized => Self::VoiceRecognized,
            LifeClaimClass::GenericPreference => Self::GenericPreference,
            LifeClaimClass::InsufficientEvidence => Self::InsufficientEvidence,
        }
    }
}

impl core::fmt::Display for ClaimClass {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A count paired with the count it is a count of.
///
/// A rate without its denominator is a claim, not a measurement: "1240
/// concept-referential steps" says nothing until the reader knows how many
/// steps there were. This type makes the denominator impossible to drop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rate {
    numerator: u64,
    denominator: u64,
}

impl Rate {
    /// A rate of {@code numerator} out of {@code denominator}.
    pub const fn new(numerator: u64, denominator: u64) -> Self {
        Self {
            numerator,
            denominator,
        }
    }

    /// The counted part.
    pub const fn numerator(self) -> u64 {
        self.numerator
    }

    /// The population the count was taken from.
    pub const fn denominator(self) -> u64 {
        self.denominator
    }

    /// The rate as {@code numerator/denominator}.
    pub fn as_ratio(self) -> String {
        format!("{}/{}", self.numerator, self.denominator)
    }

    /// The rate as a typed bound, for a refusal that names what decided it.
    pub fn as_value(self) -> Option<Value> {
        Value::ratio(self.numerator as i64, self.denominator)
    }
}

impl core::fmt::Display for Rate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} of {}", self.numerator, self.denominator)
    }
}

/// What the verifier re-derived about one arm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmDerivation {
    /// The arm's name.
    pub arm: String,
    /// The decision the arm's envelope re-derived: {@code PASS} or {@code FAIL}.
    pub decision: String,
    /// The claim class the arm's envelope carries.
    pub class: String,
    /// How many device records the arm's envelope carries.
    pub records: u64,
    /// How many distinct results those records hold.
    pub distinct: u64,
}

impl ArmDerivation {
    /// The bound that decided this arm, as a typed certificate.
    pub fn certificate(&self) -> Option<Cert> {
        Value::ratio(self.records as i64, self.distinct.max(1))
            .map(|value| Cert::new("recognition-cert/arm-records", "records", value))
    }
}

/// What the verifier re-derived about the certificate as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derivation {
    /// The class the evidence supports.
    pub claim_class: ClaimClass,
    /// Whether two plantings produced the same chain root.
    pub reconstituted: bool,
    /// Whether the voice named discovered concepts.
    pub voice_concept_referential: bool,
    /// Concepts in the developing mind.
    pub trained_concepts: usize,
    /// Concepts in the frozen control.
    pub frozen_concepts: usize,
    /// The concept-referential steps, with the steps they were taken from.
    pub concept_referential: Rate,
    /// Whether the frozen control discriminates: whether it failed to agree
    /// with the developing mind.
    pub control_fires: bool,
    /// The arms, re-derived.
    pub arms: Vec<ArmDerivation>,
    /// Notes, with every measured number beside its denominator.
    pub notes: Vec<String>,
}

impl Derivation {
    /// The re-derived arm, by name.
    pub fn arm(&self, name: &str) -> Option<&ArmDerivation> {
        self.arms.iter().find(|arm| arm.arm == name)
    }
}
