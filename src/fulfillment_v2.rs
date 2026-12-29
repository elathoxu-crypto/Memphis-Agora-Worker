//! Shared neutral fulfillment fixture contract v2. No execution authority.
//! Keep this module byte-identical in Agora and Worker until a shared crate
//! is published and reviewed. No real fulfillment is performed by either.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Shipment,
    Pickup,
    Reservation,
    DigitalDelivery,
    CustomPreparation,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    Item,
    Gram,
    Night,
    Seat,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub version: u32,
    pub merchant: String,
    pub job_id: String,
    pub order_id: String,
    pub offer_id: String,
    pub variant_id: String,
    pub offer_revision: u32,
    pub quantity: u32,
    pub unit: Measure,
    pub kind: Kind,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    ValidatedFixture,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub job: Job,
    pub outcome: Outcome,
}
fn valid_id(x: &str) -> bool {
    !x.is_empty()
        && x.len() <= 64
        && x.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}
impl Job {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.version != 2 {
            return Err("unsupported contract version");
        }
        if ![
            &self.merchant,
            &self.job_id,
            &self.order_id,
            &self.offer_id,
            &self.variant_id,
        ]
        .iter()
        .all(|s| valid_id(s))
        {
            return Err("invalid identifier");
        }
        if self.offer_revision == 0 || self.quantity == 0 {
            return Err("invalid revision or quantity");
        }
        let compatible = matches!(
            (self.kind, self.unit),
            (Kind::Shipment | Kind::Pickup, Measure::Item | Measure::Gram)
                | (Kind::Reservation, Measure::Night)
                | (Kind::DigitalDelivery, Measure::Seat | Measure::Item)
                | (Kind::CustomPreparation, Measure::Item)
        );
        if !compatible {
            return Err("incompatible fulfillment measure");
        }
        Ok(())
    }
    /// A deterministic fixture acknowledgement, NOT evidence of a delivery,
    /// booking, license, payment, stock change, or production operation.
    pub fn validate_fixture(self) -> Result<Receipt, &'static str> {
        self.validate()?;
        Ok(Receipt {
            job: self,
            outcome: Outcome::ValidatedFixture,
        })
    }
}
impl Receipt {
    pub fn matches_fixture(&self, expected: &Job) -> bool {
        expected.validate().is_ok()
            && self.job == *expected
            && self.outcome == Outcome::ValidatedFixture
    }
}
