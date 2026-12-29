use rexie::{ObjectStore, Rexie, TransactionMode};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::pin;
use std::task::Poll;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

use crate::config::is_supabase_configured;
use crate::dates::{iso_today, now_iso_utc, now_ms};
use crate::models::{
    BackupData, BackupFile, CardioWorkout, DailySteps, Exercise, HabitCompletion, JournalEntry,
    Subtask, SyncOp, SyncTable, SyncTask, Task, TaskList, WorkoutSet,
};
use crate::supabase::{is_online, run_sync_task};

const DB_NAME: &str = "habit-tracker";
const DB_VERSION: u32 = 21;
const IDB_TIMEOUT_MS: u32 = 2500;
const BACKUP_APP_ID: &str = "habit-tracker";
pub const BACKUP_SCHEMA_VERSION: u32 = 1;

async fn with_timeout<T, F: Future<Output = Result<T, String>>>(ms: u32, fut: F) -> Result<T, String> {
    let mut fut = pin!(fut);
    let mut timer = pin!(gloo_timers::future::TimeoutFuture::new(ms));
    std::future::poll_fn(|cx| {
        if let Poll::Ready(res) = fut.as_mut().poll(cx) {
            return Poll::Ready(res);
        }
        if let Poll::Ready(()) = timer.as_mut().poll(cx) {
            return Poll::Ready(Err("idb timeout".to_string()));
        }
        Poll::Pending
    })
    .await
}

const DATA_STORES: [&str; 9] = [
    "habit_completions",
    "daily_steps",
    "exercises",
    "workout_sets",
    "cardio_workouts",
    "journal_entries",
    "task_lists",
    "tasks",
    "task_subtasks",
];

#[derive(Debug, Clone, Default)]
pub struct StorageStatus {
    pub persisted: bool,
    pub supported: bool,
    pub usage: Option<f64>,
}

async fn open_db() -> Result<Rexie, String> {
    let mut builder = Rexie::builder(DB_NAME).version(DB_VERSION);
    for store_name in DATA_STORES {
        builder = builder.add_object_store(ObjectStore::new(store_name).key_path("id"));
    }
    builder = builder.add_object_store(
        ObjectStore::new("sync_queue")
            .key_path("id")
            .auto_increment(true),
    );
    with_timeout(IDB_TIMEOUT_MS, async move {
        builder.build().await.map_err(|e| format!("{:?}", e))
    })
    .await
}

pub async fn get_all<T: DeserializeOwned>(store_name: &str) -> Result<Vec<T>, String> {
    let db = open_db().await?;
    let tx = db
        .transaction(&[store_name], TransactionMode::ReadOnly)
        .map_err(|e| format!("{:?}", e))?;
    let store = tx.store(store_name).map_err(|e| format!("{:?}", e))?;
    let entries = store
        .get_all(None, None)
        .await
        .map_err(|e| format!("{:?}", e))?;
    drop(tx);
    db.close();
    let mut out = Vec::with_capacity(entries.len());
    for js_val in entries {
        if let Ok(item) = serde_wasm_bindgen::from_value::<T>(js_val) {
            out.push(item);
        }
    }
    Ok(out)
}

pub async fn put_one<T: Serialize>(store_name: &str, item: &T) -> Result<(), String> {
    let db = open_db().await?;
    let tx = db
        .transaction(&[store_name], TransactionMode::ReadWrite)
        .map_err(|e| format!("{:?}", e))?;
    let store = tx.store(store_name).map_err(|e| format!("{:?}", e))?;
    let js_val = serde_wasm_bindgen::to_value(item).map_err(|e| e.to_string())?;
    store
        .put(&js_val, None)
        .await
        .map_err(|e| format!("{:?}", e))?;
    drop(tx);
    db.close();
    Ok(())
}

