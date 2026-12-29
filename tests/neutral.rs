use memphis_agora_worker::{fulfillment_v2::*, run_json};
fn fixture(k: Kind, u: Measure) -> Job {
    Job {
        version: 2,
        merchant: "fixture-merchant".into(),
        job_id: "job".into(),
        order_id: "order".into(),
        offer_id: "offer".into(),
        variant_id: "standard".into(),
        offer_revision: 1,
        quantity: 2,
        unit: u,
        kind: k,
    }
}
#[test]
fn five_industry_examples_validate_without_execution() {
    for (k, u) in [
        (Kind::Shipment, Measure::Item),
        (Kind::Pickup, Measure::Gram),
        (Kind::Reservation, Measure::Night),
        (Kind::DigitalDelivery, Measure::Seat),
        (Kind::CustomPreparation, Measure::Item),
    ] {
        let j = fixture(k, u);
        let raw = serde_json::to_vec(&j).unwrap();
        let a = run_json(&raw).unwrap();
        let r: Receipt = serde_json::from_str(&a).unwrap();
        assert!(r.matches_fixture(&j));
        assert_eq!(r.outcome, Outcome::ValidatedFixture);
        assert_eq!(a, run_json(&raw).unwrap());
    }
}
#[test]
fn rejects_mismatched_quantity_and_kind() {
    let mut j = fixture(Kind::Reservation, Measure::Item);
    assert!(run_json(&serde_json::to_vec(&j).unwrap()).is_err());
    j.unit = Measure::Night;
    j.quantity = 0;
    assert!(run_json(&serde_json::to_vec(&j).unwrap()).is_err());
}
#[test]
fn rejects_extra_fields_and_version_confusion() {
    let j = fixture(Kind::Shipment, Measure::Item);
    let mut v = serde_json::to_value(&j).unwrap();
    v["command"] = "not-a-supported-field".into();
    assert!(run_json(&serde_json::to_vec(&v).unwrap()).is_err());
    let raw = serde_json::to_string(&j).unwrap().replacen(
        "\"version\":2",
        "\"version\":1,\"version\":2",
        1,
    );
    assert!(run_json(raw.as_bytes()).is_err());
}
#[test]
fn receipt_is_exactly_bound_to_fixture_not_merely_id() {
    let j = fixture(Kind::Shipment, Measure::Item);
    let r = j.clone().validate_fixture().unwrap();
    let mut x = j.clone();
    x.offer_revision = 2;
    assert!(!r.matches_fixture(&x));
    x = j.clone();
    x.merchant = "other".into();
    assert!(!r.matches_fixture(&x));
    assert!(r.matches_fixture(&j));
}
