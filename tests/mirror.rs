//! The mirror: a witness judgment is a proposal, never a command. The
//! self-model changes only through the actor's disposition.

mod common;

use common::{seed_scene, seed_self_model};
use witness_receipt::{Digest, Disposition, Mirror};

#[test]
fn a_proposal_does_not_overwrite_the_self_model_without_a_disposition() {
    let (bio, acts, _registry) = seed_scene();
    let mut mirror = Mirror::new(seed_self_model());
    let initial = mirror.self_model();

    // heron's valid reception for act 0 proposes an image
    let reception = &bio.witnesses()[0];
    let proposal = mirror.propose(reception);
    assert_eq!(proposal.witness_id, "heron");
    assert_eq!(proposal.act_ref, acts[0].act_ref());
    // ...and the self-model is untouched: a pending proposal changes nothing
    assert_eq!(mirror.self_model(), initial);
    assert_eq!(
        mirror.pending().map(|p| p.proposed_image),
        Some(proposal.proposed_image)
    );
}

#[test]
fn resist_keeps_the_self_model() {
    let (bio, _acts, _registry) = seed_scene();
    let mut mirror = Mirror::new(seed_self_model());
    let initial = mirror.self_model();
    mirror.propose(&bio.witnesses()[0]);
    let record = mirror.disposition(Disposition::Resist).unwrap();
    assert_eq!(record.disposition, Disposition::Resist);
    assert_eq!(mirror.self_model(), initial);
    assert!(mirror.pending().is_none());
    assert_eq!(mirror.history().len(), 1);
}

#[test]
fn accept_adopts_the_proposed_image() {
    let (bio, _acts, _registry) = seed_scene();
    let mut mirror = Mirror::new(seed_self_model());
    let proposed = mirror.propose(&bio.witnesses()[0]).proposed_image;
    mirror.disposition(Disposition::Accept);
    assert_eq!(mirror.self_model(), proposed);
}

#[test]
fn internalize_binds_the_new_image_to_the_old_self_model() {
    let (bio, _acts, _registry) = seed_scene();
    let mut mirror = Mirror::new(seed_self_model());
    let before = mirror.self_model();
    let proposed = mirror.propose(&bio.witnesses()[0]).proposed_image;
    mirror.disposition(Disposition::Internalize);
    let after = mirror.self_model();
    assert_ne!(after, before);
    assert_ne!(after, proposed);
    // the binding is deterministic: old ‖ new under the internalize domain
    let expected: Digest = witness_receipt::Sha256::digest_parts(&[
        witness_receipt::INTERNALIZE_DOMAIN,
        &before,
        &proposed,
    ]);
    assert_eq!(after, expected);
}

#[test]
fn a_disposition_without_a_proposal_records_nothing() {
    let mut mirror = Mirror::new(seed_self_model());
    assert!(mirror.disposition(Disposition::Accept).is_none());
    assert!(mirror.history().is_empty());
    assert_eq!(mirror.self_model(), seed_self_model());
}

#[test]
fn dispositions_do_not_merge_the_self_model_with_another_agents_view() {
    // The mirror is the actor's model of the witness's model of it — not a
    // copy of the witness's view. Accepting a proposal changes the
    // self-model to the PROPOSED image; the witness's own judgment digest is
    // never written into the self-model.
    let (bio, _acts, _registry) = seed_scene();
    let mut mirror = Mirror::new(seed_self_model());
    let reception = &bio.witnesses()[0];
    let proposed = mirror.propose(reception).proposed_image;
    mirror.disposition(Disposition::Accept);
    assert_eq!(mirror.self_model(), proposed);
    assert_ne!(mirror.self_model(), reception.judgment_digest);
    assert_ne!(mirror.self_model(), reception.attestation);
}
