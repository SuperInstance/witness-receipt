//! The actor's social biography: their chain of acts plus the witness
//! receipts attached to them, and the recognition verdict.

use honest_core::{Anchor, Digest, Outcome, Verdict, WhereMeasured};
use receipt_ledger::{Ledger, PushError, Receipt, VerifyFault};

use crate::act::ActReceipt;
use crate::witness::{WitnessError, WitnessReceipt, WitnessRegistry};

/// How an act stands in the social biography.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocialVerdict {
    /// A validly witness-attested reception references the act: the act is
    /// complete. It carries both receipts — the act in the self-biography
    /// chain and the reception attested by the witness.
    Witnessed,
    /// No reception references the act: the act is private, not social.
    Unwitnessed,
    /// A reception exists that references the act but is not validly
    /// witness-attested — signed under another key, by an unregistered
    /// witness, or with tampered fields. The reception is false.
    ForgedWitness,
}

impl SocialVerdict {
    /// The stable wire code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Witnessed => "WITNESSED",
            Self::Unwitnessed => "UNWITNESSED",
            Self::ForgedWitness => "FORGED-WITNESS",
        }
    }

    /// The family verdict this social verdict maps to:
    ///
    /// - `Witnessed` → `Accept` — the reception the act needed is present
    ///   and valid.
    /// - `Unwitnessed` → `CouldNotLook` — the reception the verdict needs is
    ///   absent; neither a pass nor a fail, and never merged with either.
    /// - `ForgedWitness` → `Refuse(UncertifiedClaim)` — the reception claims
    ///   an attestation it does not validly carry.
    pub const fn to_verdict(&self) -> Verdict {
        match self {
            Self::Witnessed => Verdict::Accept,
            Self::Unwitnessed => Verdict::CouldNotLook,
            Self::ForgedWitness => Verdict::refuse(receipt_ledger::Refusal::UncertifiedClaim),
        }
    }
}

impl core::fmt::Display for SocialVerdict {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.code())
    }
}

/// The actor's social biography: their chain of acts (the self-biography
/// ledger, a `receipt_ledger::Ledger`) plus the witness receipts attached to
/// them.
///
/// There is deliberately **no seal, erase, or retract surface** here. A
/// witness receipt is the witness's avowal; the actor's only lawful relation
/// to it is contest, through [`crate::Mirror`]'s dispositions (the
/// accountable-emergence adjudication, seeds 05-linter §2/§4 — see
/// DISCOVERY.md). Erasure of the actor's own acts is `forget-cert`'s
/// territory, stage 2; what stage 1 guarantees is that such erasure could not
/// touch the social verdict, because [`SocialBiography::verify_social`] binds
/// the act's identity and the judgment's digest, never the act's payload.
#[derive(Clone, Debug)]
pub struct SocialBiography {
    actor: &'static str,
    ledger: Ledger,
    acts: Vec<ActReceipt>,
    witnesses: Vec<WitnessReceipt>,
}

impl SocialBiography {
    /// A new biography for an actor, over the family's default self-biography
    /// genesis (`receipt-ledger`'s).
    pub fn new(actor: &'static str) -> Self {
        Self {
            actor,
            ledger: Ledger::new(),
            acts: Vec::new(),
            witnesses: Vec::new(),
        }
    }

