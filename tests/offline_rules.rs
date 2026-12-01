//! Unit + integration tests for the offline rule engine.

use kubesage::{diagnose, rules::rules, Matcher};

#[test]
fn matcher_contains_is_case_insensitive() {
    let m = Matcher::Contains("CrashLoopBackOff".into());
    assert!(m.is_match("pod web-1 CRASHLOOPBACKOFF"));
    assert!(m.is_match("crashloopbackoff"));
    assert!(!m.is_match("ImagePullBackOff"));
}

#[test]
fn matcher_regex_works() {
    let m = Matcher::Regex(r"(?i)oom.?kill".into());
    assert!(m.is_match("container was OOMKilled"));
    assert!(m.is_match("oomkill"));
    assert!(!m.is_match("everything fine"));
}

#[test]
fn diagnose_matches_crashloopbackoff() {
    let rs = rules();
    let d = diagnose("pod x CrashLoopBackOff restarting failed container", &rs);
    assert!(!d.is_empty());
    assert_eq!(d[0].rule_id, "CRASHLOOPBACKOFF");
    assert!(d[0].confidence >= 0.9);
    assert!(!d[0].kubectl_fix.is_empty());
}

#[test]
fn diagnose_matches_imagepullbackoff() {
    let rs = rules();
    let d = diagnose(
        "Failed to pull image \"nope:latest\": ErrImagePull ImagePullBackOff",
        &rs,
    );
    assert!(d.iter().any(|x| x.rule_id == "IMAGEPULLBACKOFF"));
}

#[test]
fn diagnose_matches_oomkilled() {
    let rs = rules();
    let d = diagnose("container \"app\" terminated OOMKilled exit code 137", &rs);
    assert!(d.iter().any(|x| x.rule_id == "OOMKILLED"));
}

#[test]
fn diagnose_matches_pending_scheduling() {
    let rs = rules();
    let d = diagnose(
        "pod pending FailedScheduling 0/3 nodes are available: Insufficient memory",
        &rs,
    );
    assert!(d
        .iter()
        .any(|x| x.rule_id == "PENDING" || x.rule_id == "FAILEDSCHEDULING"));
    assert!(d.iter().any(|x| x.rule_id == "INSUFFICIENT_MEMORY"));
}

#[test]
fn diagnose_matches_rbac_forbidden() {
    let rs = rules();
    let d = diagnose("forbidden: User \"x\" cannot get resource \"pods\"", &rs);
    assert!(d.iter().any(|x| x.rule_id == "RBAC_FORBIDDEN"));
}

#[test]
fn diagnose_no_match_returns_empty() {
    let rs = rules();
    let d = diagnose("everything is totally fine, no error at all", &rs);
    assert!(d.is_empty());
}

#[test]
fn results_sorted_by_confidence_desc() {
    let rs = rules();
    let d = diagnose("CrashLoopBackOff OOMKilled", &rs);
    for w in d.windows(2) {
        assert!(w[0].confidence >= w[1].confidence);
    }
}

#[test]
fn at_least_20_builtin_rules() {
    assert!(rules().len() >= 20);
}
