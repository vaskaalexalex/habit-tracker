use gloo_net::http::Request;
use gloo_timers::future::TimeoutFuture;
use js_sys::{Reflect, Uint8Array};
use serde::Deserialize;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Notification, NotificationOptions, NotificationPermission, PushSubscriptionOptionsInit};

use crate::config::{app_path, base_path, is_supabase_configured, vapid_public_key};
use crate::supabase::{
    delete_push_subscriptions, fetch_reminder_enabled, invoke_edge_push_test, is_online,
    upsert_push_subscription, upsert_reminder_settings,
};

#[derive(Debug, Clone, Deserialize)]
pub struct BuildMeta {
    pub id: String,
    #[serde(rename = "builtAt", default)]
    pub built_at: String,
}

pub fn device_timezone() -> String {
    let opts = js_sys::Intl::DateTimeFormat::new(&js_sys::Array::new(), &js_sys::Object::new())
        .resolved_options();
    Reflect::get(&opts, &JsValue::from_str("timeZone"))
        .ok()
        .and_then(|v| v.as_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "UTC".to_string())
}

pub async fn register_service_worker() -> Option<web_sys::ServiceWorkerRegistration> {
    let win = web_sys::window()?;
    let sw = win.navigator().service_worker();
    let sw_url = app_path("/sw.js");
    let promise = sw.register(&sw_url);
    let val = JsFuture::from(promise).await.ok()?;
    val.dyn_into::<web_sys::ServiceWorkerRegistration>().ok()
}

pub async fn fetch_deployed_build_meta() -> Option<BuildMeta> {
    let url = format!("{}?t={}", app_path("/build-id.json"), js_sys::Date::now() as u64);
    let resp = Request::get(&url).send().await.ok()?;
    if !resp.ok() {
        return None;
    }
    resp.json::<BuildMeta>().await.ok()
}

pub async fn force_app_update() -> Result<&'static str, String> {
    if !is_online() {
        return Err("Нужен интернет для обновления".to_string());
    }
    if let Some(win) = web_sys::window() {
        let sw = win.navigator().service_worker();
        if let Ok(regs_val) = JsFuture::from(sw.get_registrations()).await {
            if let Ok(arr) = regs_val.dyn_into::<js_sys::Array>() {
                for i in 0..arr.length() {
                    if let Ok(reg) = arr.get(i).dyn_into::<web_sys::ServiceWorkerRegistration>() {
                        if let Ok(p) = reg.unregister() {
                            let _ = JsFuture::from(p).await;
                        }
                    }
                }
            }
        }
        if let Ok(caches) = win.caches() {
            if let Ok(keys_val) = JsFuture::from(caches.keys()).await {
                if let Ok(arr) = keys_val.dyn_into::<js_sys::Array>() {
                    for i in 0..arr.length() {
                        if let Some(key) = arr.get(i).as_string() {
                            let _ = JsFuture::from(caches.delete(&key)).await;
                        }
                    }
                }
            }
        }
        let target = format!("{}?pwa_reset={}", app_path("/"), js_sys::Date::now() as u64);
        let _ = win.location().replace(&target);
    }
    Ok("reloading")
}

fn decode_vapid_bytes(b64_url: &str) -> Result<Uint8Array, String> {
    let win = web_sys::window().ok_or_else(|| "no window".to_string())?;
    let pad = (4 - (b64_url.len() % 4)) % 4;
    let mut b64 = b64_url.replace('-', "+").replace('_', "/");
    for _ in 0..pad {
        b64.push('=');
    }
    let raw = win.atob(&b64).map_err(|_| "invalid VAPID key".to_string())?;
    let bytes: Vec<u8> = raw.encode_utf16().map(|c| c as u8).collect();
    Ok(Uint8Array::from(bytes.as_slice()))
}

pub async fn get_reminders_enabled(user_id: &str) -> bool {
    if !is_supabase_configured() {
        return false;
    }
    fetch_reminder_enabled(user_id).await.unwrap_or(false)
}

pub async fn sync_reminder_timezone(user_id: &str) {
    if !is_supabase_configured() || !is_online() {
        return;
    }
    let _ = upsert_reminder_settings(user_id, None, &device_timezone(), base_path()).await;
}

