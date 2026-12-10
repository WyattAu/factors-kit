//! Factor and macro rate series: Fama-French daily factors and FRED
//! rates as estate.data envelopes, with window alignment.
//!
//! # Representation policy (N-01)
//!
//! Factor and rate values arrive as percent (e.g. `0.09` = 0.09%).
//! They are stored as **basis points in i64** (`BP_SCALE = 10_000`:
//! 0.09% → 9 bp) — integer storage on the money-adjacent path,
//! exact for two-decimal percent inputs.
//!
//! # Alignment
//!
//! [`FactorSeries::aligned_rates`] joins factor series with a rate
//! series over shared dates — the input A-03 (factor regression)
//! needs.

#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

/// Basis-point scale: percent values × 100, stored as i64.
pub const BP_SCALE: i64 = 10_000;

/// Date tag: `YYYYMMDD` integer (the Fama-French native form).
pub type DateKey = i64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactorsError {
    Empty,
    /// A date appears twice in one series.
    DuplicateDate(DateKey),
    /// A missing-value marker (-99.99 / -999) survived ingest.
    MissingMarker { date: DateKey, field: &'static str },
}

impl fmt::Display for FactorsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "empty series"),
            Self::DuplicateDate(d) => write!(f, "duplicate date {d}"),
            Self::MissingMarker { date, field } => {
                write!(f, "missing-value marker in {field} at {date}")
            }
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for FactorsError {}

#[cfg(feature = "json")]
mod json_codec {
    use super::{FactorDay, FactorSeries, FactorsError, RateSeries, BP_SCALE};
    use alloc::string::String;
    use alloc::vec::Vec;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize)]
    struct Env {
        fmt: String,
        ver: u32,
        kind: String,
        updatedAt: String,
        data: serde_json::Value,
    }

    /// Parse any quant.factors.v1 / quant.rates.v1 envelope into a
    /// validated series. The envelope name becomes the series name.
    ///
    /// # Errors
    /// Returns [`FactorsError`] on invariant violations; string errors
    /// on unknown kinds or malformed JSON.
    pub fn from_envelope_str(s: &str) -> Result<Series, String> {
        let env: Env = serde_json::from_str(s).map_err(|e| e.to_string())?;
        match env.kind.as_str() {
            "quant.factors.v1" => {
                let days: Vec<FactorDay> = serde_json::from_value(env.data["days"].clone())
                    .map_err(|e| e.to_string())?;
                let series = FactorSeries::new(&env.data["name"].as_str().unwrap_or("factors"), days)
                    .map_err(|e| e.to_string())?;
                Ok(Series::Factors(series))
            }
            "quant.rates.v1" => {
                let pts: Vec<(i64, i64)> = serde_json::from_value(env.data["points"].clone())
                    .map_err(|e| e.to_string())?;
                let series = RateSeries::new(&env.data["name"].as_str().unwrap_or("rates"), pts)
                    .map_err(|e| e.to_string())?;
                Ok(Series::Rates(series))
            }
            other => Err(alloc::format!("unknown kind {other}")),
        }
    }

    /// A validated series of either kind.
    #[derive(Debug)]
    pub enum Series {
        Factors(FactorSeries),
        Rates(RateSeries),
    }

    /// Percent -> basis points (exact for two-decimal percent inputs).
    #[must_use]
    pub fn pct_to_bp(percent: f64) -> i64 {
        (percent * BP_SCALE as f64 / 100.0).round() as i64
    }
}

#[cfg(feature = "json")]
pub use json_codec::{from_envelope_str, pct_to_bp, Series};


/// One daily factor observation, all fields in basis points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct FactorDay {
    pub date: DateKey,
    /// Market excess return (Mkt-RF).
    pub mkt_rf: i64,
    /// Size (SMB).
    pub smb: i64,
    /// Value (HML).
    pub hml: i64,
    /// Risk-free daily simple rate (RF).
    pub rf: i64,
}

/// A validated daily factor series, ascending by date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactorSeries {
    pub name: String,
    days: Vec<FactorDay>,
}

impl FactorSeries {
    /// Construct and validate (ascending dates, no duplicates).
    ///
    /// # Errors
    /// [`FactorsError::Empty`] on empty input;
    /// [`FactorsError::DuplicateDate`] on repeated dates.
    pub fn new(name: &str, days: Vec<FactorDay>) -> Result<Self, FactorsError> {
        if days.is_empty() {
            return Err(FactorsError::Empty);
        }
        let mut prev: Option<DateKey> = None;
        for d in &days {
            if let Some(p) = prev {
                if d.date <= p {
                    return Err(FactorsError::DuplicateDate(d.date));
                }
            }
            prev = Some(d.date);
        }
        Ok(Self { name: name.to_string(), days })
    }

    #[must_use]
    pub fn days(&self) -> &[FactorDay] {
        &self.days
    }

    #[must_use]
    pub fn start(&self) -> DateKey {
        self.days[0].date
    }

    #[must_use]
    pub fn end(&self) -> DateKey {
        self.days[self.days.len() - 1].date
    }

    /// Restrict to `[from, to]` (inclusive, YYYYMMDD keys).
    #[must_use]
    pub fn window(&self, from: DateKey, to: DateKey) -> FactorSeries {
        let days: Vec<FactorDay> =
            self.days.iter().filter(|d| d.date >= from && d.date <= to).copied().collect();
        FactorSeries { name: self.name.clone(), days }
    }
}

/// A rate series (e.g. FRED DGS3MO), percent stored as basis points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateSeries {
    pub name: String,
    /// (date YYYYMMDD, rate in bp). Sorted ascending, gaps preserved
    /// (rates are point-in-time quotes — carry the last value forward
    /// at the alignment layer, not here).
    pub points: Vec<(DateKey, i64)>,
}

impl RateSeries {
    /// Construct and validate.
    ///
    /// # Errors
    /// [`FactorsError::Empty`] on empty input;
    /// [`FactorsError::DuplicateDate`] on repeated dates.
    pub fn new(name: &str, points: Vec<(DateKey, i64)>) -> Result<Self, FactorsError> {
        if points.is_empty() {
            return Err(FactorsError::Empty);
        }
        let mut prev: Option<DateKey> = None;
        for p in &points {
            if let Some(prev) = prev {
                if p.0 <= prev {
                    return Err(FactorsError::DuplicateDate(p.0));
                }
            }
            prev = Some(p.0);
        }
        Ok(Self { name: name.to_string(), points })
    }

    /// Align: for each factor day, carry the last known rate forward.
    /// Returns `(date, mkt_rf, smb, hml, rf_bp)` rows over shared dates.
    #[must_use]
    pub fn aligned_rates<'a>(
        &'a self,
        factors: &'a FactorSeries,
    ) -> Vec<(DateKey, i64, i64, i64, i64)> {
        let mut out = Vec::with_capacity(factors.days.len());
        let mut idx = 0usize;
        let mut last: Option<i64> = None;
        for d in &factors.days {
            while idx < self.points.len() && self.points[idx].0 <= d.date {
                last = Some(self.points[idx].1);
                idx += 1;
            }
            if let Some(rf) = last {
                out.push((d.date, d.mkt_rf, d.smb, d.hml, rf));
            }
        }
        out
    }
}

