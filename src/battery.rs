//! The six pinned first-life 0.1.2 battery lives.
//!
//! Roots and rates are copied from the published first-life 0.1.2
//! `data/battery.tsv`. A life is recognized only when recognition returns
//! `VoiceRecognized` and the re-run root equals the pin for that world and
//! seed.

use first_life::LifeConfig;

/// One pinned battery life.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatteryFixture {
    /// Niche name.
    pub world: &'static str,
    /// Mind seed and training world seed.
    pub seed: u64,
    /// Training sessions.
    pub sessions: u32,
    /// Frozen eval episodes.
    pub evals: u32,
    /// Pinned chain root, lowercase hex.
    pub root: &'static str,
    /// Identity digest before training, from the published battery.
    pub identity_before: &'static str,
    /// Identity digest after training, from the published battery.
    pub identity_after: &'static str,
    /// Concepts the developing mind admitted, from the published battery.
    pub trained_concepts: usize,
    /// Concept-referential steps, from the published battery.
    pub concept_referential_steps: usize,
    /// Decision steps, from the published battery.
    pub total_steps: usize,
}

/// Bandit and grid, seeds 1, 2, and 3. Denominator 6.
pub const BATTERY: &[BatteryFixture] = &[
    BatteryFixture {
        world: "bandit",
        seed: 1,
        sessions: 20,
        evals: 8,
        root: "a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e",
        identity_before: "a0d182b15229e52934631bf518c34d13fb8047340354008e42f6c9c8d505d7d7",
        identity_after: "41a07f868a12a227b3fe406c14b794a51c6c0bebdf20e559593e1f097cc64431",
        trained_concepts: 19,
        concept_referential_steps: 1240,
        total_steps: 1280,
    },
    BatteryFixture {
        world: "bandit",
        seed: 2,
        sessions: 20,
        evals: 8,
        root: "7ee7c24a0725495154339d8a1c200cd9fb02aea00b2ae15368aa79a91641e515",
        identity_before: "060ea60e715b518a1c41650b6b0b3a0c0d780066a9761ad4bbaccdaac9da7c4b",
        identity_after: "43ca5b9de4055b14b8bc0c95530dd54a5891d219edc33a45d9ff36e7f500816d",
        trained_concepts: 19,
        concept_referential_steps: 1238,
        total_steps: 1280,
    },
    BatteryFixture {
        world: "bandit",
        seed: 3,
        sessions: 20,
        evals: 8,
        root: "7d4c792c226c88a7635c47d7b7269b3b3068ace5900c502806a8143a7c37bc05",
        identity_before: "37f9f60e6d3a636fc6725b7f1f7fd212cdebbc3f72346fee326b28e53b61a7ed",
        identity_after: "6c91c13035c697c0a87e2f1e2fcf08b9df3a67b5be80162455f1e8bfb26fc8f2",
        trained_concepts: 19,
        concept_referential_steps: 1239,
        total_steps: 1280,
    },
    BatteryFixture {
        world: "grid",
        seed: 1,
        sessions: 20,
        evals: 8,
        root: "e6eb34103b89dc9f4fb7b5360f33462fcc8a4eb58a385c24a76d6bdbff321e9b",
        identity_before: "a0d182b15229e52934631bf518c34d13fb8047340354008e42f6c9c8d505d7d7",
        identity_after: "06ffcf754a6154fa28fb81ed3be0beedd260669bccf9e16ea8c02708cbb46c1e",
        trained_concepts: 21,
        concept_referential_steps: 74,
        total_steps: 153,
    },
    BatteryFixture {
        world: "grid",
        seed: 2,
        sessions: 20,
        evals: 8,
        root: "a80c7f57c2ad9c6a0b1b99913f9530ab5b61e1d31b978319a8f5ef838dafc6df",
        identity_before: "060ea60e715b518a1c41650b6b0b3a0c0d780066a9761ad4bbaccdaac9da7c4b",
        identity_after: "c088f5980fded3bb713d0c5929e8dcd1ef94c19bb3cb471d0859796992571e31",
        trained_concepts: 16,
        concept_referential_steps: 69,
        total_steps: 122,
    },
    BatteryFixture {
        world: "grid",
        seed: 3,
        sessions: 20,
        evals: 8,
        root: "3e9b8149c029c433ceb379c461dd1bcb0e88fa9832fd41994fb84ecf6e9060e2",
        identity_before: "37f9f60e6d3a636fc6725b7f1f7fd212cdebbc3f72346fee326b28e53b61a7ed",
        identity_after: "55a2d8d1ee8e144eccd4c284a76b35a63dcbd3c13270d078391719a690689faf",
        trained_concepts: 18,
        concept_referential_steps: 75,
        total_steps: 121,
    },
];

/// The life config named by a fixture.
pub fn config_of(fixture: &BatteryFixture) -> LifeConfig {
    LifeConfig {
        world: fixture.world.to_string(),
        seed: fixture.seed,
        sessions: fixture.sessions,
        evals: fixture.evals,
    }
}

/// The pinned fixture for `cfg`, when `cfg` is one of the six battery lives.
pub fn fixture_for(cfg: &LifeConfig) -> Option<&'static BatteryFixture> {
    BATTERY.iter().find(|fixture| {
        fixture.world == cfg.world
            && fixture.seed == cfg.seed
            && fixture.sessions == cfg.sessions
            && fixture.evals == cfg.evals
    })
}

/// True when `cfg` is the original pinned bandit seed-1 event.
pub fn is_pinned_event(cfg: &LifeConfig) -> bool {
    cfg.world == "bandit" && cfg.seed == 1 && cfg.sessions == 20 && cfg.evals == 8
}