pub async fn enable_habit_reminders(user_id: &str) -> Result<(), String> {
    if !is_supabase_configured() {
        return Err("Supabase не настроен".to_string());
    }
    let perm_promise = Notification::request_permission().map_err(|_| "Уведомления недоступны".to_string())?;
    let perm_val = JsFuture::from(perm_promise)
        .await
        .map_err(|_| "Не удалось запросить разрешение".to_string())?;
    let granted = perm_val.as_string().as_deref() == Some("granted")
        || Notification::permission() == NotificationPermission::Granted;
    if !granted {
        return Err("Разрешение на уведомления не выдано".to_string());
    }

    let reg = register_service_worker()
        .await
        .ok_or_else(|| "Не удалось зарегистрировать service worker".to_string())?;
    let pm = reg
        .push_manager()
        .map_err(|_| "Push не поддерживается".to_string())?;

    let existing = JsFuture::from(pm.get_subscription().map_err(|_| "push error".to_string())?)
        .await
        .ok()
        .and_then(|v| v.dyn_into::<web_sys::PushSubscription>().ok());

    let sub = match existing {
        Some(s) => s,
        None => {
            let key_arr = decode_vapid_bytes(vapid_public_key())?;
            let opts = PushSubscriptionOptionsInit::new();
            opts.set_user_visible_only(true);
            opts.set_application_server_key(&key_arr.into());
            let sub_promise = pm
                .subscribe_with_options(&opts)
                .map_err(|_| "Не удалось подписаться на push".to_string())?;
            JsFuture::from(sub_promise)
                .await
                .map_err(|_| "Не удалось подписаться на push".to_string())?
                .dyn_into::<web_sys::PushSubscription>()
                .map_err(|_| "Некорректная подписка".to_string())?
        }
    };

    let json = sub.to_json().map_err(|_| "Некорректная подписка".to_string())?;
    let endpoint = Reflect::get(&json, &JsValue::from_str("endpoint"))
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default();
    let keys = Reflect::get(&json, &JsValue::from_str("keys")).ok();
    let p256dh = keys
        .as_ref()
        .and_then(|k| Reflect::get(k, &JsValue::from_str("p256dh")).ok())
        .and_then(|v| v.as_string())
        .unwrap_or_default();
    let auth = keys
        .as_ref()
        .and_then(|k| Reflect::get(k, &JsValue::from_str("auth")).ok())
        .and_then(|v| v.as_string())
        .unwrap_or_default();

    if endpoint.is_empty() || p256dh.is_empty() || auth.is_empty() {
        return Err("Некорректная подписка push".to_string());
    }

    upsert_push_subscription(user_id, &endpoint, &p256dh, &auth).await?;
    upsert_reminder_settings(user_id, Some(true), &device_timezone(), base_path()).await?;
    Ok(())
}

pub async fn disable_habit_reminders(user_id: &str) -> Result<(), String> {
    if !is_supabase_configured() {
        return Err("Supabase не настроен".to_string());
    }
    if let Some(reg) = register_service_worker().await {
        if let Ok(pm) = reg.push_manager() {
            if let Ok(p) = pm.get_subscription() {
                if let Ok(val) = JsFuture::from(p).await {
                    if let Ok(sub) = val.dyn_into::<web_sys::PushSubscription>() {
                        if let Ok(up) = sub.unsubscribe() {
                            let _ = JsFuture::from(up).await;
                        }
                    }
                }
            }
        }
    }
    upsert_reminder_settings(user_id, Some(false), &device_timezone(), base_path()).await?;
    let _ = delete_push_subscriptions(user_id).await;
    Ok(())
}

pub async fn show_local_push_preview() -> Result<(), String> {
    TimeoutFuture::new(10_000).await;
    if Notification::permission() != NotificationPermission::Granted {
        return Err("Нет разрешения на уведомления".to_string());
    }
    let reg = register_service_worker()
        .await
        .ok_or_else(|| "Нет service worker".to_string())?;
    let opts = NotificationOptions::new();
    opts.set_body("Расскажи как прошел твой день.");
    opts.set_tag("habit-reminder");
    let promise = reg
        .show_notification_with_options("Привычки", &opts)
        .map_err(|_| "Не удалось показать уведомление".to_string())?;
    JsFuture::from(promise)
        .await
        .map_err(|_| "Не удалось показать уведомление".to_string())?;
    Ok(())
}

pub async fn request_server_push_test(user_id: &str) -> Result<(), String> {
    let payload = invoke_edge_push_test(user_id).await?;
    let ok = payload.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let sent = payload
        .get("reminders_sent")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    if !ok || sent < 1 {
        let err = payload
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("Push не отправлен");
        return Err(err.to_string());
    }
    Ok(())
}
