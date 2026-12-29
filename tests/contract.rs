use memphis_agora_worker::{Outcome, Receipt, run_json};
const JOB: &[u8] =
    br#"{"version":1,"tenant":"a","job_id":"O","order_id":"O","kind":"prepare_production"}"#;
#[test]
fn deterministic_result() {
    let a = run_json(JOB).unwrap();
    assert_eq!(a, run_json(JOB).unwrap());
    let r: Receipt = serde_json::from_str(&a).unwrap();
    assert_eq!(r.outcome, Outcome::Prepared);
    assert_eq!(r.tenant, "a");
    assert_eq!(r.order_id, "O");
}
#[test]
fn invalid_json() {
    assert!(run_json(b"{}").is_err());
}
#[test]
fn unknown_kind() {
    assert!(
        run_json(br#"{"version":1,"tenant":"a","job_id":"O","order_id":"O","kind":"other"}"#)
            .is_err()
    );
}
#[test]
fn unknown_version() {
    assert!(run_json(br#"{"version":2,"tenant":"a","job_id":"O","order_id":"O","kind":"prepare_production"}"#).is_err());
}
#[test]
fn unknown_fields() {
    assert!(run_json(br#"{"version":1,"tenant":"a","job_id":"O","order_id":"O","kind":"prepare_production","extra":"ignored?"}"#).is_err());
}
#[test]
fn oversized() {
    assert!(run_json(&vec![b' '; 65537]).is_err());
}
#[test]
fn invalid_identifier() {
    assert!(run_json(br#"{"version":1,"tenant":"a","job_id":"bad id","order_id":"O","kind":"prepare_production"}"#).is_err());
}
