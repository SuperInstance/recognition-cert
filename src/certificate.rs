//! The certificate: how it is built, how it is sealed, how it is verified.
//!
//! A certificate is one JSON document with four parts:
//!
//! - the **event**: the niche, the seed and the lengths of the life that was
//!   measured;
//! - the **rates**: the concepts the developing mind admitted, the concepts
//!   the frozen control admitted (none), and the concept-referential steps
//!   with the number of steps they were taken from;
//! - the **arms**: a `determinism-cert/2` envelope for the reconstitution
//!   (two plantings, one chain root) and one for the frozen control (the
//!   frozen mind against the developing mind), each of which is re-derived
//!   by `determinism-cert` from its own device records;
//! - the **verdict** and the **integrity digest**: what the certificate
//!   claims, and a SHA-256 over the canonical bytes of everything else.
//!
//! The verification order is deliberate. The integrity digest is checked
//! first, so an altered document is refused before any of its contents are
//! believed. Then the scope is checked: this certificate is a
//! within-architecture certificate, and a document that claims N6
//! cross-model voice is refused outright, because N6 is unverified. Then the
//! stored event is checked against the life being re-run, the event is
//! re-run, the class is re-derived from the raw evidence, and the stored
//! class, rates and verdict are compared with the re-derived ones. Only then
//! are the envelopes opened and re-derived.

use crate::battery::{self, BatteryFixture};
use crate::golden;
use crate::verdict::{ArmDerivation, ClaimClass, Derivation, Rate};

use determinism_cert::base64;
use determinism_cert::cert;
use determinism_cert::envelope;
use determinism_cert::json::{parse_json, Json};
use determinism_cert::sha256::sha256_hex;

use first_life::{recognize, run_life, LifeConfig, Recognition};

use honest_core::{Cert, Digest, Refusal, Value, Verdict};

/// The schema tag of this certificate document.
pub const SCHEMA: &str = "recognition-cert/1";

/// The scope this certificate certifies: one architecture, no cross-model
/// voice.
pub const SCOPE: &str = "within-architecture";

const INTEGRITY_DOMAIN: &[u8] = b"recognition-cert/1";

const ARM_RECONSTITUTION: &str = "reconstitution";
const ARM_FROZEN_CONTROL: &str = "frozen_control";

const PLATFORM: &str = "first-life/0.1.1";

const N6_FIELD: &str = "n6_cross_model";

const PLANTING_A: &str = "planting-a";
const PLANTING_B: &str = "planting-b";
const FROZEN_A: &str = "frozen-a";
const FROZEN_B: &str = "frozen-b";
const FROZEN_CONTROL: &str = "frozen-control";
const DEVELOPING_MIND: &str = "developing-mind";

const PROVENANCE_NOTES: &str = "measured by running the recognition event on the bandit niche \
with the pinned seed: two plantings of the same niche and one frozen blank mind; the frozen \
control is the discriminating control, and it is what makes the claim specific to the \
developing mind; N6 cross-model voice is out of scope here and unverified";

/// A refusal, with the reason, the detail, and optionally the bound that
/// decided it.
struct RefusalInfo {
    why: Refusal,
    detail: String,
    cert: Option<Cert>,
}

fn refuse(why: Refusal, detail: impl Into<String>) -> RefusalInfo {
    RefusalInfo {
        why,
        detail: detail.into(),
        cert: None,
    }
}

fn refuse_with(why: Refusal, detail: impl Into<String>, cert: Option<Cert>) -> RefusalInfo {
    RefusalInfo {
        why,
        detail: detail.into(),
        cert,
    }
}

/// The outcome of verifying a certificate.
#[derive(Clone, Debug)]
pub struct Report {
    verdict: Verdict,
    derivation: Option<Derivation>,
    detail: String,
}

impl Report {
    /// The verdict, in the family's closed vocabulary.
    pub fn verdict(&self) -> Verdict {
        self.verdict
    }

    /// Whether the certificate verified.
    pub fn accepted(&self) -> bool {
        self.verdict.accepted()
    }

    /// One line saying why, in either direction.
    pub fn detail(&self) -> &str {
        &self.detail
    }

    /// What the verifier re-derived, when it got that far.
    pub fn derivation(&self) -> Option<&Derivation> {
        self.derivation.as_ref()
    }

    /// The re-derived claim class, when the certificate verified.
    pub fn claim_class(&self) -> Option<ClaimClass> {
        self.derivation.as_ref().map(|d| d.claim_class)
    }

    /// The re-derived verdict, line by line, with every rate beside its
    /// denominator.
    pub fn summary(&self) -> String {
        match &self.derivation {
            Some(derivation) => summarise(derivation),
            None => format!("refused: {}", self.detail),
        }
    }
}

fn summarise(derivation: &Derivation) -> String {
    let mut out = format!(
        "claim class: {}\n\
         reconstituted: {}; voice concept-referential: {}\n\
         trained concepts: {}; frozen control concepts: {}\n\
         concept-referential steps: {}\n\
         the frozen control fires: {}\n",
        derivation.claim_class,
        derivation.reconstituted,
        derivation.voice_concept_referential,
        derivation.trained_concepts,
        derivation.frozen_concepts,
        derivation.concept_referential,
        derivation.control_fires
    );
    for arm in &derivation.arms {
        out.push_str(&format!(
            "{}: {} - {} distinct result(s) of {} records\n",
            arm.arm, arm.decision, arm.distinct, arm.records
        ));
    }
    for note in &derivation.notes {
        out.push_str(&format!("note: {note}\n"));
    }
    out
}

