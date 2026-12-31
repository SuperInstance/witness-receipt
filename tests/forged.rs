//! The pre-registered kill's second half: a forged witness receipt verifies
//! ForgedWitness — never Witnessed.

mod common;

use common::seed_scene;
use witness_receipt::{payload_sha256, SocialVerdict, Verdict};

#[test]
fn a_receipt_signed_under_the_wrong_key_is_forged() {
    let (mut bio, acts, registry) = seed_scene();
    // act 2 gets a reception attested under a key nobody registered
    let forged = witness_receipt::WitnessReceipt::attest(
        "heron",
        acts[2].act_ref(),
        &witness_receipt::WitnessJudgment {
            verdict: Verdict::Accept,
            payload_digest: payload_sha256(b"pretend-weighs"),
        },
        &witness_receipt::WitnessKey::from_bytes([0xbb; 32]),
        12,
    );
    bio.receive(forged).unwrap();
    assert_eq!(
        bio.verify_social(&registry, &acts[2]),
        SocialVerdict::ForgedWitness
    );
    assert!(!bio.is_witnessed(&registry, &acts[2]));
}

#[test]
fn a_tampered_reception_is_forged() {
    let (mut bio, acts, registry) = seed_scene();
    // take the valid heron reception for act 0 and tamper with its judgment
    // digest, keeping the attestation: the commitment no longer recomputes
    let mut tampered = bio.witnesses()[0];
    tampered.judgment_digest = payload_sha256(b"a-different-judgment");
    // re-attach: the biography already holds the original; swap it in place
    // through the only mutation surface the fixture needs
    bio.witnesses_mut()[0] = tampered;
    assert_eq!(
        bio.verify_social(&registry, &acts[0]),
        SocialVerdict::ForgedWitness
    );
}

#[test]
fn a_rebound_reception_is_forged() {
    let (mut bio, acts, registry) = seed_scene();
    // take the valid heron reception for act 0 and rebind it to act 1's
    // identity: the attestation covers act_ref, so the recompute fails
    let mut rebound = bio.witnesses()[0];
    rebound.act_ref = acts[1].act_ref();
    bio.witnesses_mut()[0] = rebound;
    // act 0 loses its (now missing) reception claim; act 1 gains a forged one
    assert_eq!(
        bio.verify_social(&registry, &acts[0]),
        SocialVerdict::Unwitnessed
    );
    assert_eq!(
        bio.verify_social(&registry, &acts[1]),
        SocialVerdict::ForgedWitness
    );
}

#[test]
fn a_forged_reception_taints_even_beside_a_valid_one() {
    let (mut bio, acts, registry) = seed_scene();
    // act 0 already has heron's valid reception; add a forged one for it
    let forged = witness_receipt::WitnessReceipt::attest(
        "heron",
        acts[0].act_ref(),
        &witness_receipt::WitnessJudgment {
            verdict: Verdict::Accept,
            payload_digest: payload_sha256(b"second-hand-weighs"),
        },
        &witness_receipt::WitnessKey::from_bytes([0xcc; 32]),
        13,
    );
    bio.receive(forged).unwrap();
    // the kill: a forged reception present for this act => ForgedWitness,
    // never Witnessed
    assert_eq!(
        bio.verify_social(&registry, &acts[0]),
        SocialVerdict::ForgedWitness
    );
}

#[test]
fn a_forged_reception_can_never_verify_witnessed() {
    // the kill, stated directly: across every forgery shape above, no act
    // with a forged reception ever verifies Witnessed
    let (mut bio, acts, registry) = seed_scene();
    let forged = witness_receipt::WitnessReceipt::attest(
        "kestrel",
        acts[2].act_ref(),
        &witness_receipt::WitnessJudgment {
            verdict: Verdict::CouldNotLook,
            payload_digest: payload_sha256(b"forged-2"),
        },
        &common::kestrel_key(),
        14,
    );
    // attested under the real kestrel key — but for an act kestrel never
    // received in this scene... which is exactly what attestation proves:
    // this key committed to THIS act_ref. It verifies.
    bio.receive(forged).unwrap();
    assert_eq!(
        bio.verify_social(&registry, &acts[2]),
        SocialVerdict::Witnessed
    );
    // Now forge it: same receipt, tampered judgment digest.
    let mut forged2 = bio.witnesses()[2];
    forged2.judgment_digest = payload_sha256(b"forged-2-tampered");
    bio.witnesses_mut()[2] = forged2;
    assert_eq!(
        bio.verify_social(&registry, &acts[2]),
        SocialVerdict::ForgedWitness
    );
    assert_ne!(
        bio.verify_social(&registry, &acts[2]),
        SocialVerdict::Witnessed
    );
}
