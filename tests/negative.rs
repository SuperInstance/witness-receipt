//! Negative controls: the pre-registered kill's first half. An act with no
//! valid witness reception verifies Unwitnessed — never Witnessed.

mod common;

use common::seed_scene;
use witness_receipt::{payload_sha256, Hlc, SocialBiography, SocialVerdict, Verdict};

#[test]
fn an_act_with_no_reception_is_unwitnessed() {
    let (bio, acts, registry) = seed_scene();
    // act 2 (announce) has no reception at all
    assert_eq!(
        bio.verify_social(&registry, &acts[2]),
        SocialVerdict::Unwitnessed
    );
    assert!(!bio.is_witnessed(&registry, &acts[2]));
}

#[test]
fn an_empty_biography_witnesses_nothing() {
    let mut bio = SocialBiography::new("scout");
    let ts = Hlc::new(1_700_000_000_000, 0).unwrap().0;
    let act = bio
        .record_act(
            "read-sensor",
            payload_sha256(b"frame-0"),
            Verdict::Accept,
            ts,
            None,
        )
        .unwrap();
    let registry = witness_receipt::WitnessRegistry::new();
    assert_eq!(
        bio.verify_social(&registry, &act),
        SocialVerdict::Unwitnessed
    );
}

#[test]
fn an_act_from_another_biography_is_never_witnessed_here() {
    let (bio_a, acts_a, registry) = seed_scene();
    // A different act: different kind and payload, so a different chain
    // head. Its identity is not in bio_a's ledger. (Note: an act from a
    // byte-identical second biography WOULD verify — same chain head means
    // it is the same act identity; act identity is the chain head.)
    let mut bio_b = SocialBiography::new("scout");
    let ts = Hlc::new(1_700_000_000_000, 5).unwrap().0;
    let foreign = bio_b
        .record_act(
            "different-act",
            payload_sha256(b"foreign-payload"),
            Verdict::Accept,
            ts,
            None,
        )
        .unwrap();
    assert_ne!(foreign.act_ref(), acts_a[0].act_ref());
    assert_eq!(
        bio_a.verify_social(&registry, &foreign),
        SocialVerdict::Unwitnessed
    );
}

#[test]
fn a_forged_receipt_for_another_act_leaves_this_act_unwitnessed() {
    let (mut bio, acts, registry) = seed_scene();
    // a forged reception aimed at act 1 (which already has a valid one)
    let forged = witness_receipt::WitnessReceipt::attest(
        "heron",
        acts[1].act_ref(),
        &witness_receipt::WitnessJudgment {
            verdict: Verdict::Accept,
            payload_digest: payload_sha256(b"forged-weighs"),
        },
        &witness_receipt::WitnessKey::from_bytes([0xaa; 32]), // wrong key
        12,
    );
    bio.receive(forged).unwrap();
    // act 2 is untouched by any of this: still unwitnessed, never witnessed
    assert_eq!(
        bio.verify_social(&registry, &acts[2]),
        SocialVerdict::Unwitnessed
    );
}

#[test]
fn an_unregistered_witness_key_makes_the_reception_forged_not_missing() {
    let (mut bio, acts, registry) = seed_scene();
    // a reception signed under a key the registry does not know
    let unknown = witness_receipt::WitnessReceipt::attest(
        "osprey",
        acts[2].act_ref(),
        &witness_receipt::WitnessJudgment {
            verdict: Verdict::Accept,
            payload_digest: payload_sha256(b"osprey-weighs"),
        },
        &witness_receipt::WitnessKey::from_bytes([0x44; 32]),
        13,
    );
    bio.receive(unknown).unwrap();
    // the reception exists but is not validly attested: forged, not absent
    assert_eq!(
        bio.verify_social(&registry, &acts[2]),
        SocialVerdict::ForgedWitness
    );
    assert!(!bio.is_witnessed(&registry, &acts[2]));
}
