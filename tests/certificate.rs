//! The certificate's behaviour, including every pre-registered kill.

use determinism_cert::base64;
use determinism_cert::cert;
use determinism_cert::envelope;
use determinism_cert::json::Json;
use determinism_cert::sha256::sha256_hex;

use honest_core::Refusal;

use recognition_cert::golden;
use recognition_cert::verdict::{ClaimClass, Rate};
use recognition_cert::{issue, parse, seal, verify};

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

fn arm_mut<'a>(document: &'a mut Json, arm: &str) -> &'a mut Json {
    get_mut(get_mut(document, "arms"), arm)
}

fn predicate_of(issued: &Json) -> Json {
    let (statement, _) = envelope::open_envelope(issued).expect("the arm envelope opens");
    statement
        .get("predicate")
        .cloned()
        .expect("the arm has a predicate")
}

fn reissue(predicate: &Json) -> Json {
    let (issued, _) = cert::issue(predicate).expect("the arm re-issues");
    issued
}

/// Replace one device record's bytes with a different pattern of the same
/// length, keeping the record well formed.
fn replace_device_bytes(predicate: &mut Json, index: usize, bytes: &[u8]) {
    let devices = get_mut(predicate, "devices");
    let items = match devices {
        Json::Arr(items) => items,
        _ => panic!("the predicate carries no device list"),
    };
    let device = &mut items[index];
    let values = get_mut(device, "values_b64");
    *values = Json::Str(base64::encode(bytes));
    let digest = get_mut(device, "output_sha256");
    *digest = Json::Str(sha256_hex(bytes));
}

// ---- the happy path

#[test]
fn the_pinned_event_verifies_as_a_recognized_voice() {
    let certificate = issue().expect("the pinned event issues");
    let report = verify(&certificate);
    assert!(report.accepted(), "refused: {}", report.detail());
    assert_eq!(report.claim_class(), Some(ClaimClass::VoiceRecognized));
    let derivation = report.derivation().expect("the derivation is reported");
    assert!(derivation.reconstituted);
    assert!(derivation.voice_concept_referential);
    assert!(derivation.control_fires);
}

#[test]
fn the_pinned_measurement_is_the_measured_one() {
    let certificate = issue().expect("the pinned event issues");
    let report = verify(&certificate);
    let derivation = report.derivation().expect("the derivation is reported");
    assert_eq!(derivation.trained_concepts, golden::TRAINED_CONCEPTS);
    assert_eq!(derivation.trained_concepts, 19);
    assert_eq!(derivation.frozen_concepts, golden::FROZEN_CONCEPTS);
    assert_eq!(derivation.frozen_concepts, 0);
    assert_eq!(
        derivation.concept_referential,
        Rate::new(
            golden::CONCEPT_REFERENTIAL_STEPS as u64,
            golden::TOTAL_STEPS as u64
        )
    );
    assert_eq!(
        derivation.concept_referential,
        Rate::new(1240, 1280),
        "the rate keeps its denominator"
    );
}

#[test]
fn the_reconstitution_arm_re_derives_a_pass() {
    let mut certificate = issue().expect("the pinned event issues");
    let issued = arm_mut(&mut certificate, "reconstitution")
        .get("envelope")
        .cloned()
        .expect("the reconstitution envelope");
    let report = cert::verify(&issued);
    assert!(report.ok, "{:?}", report.errors);
    assert_eq!(report.decision.as_deref(), Some("PASS"));
}

#[test]
fn the_frozen_control_arm_re_derives_a_fail() {
    let mut certificate = issue().expect("the pinned event issues");
    let issued = arm_mut(&mut certificate, "frozen_control")
        .get("envelope_control")
        .cloned()
        .expect("the control envelope");
    let report = cert::verify(&issued);
    assert!(report.ok, "{:?}", report.errors);
    assert_eq!(
        report.decision.as_deref(),
        Some("FAIL"),
        "the control must not agree with the developing mind"
    );
}