// ------------------------------------------------------------- measuring

/// What one run of the recognition event measured.
struct Measurement {
    /// The event's own classification.
    recognition: Recognition,
    /// The chain root the first planting produced.
    root_a: Digest,
    /// The chain root the second planting produced.
    root_b: Digest,
    /// The identity digest of the blank mind.
    identity_before: String,
    /// The identity digest of the mind after training.
    identity_after: String,
    /// Steps whose reason named a discovered concept.
    concept_referential_steps: usize,
    /// Decision steps observed across the training sessions.
    total_steps: usize,
    /// The receipts on one life's chain.
    receipts: usize,
}

/// Run the recognition event and the two plantings, and read off everything
/// the certificate carries.
fn measure() -> Result<Measurement, String> {
    measure_cfg(&LifeConfig::bandit())
}

/// Run one configured life twice and read off the recognition measurement.
fn measure_cfg(cfg: &LifeConfig) -> Result<Measurement, String> {
    let recognition = recognize(cfg)?;
    let a = run_life(cfg)?;
    let b = run_life(cfg)?;
    Ok(Measurement {
        recognition,
        root_a: a.ledger.root(),
        root_b: b.ledger.root(),
        identity_before: a.identity_before.clone(),
        identity_after: a.identity_after.clone(),
        concept_referential_steps: a.concept_referential_steps,
        total_steps: a.total_steps,
        receipts: a.ledger.len(),
    })
}

// --------------------------------------------------------------- building

fn observation(id: &str, bytes: &[u8]) -> Json {
    Json::Obj(vec![
        ("id".into(), Json::Str(id.to_string())),
        ("platform".into(), Json::Str(PLATFORM.to_string())),
        ("output_sha256".into(), Json::Str(sha256_hex(bytes))),
        ("values_b64".into(), Json::Str(base64::encode(bytes))),
    ])
}

fn predicate(class: &str, name: &str, dtype: &str, count: i128, devices: Vec<Json>) -> Json {
    Json::Obj(vec![
        (
            "claim".into(),
            Json::Obj(vec![
                ("class".into(), Json::Str(class.to_string())),
                ("bound".into(), Json::Null),
            ]),
        ),
        (
            "artefact".into(),
            Json::Obj(vec![
                ("name".into(), Json::Str(name.to_string())),
                ("dtype".into(), Json::Str(dtype.to_string())),
                ("count".into(), Json::Int(count)),
                ("by_construction".into(), Json::Bool(false)),
            ]),
        ),
        ("fixture_kind".into(), Json::Str("measured".into())),
        ("devices".into(), Json::Arr(devices)),
    ])
}

fn rate_json(rate: Rate) -> Json {
    Json::Obj(vec![
        ("numerator".into(), Json::Int(rate.numerator() as i128)),
        ("denominator".into(), Json::Int(rate.denominator() as i128)),
    ])
}

/// The reconstitution arm: two plantings of the same niche, one chain root.
fn reconstitution_arm(measured: &Measurement) -> Result<Json, String> {
    let devices = vec![
        observation(PLANTING_A, &measured.root_a),
        observation(PLANTING_B, &measured.root_b),
    ];
    let body = predicate("bitwise", "life-chain-root", "bytes", 32, devices);
    let (envelope, _) = cert::issue(&body)?;
    Ok(Json::Obj(vec![
        ("envelope".into(), envelope),
        ("plantings".into(), Json::Int(golden::PLANTINGS as i128)),
        (
            "root_sha256".into(),
            Json::Str(receipt_ledger::digest_hex(&measured.root_a)),
        ),
        (
            "identity_before".into(),
            Json::Str(measured.identity_before.clone()),
        ),
        (
            "identity_after".into(),
            Json::Str(measured.identity_after.clone()),
        ),
        ("receipts".into(), Json::Int(measured.receipts as i128)),
    ]))
}

/// The frozen control arm.
///
/// The first envelope measures the frozen blank mind twice: it holds zero
/// concepts, and two readings of it agree, so that envelope re-derives PASS.
/// The second envelope is the control proper: it measures the frozen control
/// against the developing mind, and it re-derives FAIL, because the frozen
/// mind does not develop. A control that agreed would not discriminate, and
/// the recognition would not be justified.
fn frozen_control_arm(measured: &Measurement) -> Result<Json, String> {
    let zero = 0i64.to_le_bytes();
    let frozen_devices = vec![observation(FROZEN_A, &zero), observation(FROZEN_B, &zero)];
    let frozen_body = predicate("bitwise", "frozen-concept-count", "i64", 1, frozen_devices);
    let (frozen_envelope, _) = cert::issue(&frozen_body)?;

    let trained = (measured.recognition.trained_concepts as i64).to_le_bytes();
    let control_devices = vec![
        observation(FROZEN_CONTROL, &zero),
        observation(DEVELOPING_MIND, &trained),
    ];
    let control_body = predicate("bitwise", "concept-count", "i64", 1, control_devices);
    let (control_envelope, _) = cert::issue(&control_body)?;

    Ok(Json::Obj(vec![
        ("envelope".into(), frozen_envelope),
        ("envelope_control".into(), control_envelope),
        (
            "frozen_concepts".into(),
            Json::Int(measured.recognition.frozen_concepts as i128),
        ),
        (
            "trained_concepts".into(),
            Json::Int(measured.recognition.trained_concepts as i128),
        ),
        ("control_fires".into(), Json::Bool(true)),
    ]))
}

