use serde::{Deserialize, Serialize};

use crate::domain::TankSlot;

/// The upgrade levels of a design's engine or armor: each level adds the same to its cost, and
/// the higher bands of levels need research.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TankUpgrade {
    /// `engine` or `armor`.
    pub slot: TankSlot,
    /// What each level adds to the design's cost in factory output.
    pub cost_per_level: f64,
    /// The bands of levels, lowest first.
    pub tiers: Vec<UpgradeTier>,
}

/// A band of upgrade levels and what it needs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpgradeTier {
    /// The highest level of the band.
    pub up_to: i64,
    /// The technologies the band needs, as groups each needing one of its ids researched.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<Vec<String>>,
}
