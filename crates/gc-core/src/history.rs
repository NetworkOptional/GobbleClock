use jiff::civil::{Date, Time};
use serde::{Deserialize, Serialize};

use crate::{thanksgiving, CoverMode, Stuffing};

/// One year's turkey, kept so next year starts from what worked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: u64,
    pub date: Date,
    pub weight_lb: f64,
    pub carve_time: Time,
    #[serde(default)]
    pub fresh: bool,
    #[serde(default)]
    pub breast: bool,
    #[serde(default)]
    pub cover_mode: CoverMode,
    #[serde(default)]
    pub stuffing: Stuffing,
    /// 0 means not rated, otherwise 1 to 5.
    #[serde(default)]
    pub rating: u8,
    #[serde(default)]
    pub notes: String,
}

/// The turkeys from the original Turkey Schedule spreadsheet.
pub fn seed_history() -> Vec<HistoryEntry> {
    let carve = jiff::civil::time(16, 20, 0, 0);
    [(2020, 11.0), (2021, 15.5), (2024, 12.14), (2025, 13.23)]
        .into_iter()
        .enumerate()
        .map(|(i, (year, weight))| HistoryEntry {
            id: i as u64 + 1,
            date: thanksgiving(year),
            weight_lb: weight,
            carve_time: carve,
            fresh: false,
            breast: false,
            cover_mode: CoverMode::CoverThenBrown,
            stuffing: Stuffing::None,
            rating: 5,
            notes: "From the Turkey Schedule spreadsheet. Out of the oven at 4:00 PM and carved at 4:20 PM.".into(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PlanInput;

    #[test]
    fn history_and_cook_files_from_1_1_1_still_load_and_save_the_same() {
        let old = r#"{"id":7,"date":"2025-11-27","weight_lb":13.23,"carve_time":"16:20:00"}"#;
        let entry: HistoryEntry = serde_json::from_str(old).unwrap();
        assert_eq!(entry.date, jiff::civil::date(2025, 11, 27));
        assert_eq!(entry.carve_time, jiff::civil::time(16, 20, 0, 0));
        let saved = serde_json::to_string(&entry).unwrap();
        assert!(saved.contains(r#""date":"2025-11-27""#), "{saved}");
        assert!(saved.contains(r#""carve_time":"16:20:00""#), "{saved}");

        let old = r#"{"weight_lb":13.0,"carve_at":"2026-11-26T16:20:00"}"#;
        let input: PlanInput = serde_json::from_str(old).unwrap();
        assert_eq!(input.carve_at, jiff::civil::date(2026, 11, 26).at(16, 20, 0, 0));
        assert_eq!(input.stuffing, Stuffing::None);
        assert_eq!(entry.stuffing, Stuffing::None);
        assert!(serde_json::to_string(&input).unwrap().contains(r#""carve_at":"2026-11-26T16:20:00""#));
    }
}
