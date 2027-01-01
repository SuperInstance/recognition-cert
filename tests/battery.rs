//! The six first-life 0.1.2 battery lives, recognized with their pinned roots.
//!
//! A life counts only when recognition returns VoiceRecognized and the re-run
//! chain root equals the pin for that world and seed. A wrong-seed or
//! wrong-niche life is refused, never recognized as another life.

use determinism_cert::json::Json;
use first_life::LifeConfig;
use recognition_cert::battery::{config_of, BATTERY};
use recognition_cert::golden;
use recognition_cert::verdict::ClaimClass;
use recognition_cert::{issue, issue_for, seal, verify, verify_for};

fn get_mut<'a>(document: &'a mut Json, key: &str) -> &'a mut Json {
    match document {
        Json::Obj(fields) => fields
            .iter_mut()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
            .unwrap_or_else(|| panic!("no field {key}")),
        _ => panic!("not an object"),
    }
}

fn stored_root(document: &Json) -> &str {
    document
        .get("arms")
        .and_then(|arms| arms.get("reconstitution"))
        .and_then(|arm| arm.get("root_sha256"))
        .and_then(|value| value.as_str())
        .expect("the reconstitution arm states a root")
}

fn bandit_seed(seed: u64) -> LifeConfig {
    LifeConfig {
        world: "bandit".into(),
        seed,
        sessions: 20,
        evals: 8,
    }
}

fn grid_seed(seed: u64) -> LifeConfig {
    LifeConfig {
        world: "grid".into(),
        seed,
        sessions: 20,
        evals: 8,
    }
}

#[test]
fn each_battery_life_is_recognized_with_its_pinned_root() {
    assert_eq!(BATTERY.len(), 6, "the battery denominator is 6");
    let mut recognized = 0usize;
    for fixture in BATTERY {
        let cfg = config_of(fixture);
        let certificate = issue_for(&cfg).unwrap_or_else(|error| {
            panic!(
                "{} seed {} did not issue: {error}",
                fixture.world, fixture.seed
            )
        });
        let report = verify_for(&certificate, &cfg);
        assert!(
            report.accepted(),
            "{} seed {} refused: {}",
            fixture.world,
            fixture.seed,
            report.detail()
        );
        assert_eq!(
            report.claim_class(),
            Some(ClaimClass::VoiceRecognized),
            "{} seed {}",
            fixture.world,
            fixture.seed
        );
        let derivation = report.derivation().expect("the derivation is reported");
        assert!(
            derivation.reconstituted,
            "{} seed {} did not reconstitute",
            fixture.world, fixture.seed
        );
        assert_eq!(
            derivation.frozen_concepts, 0,
            "{} seed {} frozen control developed",
            fixture.world, fixture.seed
        );
        assert_eq!(
            stored_root(&certificate),
            fixture.root,
            "{} seed {} root",
            fixture.world,
            fixture.seed
        );
        recognized += 1;
        println!(
            "{} seed {} recognized VoiceRecognized root {} concepts {} rate {}/{}",
            fixture.world,
            fixture.seed,
            fixture.root,
            derivation.trained_concepts,
            derivation.concept_referential.numerator(),
            derivation.concept_referential.denominator()
        );
    }
    println!("battery_recognized {recognized}/{}", BATTERY.len());
    assert_eq!(recognized, 6);
}

#[test]
fn a_wrong_seed_life_is_refused() {
    let mut refused = 0usize;

    // 1. The pinned certificate, resealed with event.seed changed to 2.
    let mut resealed = issue().expect("the pinned event issues");
    *get_mut(get_mut(&mut resealed, "event"), "seed") = Json::Int(2);
    let resealed = seal(&resealed);
    let report = verify(&resealed);
    assert!(
        !report.accepted(),
        "a resealed seed-2 document was accepted as the seed-1 life"
    );
    refused += 1;

    // 2. The genuine seed-1 certificate, verified against bandit seed 2.
    let pinned = issue().expect("the pinned event issues");
    let seed2 = bandit_seed(2);
    let report = verify_for(&pinned, &seed2);
    assert!(
        !report.accepted(),
        "the seed-1 certificate was accepted as bandit seed 2"
    );
    refused += 1;

    // 3. Bandit seed 2 is recognized as its own root, not as seed 1.
    let seed2_certificate = issue_for(&seed2).expect("bandit seed 2 issues");
    let report = verify_for(&seed2_certificate, &seed2);
    assert!(
        report.accepted(),
        "bandit seed 2 was not recognized as itself: {}",
        report.detail()
    );
    assert_eq!(stored_root(&seed2_certificate), BATTERY[1].root);
    assert_ne!(
        stored_root(&seed2_certificate),
        golden::LIFE_ROOT,
        "bandit seed 2 produced the seed-1 root"
    );
    assert!(
        !verify(&seed2_certificate).accepted(),
        "the seed-2 certificate was accepted by the pinned seed-1 verifier"
    );
    assert!(
        !verify_for(&seed2_certificate, &LifeConfig::bandit()).accepted(),
        "the seed-2 life was recognized as the seed-1 life"
    );
    refused += 1;

    println!("wrong_seed_refused {refused}/3");
    assert_eq!(refused, 3);
}

#[test]
fn a_wrong_niche_life_is_refused() {
    let pinned = issue().expect("the pinned event issues");
    let report = verify_for(&pinned, &grid_seed(1));
    assert!(
        !report.accepted(),
        "the bandit seed-1 certificate was accepted as grid seed 1"
    );
    println!("wrong_niche_refused 1/1");
}

#[test]
fn an_unpinned_life_is_not_issued() {
    let cfg = bandit_seed(4);
    let error = issue_for(&cfg).expect_err("seed 4 is not a battery life");
    assert!(
        error.contains("not one of them"),
        "unexpected issue_for error: {error}"
    );
    let pinned = issue().expect("the pinned event issues");
    let report = verify_for(&pinned, &cfg);
    assert!(
        !report.accepted(),
        "an unpinned seed-4 request was accepted"
    );
}
