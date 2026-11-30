//! The operator's scripts under deploy/k8s/ops, run against stubbed docker and kubectl (no registry, no
//! cluster): each script's test lives beside it in `deploy/k8s/ops/tests`.

fn run(test: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../deploy/k8s/ops/tests").join(test);
    let out = std::process::Command::new("bash").arg(&path).output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{}\n{said}\n{}", path.display(), String::from_utf8_lossy(&out.stderr));
    assert!(said.contains("all passed"), "{said}");
}

/// 2026-11-26: `apply-core.sh` applies 20-core.yaml with the running core image in place of its placeholder,
/// and refuses, applying nothing, while a placeholder would remain (the raw apply took core down 20 minutes).
// Origin (real failure): 2026-11-26: the raw apply of 20-core.yaml with its placeholder took core down 20 minutes
#[test]
fn apply_core() {
    run("apply-core.sh");
}

/// 2026-11-25: `release.sh` step 11 no longer stops on a kind whose work was cancelled before a pod claimed it
/// (the re-run watch's cancelled REFCHECK jobs), and still stops on one claimable with no claim.
// Origin (real failure): 2026-11-25: release.sh step 11 stopped on the re-run watch's cancelled REFCHECK jobs
#[test]
fn release_verify() {
    run("release-verify.sh");
}
