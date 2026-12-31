#![allow(dead_code)]
//! Shared seed fixtures for the integration tests: one actor, three acts,
//! two witnesses, one unwitnessed act — the recognition question in miniature.

use witness_receipt::{
    payload_sha256, ActReceipt, Cert, Hlc, Mirror, Refusal, SocialBiography, Value, Verdict,
    WhereMeasured, WitnessJudgment, WitnessKey, WitnessReceipt, WitnessRegistry,
};

/// Fixed physical time for the seed run: 1700000000000 ms.
pub fn ts(logical: u16) -> u64 {
    Hlc::new(1_700_000_000_000, logical).unwrap().0
}

/// Fixed witness keys — test fixtures only; real keys are registered out of
/// band (see the threat model in RESULTS.md).
pub fn heron_key() -> WitnessKey {
    WitnessKey::from_bytes([0x11; 32])
}
pub fn kestrel_key() -> WitnessKey {
    WitnessKey::from_bytes([0x22; 32])
}

/// The fixed seed scene: scout acts three times; heron witnesses the first
/// act, kestrel the second; the third act has no reception at all.
pub fn seed_scene() -> (SocialBiography, Vec<ActReceipt>, WitnessRegistry) {
    let mut bio = SocialBiography::new("scout");
    let a0 = bio
        .record_act(
            "read-sensor",
            payload_sha256(b"sensor-frame-0"),
            Verdict::Accept,
            ts(0),
            Some(WhereMeasured::channel_only(2)),
        )
        .unwrap();
    let a1 = bio
        .record_act(
            "store-cache",
            payload_sha256(b"cache-blob-1"),
            Verdict::refuse_with(
                Refusal::Budget,
                Cert::new("budget", "headroom", Value::int(512)),
            ),
            ts(1),
            None,
        )
        .unwrap();
    let a2 = bio
        .record_act(
            "announce",
            payload_sha256(b"announcement-2"),
            Verdict::Accept,
            ts(2),
            None,
        )
        .unwrap();

    // heron receives act 0 and judges it
    let j0 = WitnessJudgment {
        verdict: Verdict::Accept,
        payload_digest: payload_sha256(b"heron-weighs-frame-0"),
    };
    let w0 = WitnessReceipt::attest("heron", a0.act_ref(), &j0, &heron_key(), ts(10));
    bio.receive(w0).unwrap();

    // kestrel receives act 1 and judges it
    let j1 = WitnessJudgment {
        verdict: Verdict::refuse(Refusal::Malformed),
        payload_digest: payload_sha256(b"kestrel-weighs-blob-1"),
    };
    let w1 = WitnessReceipt::attest("kestrel", a1.act_ref(), &j1, &kestrel_key(), ts(11));
    bio.receive(w1).unwrap();

    // act 2: no reception — private, not social

    let mut registry = WitnessRegistry::new();
    registry.register("heron", heron_key());
    registry.register("kestrel", kestrel_key());
    (bio, vec![a0, a1, a2], registry)
}

/// The actor's initial self-model (a fixed digest).
pub fn seed_self_model() -> [u8; 32] {
    payload_sha256(b"scout-self-model-0")
}

/// The seed mirror.
pub fn seed_mirror() -> Mirror {
    Mirror::new(seed_self_model())
}
