use gloo_net::http::Request;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::future::Future;
use std::pin::pin;
use std::task::Poll;

use crate::config::{
    is_supabase_configured, supabase_anon_key, supabase_url, AUTH_STORAGE_KEY,
    LAST_USER_STORAGE_KEY,
};
use crate::dates::now_iso_utc;
use crate::models::{
    AuthSession, AuthUser, CardioWorkout, DailySteps, Exercise, HabitCompletion, JournalEntry,
    StepSyncConfig, Subtask, SyncOp, SyncTable, SyncTask, Task, TaskList, UserProfile, WorkoutSet,
};

const JWT_SKEW_MS: f64 = 120_000.0;
const HTTP_TIMEOUT_MS: u32 = 12_000;

async fn with_http_timeout<T, F: Future<Output = Result<T, String>>>(fut: F) -> Result<T, String> {
    let mut fut = pin!(fut);
    let mut timer = pin!(gloo_timers::future::TimeoutFuture::new(HTTP_TIMEOUT_MS));
    std::future::poll_fn(|cx| {
        if let Poll::Ready(res) = fut.as_mut().poll(cx) {
            return Poll::Ready(res);
        }
        if let Poll::Ready(()) = timer.as_mut().poll(cx) {
            return Poll::Ready(Err("Превышено время ожидания сервера".to_string()));
        }
        Poll::Pending
    })
    .await
}

pub fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub fn is_online() -> bool {
    web_sys::window()
        .map(|w| w.navigator().on_line())
        .unwrap_or(true)
}

pub fn persist_last_user_id(user_id: Option<&str>) {
    let Some(ls) = local_storage() else { return };
    match user_id {
        Some(id) if !id.is_empty() => {
            let _ = ls.set_item(LAST_USER_STORAGE_KEY, id);
        }
        _ => {
            let _ = ls.remove_item(LAST_USER_STORAGE_KEY);
        }
    }
}

pub fn read_last_user_id() -> Option<String> {
    local_storage()?.get_item(LAST_USER_STORAGE_KEY).ok().flatten()
}

pub fn persist_session(session: Option<&AuthSession>) {
    let Some(ls) = local_storage() else { return };
    match session {
        Some(s) => {
            if let Ok(raw) = serde_json::to_string(s) {
                let _ = ls.set_item(AUTH_STORAGE_KEY, &raw);
            }
            if let Some(u) = &s.user {
                persist_last_user_id(Some(&u.id));
            }
        }
        None => {
            let _ = ls.remove_item(AUTH_STORAGE_KEY);
        }
    }
}

pub fn read_persisted_session() -> Option<AuthSession> {
    let raw = local_storage()?.get_item(AUTH_STORAGE_KEY).ok().flatten()?;
    let parsed: Value = serde_json::from_str(&raw).ok()?;
    let target = parsed
        .get("currentSession")
        .or_else(|| parsed.get("session"))
        .unwrap_or(&parsed);
    serde_json::from_value::<AuthSession>(target.clone()).ok()
}

fn decode_jwt_payload(token: &str) -> Option<Value> {
    let part = token.split('.').nth(1)?;
    let mut b64 = part.replace('-', "+").replace('_', "/");
    while b64.len() % 4 != 0 {
        b64.push('=');
    }
    let decoded = web_sys::window()?.atob(&b64).ok()?;
    serde_json::from_str(&decoded).ok()
}

pub fn is_access_token_valid(token: &str) -> bool {
    let Some(payload) = decode_jwt_payload(token) else {
        return false;
    };
    let Some(exp) = payload.get("exp").and_then(Value::as_f64) else {
        return false;
    };
    exp * 1000.0 > js_sys::Date::now() + JWT_SKEW_MS
}

pub fn user_from_token(token: &str) -> Option<AuthUser> {
    let payload = decode_jwt_payload(token)?;
    let id = payload.get("sub").and_then(Value::as_str)?.to_string();
    let email = payload.get("email").and_then(Value::as_str).map(str::to_string);
    Some(AuthUser { id, email })
}

pub fn current_access_token() -> Option<String> {
    let s = read_persisted_session()?;
    if s.access_token.is_empty() {
        None
    } else {
        Some(s.access_token)
    }
}

fn auth_bearer() -> String {
    current_access_token().unwrap_or_else(|| supabase_anon_key().to_string())
}

fn rest_url(path_and_query: &str) -> String {
    format!(
        "{}/rest/v1/{}",
        supabase_url().trim_end_matches('/'),
        path_and_query
    )
}

fn auth_url(path: &str) -> String {
    format!("{}/auth/v1/{}", supabase_url().trim_end_matches('/'), path)
}

