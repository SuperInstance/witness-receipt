//! # witness-receipt
//!
//! The recognition organ: an act is not complete until another agent
//! **receives** it. The receipt chain ([`receipt-ledger`]) is a
//! self-biography — what I did. This crate adds the second receipt attached
//! to the first: not "I acted" but "I acted, and you saw me act, and your
//! seeing changed what I am allowed to be next."
//!
//! Three organs, one artifact:
//!
//! - **WITNESS** ([`WitnessReceipt`]): the reception. Another agent
//!   (`witness_id`) received the act and judged it; the reception is bound
//!   to the act by the act's self-biography chain head (`act_ref`) and
//!   attested by the witness under a witness key. The attestation is a
//!   **keyed commitment** (a MAC-like model), not a public-key signature —
//!   RESULTS.md names what it proves and does not.
//! - **Social biography** ([`SocialBiography`]): the actor's chain of acts
//!   (a `receipt_ledger::Ledger`) plus the witness receipts attached to
//!   them. [`SocialBiography::verify_social`] answers the recognition
//!   question: `Witnessed` / `Unwitnessed` (private, not social) /
//!   `ForgedWitness`, mapped onto the family `Verdict` vocabulary.
//! - **MIRROR** ([`Mirror`]): the actor's model of the witness's model of
//!   it ("I think you think I am X"). The witness's judgment arrives as a
//!   **proposal** the actor disposes of — `Accept`, `Resist`, or
//!   `Internalize` — never a command that overwrites the self-model.
//!
//! The pre-registered kill: an act with no valid witness reception verifies
//! `Unwitnessed`, never `Witnessed`; a forged reception verifies
//! `ForgedWitness`. A witnessed act carries both receipts.
//!
//! The adjudication folded in from the accountable-emergence dialectic
//! (seeds 05-linter §2/§4): a witness receipt is the **witness's avowal** —
//! this crate exposes no seal, erase, or retract surface over one; the
//! actor's only lawful relation to it is contest, through the mirror's
//! dispositions. And `verify_social` binds the act's *identity* and the
//! judgment's *digest*, never the act's payload: tampering or (stage 2)
//! erasing the fact record cannot invalidate the testimony — sealing ends a
//! record's causal activity, not its interpretability. See DISCOVERY.md.
//!
//! Composition: `receipt-ledger 0.1.0` (by version) supplies the
//! self-biography chain, the `Receipt` type, and the family re-exports;
//! `honest-core 0.1.2` (by version) supplies SHA-256, the digest type, the
//! `Verdict`/`Refusal` vocabulary, and the locus. Neither chain nor hash
//! is reimplemented here. Zero third-party dependencies.
//!
//! ```
//! use witness_receipt::{
//!     payload_sha256, Hlc, SocialBiography, SocialVerdict, Verdict, WitnessJudgment,
//!     WitnessKey, WitnessReceipt, WitnessRegistry,
//! };
//!
//! let mut bio = SocialBiography::new("scout");
//! let ts = Hlc::new(1_700_000_000_000, 0).unwrap().0;
//! let act = bio
//!     .record_act("read-sensor", payload_sha256(b"frame-0"), Verdict::Accept, ts, None)
//!     .unwrap();
//!
//! // heron receives the act and judges it
//! let key = WitnessKey::from_bytes([0x11; 32]);
//! let judgment = WitnessJudgment {
//!     verdict: Verdict::Accept,
//!     payload_digest: payload_sha256(b"heron-weighs"),
//! }; // heron weighed the act and accepted it
//! let reception = WitnessReceipt::attest("heron", act.act_ref(), &judgment, &key, ts);
//! bio.receive(reception).unwrap();
//!
//! let mut registry = WitnessRegistry::new();
//! registry.register("heron", key);
//! assert_eq!(bio.verify_social(&registry, &act), SocialVerdict::Witnessed);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod act;
pub mod biography;
pub mod mirror;
pub mod witness;

pub use act::ActReceipt;
pub use biography::{SocialBiography, SocialVerdict};
pub use mirror::{Disposition, Mirror, Proposal, ProposalRecord};
pub use witness::{WitnessError, WitnessJudgment, WitnessKey, WitnessReceipt, WitnessRegistry};

pub use receipt_ledger::{
    digest_hex, payload_sha256, Anchor, Cert, Digest, Hlc, Ledger, Outcome, PushError, Receipt,
    Refusal, Sha256, Value, Verdict, VerifyFault, WhereMeasured,
};

/// Domain separator for this crate's derivations (mirror proposals,
/// internalization bindings). Family convention: domain-separated SHA-256.
pub const DOMAIN: &[u8] = b"witness-receipt/v1";

/// Sub-domain for the witness attestation keyed commitment.
pub const ATTEST_DOMAIN: &[u8] = b"witness-receipt/v1/attest";

/// Sub-domain for the mirror's proposed-image derivation.
pub const PROPOSE_DOMAIN: &[u8] = b"witness-receipt/v1/mirror-propose";

/// Sub-domain for the internalize binding (old self-model ‖ proposed image).
pub const INTERNALIZE_DOMAIN: &[u8] = b"witness-receipt/v1/mirror-internalize";

/// Canonical-encoding tag of a [`WitnessJudgment`]'s digest binding.
pub const JUDGMENT_TAG: &[u8] = b"WJDG1";

/// Magic at the start of every exported social-biography image
/// ([`SocialBiography::to_bytes`]).
pub const MAGIC: [u8; 4] = *b"WSBR";

/// Encoding version written by [`SocialBiography::to_bytes`].
pub const VERSION: u8 = 1;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