fn verdict_json(
    class: ClaimClass,
    reconstituted: bool,
    voice_concept_referential: bool,
    control_fires: bool,
) -> Json {
    Json::Obj(vec![
        ("class".into(), Json::Str(class.as_str().to_string())),
        ("reconstituted".into(), Json::Bool(reconstituted)),
        (
            "voice_concept_referential".into(),
            Json::Bool(voice_concept_referential),
        ),
        ("control_fires".into(), Json::Bool(control_fires)),
    ])
}

fn build(measured: &Measurement, class: ClaimClass) -> Result<Json, String> {
    let rate = Rate::new(
        measured.concept_referential_steps as u64,
        measured.total_steps as u64,
    );
    let event = Json::Obj(vec![
        ("world".into(), Json::Str(golden::WORLD.to_string())),
        ("seed".into(), Json::Int(golden::SEED as i128)),
        ("sessions".into(), Json::Int(golden::SESSIONS as i128)),
        ("evals".into(), Json::Int(golden::EVALS as i128)),
        ("plantings".into(), Json::Int(golden::PLANTINGS as i128)),
    ]);
    let claim = Json::Obj(vec![
        ("class".into(), Json::Str(class.as_str().to_string())),
        ("scope".into(), Json::Str(SCOPE.to_string())),
        ("fixture_kind".into(), Json::Str("measured".into())),
    ]);
    let rates = Json::Obj(vec![
        (
            "trained_concepts".into(),
            Json::Int(measured.recognition.trained_concepts as i128),
        ),
        (
            "frozen_concepts".into(),
            Json::Int(measured.recognition.frozen_concepts as i128),
        ),
        ("concept_referential_steps".into(), rate_json(rate)),
    ]);
    let arms = Json::Obj(vec![
        (ARM_RECONSTITUTION.into(), reconstitution_arm(measured)?),
        (ARM_FROZEN_CONTROL.into(), frozen_control_arm(measured)?),
    ]);
    let provenance = Json::Obj(vec![
        ("crate".into(), Json::Str(PLATFORM.to_string())),
        ("world".into(), Json::Str(golden::WORLD.to_string())),
        ("seed".into(), Json::Int(golden::SEED as i128)),
        ("notes".into(), Json::Str(PROVENANCE_NOTES.to_string())),
    ]);
    Ok(Json::Obj(vec![
        ("schema".into(), Json::Str(SCHEMA.to_string())),
        ("scope".into(), Json::Str(SCOPE.to_string())),
        (N6_FIELD.into(), Json::Bool(false)),
        ("event".into(), event),
        ("claim".into(), claim),
        ("rates".into(), rates),
        ("arms".into(), arms),
        (
            "verdict".into(),
            verdict_json(
                class,
                measured.recognition.reconstituted,
                measured.recognition.voice_concept_referential,
                true,
            ),
        ),
        ("provenance".into(), provenance),
    ]))
}

/// Issue the certificate for the pinned, measured event.
pub fn issue() -> Result<Json, String> {
    let measured = measure()?;
    let class = ClaimClass::derive(
        measured.recognition.reconstituted,
        measured.recognition.voice_concept_referential,
        measured.recognition.frozen_concepts,
        measured.total_steps,
    );
    if class != ClaimClass::VoiceRecognized {
        return Err(format!(
            "the measured event earned {}, so there is no recognized voice to certify",
            class.as_str()
        ));
    }
    let document = build(&measured, class)?;
    Ok(seal(&document))
}

/// Issue a certificate for one pinned battery life.
///
/// The pinned bandit seed-1 event uses [`issue`], so that document stays the
/// 0.1.1 certificate. Any other config must be one of the six battery lives.
pub fn issue_for(cfg: &LifeConfig) -> Result<Json, String> {
    if battery::is_pinned_event(cfg) {
        return issue();
    }
    let fixture = battery::fixture_for(cfg).ok_or_else(|| {
        format!(
            "recognition-cert issues only the six pinned battery lives; {} seed {} is not one of them",
            cfg.world, cfg.seed
        )
    })?;
    let measured = measure_cfg(cfg)?;
    let class = ClaimClass::derive(
        measured.recognition.reconstituted,
        measured.recognition.voice_concept_referential,
        measured.recognition.frozen_concepts,
        measured.total_steps,
    );
    if class != ClaimClass::VoiceRecognized {
        return Err(format!(
            "the {} seed {} event earned {}, so there is no recognized voice to certify",
            cfg.world,
            cfg.seed,
            class.as_str()
        ));
    }
    let root = receipt_ledger::digest_hex(&measured.root_a);
    if root != fixture.root {
        return Err(format!(
            "the {} seed {} root {root} does not match the pinned root {}",
            cfg.world, cfg.seed, fixture.root
        ));
    }
    let document = build_for(cfg, &measured, class)?;
    Ok(seal(&document))
}

