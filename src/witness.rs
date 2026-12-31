//! The reception: a witness-signed receipt attached to the actor's social
//! biography, plus the witness key model and the verifier's registry.

use honest_core::{Digest, Sha256, Verdict};

/// A witness's signing key: 32 secret bytes.
///
/// Stage 1 models the witness's signature as a **keyed commitment** — a
/// MAC-like construction over the receipt's bound fields — not a public-key
/// signature. The verifier holds the registered key material to recompute
/// the commitment; see the threat model in RESULTS.md for what this proves
/// and does not. Keys are registered out of band; this crate neither
/// generates nor stores them beyond what a verifier declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WitnessKey([u8; 32]);

impl WitnessKey {
    /// From fixed bytes.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The raw bytes.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// The witness keys a verifier holds, by witness id.
///
/// Registration is out of band: a verifier declares which key belongs to
/// which witness, and [`crate::SocialBiography::verify_social`] checks every
/// reception against it.
#[derive(Clone, Debug, Default)]
pub struct WitnessRegistry {
    entries: Vec<(&'static str, WitnessKey)>,
}

impl WitnessRegistry {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a witness's key under its id. A later registration under the
    /// same id replaces the earlier one: the verifier's declaration wins.
    pub fn register(&mut self, witness_id: &'static str, key: WitnessKey) {
        match self.entries.iter_mut().find(|(id, _)| *id == witness_id) {
            Some(slot) => slot.1 = key,
            None => self.entries.push((witness_id, key)),
        }
    }

    /// The key registered for a witness id.
    pub fn key(&self, witness_id: &str) -> Option<&WitnessKey> {
        self.entries
            .iter()
            .find(|(id, _)| *id == witness_id)
            .map(|(_, key)| key)
    }
}

/// The witness's judgment of the act it received: a verdict from the family
/// vocabulary plus the digest of whatever the witness weighed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WitnessJudgment {
    /// The family verdict the judgment carries.
    pub verdict: Verdict,
    /// SHA-256 of the payload the witness weighed.
    pub payload_digest: Digest,
}

impl WitnessJudgment {
    /// The judgment's canonical digest: binds the verdict's stable wire code
    /// and the weighed payload. (Stage 1 limitation: a refusal's certificate
    /// details are not individually bound — two refusals of the same kind
    /// over different payloads still differ through `payload_digest`; see
    /// RESULTS.md.)
    pub fn digest(&self) -> Digest {
        Sha256::digest_parts(&[
            crate::JUDGMENT_TAG,
            self.verdict.code().as_bytes(),
            &self.payload_digest,
        ])
    }
}

/// Why attaching a reception was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessError {
    /// The witness id was empty.
    EmptyWitnessId,
}

impl core::fmt::Display for WitnessError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::EmptyWitnessId => f.write_str("witness id is empty"),
        }
    }
}

impl std::error::Error for WitnessError {}

/// The reception: another agent received the act and judged it.
///
/// Attached to the actor's social biography, chain-bound to the act by
/// `act_ref` (the act's self-biography chain head). The witness's attestation
/// is a **keyed commitment** under the witness's key over
/// (`witness_id`, `act_ref`, `judgment_digest`) — see [`WitnessKey`] and the
/// threat model in RESULTS.md.
///
/// Canonical encoding (version tag `WRCPT1`, length-prefixed UTF-8,
/// little-endian integers, no floats — the family's certificate-row
/// conventions):
///
/// ```text
/// "WRCPT1"
/// witness_id        u32 len ‖ UTF-8 bytes (non-empty)
/// act_ref           32 bytes
/// judgment_digest   32 bytes
/// timestamp_logical u64 LE   (weight-journal Hlc word)
/// attestation       32 bytes
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WitnessReceipt {
    /// Who received (a stable label; non-empty).
    pub witness_id: &'static str,
    /// The act's identity digest (its self-biography chain head): the
    /// chain-bound reference to the received act.
    pub act_ref: Digest,
    /// The digest of the witness's judgment (see [`WitnessJudgment::digest`]).
    pub judgment_digest: Digest,
    /// When the reception happened: a weight-journal `Hlc` word.
    pub timestamp_logical: u64,
    /// The witness's attestation: the keyed commitment under the witness's
    /// key over (`witness_id`, `act_ref`, `judgment_digest`).
    pub attestation: Digest,
}

