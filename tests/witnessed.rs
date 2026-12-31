//! A witnessed act carries both receipts: the act in the self-biography
//! chain and the validly attested reception referencing it.

mod common;

use common::seed_scene;
use witness_receipt::{SocialVerdict, Verdict};

#[test]
fn act_plus_witness_is_witnessed() {
    let (bio, acts, registry) = seed_scene();
    assert_eq!(
        bio.verify_social(&registry, &acts[0]),
        SocialVerdict::Witnessed
    );
    assert_eq!(
        bio.verify_social(&registry, &acts[1]),
        SocialVerdict::Witnessed
    );
    assert!(bio.is_witnessed(&registry, &acts[0]));
    assert!(bio.is_witnessed(&registry, &acts[1]));
}

#[test]
fn a_witnessed_act_carries_both_receipts() {
    let (bio, acts, registry) = seed_scene();
    let act = &acts[0];
    // receipt one: the act, in the self-biography chain, at its seq
    let entry = bio
        .ledger()
        .iter()
        .find(|e| e.head == act.act_ref())
        .expect("act is in the self-biography chain");
    assert_eq!(entry.receipt.seq, 0);
    // receipt two: the reception, attested by the witness, referencing the act
    let reception = bio
        .witnesses()
        .iter()
        .find(|r| r.act_ref == act.act_ref())
        .expect("reception references the act");
    assert_eq!(reception.witness_id, "heron");
    assert!(reception.attests_under(&common::heron_key()));
    // and the social verdict says so
    assert_eq!(bio.verify_social(&registry, act), SocialVerdict::Witnessed);
}

#[test]
fn social_verdicts_map_to_the_family_verdict_vocabulary() {
    assert_eq!(SocialVerdict::Witnessed.to_verdict(), Verdict::Accept);
    assert_eq!(
        SocialVerdict::Unwitnessed.to_verdict(),
        Verdict::CouldNotLook
    );
    assert_eq!(
        SocialVerdict::ForgedWitness.to_verdict(),
        Verdict::refuse(witness_receipt::Refusal::UncertifiedClaim)
    );
    assert_eq!(SocialVerdict::Witnessed.code(), "WITNESSED");
    assert_eq!(SocialVerdict::Unwitnessed.code(), "UNWITNESSED");
    assert_eq!(SocialVerdict::ForgedWitness.code(), "FORGED-WITNESS");
}

#[test]
fn self_witnessing_is_not_prevented_in_stage1() {
    // Documented limitation (RESULTS.md threat model): recognition requires
    // another agent, but stage 1 does not structurally prevent the actor
    // from being their own witness. The attestation still has to be valid.
    let (mut bio, acts, mut registry) = seed_scene();
    let judgment = witness_receipt::WitnessJudgment {
        verdict: Verdict::Accept,
        payload_digest: witness_receipt::payload_sha256(b"scout-watches-scout"),
    };
    let own_key = witness_receipt::WitnessKey::from_bytes([0x33; 32]);
    let reception =
        witness_receipt::WitnessReceipt::attest("scout", acts[2].act_ref(), &judgment, &own_key, 9);
    bio.receive(reception).unwrap();
    registry.register("scout", own_key);
    // validly attested, so witnessed — the limitation is that it *can* be,
    // not that verification fails
    assert_eq!(
        bio.verify_social(&registry, &acts[2]),
        SocialVerdict::Witnessed
    );
}