fn build_for(cfg: &LifeConfig, measured: &Measurement, class: ClaimClass) -> Result<Json, String> {
    let rate = Rate::new(
        measured.concept_referential_steps as u64,
        measured.total_steps as u64,
    );
    let event = Json::Obj(vec![
        ("world".into(), Json::Str(cfg.world.clone())),
        ("seed".into(), Json::Int(cfg.seed as i128)),
        ("sessions".into(), Json::Int(cfg.sessions as i128)),
        ("evals".into(), Json::Int(cfg.evals as i128)),
        ("plantings".into(), Json::Int(golden::PLANTINGS as i128)),
    ]);
    let claim = Json::Obj(vec![
        ("class".into(), Json::Str(class.as_str().to_string())),
        ("scope".into(), Json::Str(SCOPE.to_string())),
        ("fixture_kind".into(), Json::Str("measured".into())),
    ]);
    let rates = Json::Obj(vec![
        (
            "trained_concepts".into(),
            Json::Int(measured.recognition.trained_concepts as i128),
        ),
        (
            "frozen_concepts".into(),
            Json::Int(measured.recognition.frozen_concepts as i128),
        ),
        ("concept_referential_steps".into(), rate_json(rate)),
    ]);
    let arms = Json::Obj(vec![
        (ARM_RECONSTITUTION.into(), reconstitution_arm(measured)?),
        (ARM_FROZEN_CONTROL.into(), frozen_control_arm(measured)?),
    ]);
    let notes = format!(
        "measured by running the recognition event on the {} niche with seed {}: two plantings of the same niche and one frozen blank mind; the frozen control is the discriminating control, and it is what makes the claim specific to the developing mind; N6 cross-model voice is out of scope here and unverified",
        cfg.world, cfg.seed
    );
    let provenance = Json::Obj(vec![
        ("crate".into(), Json::Str(PLATFORM.to_string())),
        ("world".into(), Json::Str(cfg.world.clone())),
        ("seed".into(), Json::Int(cfg.seed as i128)),
        ("notes".into(), Json::Str(notes)),
    ]);
    Ok(Json::Obj(vec![
        ("schema".into(), Json::Str(SCHEMA.to_string())),
        ("scope".into(), Json::Str(SCOPE.to_string())),
        (N6_FIELD.into(), Json::Bool(false)),
        ("event".into(), event),
        ("claim".into(), claim),
        ("rates".into(), rates),
        ("arms".into(), arms),
        (
            "verdict".into(),
            verdict_json(
                class,
                measured.recognition.reconstituted,
                measured.recognition.voice_concept_referential,
                true,
            ),
        ),
        ("provenance".into(), provenance),
    ]))
}

/// Parse a certificate document from text.
pub fn parse(text: &str) -> Result<Json, String> {
    parse_json(text)
}

// --------------------------------------------------------------- integrity

fn payload_bytes(document: &Json) -> Vec<u8> {
    without_integrity(document).canonical().into_bytes()
}

fn without_integrity(document: &Json) -> Json {
    match document {
        Json::Obj(fields) => Json::Obj(
            fields
                .iter()
                .filter(|(key, _)| key != "integrity")
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

fn integrity_hex(bytes: &[u8]) -> String {
    let digest = honest_core::Sha256::digest_parts(&[INTEGRITY_DOMAIN, bytes]);
    String::from_utf8_lossy(&honest_core::sha256::hex(&digest)).into_owned()
}

/// Recompute the certificate's integrity digest.
///
/// This is not a signature and not a secret: it detects corruption and edits
/// that were not re-sealed. A forger who re-seals can defeat it, which is
/// why the event is re-run and the class re-derived as well.
pub fn seal(document: &Json) -> Json {
    let digest = integrity_hex(&payload_bytes(document));
    let mut sealed = without_integrity(document);
    if let Json::Obj(fields) = &mut sealed {
        fields.push((
            "integrity".into(),
            Json::Obj(vec![
                ("algorithm".into(), Json::Str("sha256".into())),
                ("payload_sha256".into(), Json::Str(digest)),
            ]),
        ));
    }
    sealed
}

fn check_integrity(document: &Json) -> Result<(), RefusalInfo> {
    let integrity = document.get("integrity").ok_or_else(|| {
        refuse(
            Refusal::Malformed,
            "the certificate carries no integrity digest",
        )
    })?;
    let stored = integrity
        .get("payload_sha256")
        .and_then(|value| value.as_str())
        .ok_or_else(|| refuse(Refusal::Malformed, "the integrity digest is missing"))?;
    let computed = integrity_hex(&payload_bytes(document));
    if stored != computed {
        return Err(refuse(
            Refusal::Malformed,
            format!("the integrity digest does not match the certificate bytes: stored {stored}, computed {computed}"),
        ));
    }
    Ok(())
}

// --------------------------------------------------------------- observing

fn arm_object<'a>(arms: &'a [(String, Json)], name: &str) -> Result<&'a Json, RefusalInfo> {
    arms.iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value)
        .ok_or_else(|| {
            refuse(
                Refusal::Malformed,
                format!("the certificate has no {name} arm"),
            )
        })
}

fn arm_envelope(arm: &Json, name: &str, key: &str) -> Result<Json, RefusalInfo> {
    arm.get(key).cloned().ok_or_else(|| {
        refuse(
            Refusal::Malformed,
            format!("the {name} arm carries no {key}"),
        )
    })
}

fn arm_devices(issued: &Json) -> Result<Vec<Json>, RefusalInfo> {
    let (statement, _) = envelope::open_envelope(issued).map_err(|e| {
        refuse(
            Refusal::Malformed,
            format!("an arm envelope does not open: {e}"),
        )
    })?;
    statement
        .get("predicate")
        .and_then(|predicate| predicate.get("devices"))
        .and_then(|devices| devices.as_array())
        .map(|devices| devices.to_vec())
        .ok_or_else(|| {
            refuse(
                Refusal::Malformed,
                "an arm envelope carries no device records",
            )
        })
}

