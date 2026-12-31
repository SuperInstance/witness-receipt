# witness-receipt — DISCOVERY: the rights conflict (witness receipts vs. erasure)

Seed: `seeds-accountable-emergence/05-linter.md` §2 (rights need subjects;
sealed records are still contestable) and §4 (`may_forget` vs. others'
witness records). This is an ideation record, not a directive followed: the
small consequences are folded into stage 1; the rest is stage 2 material.

## The question

Can agent A seal/erase the record of B's witnessed testimony about A's act?

- If **yes**: the right-to-be-forgotten eats accountability — B's witness
  record disappears and the case law loses its precedent.
- If **no**: A's right is hollow.

The dialectic's adjudication (§4) routes the conflict through **authorship**:
fact-class records are sealable by their *subject* (with a cooling-off window
for counter-records, the seal itself recorded and contestable); avowal-class
records are sealable unilaterally by their *author*; **sealing touches others'
records: forbidden — B's witness receipt is B's avowal; A cannot seal it,
only contest it.** And §2: contestability must survive sealing, or sealing
becomes stealth amendment-by-obscurity — sealing ends a record's *causal
activity*, not its *interpretability*. A right needs a *subject*:
`may_contest(Ag, R)` is a relation; contest by the subject is clarification,
contest by others is the adversarial case.

## What stage 1 encodes (the minimal adjudication)

1. **The witness receipt is the witness's avowal — encoded as the absence of
   a surface.** `SocialBiography` exposes no seal, erase, or retract operation
   over witness receipts. The actor's only lawful relation to a reception is
   contest, and the crate's contest relation is exactly the mirror's
   dispositions: `Accept` / `Resist` / `Internalize` — the subject's
   clarification of "I think you think I am X", recorded in the mirror's
   history. The self-model is never overwritten by a reception alone, which
   is the same guarantee the dialectic wants from contestability: the
   subject's response to a judgment is an act, not an erasure.
2. **The social verdict cannot be invalidated by damage to the fact record.
   ** `verify_social` binds the act's *identity* (its self-biography chain
   head) and the judgment's *digest* — never the act's payload. Tampering
   (stage 1's stand-in for erasure) the act record fails `verify_self` at the
   exact index — the fact record's causal activity is broken, and that is
   reported — while the social verdict stays `Witnessed` (tested,
   `tests/erasure.rs`). Sealing ends causal activity, not interpretability:
   the two verdict surfaces are independent by construction.
3. **The witness retains a contestable interpretation after erasure.** The
   mirror's proposed image is derived from the reception
   (`witness_id ‖ act_ref ‖ judgment_digest`), never from the fact's content.
   "I think you think I am X" therefore survives any later erasure of the
   act: the second-order perspective was never carried by the fact record.

## What stage 1 deliberately does NOT encode

- No sealed-marker, no cooling-off window, no counter-record append: stage 1
  has no erasure mechanism at all (that is forget-cert's), so the adjudication
  is encoded as independence + absence-of-surface, not as policy machinery.
- No adversarial contest: dispositions are the *subject's* relation only.
  Another agent contesting a witness's judgment (the adversarial case of §2)
  has no record shape here yet.
- No retraction surface for the witness: the witness (author of the avowal)
  *should* be able to retract their own testimony (avowal class), but stage 1
  gives no surface — noted, not built.

## Open questions for stage 2

1. **Orphan handling.** After the subject erases an act (forget-cert), the
   witness receipt references an erased chain head. Should the biography render
   the act as "sealed — reception survives"? What does the export image show —
   the sealed fact's digest, or a tombstone? The seal itself must be recorded
   and contestable (§4), which means the biography needs a record shape for
   it.
2. **Cooling-off windows.** During a seal, counter-records (other witnesses'
   receptions, contest records) may still be appended. Stage 1 has no
   time-window primitive for this beyond the `Hlc` word; the window policy is
   the erasure side's to define.
3. **`may_contest(Ag, R)` as a relation.** Stage 1's dispositions cover the
   subject's clarification. Stage 2 needs: contest records with their own
   authorship (who contests what, when), and a mirror for the *witness* — the
   witness's model of how their testimony is being received (the dialectic's
   adversarial case, mirrored one order up).
4. **Interpretability of the judgment.** The judgment travels as a digest;
   its content is out of band. If the fact is sealed and the judgment is only
   a digest, the testimony is interpretable only by its digest — exactly the
   amendment-by-obscurity risk §2 warns about. Stage 2 must give the judgment
   a contestable carrier: an out-of-band judgment document bound by its
   digest, or a payload that survives the fact's seal under a named policy.
5. **The minimal adjudication principle, stated for the record:**
   *authorship routes sealing; independence protects testimony; contest is the
   subject's relation to what is said about them, and never a delete.* Stage 1
   encodes it as (1) absence of surface over others' avowals, (2) verdict
   independence from fact-record integrity, (3) dispositions as the subject's
   recorded response. The full mechanism — sealed markers, windows,
   counter-records, contest records, retraction — is stage 2.
