//! Golden-pinned biography export, verdicts, witness rows, and mirror
//! trajectory. The pins are measured values; a change to any encoding or
//! derivation breaks this file.

mod common;

use common::seed_scene;
use witness_receipt::{digest_hex, payload_sha256, Disposition, Mirror};

// Filled after the first measured run (see RESULTS.md).
const GOLDEN_EXPORT_SHA256: &str =
    "f1c46290dd921189066e3644bea65bde01933d5f617801a9b1eb6887cd9cf408";
const GOLDEN_HERON_ROW_SHA256: &str =
    "33927a4d40614f906301d254ba8f14b5ed3f4a5da2f6bf679510fab9a4638552";
const GOLDEN_VERDICTS: &[&str] = &["WITNESSED", "WITNESSED", "UNWITNESSED"];

const GOLDEN_MIRROR_TRAJECTORY: &str = r#"initial cc3ed5a6f735033d5f29e9f831d4920296a622a1d13e156956d9bb3cf4e871c7
propose 65927cbf99de26631b30c122d07ed21ee6355d2863422ce47fc566c017252f6d
resist cc3ed5a6f735033d5f29e9f831d4920296a622a1d13e156956d9bb3cf4e871c7
propose 57b14bae6b526d1a194ab2e747966faa2c970114907d64238abbd903ddd11979
accept 57b14bae6b526d1a194ab2e747966faa2c970114907d64238abbd903ddd11979
internalize 8c4f5817b0d7c33494ba5b362c11ba9a1ad8b129286af4b606df6f4d176a0567"#;

#[test]
fn golden_export_image() {
    let (bio, _acts, _registry) = seed_scene();
    assert_eq!(
        digest_hex(&payload_sha256(&bio.to_bytes())),
        GOLDEN_EXPORT_SHA256
    );
}

#[test]
fn golden_witness_row() {
    let (bio, _acts, _registry) = seed_scene();
    assert_eq!(
        digest_hex(&payload_sha256(&bio.witnesses()[0].encode_vec())),
        GOLDEN_HERON_ROW_SHA256
    );
}

#[test]
fn golden_verdicts() {
    let (bio, acts, registry) = seed_scene();
    let verdicts: Vec<&str> = acts
        .iter()
        .map(|a| bio.verify_social(&registry, a).code())
        .collect();
    assert_eq!(verdicts, GOLDEN_VERDICTS);
}

#[test]
fn golden_mirror_trajectory() {
    let (bio, _acts, _registry) = seed_scene();
    let mut mirror = Mirror::new(common::seed_self_model());
    let mut lines = Vec::new();
    lines.push(format!("initial {}", digest_hex(&mirror.self_model())));
    mirror.propose(&bio.witnesses()[0]);
    lines.push(format!(
        "propose {}",
        digest_hex(&mirror.pending().unwrap().proposed_image)
    ));
    mirror.disposition(Disposition::Resist);
    lines.push(format!("resist {}", digest_hex(&mirror.self_model())));
    mirror.propose(&bio.witnesses()[1]);
    lines.push(format!(
        "propose {}",
        digest_hex(&mirror.pending().unwrap().proposed_image)
    ));
    mirror.disposition(Disposition::Accept);
    lines.push(format!("accept {}", digest_hex(&mirror.self_model())));
    mirror.propose(&bio.witnesses()[0]);
    mirror.disposition(Disposition::Internalize);
    lines.push(format!("internalize {}", digest_hex(&mirror.self_model())));
    assert_eq!(lines.join("\n"), GOLDEN_MIRROR_TRAJECTORY);
}