fn functions_url(name: &str) -> String {
    format!("{}/functions/v1/{}", supabase_url().trim_end_matches('/'), name)
}

pub fn localize_auth_error(message: &str, status: u16) -> String {
    let m = message.to_lowercase();
    if status == 429 || m.contains("rate limit") || m.contains("too many") {
        return "Слишком много запросов. Попробуй через минуту.".to_string();
    }
    if m.contains("invalid email") || m.contains("email_address_invalid") {
        return "Некорректный email.".to_string();
    }
    if m.contains("email not confirmed") || m.contains("email_not_confirmed") {
        return "Email не подтверждён. Проверь почту.".to_string();
    }
    if m.contains("signups not allowed") || m.contains("signup is disabled") {
        return "Регистрация отключена.".to_string();
    }
    if m.contains("network") || m.contains("failed to fetch") {
        return "Нет связи. Проверь интернет.".to_string();
    }
    if m.contains("user not found") {
        return "Пользователь не найден.".to_string();
    }
    if m.contains("invalid login credentials") || m.contains("invalid_credentials") {
        return "Неверный email или пароль.".to_string();
    }
    "Не удалось войти. Попробуй позже.".to_string()
}

pub async fn sign_in_with_password(email: &str, password: &str) -> Result<AuthSession, String> {
    if !is_supabase_configured() {
        return Err("Supabase не настроен. Заполни PUBLIC_SUPABASE_* в .env".to_string());
    }
    let body = json!({ "email": email, "password": password });
    let resp = Request::post(&auth_url("token?grant_type=password"))
        .header("apikey", supabase_anon_key())
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|_| "Нет связи. Проверь интернет.".to_string())?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !(200..300).contains(&status) {
        let msg = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| {
                v.get("error_description")
                    .or_else(|| v.get("msg"))
                    .or_else(|| v.get("message"))
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .unwrap_or(text);
        return Err(localize_auth_error(&msg, status));
    }

    let mut session: AuthSession =
        serde_json::from_str(&text).map_err(|_| "Некорректный ответ авторизации".to_string())?;
    if session.user.is_none() {
        session.user = user_from_token(&session.access_token);
    }
    persist_session(Some(&session));
    Ok(session)
}

pub async fn refresh_session(refresh_token: &str) -> Result<AuthSession, String> {
    if !is_supabase_configured() {
        return Err("Supabase не настроен".to_string());
    }
    let body = json!({ "refresh_token": refresh_token });
    let resp = Request::post(&auth_url("token?grant_type=refresh_token"))
        .header("apikey", supabase_anon_key())
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !(200..300).contains(&resp.status()) {
        return Err(format!("refresh HTTP {}", resp.status()));
    }
    let text = resp.text().await.map_err(|e| e.to_string())?;
    let mut session: AuthSession = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if session.user.is_none() {
        session.user = user_from_token(&session.access_token);
    }
    persist_session(Some(&session));
    Ok(session)
}

pub async fn sign_out_remote() {
    if is_supabase_configured() && is_online() {
        if let Some(token) = current_access_token() {
            let _ = Request::post(&auth_url("logout"))
                .header("apikey", supabase_anon_key())
                .header("Authorization", &format!("Bearer {}", token))
                .send()
                .await;
        }
    }
    persist_session(None);
    persist_last_user_id(None);
}

pub async fn ensure_fresh_session() -> Option<AuthSession> {
    let persisted = read_persisted_session()?;
    if is_access_token_valid(&persisted.access_token) {
        return Some(persisted);
    }
    if !is_online() || persisted.refresh_token.is_empty() {
        return None;
    }
    refresh_session(&persisted.refresh_token).await.ok()
}

async fn get_json<T: DeserializeOwned>(query: &str) -> Result<T, String> {
    let _ = ensure_fresh_session().await;
    with_http_timeout(async move {
        let resp = Request::get(&rest_url(query))
            .header("apikey", supabase_anon_key())
            .header("Authorization", &format!("Bearer {}", auth_bearer()))
            .header("Accept", "application/json")
            .header("x-client-info", "habit-tracker-rust")
            .send()
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        let text = resp.text().await.map_err(|e| e.to_string())?;
        if !(200..300).contains(&status) {
            return Err(format!("HTTP {}: {}", status, text));
        }
        serde_json::from_str(&text).map_err(|e| e.to_string())
    })
    .await
}