pub async fn bulk_put<T: Serialize>(store_name: &str, items: &[T]) -> Result<(), String> {
    if items.is_empty() {
        return Ok(());
    }
    let db = open_db().await?;
    let tx = db
        .transaction(&[store_name], TransactionMode::ReadWrite)
        .map_err(|e| format!("{:?}", e))?;
    let store = tx.store(store_name).map_err(|e| format!("{:?}", e))?;
    for item in items {
        let js_val = serde_wasm_bindgen::to_value(item).map_err(|e| e.to_string())?;
        store
            .put(&js_val, None)
            .await
            .map_err(|e| format!("{:?}", e))?;
    }
    drop(tx);
    db.close();
    Ok(())
}

pub async fn delete_one(store_name: &str, id: &str) -> Result<(), String> {
    let db = open_db().await?;
    let tx = db
        .transaction(&[store_name], TransactionMode::ReadWrite)
        .map_err(|e| format!("{:?}", e))?;
    let store = tx.store(store_name).map_err(|e| format!("{:?}", e))?;
    store
        .delete(JsValue::from_str(id))
        .await
        .map_err(|e| format!("{:?}", e))?;
    drop(tx);
    db.close();
    Ok(())
}

pub async fn clear_store(store_name: &str) -> Result<(), String> {
    let db = open_db().await?;
    let tx = db
        .transaction(&[store_name], TransactionMode::ReadWrite)
        .map_err(|e| format!("{:?}", e))?;
    let store = tx.store(store_name).map_err(|e| format!("{:?}", e))?;
    store.clear().await.map_err(|e| format!("{:?}", e))?;
    drop(tx);
    db.close();
    Ok(())
}

pub async fn enqueue_sync(table: SyncTable, op: SyncOp, payload: Value) -> Result<(), String> {
    let task = SyncTask {
        id: None,
        op,
        table,
        payload,
        ts: now_ms(),
        attempts: 0,
        last_error: None,
    };
    let db = open_db().await?;
    let tx = db
        .transaction(&["sync_queue"], TransactionMode::ReadWrite)
        .map_err(|e| format!("{:?}", e))?;
    let store = tx.store("sync_queue").map_err(|e| format!("{:?}", e))?;
    let js_val = serde_wasm_bindgen::to_value(&task).map_err(|e| e.to_string())?;
    store
        .add(&js_val, None)
        .await
        .map_err(|e| format!("{:?}", e))?;
    drop(tx);
    db.close();
    Ok(())
}

pub async fn pending_sync_count() -> usize {
    let Ok(db) = open_db().await else { return 0 };
    let Ok(tx) = db.transaction(&["sync_queue"], TransactionMode::ReadOnly) else {
        return 0;
    };
    let Ok(store) = tx.store("sync_queue") else {
        return 0;
    };
    let count = store.count(None).await.unwrap_or(0);
    drop(tx);
    db.close();
    count as usize
}

pub async fn has_pending_sync(table: SyncTable) -> bool {
    let tasks: Vec<SyncTask> = get_all("sync_queue").await.unwrap_or_default();
    tasks.iter().any(|t| t.table == table)
}

fn task_dedup_key(task: &SyncTask) -> String {
    if task.table == SyncTable::HabitCompletions {
        let u = task.payload.get("user_id").and_then(Value::as_str).unwrap_or("");
        let h = task.payload.get("habit_type").and_then(Value::as_str).unwrap_or("");
        let d = task.payload.get("date").and_then(Value::as_str).unwrap_or("");
        return format!("{}|{}|{}|{}", task.table.as_str(), u, h, d);
    }
    if task.table == SyncTable::DailySteps {
        let u = task.payload.get("user_id").and_then(Value::as_str).unwrap_or("");
        let d = task.payload.get("date").and_then(Value::as_str).unwrap_or("");
        return format!("{}|{}|{}", task.table.as_str(), u, d);
    }
    let id = task.payload.get("id").and_then(Value::as_str).unwrap_or("");
    format!("{}|{}", task.table.as_str(), id)
}

async fn delete_sync_id(id: u64) -> Result<(), String> {
    let db = open_db().await?;
    let tx = db
        .transaction(&["sync_queue"], TransactionMode::ReadWrite)
        .map_err(|e| format!("{:?}", e))?;
    let store = tx.store("sync_queue").map_err(|e| format!("{:?}", e))?;
    store
        .delete(JsValue::from_f64(id as f64))
        .await
        .map_err(|e| format!("{:?}", e))?;
    drop(tx);
    db.close();
    Ok(())
}