impl WitnessReceipt {
    /// The witness signs a reception: a keyed commitment under the witness's
    /// key over (`witness_id`, `act_ref`, the judgment's digest).
    pub fn attest(
        witness_id: &'static str,
        act_ref: Digest,
        judgment: &WitnessJudgment,
        key: &WitnessKey,
        timestamp_logical: u64,
    ) -> Self {
        let judgment_digest = judgment.digest();
        let attestation = attestation(key, witness_id, &act_ref, &judgment_digest);
        Self {
            witness_id,
            act_ref,
            judgment_digest,
            timestamp_logical,
            attestation,
        }
    }

    /// The receipt's canonical row bytes.
    pub fn encode_vec(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(6 + 4 + self.witness_id.len() + 32 + 32 + 8 + 32);
        out.extend_from_slice(b"WRCPT1");
        put_str(&mut out, self.witness_id);
        out.extend_from_slice(&self.act_ref);
        out.extend_from_slice(&self.judgment_digest);
        out.extend_from_slice(&self.timestamp_logical.to_le_bytes());
        out.extend_from_slice(&self.attestation);
        out
    }

    /// Whether the attestation recomputes correctly under `key`. This is the
    /// whole of stage-1 attestation checking: a receipt whose fields were
    /// tampered with, rebound to another act, or signed under another key
    /// fails here.
    pub fn attests_under(&self, key: &WitnessKey) -> bool {
        self.attestation == attestation(key, self.witness_id, &self.act_ref, &self.judgment_digest)
    }
}

/// The keyed commitment: SHA-256 over the attestation sub-domain, the
/// witness's key bytes, and the length-prefixed bound fields.
fn attestation(
    key: &WitnessKey,
    witness_id: &str,
    act_ref: &Digest,
    judgment_digest: &Digest,
) -> Digest {
    let len = (witness_id.len() as u32).to_le_bytes();
    Sha256::digest_parts(&[
        crate::ATTEST_DOMAIN,
        key.as_bytes(),
        &len,
        witness_id.as_bytes(),
        act_ref,
        judgment_digest,
    ])
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use receipt_ledger::payload_sha256;

    fn judgment() -> WitnessJudgment {
        WitnessJudgment {
            verdict: Verdict::Accept,
            payload_digest: payload_sha256(b"weighed"),
        }
    }

    fn receipt() -> WitnessReceipt {
        WitnessReceipt::attest(
            "heron",
            payload_sha256(b"act"),
            &judgment(),
            &WitnessKey::from_bytes([0x11; 32]),
            7,
        )
    }

    #[test]
    fn attestation_is_deterministic_and_key_bound() {
        let r = receipt();
        let key = WitnessKey::from_bytes([0x11; 32]);
        assert!(r.attests_under(&key));
        assert!(!r.attests_under(&WitnessKey::from_bytes([0x22; 32])));
    }

    #[test]
    fn every_bound_field_changes_the_attestation() {
        let key = WitnessKey::from_bytes([0x11; 32]);
        let base = receipt();
        let mut tampered = base;
        tampered.judgment_digest = [0u8; 32];
        assert!(!tampered.attests_under(&key));
        let mut tampered = base;
        tampered.act_ref = [0u8; 32];
        assert!(!tampered.attests_under(&key));
        let mut tampered = base;
        tampered.witness_id = "other";
        assert!(!tampered.attests_under(&key));
    }

    #[test]
    fn judgment_digest_binds_verdict_and_payload() {
        let a = WitnessJudgment {
            verdict: Verdict::Accept,
            payload_digest: payload_sha256(b"one"),
        };
        let b = WitnessJudgment {
            verdict: Verdict::refuse(receipt_ledger::Refusal::Malformed),
            payload_digest: payload_sha256(b"one"),
        };
        let c = WitnessJudgment {
            verdict: Verdict::Accept,
            payload_digest: payload_sha256(b"two"),
        };
        assert_ne!(a.digest(), b.digest());
        assert_ne!(a.digest(), c.digest());
        assert_eq!(a.digest(), a.digest());
    }

    #[test]
    fn row_encoding_starts_with_tag_and_is_deterministic() {
        let r = receipt();
        assert_eq!(&r.encode_vec()[..6], b"WRCPT1");
        assert_eq!(r.encode_vec(), r.encode_vec());
    }
}