fn device_values(devices: &[Json], id: &str) -> Result<Vec<u8>, RefusalInfo> {
    let device = devices
        .iter()
        .find(|device| device.get("id").and_then(|v| v.as_str()) == Some(id))
        .ok_or_else(|| refuse(Refusal::Malformed, format!("an arm carries no {id} record")))?;
    let encoded = device
        .get("values_b64")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            refuse(
                Refusal::Malformed,
                format!("the {id} record carries no values"),
            )
        })?;
    base64::decode(encoded).map_err(|e| {
        refuse(
            Refusal::Malformed,
            format!("the {id} record is not base64: {e}"),
        )
    })
}

fn distinct_digests(devices: &[Json]) -> u64 {
    let mut distinct: Vec<&str> = Vec::new();
    for device in devices {
        let digest = device
            .get("output_sha256")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !distinct.contains(&digest) {
            distinct.push(digest);
        }
    }
    distinct.len() as u64
}

fn verify_envelope(
    issued: &Json,
    name: &str,
    expected: &str,
) -> Result<cert::VerifyReport, RefusalInfo> {
    let report = cert::verify(issued);
    if !report.ok {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the {name} arm does not re-derive: {}",
                report.errors.join("; ")
            ),
        ));
    }
    match report.decision.as_deref() {
        Some(decision) if decision == expected => Ok(report),
        Some(decision) => Err(refuse(
            Refusal::UncertifiedClaim,
            format!("the {name} arm re-derives {decision}, not {expected}"),
        )),
        None => Err(refuse(
            Refusal::Inconsistent,
            format!("the {name} arm re-derives no decision"),
        )),
    }
}

// --------------------------------------------------------------- verifying

/// Verify a certificate: re-derive everything, believe nothing.
pub fn verify(document: &Json) -> Report {
    match verify_inner(document) {
        Ok(derivation) => {
            let detail = format!(
                "the certificate re-derives to {} on a within-architecture voice, with a frozen control that fires",
                derivation.claim_class
            );
            Report {
                verdict: Verdict::Accept,
                derivation: Some(derivation),
                detail,
            }
        }
        Err(info) => Report {
            verdict: Verdict::Refuse {
                why: info.why,
                cert: info.cert,
            },
            derivation: None,
            detail: info.detail,
        },
    }
}

fn stored_str(document: &Json, path: &[&str], what: &str) -> Result<String, RefusalInfo> {
    let mut node = document;
    for key in path {
        node = node.get(key).ok_or_else(|| {
            refuse(
                Refusal::Malformed,
                format!("the certificate states no {what}"),
            )
        })?;
    }
    node.as_str().map(|value| value.to_string()).ok_or_else(|| {
        refuse(
            Refusal::Malformed,
            format!("the certificate's {what} is not text"),
        )
    })
}

fn check_stored_event(
    document: &Json,
    world: &str,
    seed: i128,
    sessions: i128,
    evals: i128,
) -> Result<(), RefusalInfo> {
    let stored_world = stored_str(document, &["event", "world"], "event world")?;
    let stored_seed = stored_i128(document, &["event", "seed"], "event seed")?;
    let stored_sessions = stored_i128(document, &["event", "sessions"], "event sessions")?;
    let stored_evals = stored_i128(document, &["event", "evals"], "event evals")?;
    if stored_world != world
        || stored_seed != seed
        || stored_sessions != sessions
        || stored_evals != evals
    {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the certificate names {stored_world} seed {stored_seed} ({stored_sessions} sessions, {stored_evals} evals), but this check re-runs {world} seed {seed} ({sessions} sessions, {evals} evals)"
            ),
        ));
    }
    Ok(())
}

fn stored_i128(document: &Json, path: &[&str], what: &str) -> Result<i128, RefusalInfo> {
    let mut node = document;
    for (index, key) in path.iter().enumerate() {
        node = node.get(key).ok_or_else(|| {
            refuse(
                Refusal::Malformed,
                format!("the certificate states no {what}"),
            )
        })?;
        if index + 1 == path.len() {
            return node.as_i128().ok_or_else(|| {
                refuse(
                    Refusal::Malformed,
                    format!("the certificate's {what} is not a number"),
                )
            });
        }
    }
    Err(refuse(
        Refusal::Malformed,
        format!("the certificate states no {what}"),
    ))
}

fn stored_bool(document: &Json, path: &[&str], what: &str) -> Result<bool, RefusalInfo> {
    let mut node = document;
    for (index, key) in path.iter().enumerate() {
        node = node.get(key).ok_or_else(|| {
            refuse(
                Refusal::Malformed,
                format!("the certificate states no {what}"),
            )
        })?;
        if index + 1 == path.len() {
            return node.as_bool().ok_or_else(|| {
                refuse(
                    Refusal::Malformed,
                    format!("the certificate's {what} is not a true/false"),
                )
            });
        }
    }
    Err(refuse(
        Refusal::Malformed,
        format!("the certificate states no {what}"),
    ))
}

fn stored_rate(document: &Json, path: &[&str], what: &str) -> Result<Rate, RefusalInfo> {
    let mut node = document;
    for key in path {
        node = node.get(key).ok_or_else(|| {
            refuse(
                Refusal::Malformed,
                format!("the certificate states no {what}"),
            )
        })?;
    }
    let numerator = node
        .get("numerator")
        .and_then(|v| v.as_i128())
        .ok_or_else(|| refuse(Refusal::Malformed, format!("the {what} has no numerator")))?;
    let denominator = node
        .get("denominator")
        .and_then(|v| v.as_i128())
        .ok_or_else(|| refuse(Refusal::Malformed, format!("the {what} has no denominator")))?;
    if numerator < 0 || denominator <= 0 {
        return Err(refuse(
            Refusal::Malformed,
            format!("the {what} is not a rate: {numerator} of {denominator}"),
        ));
    }
    Ok(Rate::new(numerator as u64, denominator as u64))
}

