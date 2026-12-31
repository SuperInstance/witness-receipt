//! The accountable-emergence fold (seeds 05-linter §2/§4): sealing or
//! tampering the FACT record ends that record's causal activity; it does not
//! touch the witness's testimony. The social verdict and the self-biography
//! verdict are independent surfaces.

mod common;

use common::seed_scene;
use witness_receipt::SocialVerdict;

#[test]
fn the_witness_verdict_survives_tampering_of_the_act_record() {
    let (mut bio, acts, registry) = seed_scene();
    // tamper act 0's stored payload in the self-biography ledger (the
    // receipt-ledger tamper convention): the fact record is damaged
    bio.ledger_mut().get_mut(0).unwrap().receipt.payload_digest =
        witness_receipt::payload_sha256(b"a-erased-payload");

    // the self-biography chain verify fails at the exact index — the fact
    // record's causal activity is broken, and that is reported
    let fault = bio.verify_self(None).expect_err("tampered ledger fails");
    assert!(format!("{fault}").contains("record 0"), "{fault}");

    // but the social verdict is untouched: the reception was bound to the
    // act's IDENTITY and the judgment's DIGEST, never the act's payload.
    // Sealing ends causal activity, not interpretability.
    assert_eq!(
        bio.verify_social(&registry, &acts[0]),
        SocialVerdict::Witnessed
    );
    assert_eq!(bio.witnesses().len(), 2);
}

#[test]
fn a_forged_reception_cannot_be_erased_by_the_actor_and_still_count() {
    // The adjudication's other half: the actor's only lawful relation to a
    // witness receipt is contest (the mirror's dispositions), never erasure.
    // This crate exposes no seal/erase/retract surface over witness receipts;
    // the fixture here can only tamper (witnesses_mut), which verify_social
    // catches as forgery — it cannot make a false reception silently absent.
    let (mut bio, acts, registry) = seed_scene();
    let mut forged = bio.witnesses()[0];
    forged.judgment_digest = witness_receipt::payload_sha256(b"tampered");
    bio.witnesses_mut()[0] = forged;
    assert_eq!(
        bio.verify_social(&registry, &acts[0]),
        SocialVerdict::ForgedWitness
    );
}
