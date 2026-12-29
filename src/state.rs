use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use serde_json::json;
use std::collections::HashSet;
use uuid::Uuid;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::config::{is_supabase_configured, PROFILE_NAME_KEY, THEME_STORAGE_KEY};
use crate::dates::{iso_today, last_n_months_range, now_iso_utc, shift_days};
use crate::merge::merge_by_key;
use crate::models::{
    AuthUser, CardioType, CardioWorkout, DailySteps, Exercise, HabitCompletion, HabitType,
    JournalEntry, Subtask, SyncOp, SyncTable, Task, TaskList, TaskPriority, TaskStatus, WorkoutSet,
};
use crate::storage::{
    bulk_put, clear_store, delete_one, drain_queue, enqueue_sync, get_all, has_pending_sync,
    pending_sync_count, put_one, request_persistent_storage,
};
use crate::supabase::{
    ensure_fresh_session, fetch_cardio, fetch_daily_steps_range, fetch_exercises,
    fetch_habit_completions_range, fetch_journal, fetch_journal_day, fetch_subtasks,
    fetch_task_lists, fetch_tasks, fetch_user_profile, fetch_workout_sets, is_access_token_valid,
    is_online, local_storage, persist_last_user_id, read_last_user_id, read_persisted_session,
    sign_in_with_password, sign_out_remote, update_step_sync_target, upsert_user_profile,
    user_from_token,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastItem {
    pub id: u64,
    pub message: String,
    pub kind: ToastKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncTier {
    Green,
    Yellow,
    Red,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub booted: RwSignal<bool>,
    pub user: RwSignal<Option<AuthUser>>,
    pub today: RwSignal<String>,
    pub theme: RwSignal<String>,
    pub sheet_open: RwSignal<bool>,
    pub profile_name: RwSignal<String>,
    pub habits: RwSignal<Vec<HabitCompletion>>,
    pub daily_steps: RwSignal<Vec<DailySteps>>,
    pub step_target: RwSignal<u32>,
    pub exercises: RwSignal<Vec<Exercise>>,
    pub workout_sets: RwSignal<Vec<WorkoutSet>>,
    pub cardio: RwSignal<Vec<CardioWorkout>>,
    pub journal: RwSignal<Vec<JournalEntry>>,
    pub task_lists: RwSignal<Vec<TaskList>>,
    pub tasks: RwSignal<Vec<Task>>,
    pub subtasks: RwSignal<Vec<Subtask>>,
    pub data_loaded: RwSignal<bool>,
    pub syncing: RwSignal<bool>,
    pub pending_sync: RwSignal<usize>,
    pub online: RwSignal<bool>,
    pub toasts: RwSignal<Vec<ToastItem>>,
    next_toast_id: RwSignal<u64>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            booted: RwSignal::new(false),
            user: RwSignal::new(None),
            today: RwSignal::new(iso_today()),
            theme: RwSignal::new("dark".to_string()),
            sheet_open: RwSignal::new(false),
            profile_name: RwSignal::new(String::new()),
            habits: RwSignal::new(Vec::new()),
            daily_steps: RwSignal::new(Vec::new()),
            step_target: RwSignal::new(8000),
            exercises: RwSignal::new(Vec::new()),
            workout_sets: RwSignal::new(Vec::new()),
            cardio: RwSignal::new(Vec::new()),
            journal: RwSignal::new(Vec::new()),
            task_lists: RwSignal::new(Vec::new()),
            tasks: RwSignal::new(Vec::new()),
            subtasks: RwSignal::new(Vec::new()),
            data_loaded: RwSignal::new(false),
            syncing: RwSignal::new(false),
            pending_sync: RwSignal::new(0),
            online: RwSignal::new(is_online()),
            toasts: RwSignal::new(Vec::new()),
            next_toast_id: RwSignal::new(1),
        }
    }

    pub fn toast(&self, message: impl Into<String>, kind: ToastKind) {
        let id = self.next_toast_id.get_untracked();
        self.next_toast_id.set(id + 1);
        let msg = message.into();
        self.toasts.update(|list| {
            list.push(ToastItem {
                id,
                message: msg,
                kind,
            });
        });
        let toasts = self.toasts;
        spawn_local(async move {
            TimeoutFuture::new(3200).await;
            toasts.update(|list| list.retain(|t| t.id != id));
        });
    }

    pub fn toast_ok(&self, message: impl Into<String>) {
        self.toast(message, ToastKind::Success);
    }

    pub fn toast_err(&self, message: impl Into<String>) {
        self.toast(message, ToastKind::Error);
    }

    pub fn sync_tier(&self) -> SyncTier {
        if !self.online.get() {
            return SyncTier::Red;
        }
        if self.syncing.get() || self.pending_sync.get() > 0 {
            return SyncTier::Yellow;
        }
        SyncTier::Green
    }

    pub fn init_preferences(&self) {
        if let Some(ls) = local_storage() {
            let t = ls
                .get_item(THEME_STORAGE_KEY)
                .ok()
                .flatten()
                .filter(|v| v == "light" || v == "dark")
                .unwrap_or_else(|| "dark".to_string());
            self.theme.set(t.clone());
            apply_html_attr("data-theme", &t);
            apply_theme_color(&t);

            if let Ok(Some(name)) = ls.get_item(PROFILE_NAME_KEY) {
                self.profile_name.set(name);
            }
        }
    }

    pub fn set_theme(&self, next: &str) {
        let val = if next == "light" { "light" } else { "dark" };
        self.theme.set(val.to_string());
        if let Some(ls) = local_storage() {
            let _ = ls.set_item(THEME_STORAGE_KEY, val);
        }
        apply_html_attr("data-theme", val);
        apply_theme_color(val);
    }

    pub fn toggle_theme(&self) {
        let next = if self.theme.get_untracked() == "dark" {
            "light"
        } else {
            "dark"
        };
        self.set_theme(next);
    }

    pub fn bootstrap(&self) {
        let state = *self;
        state.init_preferences();

        if let Some(persisted) = read_persisted_session() {
            if let Some(u) = persisted
                .user
                .or_else(|| user_from_token(&persisted.access_token))
            {
                persist_last_user_id(Some(&u.id));
                state.user.set(Some(u));
            }
        } else if let Some(last_id) = read_last_user_id() {
            state.user.set(Some(AuthUser {
                id: last_id,
                email: None,
            }));
        }

        state.booted.set(true);

        spawn_local(async move {
            let _ = request_persistent_storage().await;
        });

        spawn_local(async move {
            if let Some(u) = state.user.get_untracked() {
                state.hydrate_local(&u.id).await;
            }
        });

        spawn_local(async move {
            if let Some(persisted) = read_persisted_session() {
                if !is_access_token_valid(&persisted.access_token) {
                    if let Some(refreshed) = ensure_fresh_session().await {
                        let u = refreshed
                            .user
                            .or_else(|| user_from_token(&refreshed.access_token));
                        if let Some(auth_user) = u {
                            persist_last_user_id(Some(&auth_user.id));
                            state.user.set(Some(auth_user));
                        }
                    }
                }
            }

            if let Some(u) = state.user.get_untracked() {
                state.refresh_remote(&u.id).await;
            }
        });
    }

    pub async fn sign_in(&self, email: &str, password: &str) -> Result<(), String> {
        let session = sign_in_with_password(email, password).await?;
        let user = session
            .user
            .or_else(|| user_from_token(&session.access_token))
            .ok_or_else(|| "Пользователь не найден".to_string())?;
        let uid = user.id.clone();
        self.user.set(Some(user));
        let state = *self;
        spawn_local(async move {
            state.hydrate_local(&uid).await;
            state.refresh_remote(&uid).await;
        });
        Ok(())
    }

    pub fn manual_sync(&self) {
        if !is_online() {
            self.online.set(false);
            self.toast_err("Нет связи с сервером");
            return;
        }
        let Some(u) = self.user.get_untracked() else {
            return;
        };
        if let Some(win) = web_sys::window() {
            if let Ok(func) = js_sys::Reflect::get(&win, &"syncHabitNativeSteps".into()) {
                if let Some(f) = func.dyn_ref::<js_sys::Function>() {
                    let _ = f.call0(&win);
                }
            }
        }
        let state = *self;
        spawn_local(async move {
            match state.refresh_remote_inner(&u.id).await {
                Ok(()) => state.toast_ok("Данные синхронизированы"),
                Err(msg) => state.toast_err(msg),
            }
        });
    }

    pub fn sign_out(&self) {
        let state = *self;
        spawn_local(async move {
            sign_out_remote().await;
            state.user.set(None);
            state.profile_name.set(String::new());
            if let Some(ls) = local_storage() {
                let _ = ls.remove_item(PROFILE_NAME_KEY);
            }
            state.habits.set(Vec::new());
            state.exercises.set(Vec::new());
            state.workout_sets.set(Vec::new());
            state.cardio.set(Vec::new());
            state.journal.set(Vec::new());
            state.task_lists.set(Vec::new());
            state.tasks.set(Vec::new());
            state.subtasks.set(Vec::new());
            state.data_loaded.set(false);
        });
    }

    pub async fn hydrate_local(&self, user_id: &str) {
        let today = self.today.get_untracked();
        let (from12, to12) = last_n_months_range(12, &today);

        let all_habits: Vec<HabitCompletion> = get_all("habit_completions").await.unwrap_or_default();
        let habits: Vec<HabitCompletion> = all_habits
            .into_iter()
            .filter(|h| h.user_id == user_id && h.date >= from12 && h.date <= to12)
            .collect();

        let all_steps: Vec<DailySteps> = get_all("daily_steps").await.unwrap_or_default();
        let steps: Vec<DailySteps> = all_steps
            .into_iter()
            .filter(|s| s.user_id == user_id && s.date >= from12 && s.date <= to12)
            .collect();
        if let Some(latest) = steps.first() {
            if latest.target > 0 {
                self.step_target.set(latest.target);
            }
        }

        let exercises: Vec<Exercise> = get_all("exercises").await.unwrap_or_default();

        let all_sets: Vec<WorkoutSet> = get_all("workout_sets").await.unwrap_or_default();
        let sets: Vec<WorkoutSet> = all_sets
            .into_iter()
            .filter(|s| s.user_id == user_id && s.date >= from12 && s.date <= to12)
            .collect();

        let all_cardio: Vec<CardioWorkout> = get_all("cardio_workouts").await.unwrap_or_default();
        let mut cardio: Vec<CardioWorkout> = all_cardio
            .into_iter()
            .filter(|c| c.user_id == user_id && c.date >= from12 && c.date <= to12)
            .collect();
        cardio.sort_by(|a, b| b.date.cmp(&a.date));

        let all_journal: Vec<JournalEntry> = get_all("journal_entries").await.unwrap_or_default();
        let mut journal: Vec<JournalEntry> = all_journal
            .into_iter()
            .filter(|j| j.user_id == user_id && j.date >= from12 && j.date <= to12)
            .collect();
        journal.sort_by(|a, b| b.date.cmp(&a.date));

        let lists: Vec<TaskList> = get_all::<TaskList>("task_lists")
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|l| l.user_id == user_id)
            .collect();
        let tasks: Vec<Task> = get_all::<Task>("tasks")
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|t| t.user_id == user_id)
            .collect();
        let subs: Vec<Subtask> = get_all::<Subtask>("task_subtasks")
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|s| s.user_id == user_id)
            .collect();

        self.habits.set(habits);
        self.daily_steps.set(steps);
        self.exercises.set(exercises);
        self.workout_sets.set(sets);
        self.cardio.set(cardio);
        self.journal.set(journal);
        self.task_lists.set(lists);
        self.tasks.set(tasks);
        self.subtasks.set(subs);
        self.pending_sync.set(pending_sync_count().await);
        self.data_loaded.set(true);
    }

    pub async fn refresh_remote(&self, user_id: &str) {
        let _ = self.refresh_remote_inner(user_id).await;
    }

    async fn refresh_remote_inner(&self, user_id: &str) -> Result<(), String> {
        if !is_supabase_configured() || !is_online() {
            self.online.set(is_online());
            return Err("Нет связи с сервером".to_string());
        }
        if self.syncing.get_untracked() {
            return Ok(());
        }
        self.online.set(true);
        self.syncing.set(true);

        let _ = drain_queue().await;
        self.pending_sync.set(pending_sync_count().await);

        let today = self.today.get_untracked();
        let (from12, to12) = last_n_months_range(12, &today);
        let mut auth_expired = false;

        if let Ok(Some(prof)) = fetch_user_profile(user_id).await {
            if !prof.display_name.trim().is_empty() {
                let name = prof.display_name.trim().to_string();
                self.profile_name.set(name.clone());
                if let Some(ls) = local_storage() {
                    let _ = ls.set_item(PROFILE_NAME_KEY, &name);
                }
            }
        }

        match fetch_habit_completions_range(user_id, &from12, &to12).await {
            Ok(remote_h) => {
                let local = self.habits.get_untracked();
                let merged = merge_by_key(
                    &local,
                    &remote_h,
                    |i| format!("{}:{}:{}", i.user_id, i.habit_type.as_str(), i.date),
                    |_, r| r.clone(),
                );
                self.habits.set(merged);
                let _ = bulk_put("habit_completions", &remote_h).await;
            }
            Err(e) if e.contains("HTTP 401") || e.contains("JWT") => {
                auth_expired = true;
            }
            Err(_) => {}
        }

        if let Ok(remote_st) = fetch_daily_steps_range(user_id, &from12, &to12).await {
            let local = self.daily_steps.get_untracked();
            let mut merged = merge_by_key(
                &local,
                &remote_st,
                |i| format!("{}:{}", i.user_id, i.date),
                |l, r| if l.updated_at > r.updated_at { l.clone() } else { r.clone() },
            );
            merged.sort_by(|a, b| b.date.cmp(&a.date));
            if let Some(latest) = merged.first() {
                if latest.target > 0 {
                    self.step_target.set(latest.target);
                }
            }
            self.daily_steps.set(merged);
            let _ = bulk_put("daily_steps", &remote_st).await;
        }

        if let Ok(remote_ex) = fetch_exercises().await {
            self.exercises.set(remote_ex.clone());
            let _ = clear_store("exercises").await;
            let _ = bulk_put("exercises", &remote_ex).await;
        }

        if let Ok(remote_sets) = fetch_workout_sets(user_id, &from12, &to12).await {
            if has_pending_sync(SyncTable::WorkoutSets).await {
                let local = self.workout_sets.get_untracked();
                let merged = merge_by_key(&local, &remote_sets, |s| s.id.clone(), |_, r| r.clone());
                self.workout_sets.set(merged);
            } else {
                self.workout_sets.set(remote_sets.clone());
            }
            let _ = bulk_put("workout_sets", &remote_sets).await;
        }

        if let Ok(remote_c) = fetch_cardio(user_id, &from12, &to12).await {
            let local = self.cardio.get_untracked();
            let mut merged = merge_by_key(&local, &remote_c, |c| c.id.clone(), |_, r| r.clone());
            merged.sort_by(|a, b| b.date.cmp(&a.date));
            self.cardio.set(merged);
            let _ = bulk_put("cardio_workouts", &remote_c).await;
        }

        if let Ok(remote_j) = fetch_journal(user_id, &from12, &to12).await {
            let mut merged = if has_pending_sync(SyncTable::JournalEntries).await {
                let local = self.journal.get_untracked();
                merge_by_key(
                    &local,
                    &remote_j,
                    |j| format!("{}:{}", j.user_id, j.date),
                    |l, r| if l.updated_at > r.updated_at { l.clone() } else { r.clone() },
                )
            } else {
                remote_j.clone()
            };
            merged.sort_by(|a, b| b.date.cmp(&a.date));
            self.journal.set(merged);
            let _ = bulk_put("journal_entries", &remote_j).await;
        }

        if let Ok(remote_lists) = fetch_task_lists(user_id).await {
            let local = self.task_lists.get_untracked();
            let merged = merge_by_key(&local, &remote_lists, |l| l.id.clone(), |_, r| r.clone());
            self.task_lists.set(merged);
            let _ = bulk_put("task_lists", &remote_lists).await;
        }

        if let Ok(remote_tasks) = fetch_tasks(user_id).await {
            let local = self.tasks.get_untracked();
            let merged = merge_by_key(
                &local,
                &remote_tasks,
                |t| t.id.clone(),
                |l, r| if l.updated_at > r.updated_at { l.clone() } else { r.clone() },
            );
            self.tasks.set(merged);
            let _ = bulk_put("tasks", &remote_tasks).await;
        }

        if let Ok(remote_subs) = fetch_subtasks(user_id).await {
            let local = self.subtasks.get_untracked();
            let merged = merge_by_key(&local, &remote_subs, |s| s.id.clone(), |_, r| r.clone());
            self.subtasks.set(merged);
            let _ = bulk_put("task_subtasks", &remote_subs).await;
        }

        self.pending_sync.set(pending_sync_count().await);
        self.syncing.set(false);
        if auth_expired {
            Err("Сессия истекла — перезайди в Настройках".to_string())
        } else {
            Ok(())
        }
    }

    pub fn trigger_drain(&self) {
        let state = *self;
        spawn_local(async move {
            state.pending_sync.set(pending_sync_count().await);
            if !is_online() {
                state.online.set(false);
                return;
            }
            state.syncing.set(true);
            let _ = drain_queue().await;
            state.pending_sync.set(pending_sync_count().await);
            state.syncing.set(false);
        });
    }

    pub fn is_habit_completed(&self, habit: HabitType, date: &str) -> bool {
        self.habits
            .with(|list| list.iter().any(|c| c.habit_type == habit && c.date == date))
    }

    pub fn habit_streak(&self, habit: HabitType, ref_date: &str) -> u32 {
        let dates: HashSet<String> = self.habits.with(|list| {
            list.iter()
                .filter(|c| c.habit_type == habit)
                .map(|c| c.date.clone())
                .collect()
        });
        let mut streak = 0;
        for i in 0..365 {
            let d = shift_days(ref_date, -(i as i64));
            if dates.contains(&d) {
                streak += 1;
            } else if i == 0 {
                continue;
            } else {
                break;
            }
        }
        streak
    }

    pub fn toggle_habit(&self, habit: HabitType, date: String) {
        if self.is_habit_completed(habit, &date) {
            self.mark_habit_undone(habit, date);
        } else {
            self.mark_habit_done(habit, date);
        }
    }

    pub fn mark_habit_done(&self, habit: HabitType, date: String) {
        let Some(u) = self.user.get_untracked() else { return };
        if self.is_habit_completed(habit, &date) {
            return;
        }
        let row = HabitCompletion {
            id: Uuid::new_v4().to_string(),
            user_id: u.id,
            habit_type: habit,
            date,
            created_at: now_iso_utc(),
        };
        self.habits.update(|list| list.push(row.clone()));
        let state = *self;
        spawn_local(async move {
            let _ = put_one("habit_completions", &row).await;
            if let Ok(v) = serde_json::to_value(&row) {
                let _ = enqueue_sync(SyncTable::HabitCompletions, SyncOp::Upsert, v).await;
            }
            state.trigger_drain();
        });
    }

    pub fn mark_habit_undone(&self, habit: HabitType, date: String) {
        let existing = self.habits.with_untracked(|list| {
            list.iter()
                .find(|c| c.habit_type == habit && c.date == date)
                .cloned()
        });
        let Some(ex) = existing else { return };
        self.habits.update(|list| list.retain(|c| c.id != ex.id));
        let state = *self;
        spawn_local(async move {
            let _ = delete_one("habit_completions", &ex.id).await;
            let payload = json!({
                "id": ex.id,
                "user_id": ex.user_id,
                "habit_type": ex.habit_type,
                "date": ex.date,
            });
            let _ = enqueue_sync(SyncTable::HabitCompletions, SyncOp::Delete, payload).await;
            state.trigger_drain();
        });
    }

    pub fn ensure_sport_reconcile_for_day(&self, date: &str) {
        let has_strength = self
            .workout_sets
            .with_untracked(|list| list.iter().any(|s| s.date == date));
        let has_cardio = self
            .cardio
            .with_untracked(|list| list.iter().any(|c| c.date == date));
        if has_strength || has_cardio {
            self.mark_habit_done(HabitType::Sport, date.to_string());
        } else {
            self.mark_habit_undone(HabitType::Sport, date.to_string());
        }
    }

    pub fn save_strength_day(&self, date: String, entries: Vec<(String, f64, u32)>) {
        let Some(u) = self.user.get_untracked() else { return };
        let old_ids: Vec<String> = self.workout_sets.with_untracked(|list| {
            list.iter()
                .filter(|s| s.date == date)
                .map(|s| s.id.clone())
                .collect()
        });
        let old_set: HashSet<String> = old_ids.iter().cloned().collect();
        self.workout_sets
            .update(|list| list.retain(|s| !old_set.contains(&s.id)));

        let mut new_sets = Vec::new();
        for (exercise_id, weight, count) in entries {
            for set_idx in 1..=count {
                new_sets.push(WorkoutSet {
                    id: Uuid::new_v4().to_string(),
                    user_id: u.id.clone(),
                    date: date.clone(),
                    exercise_id: exercise_id.clone(),
                    weight,
                    reps: 10,
                    set_number: set_idx as i32,
                    note: None,
                    created_at: now_iso_utc(),
                });
            }
        }
        self.workout_sets.update(|list| list.extend(new_sets.clone()));
        self.mark_habit_done(HabitType::Sport, date);

        let state = *self;
        spawn_local(async move {
            for id in old_ids {
                let _ = delete_one("workout_sets", &id).await;
                let _ = enqueue_sync(SyncTable::WorkoutSets, SyncOp::Delete, json!({ "id": id })).await;
            }
            for s in new_sets {
                let _ = put_one("workout_sets", &s).await;
                if let Ok(v) = serde_json::to_value(&s) {
                    let _ = enqueue_sync(SyncTable::WorkoutSets, SyncOp::Upsert, v).await;
                }
            }
            state.trigger_drain();
        });
    }

    pub fn delete_strength_day(&self, date: String) {
        let old_ids: Vec<String> = self.workout_sets.with_untracked(|list| {
            list.iter()
                .filter(|s| s.date == date)
                .map(|s| s.id.clone())
                .collect()
        });
        let old_set: HashSet<String> = old_ids.iter().cloned().collect();
        self.workout_sets
            .update(|list| list.retain(|s| !old_set.contains(&s.id)));
        self.ensure_sport_reconcile_for_day(&date);
        let state = *self;
        spawn_local(async move {
            for id in old_ids {
                let _ = delete_one("workout_sets", &id).await;
                let _ = enqueue_sync(SyncTable::WorkoutSets, SyncOp::Delete, json!({ "id": id })).await;
            }
            state.trigger_drain();
        });
    }

    pub fn add_cardio(
        &self,
        date: String,
        kind: CardioType,
        duration_min: u32,
        distance_km: Option<f64>,
        note: Option<String>,
    ) {
        let Some(u) = self.user.get_untracked() else { return };
        let row = CardioWorkout {
            id: Uuid::new_v4().to_string(),
            user_id: u.id,
            date: date.clone(),
            kind,
            duration_min,
            distance_km,
            note,
            created_at: now_iso_utc(),
        };
        self.cardio.update(|list| list.insert(0, row.clone()));
        self.mark_habit_done(HabitType::Sport, date);
        let state = *self;
        spawn_local(async move {
            let _ = put_one("cardio_workouts", &row).await;
            if let Ok(v) = serde_json::to_value(&row) {
                let _ = enqueue_sync(SyncTable::CardioWorkouts, SyncOp::Upsert, v).await;
            }
            state.trigger_drain();
        });
    }

    pub fn delete_cardio(&self, id: String, date: String) {
        self.cardio.update(|list| list.retain(|c| c.id != id));
        self.ensure_sport_reconcile_for_day(&date);
        let state = *self;
        spawn_local(async move {
            let _ = delete_one("cardio_workouts", &id).await;
            let _ = enqueue_sync(SyncTable::CardioWorkouts, SyncOp::Delete, json!({ "id": id })).await;
            state.trigger_drain();
        });
    }

    pub fn load_journal_day(&self, date: String) {
        let exists = self
            .journal
            .with_untracked(|list| list.iter().any(|e| e.date == date));
        if exists {
            return;
        }
        let Some(u) = self.user.get_untracked() else { return };
        let state = *self;
        spawn_local(async move {
            if !is_supabase_configured() || !is_online() {
                return;
            }
            if let Ok(Some(remote)) = fetch_journal_day(&u.id, &date).await {
                let _ = put_one("journal_entries", &remote).await;
                state.journal.update(|list| {
                    list.retain(|e| e.date != date);
                    list.insert(0, remote);
                });
            }
        });
    }

    pub fn upsert_journal(&self, date: String, content: String, mood: Option<i32>) {
        let Some(u) = self.user.get_untracked() else { return };
        let now = now_iso_utc();
        let existing = self
            .journal
            .with_untracked(|list| list.iter().find(|e| e.date == date).cloned());
        let row = match existing {
            Some(ex) => JournalEntry {
                content: content.clone(),
                mood,
                updated_at: now,
                ..ex
            },
            None => JournalEntry {
                id: Uuid::new_v4().to_string(),
                user_id: u.id,
                date: date.clone(),
                content: content.clone(),
                mood,
                created_at: now.clone(),
                updated_at: now,
            },
        };
        self.journal.update(|list| {
            list.retain(|e| e.date != date);
            list.insert(0, row.clone());
        });
        if !content.trim().is_empty() {
            self.mark_habit_done(HabitType::Journal, date);
        } else {
            self.mark_habit_undone(HabitType::Journal, date);
        }
        let state = *self;
        spawn_local(async move {
            let _ = put_one("journal_entries", &row).await;
            if let Ok(v) = serde_json::to_value(&row) {
                let _ = enqueue_sync(SyncTable::JournalEntries, SyncOp::Upsert, v).await;
            }
            state.trigger_drain();
        });
    }

    pub fn delete_journal_day(&self, date: String) {
        let existing = self
            .journal
            .with_untracked(|list| list.iter().find(|e| e.date == date).cloned());
        self.mark_habit_undone(HabitType::Journal, date.clone());
        let Some(ex) = existing else { return };
        self.journal.update(|list| list.retain(|e| e.date != date));
        let state = *self;
        spawn_local(async move {
            let _ = delete_one("journal_entries", &ex.id).await;
            let _ = enqueue_sync(SyncTable::JournalEntries, SyncOp::Delete, json!({ "id": ex.id })).await;
            state.trigger_drain();
        });
    }

    pub fn create_task_list(&self, name: String) -> Option<String> {
        let u = self.user.get_untracked()?;
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return None;
        }
        let next_order = self
            .task_lists
            .with_untracked(|l| l.iter().map(|x| x.sort_order).max().unwrap_or(0) + 1);
        let row = TaskList {
            id: Uuid::new_v4().to_string(),
            user_id: u.id,
            name: trimmed.chars().take(60).collect(),
            sort_order: next_order,
            created_at: now_iso_utc(),
        };
        let id = row.id.clone();
        self.task_lists.update(|l| l.push(row.clone()));
        let state = *self;
        spawn_local(async move {
            let _ = put_one("task_lists", &row).await;
            if let Ok(v) = serde_json::to_value(&row) {
                let _ = enqueue_sync(SyncTable::TaskLists, SyncOp::Upsert, v).await;
            }
            state.trigger_drain();
        });
        Some(id)
    }

    pub fn create_task(&self, title: String, list_id: Option<String>) {
        let Some(u) = self.user.get_untracked() else { return };
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return;
        }
        let next_order = self
            .tasks
            .with_untracked(|l| l.iter().map(|x| x.sort_order).max().unwrap_or(0) + 1);
        let now = now_iso_utc();
        let row = Task {
            id: Uuid::new_v4().to_string(),
            user_id: u.id,
            list_id,
            title: trimmed.chars().take(200).collect(),
            notes: String::new(),
            status: TaskStatus::InProgress,
            priority: TaskPriority::Medium,
            due_date: None,
            sort_order: next_order,
            created_at: now.clone(),
            updated_at: now,
        };
        self.tasks.update(|l| l.push(row.clone()));
        let state = *self;
        spawn_local(async move {
            let _ = put_one("tasks", &row).await;
            if let Ok(v) = serde_json::to_value(&row) {
                let _ = enqueue_sync(SyncTable::Tasks, SyncOp::Upsert, v).await;
            }
            state.trigger_drain();
        });
    }

    pub fn update_task<F: FnOnce(&mut Task)>(&self, id: &str, f: F) {
        let mut updated_opt = None;
        self.tasks.update(|list| {
            if let Some(t) = list.iter_mut().find(|x| x.id == id) {
                f(t);
                t.updated_at = now_iso_utc();
                updated_opt = Some(t.clone());
            }
        });
        if let Some(updated) = updated_opt {
            let state = *self;
            spawn_local(async move {
                let _ = put_one("tasks", &updated).await;
                if let Ok(v) = serde_json::to_value(&updated) {
                    let _ = enqueue_sync(SyncTable::Tasks, SyncOp::Upsert, v).await;
                }
                state.trigger_drain();
            });
        }
    }

    pub fn delete_task(&self, id: String) {
        let sub_ids: Vec<String> = self.subtasks.with_untracked(|list| {
            list.iter()
                .filter(|s| s.task_id == id)
                .map(|s| s.id.clone())
                .collect()
        });
        self.tasks.update(|l| l.retain(|t| t.id != id));
        self.subtasks.update(|l| l.retain(|s| s.task_id != id));
        let state = *self;
        spawn_local(async move {
            for sid in sub_ids {
                let _ = delete_one("task_subtasks", &sid).await;
            }
            let _ = delete_one("tasks", &id).await;
            let _ = enqueue_sync(SyncTable::Tasks, SyncOp::Delete, json!({ "id": id })).await;
            state.trigger_drain();
        });
    }

    pub fn add_subtask(&self, task_id: String, title: String) {
        let Some(u) = self.user.get_untracked() else { return };
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return;
        }
        let next_order = self.subtasks.with_untracked(|list| {
            list.iter()
                .filter(|s| s.task_id == task_id)
                .map(|s| s.sort_order)
                .max()
                .unwrap_or(0)
                + 1
        });
        let row = Subtask {
            id: Uuid::new_v4().to_string(),
            user_id: u.id,
            task_id,
            title: trimmed.chars().take(200).collect(),
            done: false,
            sort_order: next_order,
            created_at: now_iso_utc(),
        };
        self.subtasks.update(|l| l.push(row.clone()));
        let state = *self;
        spawn_local(async move {
            let _ = put_one("task_subtasks", &row).await;
            if let Ok(v) = serde_json::to_value(&row) {
                let _ = enqueue_sync(SyncTable::TaskSubtasks, SyncOp::Upsert, v).await;
            }
            state.trigger_drain();
        });
    }

    pub fn toggle_subtask(&self, id: &str) {
        let mut updated_opt = None;
        self.subtasks.update(|list| {
            if let Some(s) = list.iter_mut().find(|x| x.id == id) {
                s.done = !s.done;
                updated_opt = Some(s.clone());
            }
        });
        if let Some(updated) = updated_opt {
            let state = *self;
            spawn_local(async move {
                let _ = put_one("task_subtasks", &updated).await;
                if let Ok(v) = serde_json::to_value(&updated) {
                    let _ = enqueue_sync(SyncTable::TaskSubtasks, SyncOp::Upsert, v).await;
                }
                state.trigger_drain();
            });
        }
    }

    pub fn delete_subtask(&self, id: String) {
        self.subtasks.update(|l| l.retain(|s| s.id != id));
        let state = *self;
        spawn_local(async move {
            let _ = delete_one("task_subtasks", &id).await;
            let _ = enqueue_sync(SyncTable::TaskSubtasks, SyncOp::Delete, json!({ "id": id })).await;
            state.trigger_drain();
        });
    }

    pub fn save_profile_name(&self, name: String) {
        let trimmed = name.trim().to_string();
        if trimmed == self.profile_name.get_untracked() {
            return;
        }
        self.profile_name.set(trimmed.clone());
        if let Some(ls) = local_storage() {
            if trimmed.is_empty() {
                let _ = ls.remove_item(PROFILE_NAME_KEY);
            } else {
                let _ = ls.set_item(PROFILE_NAME_KEY, &trimmed);
            }
        }
        let Some(u) = self.user.get_untracked() else { return };
        let state = *self;
        spawn_local(async move {
            if !is_supabase_configured() || !is_online() {
                state.toast_ok("Сохранено локально");
                return;
            }
            match upsert_user_profile(&u.id, &trimmed).await {
                Ok(()) => state.toast_ok("Сохранено"),
                Err(e) => state.toast_err(e),
            }
        });
    }

    pub fn steps_for_date(&self, date: &str) -> (u32, u32) {
        let default_target = self.step_target.get().max(1);
        self.daily_steps.with(|list| {
            list.iter()
                .find(|s| s.date == date)
                .map(|s| (s.steps, s.target.max(1)))
                .unwrap_or((0, default_target))
        })
    }

    pub fn set_daily_steps(&self, date: String, steps: u32, target: u32) {
        let Some(u) = self.user.get_untracked() else { return };
        let clean_target = target.max(1000);
        self.step_target.set(clean_target);
        let existing_id = self
            .daily_steps
            .with_untracked(|list| list.iter().find(|s| s.date == date).map(|s| s.id.clone()));
        let row = DailySteps {
            id: existing_id.unwrap_or_else(|| Uuid::new_v4().to_string()),
            user_id: u.id.clone(),
            date: date.clone(),
            steps,
            target: clean_target,
            updated_at: now_iso_utc(),
        };
        self.daily_steps.update(|list| {
            list.retain(|s| s.date != date);
            list.insert(0, row.clone());
        });
        if steps >= clean_target {
            self.mark_habit_done(HabitType::Steps, date);
        } else {
            self.mark_habit_undone(HabitType::Steps, date);
        }
        let state = *self;
        spawn_local(async move {
            let _ = put_one("daily_steps", &row).await;
            if let Ok(v) = serde_json::to_value(&row) {
                let _ = enqueue_sync(SyncTable::DailySteps, SyncOp::Upsert, v).await;
            }
            state.trigger_drain();
        });
    }

    pub fn save_step_target(&self, target: u32) {
        let clean = target.max(1000);
        self.step_target.set(clean);
        let Some(u) = self.user.get_untracked() else { return };
        let state = *self;
        spawn_local(async move {
            if is_supabase_configured() && is_online() {
                let _ = update_step_sync_target(&u.id, clean).await;
            }
            state.toast_ok(format!("Цель шагов: {}", clean));
        });
    }

    pub fn week_momentum(&self, ref_date: &str) -> u32 {
        let habits = self.habits.get();
        let denom = (HabitType::ORDER.len() as u32) * 7;
        let mut total = 0u32;
        for delta in 0..7 {
            let d = shift_days(ref_date, -delta);
            let mut seen = HashSet::new();
            for c in &habits {
                if c.date == d {
                    seen.insert(c.habit_type);
                }
            }
            total += seen.len() as u32;
        }
        ((total * 100) / denom.max(1)).min(100)
    }
}

fn apply_html_attr(attr: &str, value: &str) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(el) = doc.document_element() {
            let _ = el.set_attribute(attr, value);
        }
    }
}

fn apply_theme_color(theme: &str) {
    let color = if theme == "light" { "#f5f5f3" } else { "#0c0c0c" };
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Ok(Some(meta)) = doc.query_selector("meta[name='theme-color']") {
            let _ = meta.set_attribute("content", color);
        }
    }
}