#[test]
fn the_summary_pairs_every_rate_with_its_denominator() {
    let certificate = issue().expect("the pinned event issues");
    let report = verify(&certificate);
    let summary = report.summary();
    assert!(summary.contains("1240 of 1280"), "{summary}");
    assert!(summary.contains("trained concepts: 19"), "{summary}");
    assert!(summary.contains("frozen control concepts: 0"), "{summary}");
}

#[test]
fn the_certificate_names_the_class_and_the_scope() {
    let certificate = issue().expect("the pinned event issues");
    let text = certificate.canonical();
    assert!(text.contains("\"class\":\"VoiceRecognized\""), "{text}");
    assert!(text.contains("\"scope\":\"within-architecture\""), "{text}");
    assert!(text.contains("\"n6_cross_model\":false"), "{text}");
    assert!(text.contains(golden::LIFE_ROOT), "{text}");
}

#[test]
fn the_certificate_carries_no_floats() {
    fn walk(value: &Json) -> bool {
        match value {
            Json::Float(_) => false,
            Json::Arr(items) => items.iter().all(walk),
            Json::Obj(fields) => fields.iter().all(|(_, value)| walk(value)),
            _ => true,
        }
    }
    let certificate = issue().expect("the pinned event issues");
    assert!(walk(&certificate), "a float reached the certificate");
}

#[test]
fn the_certificate_round_trips_through_text() {
    let certificate = issue().expect("the pinned event issues");
    let text = certificate.canonical();
    let reparsed = parse(&text).expect("the certificate parses");
    assert_eq!(reparsed.canonical(), text);
    assert!(verify(&reparsed).accepted());
}

// ---- kill: a forged claim class

#[test]
fn a_forged_claim_class_is_refused() {
    let mut certificate = issue().expect("the pinned event issues");
    let claim = get_mut(&mut certificate, "claim");
    let class = get_mut(claim, "class");
    *class = Json::Str("GenericPreference".into());
    let certificate = seal(&certificate);
    let report = verify(&certificate);
    assert!(!report.accepted(), "a forged class was accepted");
    assert_eq!(report.verdict().refusal(), Some(Refusal::UncertifiedClaim));
    assert!(
        report.detail().contains("claims GenericPreference"),
        "{}",
        report.detail()
    );
}

#[test]
fn a_doctored_verdict_is_refused() {
    let mut certificate = issue().expect("the pinned event issues");
    let verdict = get_mut(&mut certificate, "verdict");
    let class = get_mut(verdict, "class");
    *class = Json::Str("GenericPreference".into());
    let certificate = seal(&certificate);
    let report = verify(&certificate);
    assert!(!report.accepted(), "a doctored verdict was accepted");
    assert_eq!(report.verdict().refusal(), Some(Refusal::Inconsistent));
    assert!(report.detail().contains("verdict"), "{}", report.detail());
}

// ---- kill: a frozen control that also developed

#[test]
fn a_frozen_control_that_also_developed_is_refused() {
    let mut certificate = issue().expect("the pinned event issues");
    let rates = get_mut(&mut certificate, "rates");
    let frozen = get_mut(rates, "frozen_concepts");
    *frozen = Json::Int(1);
    let certificate = seal(&certificate);
    let report = verify(&certificate);
    assert!(
        !report.accepted(),
        "a frozen control that developed was accepted"
    );
    assert_eq!(report.verdict().refusal(), Some(Refusal::UncertifiedClaim));
    assert!(
        report
            .detail()
            .contains("the frozen control also developed"),
        "{}",
        report.detail()
    );
}

#[test]
fn a_forged_control_that_stops_discriminating_is_refused() {
    let mut certificate = issue().expect("the pinned event issues");
    let frozen = arm_mut(&mut certificate, "frozen_control");
    let issued = frozen
        .get("envelope_control")
        .cloned()
        .expect("the control envelope");
    let mut predicate = predicate_of(&issued);
    // The frozen control now holds what the developing mind holds: the two
    // devices agree, so the control no longer discriminates.
    replace_device_bytes(&mut predicate, 0, &19i64.to_le_bytes());
    let reissued = reissue(&predicate);
    *get_mut(frozen, "envelope_control") = reissued;
    let certificate = seal(&certificate);
    let report = verify(&certificate);
    assert!(
        !report.accepted(),
        "a control that stopped discriminating was accepted"
    );
    assert_eq!(report.verdict().refusal(), Some(Refusal::UncertifiedClaim));
    assert!(
        report.detail().contains("PASS") || report.detail().contains("discriminate"),
        "{}",
        report.detail()
    );
}

