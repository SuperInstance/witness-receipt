//! Two runs of the same seed scene produce the same bytes, the same
//! verdicts, and the same mirror trajectory.

mod common;

use common::seed_scene;
use witness_receipt::{digest_hex, payload_sha256, Disposition, Mirror};

fn run_once() -> (String, Vec<String>, String) {
    let (bio, acts, registry) = seed_scene();
    let export = digest_hex(&payload_sha256(&bio.to_bytes()));
    let verdicts = acts
        .iter()
        .map(|a| bio.verify_social(&registry, a).code().to_string())
        .collect();

    let mut mirror = Mirror::new(common::seed_self_model());
    let mut trajectory = Vec::new();
    trajectory.push(format!("initial {}", digest_hex(&mirror.self_model())));
    // heron's reception: propose, resist
    mirror.propose(&bio.witnesses()[0]);
    trajectory.push(format!(
        "propose {}",
        digest_hex(&mirror.pending().unwrap().proposed_image)
    ));
    mirror.disposition(Disposition::Resist);
    trajectory.push(format!("resist {}", digest_hex(&mirror.self_model())));
    // kestrel's reception: propose, accept
    mirror.propose(&bio.witnesses()[1]);
    trajectory.push(format!(
        "propose {}",
        digest_hex(&mirror.pending().unwrap().proposed_image)
    ));
    mirror.disposition(Disposition::Accept);
    trajectory.push(format!("accept {}", digest_hex(&mirror.self_model())));
    // heron's reception again: propose, internalize
    mirror.propose(&bio.witnesses()[0]);
    mirror.disposition(Disposition::Internalize);
    trajectory.push(format!("internalize {}", digest_hex(&mirror.self_model())));

    (export, verdicts, trajectory.join("\n"))
}

#[test]
fn two_runs_are_identical() {
    let (export_a, verdicts_a, trajectory_a) = run_once();
    let (export_b, verdicts_b, trajectory_b) = run_once();
    assert_eq!(export_a, export_b);
    assert_eq!(verdicts_a, verdicts_b);
    assert_eq!(verdicts_a, vec!["WITNESSED", "WITNESSED", "UNWITNESSED"]);
    assert_eq!(trajectory_a, trajectory_b);
}

#[test]
fn receipt_encoding_is_deterministic_across_runs() {
    let row_a = seed_scene().0.witnesses()[0].encode_vec();
    let row_b = seed_scene().0.witnesses()[0].encode_vec();
    assert_eq!(row_a, row_b);
}