pub async fn post_upsert(table: &str, payload: &Value, on_conflict: Option<&str>) -> Result<(), String> {
    let _ = ensure_fresh_session().await;
    let query = match on_conflict {
        Some(cols) => format!("{}?on_conflict={}", table, cols),
        None => table.to_string(),
    };
    let body = payload.to_string();
    let tbl = table.to_string();
    with_http_timeout(async move {
        let resp = Request::post(&rest_url(&query))
            .header("apikey", supabase_anon_key())
            .header("Authorization", &format!("Bearer {}", auth_bearer()))
            .header("Content-Type", "application/json")
            .header("Prefer", "resolution=merge-duplicates,return=minimal")
            .header("x-client-info", "habit-tracker-rust")
            .body(body)
            .map_err(|e| e.to_string())?
            .send()
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        if !(200..300).contains(&status) {
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("upsert {} HTTP {}: {}", tbl, status, text));
        }
        Ok(())
    })
    .await
}

pub async fn delete_query(query: &str) -> Result<(), String> {
    let _ = ensure_fresh_session().await;
    let q = query.to_string();
    with_http_timeout(async move {
        let resp = Request::delete(&rest_url(&q))
            .header("apikey", supabase_anon_key())
            .header("Authorization", &format!("Bearer {}", auth_bearer()))
            .header("Prefer", "return=minimal")
            .header("x-client-info", "habit-tracker-rust")
            .send()
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        if !(200..300).contains(&status) {
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("delete {} HTTP {}: {}", q, status, text));
        }
        Ok(())
    })
    .await
}

pub async fn run_sync_task(task: &SyncTask) -> Result<(), String> {
    let table = task.table.as_str();
    match task.op {
        SyncOp::Upsert => {
            let conflict = match task.table {
                SyncTable::HabitCompletions => Some("user_id,habit_type,date"),
                SyncTable::DailySteps => Some("user_id,date"),
                SyncTable::JournalEntries => Some("user_id,date"),
                _ => None,
            };
            post_upsert(table, &task.payload, conflict).await
        }
        SyncOp::Delete => {
            if task.table == SyncTable::HabitCompletions {
                let uid = task.payload.get("user_id").and_then(Value::as_str).unwrap_or("");
                let ht = task.payload.get("habit_type").and_then(Value::as_str).unwrap_or("");
                let date = task.payload.get("date").and_then(Value::as_str).unwrap_or("");
                let q = format!(
                    "habit_completions?user_id=eq.{}&habit_type=eq.{}&date=eq.{}",
                    uid, ht, date
                );
                return delete_query(&q).await;
            }
            let id = task
                .payload
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("delete {}: missing id", table))?;
            let q = format!("{}?id=eq.{}", table, id);
            delete_query(&q).await
        }
    }
}

pub async fn fetch_habit_completions_range(
    user_id: &str,
    from: &str,
    to: &str,
) -> Result<Vec<HabitCompletion>, String> {
    let q = format!(
        "habit_completions?select=*&user_id=eq.{}&date=gte.{}&date=lte.{}&order=date.asc",
        user_id, from, to
    );
    get_json(&q).await
}

pub async fn fetch_daily_steps_range(
    user_id: &str,
    from: &str,
    to: &str,
) -> Result<Vec<DailySteps>, String> {
    let q = format!(
        "daily_steps?select=*&user_id=eq.{}&date=gte.{}&date=lte.{}&order=date.desc",
        user_id, from, to
    );
    get_json(&q).await
}

pub async fn fetch_or_create_step_sync(timezone: &str) -> Result<StepSyncConfig, String> {
    let _ = ensure_fresh_session().await;
    let body = json!({ "p_timezone": timezone });
    let resp = Request::post(&rest_url("rpc/get_or_create_step_sync"))
        .header("apikey", supabase_anon_key())
        .header("Authorization", &format!("Bearer {}", auth_bearer()))
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = resp.status();
    let text = resp.text().await.map_err(|e| e.to_string())?;
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {}: {}", status, text));
    }
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

pub async fn update_step_sync_target(user_id: &str, daily_target: u32) -> Result<(), String> {
    let payload = json!({
        "user_id": user_id,
        "daily_target": daily_target,
        "updated_at": now_iso_utc(),
    });
    post_upsert("user_step_sync", &payload, Some("user_id")).await
}

pub fn step_sync_webhook_url(token: &str) -> String {
    format!("{}?token={}", functions_url("sync-steps"), token)
}

pub async fn fetch_exercises() -> Result<Vec<Exercise>, String> {
    get_json("exercises?select=*&order=muscle_group.asc,sort_order.asc.nullslast,name.asc").await
}

pub async fn fetch_workout_sets(
    user_id: &str,
    from: &str,
    to: &str,
) -> Result<Vec<WorkoutSet>, String> {
    let q = format!(
        "workout_sets?select=*&user_id=eq.{}&date=gte.{}&date=lte.{}&order=created_at.asc",
        user_id, from, to
    );
    get_json(&q).await
}

