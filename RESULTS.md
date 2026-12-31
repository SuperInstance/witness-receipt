# witness-receipt 0.1.0 — Stage 1 RESULTS

The recognition organ: an act is not complete until another agent **receives**
it. Stage 1: the `ActReceipt` (the actor's act, bound to its origin in the
self-biography chain), the `WitnessReceipt` (the reception, chain-bound to the
act and attested by the witness), the `SocialBiography` (acts + attached
receptions, with `verify_social`), and the `Mirror` (the actor's model of the
witness's model of it, where the witness's judgment arrives as a proposal —
accept / resist / internalize — never a command). `publish = false`.

Name check: `witness-receipt` returned **404** from the crates.io API on
2026-12-30 — the name is FREE.

## Composition (not duplication)

- `receipt-ledger 0.1.0` (by version, tarball fetched and read): the
  self-biography hash chain (`Ledger`), the `Receipt` type with its canonical
  `RCPT1` encoding, `payload_sha256`, `digest_hex`, and the family re-exports.
  The act's identity is the chain head `Ledger::push` produced — the chain is
  theirs; this crate references it, never recomputes it.
- `honest-core 0.1.2` (by version, tarball fetched and read): SHA-256
  (`Sha256::digest_parts`), `Digest`, the closed `Verdict`/`Refusal`
  vocabulary, `Cert`/`Value`, `WhereMeasured`, `Anchor`/`Outcome`.
- Zero third-party dependencies (both deps have none either; `weight-journal`
  rides in transitively via receipt-ledger, for the `Hlc` word convention).
- Constants: domain `witness-receipt/v1`, sub-domains `/attest`,
  `/mirror-propose`, `/mirror-internalize`, judgment tag `WJDG1`, export magic
  `WSBR` v1, witness-row tag `WRCPT1`.

## The witness attestation model

A witness signature is modeled as a **keyed commitment** (MAC-like):

```text
attestation = SHA256("witness-receipt/v1/attest" ‖ key ‖ len(witness_id) ‖ witness_id ‖ act_ref ‖ judgment_digest)
```

The verifier holds registered key material (`WitnessRegistry`: witness_id →
key) and recomputes. This is a shared-secret model, not a public-key
signature — see the threat model below.

## [measured] Test counts

`cargo test` (stable 1.99.1): **36 passed, 0 failed** — 6 unit + 4 golden +
5 forged + 5 negative + 6 mirror + 2 erasure + 2 determinism + 4 witnessed +
2 doctests (lib example + README example).

`cargo +1.70.0 test`: **36 passed, 0 failed** (Cargo.lock moved aside for the
run, restored byte-identical afterwards; sha256
`73d67629b5e4fae06ad270f684b01bb4004e83a14c811d7023a5d7c60a300949` before and
after).

## [measured] Kill evidence (the pre-registered criterion)

Seed scene: actor `scout`, three acts; `heron` witnesses act 0, `kestrel`
act 1; act 2 has no reception.

| scene | verdict | required |
|---|---|---|
| act 0 + valid heron reception | `Witnessed` | ✓ (witnessed.rs) |
| act 1 + valid kestrel reception | `Witnessed` | ✓ |
| act 2 alone (no reception) | `Unwitnessed` — **never Witnessed** | ✓ (negative.rs) |
| empty biography, one act | `Unwitnessed` | ✓ |
| act from a different biography (different chain head) | `Unwitnessed` | ✓ |
| reception under an unregistered key | `ForgedWitness` | ✓ |
| reception with tampered `judgment_digest` | `ForgedWitness` | ✓ |
| reception rebound to another act's `act_ref` | `ForgedWitness` at the target, `Unwitnessed` at the original | ✓ |
| unregistered witness id in the receipt | `ForgedWitness` | ✓ |
| forged reception alongside a valid one for the same act | `ForgedWitness` (taint priority) | ✓ |
| witnessed act carries both receipts (act in chain + attested reception referencing it) | ✓ | ✓ (witnessed.rs) |

**Kill criterion status: NOT triggered.** No unwitnessed act verified
`Witnessed`; no forged reception verified valid. A witnessed act carries both
receipts, asserted directly.

Verdict mapping (family vocabulary): `Witnessed` → `Accept`; `Unwitnessed` →
`CouldNotLook` (the reception the verdict needs is absent — neither pass nor
fail, never merged); `ForgedWitness` → `Refuse(UncertifiedClaim)` (the
reception claims an attestation it does not validly carry).

## [measured] Golden pins

- **biography export sha256**: `f1c46290dd921189066e3644bea65bde01933d5f617801a9b1eb6887cd9cf408`
- **heron witness row sha256**: `33927a4d40614f906301d254ba8f14b5ed3f4a5da2f6bf679510fab9a4638552`
- **verdicts**: `WITNESSED`, `WITNESSED`, `UNWITNESSED`
- **mirror trajectory** (initial self-model → propose/resist heron →
  propose/accept kestrel → propose/internalize heron):