    /// The actor's label.
    pub fn actor(&self) -> &'static str {
        self.actor
    }

    /// The self-biography ledger (the actor's chain of acts).
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    /// Mutable access to the self-biography ledger. Mutating a stored entry
    /// breaks the chain by design; [`SocialBiography::verify_self`] then
    /// fails at the exact index (the `receipt-ledger` tamper convention).
    pub fn ledger_mut(&mut self) -> &mut Ledger {
        &mut self.ledger
    }

    /// The acts recorded so far, in order.
    pub fn acts(&self) -> &[ActReceipt] {
        &self.acts
    }

    /// The attached witness receipts, in reception order.
    pub fn witnesses(&self) -> &[WitnessReceipt] {
        &self.witnesses
    }

    /// Mutable access to the attached witness receipts. Mutating a stored
    /// receipt breaks its attestation by design; [`SocialBiography::verify_social`]
    /// then reports it as [`SocialVerdict::ForgedWitness`] (the
    /// `receipt-ledger` tamper convention, at the social layer).
    pub fn witnesses_mut(&mut self) -> &mut [WitnessReceipt] {
        &mut self.witnesses
    }

    /// Record the actor's act and return it bound to its origin.
    pub fn record_act(
        &mut self,
        action_kind: &'static str,
        payload_digest: Digest,
        verdict: Verdict,
        timestamp_logical: u64,
        locus: Option<WhereMeasured>,
    ) -> Result<ActReceipt, PushError> {
        let origin_head = self.ledger.root();
        let receipt = Receipt::new(
            self.actor,
            action_kind,
            payload_digest,
            verdict,
            timestamp_logical,
            locus,
        );
        let head = self.ledger.push(receipt)?;
        let idx = self.ledger.len() - 1;
        let stored = self.ledger.get(idx).expect("entry just pushed").receipt;
        let act = ActReceipt {
            receipt: stored,
            origin_head,
            head,
        };
        self.acts.push(act);
        Ok(act)
    }

    /// Attach a witness receipt (a reception) to the biography. Only
    /// well-formedness is checked here; whether the attestation is valid is
    /// [`SocialBiography::verify_social`]'s job — a forged reception must be
    /// storable so that it can be caught.
    pub fn receive(&mut self, receipt: WitnessReceipt) -> Result<(), WitnessError> {
        if receipt.witness_id.is_empty() {
            return Err(WitnessError::EmptyWitnessId);
        }
        self.witnesses.push(receipt);
        Ok(())
    }

    /// Verify the self-biography chain (delegates to `receipt-ledger`:
    /// without an anchor, internal consistency only, reported as
    /// `Outcome::Unanchored`).
    pub fn verify_self(&self, anchor: Option<&Anchor>) -> Result<Outcome, VerifyFault> {
        self.ledger.verify(anchor)
    }

    /// The social verdict for an act: is it complete — received?
    ///
    /// Priority (the pre-registered kill): any reception referencing the act
    /// that fails attestation makes the verdict [`SocialVerdict::ForgedWitness`],
    /// even alongside a valid one; with no attestation failure, at least one
    /// valid reception makes it [`SocialVerdict::Witnessed`]; with no
    /// reception referencing the act, [`SocialVerdict::Unwitnessed`]. An act
    /// the biography never recorded can never be witnessed by it.
    ///
    /// The verdict depends on the act's identity (its chain head) and the
    /// receptions' attestations — never on the act's payload content. Tamper
    /// damage to the fact record is `verify_self`'s to report, separately;
    /// it cannot turn a reception false (see DISCOVERY.md).
    pub fn verify_social(&self, registry: &WitnessRegistry, act: &ActReceipt) -> SocialVerdict {
        let act_ref = act.act_ref();
        // The act must be one this biography recorded (by its chain head).
        let recorded = self.ledger.iter().any(|entry| entry.head == act_ref);
        if !recorded {
            return SocialVerdict::Unwitnessed;
        }
        let mut forged = false;
        let mut witnessed = false;
        for reception in &self.witnesses {
            if reception.act_ref != act_ref {
                continue;
            }
            match registry.key(reception.witness_id) {
                Some(key) if reception.attests_under(key) => witnessed = true,
                _ => forged = true,
            }
        }
        if forged {
            SocialVerdict::ForgedWitness
        } else if witnessed {
            SocialVerdict::Witnessed
        } else {
            SocialVerdict::Unwitnessed
        }
    }

    /// Whether a validly witness-attested reception references the act.
    pub fn is_witnessed(&self, registry: &WitnessRegistry, act: &ActReceipt) -> bool {
        matches!(self.verify_social(registry, act), SocialVerdict::Witnessed)
    }

    /// The canonical export image: magic, version, actor, the self-biography
    /// genesis digest, then the acts (row bytes ‖ origin ‖ head) and the
    /// witness receipts (row bytes). For comparison and pinning; the anchor
    /// and any witness keys stay out of band.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&crate::MAGIC);
        out.push(crate::VERSION);
        put_str(&mut out, self.actor);
        out.extend_from_slice(&self.ledger.anchor().genesis_sha256);
        out.extend_from_slice(&(self.acts.len() as u64).to_le_bytes());
        for act in &self.acts {
            let row = act.receipt.encode_vec();
            out.extend_from_slice(&(row.len() as u64).to_le_bytes());
            out.extend_from_slice(&row);
            out.extend_from_slice(&act.origin_head);
            out.extend_from_slice(&act.head);
        }
        out.extend_from_slice(&(self.witnesses.len() as u64).to_le_bytes());
        for reception in &self.witnesses {
            let row = reception.encode_vec();
            out.extend_from_slice(&(row.len() as u64).to_le_bytes());
            out.extend_from_slice(&row);
        }
        out
    }
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}