pub async fn fetch_cardio(
    user_id: &str,
    from: &str,
    to: &str,
) -> Result<Vec<CardioWorkout>, String> {
    let q = format!(
        "cardio_workouts?select=*&user_id=eq.{}&date=gte.{}&date=lte.{}&order=date.desc",
        user_id, from, to
    );
    get_json(&q).await
}

pub async fn fetch_journal(
    user_id: &str,
    from: &str,
    to: &str,
) -> Result<Vec<JournalEntry>, String> {
    let q = format!(
        "journal_entries?select=*&user_id=eq.{}&date=gte.{}&date=lte.{}&order=date.desc",
        user_id, from, to
    );
    get_json(&q).await
}

pub async fn fetch_journal_day(user_id: &str, date: &str) -> Result<Option<JournalEntry>, String> {
    let q = format!(
        "journal_entries?select=*&user_id=eq.{}&date=eq.{}&limit=1",
        user_id, date
    );
    let rows: Vec<JournalEntry> = get_json(&q).await?;
    Ok(rows.into_iter().next())
}

pub async fn fetch_user_profile(user_id: &str) -> Result<Option<UserProfile>, String> {
    let q = format!("user_profiles?select=*&id=eq.{}&limit=1", user_id);
    let rows: Vec<UserProfile> = get_json(&q).await?;
    Ok(rows.into_iter().next())
}

pub async fn upsert_user_profile(user_id: &str, display_name: &str) -> Result<(), String> {
    let payload = json!({
        "id": user_id,
        "display_name": display_name,
        "updated_at": now_iso_utc(),
    });
    post_upsert("user_profiles", &payload, Some("id")).await
}

pub async fn fetch_task_lists(user_id: &str) -> Result<Vec<TaskList>, String> {
    let q = format!(
        "task_lists?select=*&user_id=eq.{}&order=sort_order.asc,created_at.asc",
        user_id
    );
    get_json(&q).await
}

pub async fn fetch_tasks(user_id: &str) -> Result<Vec<Task>, String> {
    let q = format!(
        "tasks?select=*&user_id=eq.{}&order=sort_order.asc,created_at.desc",
        user_id
    );
    get_json(&q).await
}

pub async fn fetch_subtasks(user_id: &str) -> Result<Vec<Subtask>, String> {
    let q = format!(
        "task_subtasks?select=*&user_id=eq.{}&order=sort_order.asc,created_at.asc",
        user_id
    );
    get_json(&q).await
}

pub async fn fetch_reminder_enabled(user_id: &str) -> Result<bool, String> {
    let q = format!(
        "user_push_reminders?select=reminders_enabled&user_id=eq.{}&limit=1",
        user_id
    );
    let rows: Vec<Value> = get_json(&q).await?;
    Ok(rows
        .first()
        .and_then(|v| v.get("reminders_enabled"))
        .and_then(Value::as_bool)
        .unwrap_or(false))
}

pub async fn upsert_reminder_settings(
    user_id: &str,
    enabled: Option<bool>,
    timezone: &str,
    base_path: &str,
) -> Result<(), String> {
    let mut payload = json!({
        "user_id": user_id,
        "user_timezone": timezone,
        "app_base_path": base_path,
        "updated_at": now_iso_utc(),
    });
    if let Some(en) = enabled {
        payload["reminders_enabled"] = json!(en);
    }
    post_upsert("user_push_reminders", &payload, Some("user_id")).await
}

pub async fn upsert_push_subscription(
    user_id: &str,
    endpoint: &str,
    p256dh: &str,
    auth: &str,
) -> Result<(), String> {
    let payload = json!({
        "user_id": user_id,
        "endpoint": endpoint,
        "p256dh": p256dh,
        "auth": auth,
    });
    post_upsert("push_subscriptions", &payload, Some("user_id,endpoint")).await
}

pub async fn delete_push_subscriptions(user_id: &str) -> Result<(), String> {
    delete_query(&format!("push_subscriptions?user_id=eq.{}", user_id)).await
}

pub async fn invoke_edge_push_test(user_id: &str) -> Result<Value, String> {
    let session = ensure_fresh_session()
        .await
        .ok_or_else(|| "Нужен вход в аккаунт для серверного push".to_string())?;
    let body = json!({
        "test_user_id": user_id,
        "skip_window": true,
        "test": true,
    });
    let resp = Request::post(&functions_url("send-habit-reminders"))
        .header("apikey", supabase_anon_key())
        .header("Authorization", &format!("Bearer {}", session.access_token))
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    let parsed: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({ "error": text }));
    if !(200..300).contains(&status) {
        let msg = parsed
            .get("error")
            .or_else(|| parsed.get("message"))
            .and_then(Value::as_str)
            .unwrap_or("Ошибка Edge Function");
        return Err(msg.to_string());
    }
    Ok(parsed)
}
