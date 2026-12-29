use crate::dates::{format_ru_short, shift_days};
use crate::models::TaskStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeadlineState {
    None,
    Soon,
    Overdue,
}

pub fn deadline_state(due: Option<&str>, status: TaskStatus, today: &str) -> DeadlineState {
    let Some(due_date) = due else {
        return DeadlineState::None;
    };
    if status == TaskStatus::Done {
        return DeadlineState::None;
    }
    if due_date < today {
        return DeadlineState::Overdue;
    }
    if due_date == today || due_date == shift_days(today, 1) {
        return DeadlineState::Soon;
    }
    DeadlineState::None
}

pub fn deadline_label(due: &str, today: &str) -> String {
    if due == today {
        return "Сегодня".to_string();
    }
    if due == shift_days(today, 1) {
        return "Завтра".to_string();
    }
    if due == shift_days(today, -1) {
        return "Вчера".to_string();
    }
    format_ru_short(due)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_deadline_states() {
        assert_eq!(
            deadline_state(Some("2026-11-10"), TaskStatus::Todo, "2026-11-11"),
            DeadlineState::Overdue
        );
        assert_eq!(
            deadline_state(Some("2026-11-12"), TaskStatus::InProgress, "2026-11-11"),
            DeadlineState::Soon
        );
        assert_eq!(
            deadline_state(Some("2026-11-10"), TaskStatus::Done, "2026-11-11"),
            DeadlineState::None
        );
        assert_eq!(deadline_label("2026-11-12", "2026-11-11"), "Завтра");
    }
}