// ---- kill: an N6 over-claim

#[test]
fn an_n6_cross_model_claim_is_refused() {
    let mut certificate = issue().expect("the pinned event issues");
    let n6 = get_mut(&mut certificate, "n6_cross_model");
    *n6 = Json::Bool(true);
    let certificate = seal(&certificate);
    let report = verify(&certificate);
    assert!(!report.accepted(), "an N6 over-claim was accepted");
    assert_eq!(report.verdict().refusal(), Some(Refusal::UncertifiedClaim));
    assert!(report.detail().contains("N6"), "{}", report.detail());
}

// ---- kill: a missing or tampered integrity digest

#[test]
fn a_certificate_without_an_integrity_digest_is_refused() {
    let mut certificate = issue().expect("the pinned event issues");
    if let Json::Obj(fields) = &mut certificate {
        fields.retain(|(key, _)| key != "integrity");
    }
    let report = verify(&certificate);
    assert!(
        !report.accepted(),
        "a certificate with no digest was accepted"
    );
    assert_eq!(report.verdict().refusal(), Some(Refusal::Malformed));
    assert!(
        report.detail().contains("integrity digest"),
        "{}",
        report.detail()
    );
}

#[test]
fn a_tampered_integrity_digest_is_refused() {
    let mut certificate = issue().expect("the pinned event issues");
    let integrity = get_mut(&mut certificate, "integrity");
    let digest = get_mut(integrity, "payload_sha256");
    *digest = Json::Str("0".repeat(64));
    let report = verify(&certificate);
    assert!(!report.accepted(), "a tampered digest was accepted");
    assert_eq!(report.verdict().refusal(), Some(Refusal::Malformed));
    assert!(
        report.detail().contains("integrity digest"),
        "{}",
        report.detail()
    );
}

#[test]
fn an_altered_certificate_fails_its_integrity_digest() {
    let mut certificate = issue().expect("the pinned event issues");
    let rates = get_mut(&mut certificate, "rates");
    let trained = get_mut(rates, "trained_concepts");
    *trained = Json::Int(20);
    let report = verify(&certificate);
    assert!(!report.accepted(), "an altered certificate was accepted");
    assert!(
        report.detail().contains("integrity digest"),
        "{}",
        report.detail()
    );
}

// ---- the refusals that are not kills but must not pass either

#[test]
fn a_document_that_is_not_a_certificate_is_refused() {
    let report = verify(&Json::Obj(Vec::new()));
    assert!(!report.accepted());
    assert_eq!(report.verdict().refusal(), Some(Refusal::Malformed));
    assert!(report.detail().contains("schema"), "{}", report.detail());
}

#[test]
fn a_certificate_that_claims_another_scope_is_refused() {
    let mut certificate = issue().expect("the pinned event issues");
    let scope = get_mut(&mut certificate, "scope");
    *scope = Json::Str("cross-model".into());
    let certificate = seal(&certificate);
    let report = verify(&certificate);
    assert!(!report.accepted(), "another scope was accepted");
    assert_eq!(report.verdict().refusal(), Some(Refusal::Malformed));
    assert!(report.detail().contains("scope"), "{}", report.detail());
}

#[test]
fn the_crate_forbids_unsafe_code_and_declares_its_msrv() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("the manifest reads");
    assert!(manifest.contains("rust-version = \"1.77\""), "{manifest}");
    // The publish flag is a build-time state that flips to true at publish;
    // it is not an invariant of the crate, so it is not asserted here.
    let lib = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
        .expect("the library reads");
    assert!(lib.contains("#![forbid(unsafe_code)]"), "{lib}");
    assert!(lib.contains("#![warn(missing_docs)]"), "{lib}");
}