async fn compact_queue() -> Vec<SyncTask> {
    let mut all: Vec<SyncTask> = get_all("sync_queue").await.unwrap_or_default();
    all.sort_by(|a, b| a.ts.partial_cmp(&b.ts).unwrap_or(std::cmp::Ordering::Equal));
    let mut last_by_key: HashMap<String, u64> = HashMap::new();
    for task in &all {
        if let Some(id) = task.id {
            last_by_key.insert(task_dedup_key(task), id);
        }
    }
    let keep: HashSet<u64> = last_by_key.into_values().collect();
    let mut kept = Vec::new();
    for task in all {
        if let Some(id) = task.id {
            if keep.contains(&id) {
                kept.push(task);
            } else {
                let _ = delete_sync_id(id).await;
            }
        }
    }
    kept
}

pub async fn drain_queue() -> (usize, usize) {
    if !is_supabase_configured() || !is_online() {
        return (0, 0);
    }
    let tasks = compact_queue().await;
    let mut ok = 0;
    let mut failed = 0;
    for mut task in tasks.into_iter().take(50) {
        if !is_online() {
            break;
        }
        let Some(id) = task.id else { continue };
        match run_sync_task(&task).await {
            Ok(()) => {
                let _ = delete_sync_id(id).await;
                ok += 1;
            }
            Err(err) => {
                failed += 1;
                task.attempts += 1;
                let permanent = err.contains("HTTP 400")
                    || err.contains("HTTP 403")
                    || err.contains("HTTP 404")
                    || err.contains("HTTP 409")
                    || err.contains("HTTP 422");
                if permanent || task.attempts >= 3 {
                    let _ = delete_sync_id(id).await;
                } else {
                    task.last_error = Some(err);
                    let _ = put_one("sync_queue", &task).await;
                }
            }
        }
    }
    (ok, failed)
}

pub async fn build_backup() -> Result<(String, String, usize), String> {
    let data = BackupData {
        habit_completions: get_all::<HabitCompletion>("habit_completions").await?,
        daily_steps: get_all::<DailySteps>("daily_steps").await.unwrap_or_default(),
        exercises: get_all::<Exercise>("exercises").await?,
        workout_sets: get_all::<WorkoutSet>("workout_sets").await?,
        cardio_workouts: get_all::<CardioWorkout>("cardio_workouts").await?,
        journal_entries: get_all::<JournalEntry>("journal_entries").await?,
        task_lists: get_all::<TaskList>("task_lists").await?,
        tasks: get_all::<Task>("tasks").await?,
        task_subtasks: get_all::<Subtask>("task_subtasks").await?,
    };
    let total = data.habit_completions.len()
        + data.daily_steps.len()
        + data.exercises.len()
        + data.workout_sets.len()
        + data.cardio_workouts.len()
        + data.journal_entries.len()
        + data.task_lists.len()
        + data.tasks.len()
        + data.task_subtasks.len();
    let file = BackupFile {
        app: BACKUP_APP_ID.to_string(),
        schema_version: BACKUP_SCHEMA_VERSION,
        exported_at: now_iso_utc(),
        data,
    };
    let json_text = serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?;
    let filename = format!("habit-backup-{}.json", iso_today());
    Ok((json_text, filename, total))
}