```text
initial cc3ed5a6f735033d5f29e9f831d4920296a622a1d13e156956d9bb3cf4e871c7
propose 65927cbf99de26631b30c122d07ed21ee6355d2863422ce47fc566c017252f6d
resist cc3ed5a6f735033d5f29e9f831d4920296a622a1d13e156956d9bb3cf4e871c7
propose 57b14bae6b526d1a194ab2e747966faa2c970114907d64238abbd903ddd11979
accept 57b14bae6b526d1a194ab2e747966faa2c970114907d64238abbd903ddd11979
internalize 8c4f5817b0d7c33494ba5b362c11ba9a1ad8b129286af4b606df6f4d176a0567
```

Note the resist line: the self-model is unchanged — a pending proposal and a
resist never touch it. All pins are in `tests/golden.rs`; two-run determinism
is asserted in `tests/determinism.rs` (exports, verdicts, and trajectory
byte-identical across independent runs).

## Threat model: what witness-attestation proves and does not

**Proves:**

1. The holder of the registered witness key computed the keyed commitment
   over (`witness_id`, `act_ref`, `judgment_digest`) — key possession at
   commit time.
2. Chain-bound reception: the commitment covers the act's self-biography
   chain head, so a receipt cannot attest "an act" but *this* act, at *this*
   position of *this* biography; rebinding breaks the attestation (tested).
3. Field-level tamper detection: any change to a bound field breaks the
   recompute (every bound field is tested to change the attestation).
4. Taint priority: a forged reception for an act blocks `Witnessed` even
   alongside a valid one.
5. Verdict independence from the fact record: tampering the act's stored
   payload leaves the social verdict `Witnessed` while `verify_self` fails at
   the exact index — the testimony survives damage to the fact record
   (tested, `tests/erasure.rs`; see DISCOVERY.md).

**Does not prove:**

1. The witness's real-world identity — keys are registered out of band; the
   registry is the verifier's declaration, nothing more.
2. That the witness actually perceived or received the act — reception is
   asserted by the key holder; no attestation can evidence perception.
3. Anything after key compromise — a leaked witness key forges any reception
   for that witness.
4. Authenticity against parties holding only public material: this is a
   shared-secret (MAC-like) model; the verifier holds key material. A
   public-key scheme (ed25519 or a family equivalent) is stage 2.
5. The judgment's content is well-formed — only its digest is bound; what the
   witness weighed travels out of band.
6. Timing safety — comparison is not constant-time (this is a model, not
   production crypto).
7. That the witness is another agent: self-witnessing is not structurally
   prevented (tested as a documented limitation; recognition requires another
   agent, stage 2 must decide the policy).

## Gates

| Gate | Result |
|---|---|
| `cargo test` (stable 1.99.1) | 36/36 passed |
| `cargo +1.70.0 test` (lock moved aside, restored byte-identical, sha256 verified) | 36/36 passed |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `#![forbid(unsafe_code)]` | set |
| MSRV 1.70 (`rust-version`) | declared + tested |
| third-party deps | none (receipt-ledger + honest-core by version only) |
| publish | false |

## Assumptions

- Act identity is the self-biography chain head. Two byte-identical
  biographies therefore share act identities (they are the same chain) — by
  design, and noted in the negative tests.
- `Unwitnessed` maps to `CouldNotLook`, not `Inconclusive`: the reception the
  verdict needs is absent, which is "could not look", never a silent fail.
- Labels are `&'static str` (family convention); owned strings are stage 2.
- The judgment digest binds the verdict's wire code and payload digest; a
  refusal's certificate details are not individually bound (two refusals of
  the same kind over different payloads still differ through the payload).
- The keyed commitment uses the naive `H(key ‖ msg)` construction — adequate
  for the model, not for production crypto.

## What stage 2 needs

1. **forget-cert integration**: sealing of fact-class records by their
   subject, with cooling-off windows and counter-records; the seal recorded
   and contestable; orphan handling for witness receipts referencing erased
   heads (stage 1 already guarantees verdict independence — stage 2 adds the
   mechanism). See DISCOVERY.md.
2. **Public-key witness attestation** so verifiers hold public verification
   material instead of key material.
3. **Retraction surface for the witness** (avowal class: the witness may
   retract their own testimony), with the retraction recorded.
4. **`may_contest` as an explicit subject relation**: adversarial contest by
   others vs. clarification by the subject; contest records; a second-order
   mirror for the witness.
5. **Judgment visibility policy**: how the digest-only judgment becomes
   interpretable (out-of-band judgment carrier or re-encryptable payload) —
   without it, sealing risks becoming amendment-by-obscurity.
6. Biography decoding/persistence (`from_bytes`), anchor distribution,
   owned-string actors/actions.
7. Self-witnessing policy (structural prevention or explicit registration).
