//! Rank animals by a measurement: length, weight or lifespan.

use crate::animal::Animal;
use crate::database;
use crate::physical::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    Length,
    Weight,
    Lifespan,
}

impl Measure {
    pub const ALL: [Measure; 3] = [Measure::Length, Measure::Weight, Measure::Lifespan];

    pub fn parse(s: &str) -> Option<Measure> {
        match s.trim().to_lowercase().as_str() {
            "length" | "size" | "height" => Some(Measure::Length),
            "weight" | "mass" => Some(Measure::Weight),
            "lifespan" | "life" | "age" => Some(Measure::Lifespan),
            _ => None,
        }
    }

    /// Lowercase key used in URLs and on the command line.
    pub fn key(&self) -> &'static str {
        match self {
            Measure::Length => "length",
            Measure::Weight => "weight",
            Measure::Lifespan => "lifespan",
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            Measure::Length => "Length",
            Measure::Weight => "Weight",
            Measure::Lifespan => "Lifespan",
        }
    }

    /// The value for one animal, or `None` if it isn't recorded (some weights).
    pub fn value(&self, a: &Animal) -> Option<Range> {
        match self {
            Measure::Length => Some(a.physical.length_cm),
            Measure::Weight => a.physical.weight_kg,
            Measure::Lifespan => Some(a.physical.lifespan_years),
        }
    }

    pub fn format(&self, r: &Range) -> String {
        match self {
            Measure::Length => r.as_length(),
            Measure::Weight => r.as_weight(),
            Measure::Lifespan => r.as_lifespan(),
        }
    }
}

/// Every animal with a value for `m`, largest first (by the middle of its range).
pub fn ranked(m: Measure) -> Vec<(&'static Animal, Range)> {
    let mut rows: Vec<(&'static Animal, Range)> =
        database::all().filter_map(|a| m.value(a).map(|v| (a, v))).collect();
    rows.sort_by(|x, y| y.1.mid().total_cmp(&x.1.mid()));
    rows
}

/// Where `a` ranks for `m`: (position starting at 1, out of how many).
pub fn position(m: Measure, a: &Animal) -> Option<(usize, usize)> {
    let rows = ranked(m);
    let i = rows.iter().position(|(o, _)| o.common_name == a.common_name)?;
    Some((i + 1, rows.len()))
}

/// Bar length from 0.0 to 1.0 on a log scale, so a flea and a blue whale
/// can share one chart.
pub fn log_fraction(value: f32, min: f32, max: f32) -> f32 {
    if max <= min {
        return 1.0;
    }
    let (lv, lmin, lmax) = (value.max(min).ln(), min.ln(), max.ln());
    // Keep the smallest bar visible.
    0.02 + 0.98 * (lv - lmin) / (lmax - lmin)
}
