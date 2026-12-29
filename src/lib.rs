//! Deterministic worker fixture. No network, shell, files, credentials or merchant side effects.
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    PrepareProduction,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub version: u32,
    pub tenant: String,
    pub job_id: String,
    pub order_id: String,
    pub kind: JobKind,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Prepared,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub version: u32,
    pub tenant: String,
    pub job_id: String,
    pub order_id: String,
    pub kind: JobKind,
    pub outcome: Outcome,
}
fn valid(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 64
        && v.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}
pub fn prepare(job: Job) -> Result<Receipt, &'static str> {
    if job.version != 1 {
        return Err("unsupported contract version");
    }
    if ![&job.tenant, &job.job_id, &job.order_id]
        .iter()
        .all(|id| valid(id))
    {
        return Err("invalid identifier");
    }
    Ok(Receipt {
        version: 1,
        tenant: job.tenant,
        job_id: job.job_id,
        order_id: job.order_id,
        kind: job.kind,
        outcome: Outcome::Prepared,
    })
}
pub fn run_json(input: &[u8]) -> Result<String, String> {
    if input.len() > 65_536 {
        return Err("input exceeds limit".into());
    }
    #[derive(Deserialize)]
    struct VersionHeader {
        version: u32,
    }
    let v: VersionHeader =
        serde_json::from_slice(input).map_err(|_| "invalid job JSON".to_owned())?;
    match v.version {
        1 => {
            let job: Job =
                serde_json::from_slice(input).map_err(|_| "invalid job JSON".to_owned())?;
            let receipt = prepare(job).map_err(str::to_owned)?;
            serde_json::to_string(&receipt).map_err(|_| "receipt serialization error".into())
        }
        2 => {
            let job: fulfillment_v2::Job =
                serde_json::from_slice(input).map_err(|_| "invalid neutral job JSON".to_owned())?;
            let receipt = job.validate_fixture().map_err(str::to_owned)?;
            serde_json::to_string(&receipt).map_err(|_| "receipt serialization error".into())
        }
        _ => Err("unsupported contract version".into()),
    }
}

pub mod fulfillment_v2;