fn check_pinned(measured: &Measurement, class: ClaimClass) -> Result<(), RefusalInfo> {
    if class.as_str() != golden::CLAIM_CLASS {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the re-derived class {} does not match the pinned measurement {}",
                class.as_str(),
                golden::CLAIM_CLASS
            ),
        ));
    }
    if measured.recognition.trained_concepts != golden::TRAINED_CONCEPTS {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the re-trained mind admitted {} concepts, not the pinned {}",
                measured.recognition.trained_concepts,
                golden::TRAINED_CONCEPTS
            ),
        ));
    }
    if measured.recognition.frozen_concepts != golden::FROZEN_CONCEPTS {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the re-derived frozen control holds {} concepts, not the pinned {}",
                measured.recognition.frozen_concepts,
                golden::FROZEN_CONCEPTS
            ),
        ));
    }
    if measured.concept_referential_steps != golden::CONCEPT_REFERENTIAL_STEPS
        || measured.total_steps != golden::TOTAL_STEPS
    {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the re-derived voice is {} concept-referential steps of {}, not the pinned {} of {}",
                measured.concept_referential_steps,
                measured.total_steps,
                golden::CONCEPT_REFERENTIAL_STEPS,
                golden::TOTAL_STEPS
            ),
        ));
    }
    if receipt_ledger::digest_hex(&measured.root_a) != golden::LIFE_ROOT {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the re-derived chain root {} does not match the pinned measurement {}",
                receipt_ledger::digest_hex(&measured.root_a),
                golden::LIFE_ROOT
            ),
        ));
    }
    if measured.identity_before != golden::IDENTITY_BEFORE
        || measured.identity_after != golden::IDENTITY_AFTER
    {
        return Err(refuse(
            Refusal::Inconsistent,
            "the re-derived identity digests do not match the pinned measurement",
        ));
    }
    Ok(())
}

fn check_header(document: &Json) -> Result<(), RefusalInfo> {
    // ---- the schema
    if document.get("schema").and_then(|v| v.as_str()) != Some(SCHEMA) {
        return Err(refuse(
            Refusal::Malformed,
            format!("the schema must be {SCHEMA}"),
        ));
    }

    // ---- the integrity digest, checked first
    check_integrity(document)?;

    // ---- the scope: no N6 cross-model voice, here or ever
    match document.get(N6_FIELD).and_then(|v| v.as_bool()) {
        Some(false) => {}
        Some(true) => {
            return Err(refuse(
                Refusal::UncertifiedClaim,
                "the certificate claims N6 cross-model voice, which is unverified and out of scope for this certificate",
            ))
        }
        None => {
            return Err(refuse(
                Refusal::Malformed,
                "the certificate does not say whether it claims N6 cross-model voice",
            ))
        }
    }
    if document.get("scope").and_then(|v| v.as_str()) != Some(SCOPE) {
        return Err(refuse(
            Refusal::Malformed,
            format!("the scope must be {SCOPE}"),
        ));
    }
    Ok(())
}

fn verify_inner(document: &Json) -> Result<Derivation, RefusalInfo> {
    check_header(document)?;

    // ---- the stored event must be the pinned bandit seed-1 life
    check_stored_event(
        document,
        golden::WORLD,
        golden::SEED as i128,
        golden::SESSIONS as i128,
        golden::EVALS as i128,
    )?;

    // ---- the event, re-run
    let measured = measure().map_err(|e| {
        refuse(
            Refusal::Inconsistent,
            format!("the event could not be re-run: {e}"),
        )
    })?;
    let derivation = compare_measured(document, &measured, golden::WORLD)?;
    check_pinned(&measured, derivation.claim_class)?;
    Ok(derivation)
}

/// Verify a certificate against one pinned battery life.
///
/// The requested config must be one of the six battery lives. The stored
/// event must name that same life. A wrong-seed or wrong-niche request is
/// refused, and a life is never recognized as another life.
pub fn verify_for(document: &Json, cfg: &LifeConfig) -> Report {
    match verify_for_inner(document, cfg) {
        Ok(derivation) => {
            let detail = format!(
                "the certificate re-derives to {} on a within-architecture voice, with a frozen control that fires",
                derivation.claim_class
            );
            Report {
                verdict: Verdict::Accept,
                derivation: Some(derivation),
                detail,
            }
        }
        Err(info) => Report {
            verdict: Verdict::Refuse {
                why: info.why,
                cert: info.cert,
            },
            derivation: None,
            detail: info.detail,
        },
    }
}

fn verify_for_inner(document: &Json, cfg: &LifeConfig) -> Result<Derivation, RefusalInfo> {
    check_header(document)?;
    let fixture = battery::fixture_for(cfg).ok_or_else(|| {
        refuse(
            Refusal::UncertifiedClaim,
            format!(
                "recognition-cert verifies only the six pinned battery lives; {} seed {} is not one of them",
                cfg.world, cfg.seed
            ),
        )
    })?;
    check_stored_event(
        document,
        &cfg.world,
        cfg.seed as i128,
        cfg.sessions as i128,
        cfg.evals as i128,
    )?;
    if battery::is_pinned_event(cfg) {
        return verify_inner(document);
    }
    let measured = measure_cfg(cfg).map_err(|e| {
        refuse(
            Refusal::Inconsistent,
            format!("the event could not be re-run: {e}"),
        )
    })?;
    let derivation = compare_measured(document, &measured, &cfg.world)?;
    check_fixture(&measured, derivation.claim_class, fixture)?;
    Ok(derivation)
}

