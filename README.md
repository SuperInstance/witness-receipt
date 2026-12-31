# witness-receipt

An act is not complete until another agent **receives** it.

Most systems keep a log of what an agent did — and that log is a
self-biography: "I acted." But identity is also constituted by how one is
*received*. "Tell me who your friends are and I will tell you who you are."
A log can never answer the question this crate exists for: **did anyone see
it happen, and did their seeing change what I am allowed to be next?**

`witness-receipt` attaches a second receipt to the first. Three organs:

1. **WITNESS** — a `WitnessReceipt` records a *reception*: another agent
   (`witness_id`) received a specific act and judged it. The reception is
   chain-bound to the act (it references the act's position in the actor's
   self-biography chain) and attested by the witness under a witness key.
   The attestation is a **keyed commitment** — a MAC-like construction, not
   a public-key signature. See "Honest limits" below.
2. **Social biography** — a `SocialBiography` holds the actor's chain of
   acts (a `receipt-ledger` ledger) plus the witness receipts attached to
   them. `verify_social` answers the recognition question with one of three
   verdicts:
   - `Witnessed` — a validly attested reception references the act. The act
     carries both receipts and is complete.
   - `Unwitnessed` — no reception references the act. The act is private,
     not social. Never reported as witnessed.
   - `ForgedWitness` — a reception exists that references the act but is not
     validly attested: signed under another key, by an unregistered witness,
     or with tampered fields.

   Each maps onto the family verdict vocabulary (`honest-core`): Accept /
   CouldNotLook / Refuse(UncertifiedClaim).
3. **MIRROR** — the actor's model of the witness's model of it: "I think you
   think I am X." A witness judgment arrives as a **proposal**, and the
   actor disposes of it — `Accept` (take the proposed image as given),
   `Resist` (hear it, keep the self-model), or `Internalize` (take the image
   up as one's own, binding it to the self-model it replaces). The
   self-model is never overwritten by a reception alone. That is the
   difference between a log and a mirror.

## The kill criterion

The primitive is unsound if an unwitnessed act can verify `Witnessed`, or a
forged reception can verify valid. It cannot: `verify_social` reports
`Witnessed` only when at least one reception's keyed commitment recomputes
under the registry's key for that witness, references the act's chain head,
and no competing reception for the act fails. The test suite pins this with
negative controls (act alone → `Unwitnessed`), forgery shapes (wrong key,
tampered fields, rebound reference, unknown witness → `ForgedWitness`), and
golden-pinned verdicts.

## Example

```rust
use witness_receipt::{
    payload_sha256, Hlc, SocialBiography, SocialVerdict, Verdict, WitnessJudgment,
    WitnessKey, WitnessReceipt, WitnessRegistry,
};

let mut bio = SocialBiography::new("scout");
let ts = Hlc::new(1_700_000_000_000, 0).unwrap().0;
let act = bio
    .record_act("read-sensor", payload_sha256(b"frame-0"), Verdict::Accept, ts, None)
    .unwrap();

// heron receives the act and judges it
let key = WitnessKey::from_bytes([0x11; 32]);
let judgment = WitnessJudgment {
    verdict: Verdict::Accept,
    payload_digest: payload_sha256(b"heron-weighs"),
};
let reception = WitnessReceipt::attest("heron", act.act_ref(), &judgment, &key, ts);
bio.receive(reception).unwrap();

let mut registry = WitnessRegistry::new();
registry.register("heron", key);
assert_eq!(bio.verify_social(&registry, &act), SocialVerdict::Witnessed);
```

## Composition

This crate composes the family's published building blocks and reimplements
none of them: `receipt-ledger 0.1.0` supplies the self-biography hash chain
and the `Receipt` type; `honest-core 0.1.2` supplies SHA-256, the digest
type, and the closed `Verdict`/`Refusal` vocabulary. Zero third-party
dependencies, `#![forbid(unsafe_code)]`, MSRV 1.70.

## Honest limits

- **The attestation is a model.** A keyed commitment proves that whoever
  holds the witness's key committed to (witness, act, judgment) at commit
  time. It does not prove the witness's real-world identity, that the
  witness actually perceived the act, or anything after a key compromise.
  The verifier holds registered key material (a shared-secret model); a
  public-key scheme is a stage-2 concern. RESULTS.md carries the full
  threat model.
- **Self-witnessing is not prevented.** Recognition requires another agent,
  but stage 1 does not structurally stop the actor from being their own
  witness (a documented limitation, tested as such).
- **The judgment travels as a digest.** What the witness actually weighed is
  out of band; the receipt binds its SHA-256. Interpretability of the
  testimony beyond the digest is a stage-2 question (DISCOVERY.md).
- **No seal, erase, or retract surface exists** over witness receipts — by
  design. A witness receipt is the witness's avowal; the actor's only lawful
  relation to it is contest, through the mirror's dispositions (the
  accountable-emergence adjudication). Erasure of the actor's own acts is
  `forget-cert`'s territory, and stage 1 guarantees such erasure could not
  touch the social verdict: verdicts bind the act's identity and the
  judgment's digest, never the act's payload.

See RESULTS.md for measured results and the threat model, and DISCOVERY.md
for the rights-conflict analysis and what stage 2 needs.
