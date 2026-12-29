pub const DEFAULT_VAPID_PUBLIC_KEY: &str =
    "BHehNjCZwbeFPt_eSAPLJmUfmTNaZRDP6QgrUK5CQAwe2Vcx4ULvvTdaM315KgXFAVL4h69mx8Ocumkz8IKFJiQ";

pub const AUTH_STORAGE_KEY: &str = "habits-auth";
pub const LAST_USER_STORAGE_KEY: &str = "habits-last-user-id";
pub const PROFILE_NAME_KEY: &str = "habits-profile-name";
pub const THEME_STORAGE_KEY: &str = "theme";
pub const STRENGTH_DRAFT_KEY: &str = "strength-session-draft";

pub fn supabase_url() -> &'static str {
    option_env!("PUBLIC_SUPABASE_URL").unwrap_or("")
}

pub fn supabase_anon_key() -> &'static str {
    option_env!("PUBLIC_SUPABASE_ANON_KEY").unwrap_or("")
}

pub fn is_supabase_configured() -> bool {
    let u = supabase_url();
    let k = supabase_anon_key();
    !u.is_empty() && !k.is_empty() && !u.contains("your-project-ref")
}

pub fn vapid_public_key() -> &'static str {
    match option_env!("PUBLIC_VAPID_PUBLIC_KEY") {
        Some(v) if !v.is_empty() => v,
        _ => DEFAULT_VAPID_PUBLIC_KEY,
    }
}

pub fn local_build_id() -> &'static str {
    match option_env!("PUBLIC_APP_BUILD_ID") {
        Some(v) if !v.is_empty() => v,
        _ => "dev",
    }
}

pub fn base_path() -> &'static str {
    option_env!("BASE_PATH").unwrap_or("")
}

pub fn app_path(subpath: &str) -> String {
    let base = base_path().trim_end_matches('/');
    if base.is_empty() {
        if subpath.starts_with('/') {
            subpath.to_string()
        } else {
            format!("/{}", subpath)
        }
    } else if subpath == "/" || subpath.is_empty() {
        format!("{}/", base)
    } else if subpath.starts_with('/') {
        format!("{}{}", base, subpath)
    } else {
        format!("{}/{}", base, subpath)
    }
}

pub fn short_build_id(id: &str) -> String {
    if id.len() > 7 {
        id[..7].to_string()
    } else {
        id.to_string()
    }
}

#[cfg(target_arch = "wasm32")]
pub fn nav_opts() -> leptos_router::NavigateOptions {
    leptos_router::NavigateOptions {
        resolve: false,
        ..Default::default()
    }
}
