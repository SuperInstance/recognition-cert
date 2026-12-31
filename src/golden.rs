//! The measured record, pinned.
//!
//! Every constant here was measured by running the recognition event on the
//! bandit niche: two plantings of the same niche, and one frozen control. The
//! numbers are what the event did. Nothing here is a target, a threshold, or
//! a wish.

/// The niche the recognition event happened in.
pub const WORLD: &str = "bandit";

/// The mind seed and the training world seed.
pub const SEED: u64 = 1;

/// Training sessions in one life.
pub const SESSIONS: u32 = 20;

/// Frozen episodes scored before and after training.
pub const EVALS: u32 = 8;

/// The plantings compared for reconstitution.
pub const PLANTINGS: usize = 2;

/// The claim class the measured event earned.
pub const CLAIM_CLASS: &str = "VoiceRecognized";

/// Concepts the developing mind admitted.
pub const TRAINED_CONCEPTS: usize = 19;

/// Concepts the frozen blank control admitted: none.
pub const FROZEN_CONCEPTS: usize = 0;

/// Steps whose reason named a discovered concept.
pub const CONCEPT_REFERENTIAL_STEPS: usize = 1240;

/// Decision steps observed across the training sessions.
pub const TOTAL_STEPS: usize = 1280;

/// The chain root both plantings produced.
pub const LIFE_ROOT: &str = "a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e";

/// The identity digest of the blank mind before training.
pub const IDENTITY_BEFORE: &str =
    "a0d182b15229e52934631bf518c34d13fb8047340354008e42f6c9c8d505d7d7";

/// The identity digest of the mind after training.
pub const IDENTITY_AFTER: &str = "41a07f868a12a227b3fe406c14b794a51c6c0bebdf20e559593e1f097cc64431";

/// The blank mind's reward sum over the frozen episodes.
pub const BASELINE_REWARD: i64 = -142;

/// The developing mind's reward sum over the same episodes.
pub const TRAINED_REWARD: i64 = 230;

/// The receipts on one life's chain.
pub const RECEIPTS: usize = 20;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pinned_rate_is_the_pinned_steps() {
        assert_eq!(CONCEPT_REFERENTIAL_STEPS, 1240);
        assert_eq!(TOTAL_STEPS, 1280);
        assert_eq!(TOTAL_STEPS - CONCEPT_REFERENTIAL_STEPS, 40);
    }

    #[test]
    fn the_frozen_control_holds_nothing() {
        assert_eq!(FROZEN_CONCEPTS, 0);
        assert_eq!(TRAINED_CONCEPTS, 19);
        assert_eq!(TRAINED_CONCEPTS - FROZEN_CONCEPTS, 19);
    }

    #[test]
    fn the_pinned_root_is_a_digest() {
        assert_eq!(LIFE_ROOT.len(), 64);
        assert!(LIFE_ROOT
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
        assert_eq!(IDENTITY_BEFORE.len(), 64);
        assert_eq!(IDENTITY_AFTER.len(), 64);
    }
}