fn check_fixture(
    measured: &Measurement,
    class: ClaimClass,
    fixture: &BatteryFixture,
) -> Result<(), RefusalInfo> {
    if class != ClaimClass::VoiceRecognized {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the re-derived {} seed {} class {} is not a recognized voice",
                fixture.world,
                fixture.seed,
                class.as_str()
            ),
        ));
    }
    if !measured.recognition.reconstituted {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the {} seed {} life did not reconstitute",
                fixture.world, fixture.seed
            ),
        ));
    }
    if measured.recognition.frozen_concepts != 0 {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            format!(
                "the frozen control also developed ({} concepts), so the recognition is not justified",
                measured.recognition.frozen_concepts
            ),
        ));
    }
    let root = receipt_ledger::digest_hex(&measured.root_a);
    if root != fixture.root {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the re-derived {} seed {} root {root} does not match the pinned root {}",
                fixture.world, fixture.seed, fixture.root
            ),
        ));
    }
    if measured.identity_before != fixture.identity_before
        || measured.identity_after != fixture.identity_after
    {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the re-derived {} seed {} identity digests do not match the pinned measurement",
                fixture.world, fixture.seed
            ),
        ));
    }
    if measured.recognition.trained_concepts != fixture.trained_concepts {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the re-trained {} seed {} mind admitted {} concepts, not the pinned {}",
                fixture.world,
                fixture.seed,
                measured.recognition.trained_concepts,
                fixture.trained_concepts
            ),
        ));
    }
    if measured.concept_referential_steps != fixture.concept_referential_steps
        || measured.total_steps != fixture.total_steps
    {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the re-derived {} seed {} voice is {} concept-referential steps of {}, not the pinned {} of {}",
                fixture.world,
                fixture.seed,
                measured.concept_referential_steps,
                measured.total_steps,
                fixture.concept_referential_steps,
                fixture.total_steps
            ),
        ));
    }
    Ok(())
}

