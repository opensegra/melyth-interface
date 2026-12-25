use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const RING_CAPACITY: usize = 256;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Which kind of interaction a timing sample measures.")]
pub enum InteractionKind {
    Select,
    PropertiesTab,
    Workspace,
    MenuOpen,
    Key,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[schemars(
    description = "One interaction's timing in milliseconds: response, latency, the work done and the engine's share of it."
)]
pub struct InteractionRecord {
    pub response_milliseconds: f64,
    pub latency_milliseconds: f64,
    pub work_milliseconds: f64,
    pub engine_milliseconds: f64,
}

impl InteractionRecord {
    pub fn new(
        response_milliseconds: Option<f64>,
        latency_milliseconds: f64,
        work_milliseconds: f64,
        engine_milliseconds: f64,
    ) -> Self {
        InteractionRecord {
            response_milliseconds: response_milliseconds.unwrap_or(latency_milliseconds),
            latency_milliseconds,
            work_milliseconds,
            engine_milliseconds,
        }
    }

    pub fn interface_milliseconds(&self) -> f64 {
        (self.work_milliseconds - self.engine_milliseconds).max(0.0)
    }
}

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[schemars(description = "The last 256 interaction timings, oldest overwritten first.")]
pub struct InteractionRing {
    pub records: Vec<InteractionRecord>,
    pub next: usize,
}

impl InteractionRing {
    pub fn add(&mut self, record: InteractionRecord) {
        if self.records.len() < RING_CAPACITY {
            self.records.push(record);
        } else if let Some(slot) = self.records.get_mut(self.next) {
            *slot = record;
        }

        self.next = (self.next + 1) % RING_CAPACITY;
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[schemars(
    description = "Timing percentiles over a set of samples: how many, the median, 95th and 99th percentile, and the worst."
)]
pub struct InteractionPercentiles {
    pub count: usize,
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub worst: f64,
}

impl InteractionPercentiles {
    pub fn of_samples(samples: &[f64]) -> Option<Self> {
        let mut sorted = samples.to_vec();

        sorted.sort_by(f64::total_cmp);

        let worst = *sorted.last()?;
        let last_index = sorted.len() - 1;
        let rank = |fraction: f64| {
            sorted.get(((last_index as f64 * fraction).round() as usize).min(last_index)).copied().unwrap_or(worst)
        };

        Some(InteractionPercentiles { count: sorted.len(), p50: rank(0.5), p95: rank(0.95), p99: rank(0.99), worst })
    }
}
