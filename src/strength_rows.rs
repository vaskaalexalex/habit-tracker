use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::models::{Exercise, MuscleGroup, WorkoutSet};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrengthRow {
    pub id: String,
    pub group: MuscleGroup,
    #[serde(rename = "exerciseId")]
    pub exercise_id: Option<String>,
    pub weight: f64,
    pub sets: u32,
}

pub fn epley_1rm(weight: f64, reps: i32) -> f64 {
    if reps <= 0 || weight <= 0.0 {
        return 0.0;
    }
    if reps == 1 {
        return weight;
    }
    weight * (1.0 + f64::from(reps) / 30.0)
}

pub fn normalize_muscle(raw: Option<&str>) -> MuscleGroup {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("chest") => MuscleGroup::Chest,
        Some("back") => MuscleGroup::Back,
        Some("legs") => MuscleGroup::Legs,
        Some("core") => MuscleGroup::Core,
        _ => MuscleGroup::Arms,
    }
}

pub fn summary_from_session_sets(list: &[WorkoutSet]) -> Option<(f64, u32)> {
    if list.is_empty() {
        return None;
    }
    let last = list.iter().max_by_key(|s| s.set_number)?;
    Some((last.weight, list.len() as u32))
}

pub fn build_rows_from_sets(sets: &[WorkoutSet], exercises: &[Exercise]) -> Vec<StrengthRow> {
    if sets.is_empty() {
        return Vec::new();
    }

    let mut by_ex: HashMap<&str, Vec<WorkoutSet>> = HashMap::new();
    for s in sets {
        by_ex.entry(s.exercise_id.as_str()).or_default().push(s.clone());
    }

    let mut result = Vec::with_capacity(by_ex.len());
    for (exercise_id, list) in by_ex {
        let Some((weight, set_count)) = summary_from_session_sets(&list) else {
            continue;
        };
        let ex = exercises.iter().find(|e| e.id == exercise_id);
        let group = normalize_muscle(ex.and_then(|e| e.muscle_group.as_deref()));
        result.push(StrengthRow {
            id: Uuid::new_v4().to_string(),
            group,
            exercise_id: Some(exercise_id.to_string()),
            weight,
            sets: set_count,
        });
    }

    result.sort_by(|a, b| {
        let ord = a.group.order_index().cmp(&b.group.order_index());
        if ord != std::cmp::Ordering::Equal {
            return ord;
        }
        let na = a
            .exercise_id
            .as_deref()
            .and_then(|id| exercises.iter().find(|e| e.id == id))
            .map(|e| e.name.as_str())
            .unwrap_or("");
        let nb = b
            .exercise_id
            .as_deref()
            .and_then(|id| exercises.iter().find(|e| e.id == id))
            .map(|e| e.name.as_str())
            .unwrap_or("");
        na.cmp(nb)
    });

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_epley_1rm() {
        assert_eq!(epley_1rm(100.0, 1), 100.0);
        assert_eq!(epley_1rm(0.0, 10), 0.0);
        assert!((epley_1rm(90.0, 10) - 120.0).abs() < 1e-6);
    }
}