fn compare_measured(
    document: &Json,
    measured: &Measurement,
    world: &str,
) -> Result<Derivation, RefusalInfo> {
    // ---- the arms
    let arms = document
        .get("arms")
        .and_then(|a| a.as_obj())
        .ok_or_else(|| refuse(Refusal::Malformed, "the certificate has no arms"))?;
    let reconstitution = arm_object(arms, ARM_RECONSTITUTION)?;
    let frozen = arm_object(arms, ARM_FROZEN_CONTROL)?;

    let derived_class = ClaimClass::derive(
        measured.recognition.reconstituted,
        measured.recognition.voice_concept_referential,
        measured.recognition.frozen_concepts,
        measured.total_steps,
    );
    let upstream_class = ClaimClass::from(measured.recognition.claim);
    if upstream_class != derived_class {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the upstream event claims {}, but its own evidence supports {}",
                upstream_class.as_str(),
                derived_class.as_str()
            ),
        ));
    }

    // ---- the stored class, compared with the re-derived one
    let stored_class = document
        .get("claim")
        .and_then(|claim| claim.get("class"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| refuse(Refusal::Malformed, "the certificate states no claim class"))?;
    if stored_class != derived_class.as_str() {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            format!(
                "the certificate claims {stored_class}, but the re-derived event is {}",
                derived_class.as_str()
            ),
        ));
    }

    // ---- the frozen control must not have developed
    let stored_frozen = stored_i128(
        document,
        &["rates", "frozen_concepts"],
        "frozen concept count",
    )?;
    if stored_frozen != 0 {
        return Err(refuse_with(
            Refusal::UncertifiedClaim,
            format!(
                "the frozen control also developed ({stored_frozen} concepts), so the recognition is not justified"
            ),
            Some(Cert::new(
                "recognition-cert/frozen-concepts",
                "concepts",
                Value::int(stored_frozen as i64),
            )),
        ));
    }
    let arm_frozen = stored_i128(
        document,
        &["arms", ARM_FROZEN_CONTROL, "frozen_concepts"],
        "frozen concept count",
    )?;
    if arm_frozen != 0 {
        return Err(refuse_with(
            Refusal::UncertifiedClaim,
            format!(
                "the frozen control also developed ({arm_frozen} concepts), so the recognition is not justified"
            ),
            Some(Cert::new(
                "recognition-cert/frozen-concepts",
                "concepts",
                Value::int(arm_frozen as i64),
            )),
        ));
    }

    // ---- the rates, compared with the re-derived ones
    let stored_trained = stored_i128(
        document,
        &["rates", "trained_concepts"],
        "trained concept count",
    )?;
    if stored_trained as usize != measured.recognition.trained_concepts {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the certificate states {stored_trained} trained concepts, but the re-derived event has {}",
                measured.recognition.trained_concepts
            ),
        ));
    }
    if stored_frozen as usize != measured.recognition.frozen_concepts {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the certificate states {stored_frozen} frozen concepts, but the re-derived control has {}",
                measured.recognition.frozen_concepts
            ),
        ));
    }
    let derived_rate = Rate::new(
        measured.concept_referential_steps as u64,
        measured.total_steps as u64,
    );
    let stored_rate_value = stored_rate(
        document,
        &["rates", "concept_referential_steps"],
        "concept-referential rate",
    )?;
    if stored_rate_value != derived_rate {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the certificate states {} concept-referential steps, but the re-derived voice has {}",
                stored_rate_value, derived_rate
            ),
        ));
    }

    // ---- the reconstitution arm: two plantings, one chain root
    let reconstitution_envelope = arm_envelope(reconstitution, ARM_RECONSTITUTION, "envelope")?;
    verify_envelope(&reconstitution_envelope, ARM_RECONSTITUTION, "PASS")?;
    let reconstitution_devices = arm_devices(&reconstitution_envelope)?;
    let planting_a = device_values(&reconstitution_devices, PLANTING_A)?;
    let planting_b = device_values(&reconstitution_devices, PLANTING_B)?;
    if planting_a != measured.root_a || planting_b != measured.root_b {
        return Err(refuse(
            Refusal::Inconsistent,
            "the certificate's plantings are not the chain roots the re-derived life produces",
        ));
    }
    let stored_root = reconstitution
        .get("root_sha256")
        .and_then(|v| v.as_str())
        .ok_or_else(|| refuse(Refusal::Malformed, "the reconstitution arm states no root"))?;
    if stored_root != receipt_ledger::digest_hex(&measured.root_a) {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the reconstitution arm states the root {stored_root}, but the re-derived life produces {}",
                receipt_ledger::digest_hex(&measured.root_a)
            ),
        ));
    }
    let stored_reconstituted = stored_bool(document, &["verdict", "reconstituted"], "verdict")?;
    if stored_reconstituted != measured.recognition.reconstituted {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the certificate states reconstituted: {stored_reconstituted}, but the re-derived event is {}",
                measured.recognition.reconstituted
            ),
        ));
    }
    let stored_voice = stored_bool(
        document,
        &["verdict", "voice_concept_referential"],
        "voice flag",
    )?;
    if stored_voice != measured.recognition.voice_concept_referential {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "the certificate states a concept-referential voice: {stored_voice}, but the re-derived event is {}",
                measured.recognition.voice_concept_referential
            ),
        ));
    }

    // ---- the frozen control arm: the control must fail to agree
    let frozen_envelope = arm_envelope(frozen, ARM_FROZEN_CONTROL, "envelope")?;
    verify_envelope(&frozen_envelope, ARM_FROZEN_CONTROL, "PASS")?;
    let frozen_devices = arm_devices(&frozen_envelope)?;
    for id in [FROZEN_A, FROZEN_B] {
        let values = device_values(&frozen_devices, id)?;
        if values != 0i64.to_le_bytes() {
            return Err(refuse(
                Refusal::Inconsistent,
                format!("the frozen control's {id} record is not the measured zero"),
            ));
        }
    }
    let control_envelope = arm_envelope(frozen, ARM_FROZEN_CONTROL, "envelope_control")?;
    verify_envelope(&control_envelope, ARM_FROZEN_CONTROL, "FAIL")?;
    let control_devices = arm_devices(&control_envelope)?;
    let control_frozen = device_values(&control_devices, FROZEN_CONTROL)?;
    let control_trained = device_values(&control_devices, DEVELOPING_MIND)?;
    if control_frozen != (measured.recognition.frozen_concepts as i64).to_le_bytes() {
        return Err(refuse(
            Refusal::Inconsistent,
            "the control's frozen record is not the re-derived frozen concept count",
        ));
    }
    if control_trained != (measured.recognition.trained_concepts as i64).to_le_bytes() {
        return Err(refuse(
            Refusal::Inconsistent,
            "the control's developing record is not the re-derived trained concept count",
        ));
    }

    // ---- the stored verdict, compared with the re-derived one
    let derived_verdict = verdict_json(
        derived_class,
        measured.recognition.reconstituted,
        measured.recognition.voice_concept_referential,
        true,
    );
    let stored_verdict = document
        .get("verdict")
        .ok_or_else(|| refuse(Refusal::Malformed, "the certificate stores no verdict"))?;
    if stored_verdict.canonical() != derived_verdict.canonical() {
        return Err(refuse(
            Refusal::Inconsistent,
            "the stored verdict differs from the re-derived verdict",
        ));
    }

    let mut notes = Vec::new();
    notes.push(format!(
        "two plantings of the {} niche produced the same chain root: {}",
        world,
        receipt_ledger::digest_hex(&measured.root_a)
    ));
    notes.push(format!(
        "the developing mind admitted {} concepts; the frozen blank control admitted {}",
        measured.recognition.trained_concepts, measured.recognition.frozen_concepts
    ));
    notes.push(format!(
        "the voice was concept-referential on {} of {} decision steps",
        measured.concept_referential_steps, measured.total_steps
    ));
    notes.push(
        "N6 cross-model voice is out of scope for this certificate and unverified".to_string(),
    );

    Ok(Derivation {
        claim_class: derived_class,
        reconstituted: measured.recognition.reconstituted,
        voice_concept_referential: measured.recognition.voice_concept_referential,
        trained_concepts: measured.recognition.trained_concepts,
        frozen_concepts: measured.recognition.frozen_concepts,
        concept_referential: derived_rate,
        control_fires: true,
        arms: vec![
            ArmDerivation {
                arm: ARM_RECONSTITUTION.to_string(),
                decision: "PASS".to_string(),
                class: "bitwise".to_string(),
                records: reconstitution_devices.len() as u64,
                distinct: distinct_digests(&reconstitution_devices),
            },
            ArmDerivation {
                arm: ARM_FROZEN_CONTROL.to_string(),
                decision: "FAIL".to_string(),
                class: "bitwise".to_string(),
                records: control_devices.len() as u64,
                distinct: distinct_digests(&control_devices),
            },
        ],
        notes,
    })
}