pub async fn import_backup_json(raw: &str) -> Result<usize, String> {
    let parsed: BackupFile =
        serde_json::from_str(raw).map_err(|_| "Файл не является корректной резервной копией Habit".to_string())?;
    if parsed.app != BACKUP_APP_ID {
        return Err("Это не файл резервной копии Habit".to_string());
    }
    if parsed.schema_version > BACKUP_SCHEMA_VERSION {
        return Err("Версия резервной копии не поддерживается".to_string());
    }
    let d = parsed.data;
    bulk_put("habit_completions", &d.habit_completions).await?;
    bulk_put("daily_steps", &d.daily_steps).await?;
    bulk_put("exercises", &d.exercises).await?;
    bulk_put("workout_sets", &d.workout_sets).await?;
    bulk_put("cardio_workouts", &d.cardio_workouts).await?;
    bulk_put("journal_entries", &d.journal_entries).await?;
    bulk_put("task_lists", &d.task_lists).await?;
    bulk_put("tasks", &d.tasks).await?;
    bulk_put("task_subtasks", &d.task_subtasks).await?;

    for row in &d.habit_completions {
        if let Ok(v) = serde_json::to_value(row) {
            let _ = enqueue_sync(SyncTable::HabitCompletions, SyncOp::Upsert, v).await;
        }
    }
    for row in &d.daily_steps {
        if let Ok(v) = serde_json::to_value(row) {
            let _ = enqueue_sync(SyncTable::DailySteps, SyncOp::Upsert, v).await;
        }
    }
    for row in &d.journal_entries {
        if let Ok(v) = serde_json::to_value(row) {
            let _ = enqueue_sync(SyncTable::JournalEntries, SyncOp::Upsert, v).await;
        }
    }
    for row in &d.workout_sets {
        if let Ok(v) = serde_json::to_value(row) {
            let _ = enqueue_sync(SyncTable::WorkoutSets, SyncOp::Upsert, v).await;
        }
    }
    for row in &d.cardio_workouts {
        if let Ok(v) = serde_json::to_value(row) {
            let _ = enqueue_sync(SyncTable::CardioWorkouts, SyncOp::Upsert, v).await;
        }
    }
    for row in &d.task_lists {
        if let Ok(v) = serde_json::to_value(row) {
            let _ = enqueue_sync(SyncTable::TaskLists, SyncOp::Upsert, v).await;
        }
    }
    for row in &d.tasks {
        if let Ok(v) = serde_json::to_value(row) {
            let _ = enqueue_sync(SyncTable::Tasks, SyncOp::Upsert, v).await;
        }
    }
    for row in &d.task_subtasks {
        if let Ok(v) = serde_json::to_value(row) {
            let _ = enqueue_sync(SyncTable::TaskSubtasks, SyncOp::Upsert, v).await;
        }
    }

    let total = d.habit_completions.len()
        + d.daily_steps.len()
        + d.exercises.len()
        + d.workout_sets.len()
        + d.cardio_workouts.len()
        + d.journal_entries.len()
        + d.task_lists.len()
        + d.tasks.len()
        + d.task_subtasks.len();
    Ok(total)
}

pub async fn reset_local_data() -> Result<bool, String> {
    let _ = drain_queue().await;
    if pending_sync_count().await > 0 {
        return Ok(false);
    }
    for s in DATA_STORES {
        clear_store(s).await?;
    }
    Ok(true)
}

pub async fn request_persistent_storage() -> bool {
    let Some(win) = web_sys::window() else { return false };
    let storage = win.navigator().storage();
    if let Ok(p) = storage.persisted() {
        if let Ok(v) = JsFuture::from(p).await {
            if v.as_bool() == Some(true) {
                return true;
            }
        }
    }
    if let Ok(p) = storage.persist() {
        if let Ok(v) = JsFuture::from(p).await {
            return v.as_bool() == Some(true);
        }
    }
    false
}

pub async fn query_storage_status() -> StorageStatus {
    let Some(win) = web_sys::window() else {
        return StorageStatus::default();
    };
    let storage = win.navigator().storage();
    let persisted = match storage.persisted() {
        Ok(p) => JsFuture::from(p)
            .await
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        Err(_) => return StorageStatus { persisted: false, supported: false, usage: None },
    };
    let usage = match storage.estimate() {
        Ok(p) => JsFuture::from(p).await.ok().and_then(|v| {
            js_sys::Reflect::get(&v, &JsValue::from_str("usage"))
                .ok()
                .and_then(|u| u.as_f64())
        }),
        Err(_) => None,
    };
    StorageStatus {
        persisted,
        supported: true,
        usage,
    }
}
