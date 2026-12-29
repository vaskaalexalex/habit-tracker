use leptos::prelude::*;

#[component]
pub fn SvgIcon(
    #[prop(default = 20)] size: u32,
    #[prop(default = "")] class: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width=size
            height=size
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class=class
        >
            {children()}
        </svg>
    }
}

#[component]
pub fn IconHome(#[prop(default = 20)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8" />
            <path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
        </SvgIcon>
    }
}

#[component]
pub fn IconDumbbell(#[prop(default = 20)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M14.4 14.4 9.6 9.6" />
            <path d="M18.657 21.485a2 2 0 1 1-2.829-2.828l-1.767 1.768a2 2 0 1 1-2.829-2.829l6.364-6.364a2 2 0 1 1 2.829 2.829l-1.768 1.767a2 2 0 1 1 2.828 2.829z" />
            <path d="m21.5 21.5-1.4-1.4" />
            <path d="M3.9 3.9 2.5 2.5" />
            <path d="M6.404 12.768a2 2 0 1 1-2.829-2.829l1.768-1.767a2 2 0 1 1-2.828-2.829l2.828-2.828a2 2 0 1 1 2.829 2.828l1.767-1.768a2 2 0 1 1 2.829 2.829z" />
        </SvgIcon>
    }
}

#[component]
pub fn IconCode(#[prop(default = 20)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <polyline points="16 18 22 12 16 6" />
            <polyline points="8 6 2 12 8 18" />
        </SvgIcon>
    }
}

#[component]
pub fn IconBookOpen(#[prop(default = 20)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M12 7v14" />
            <path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z" />
        </SvgIcon>
    }
}

#[component]
pub fn IconNotebook(#[prop(default = 20)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M2 6h4" />
            <path d="M2 10h4" />
            <path d="M2 14h4" />
            <path d="M2 18h4" />
            <rect width="16" height="20" x="4" y="2" rx="2" />
            <path d="M9.5 8h5" />
            <path d="M9.5 12H16" />
            <path d="M9.5 16H14" />
        </SvgIcon>
    }
}

#[component]
pub fn IconListChecks(#[prop(default = 20)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="m3 17 2 2 4-4" />
            <path d="m3 7 2 2 4-4" />
            <path d="M13 6h8" />
            <path d="M13 12h8" />
            <path d="M13 18h8" />
        </SvgIcon>
    }
}

#[component]
pub fn IconUser(#[prop(default = 20)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2" />
            <circle cx="12" cy="7" r="4" />
        </SvgIcon>
    }
}

#[component]
pub fn IconFlame(#[prop(default = 14)] size: u32, #[prop(default = "")] class: &'static str) -> impl IntoView {
    view! {
        <SvgIcon size=size class=class>
            <path d="M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 1 1-14 0c0-1.153.433-2.294 1-3a2.5 2.5 0 0 0 2.5 2.5z" />
        </SvgIcon>
    }
}

#[component]
pub fn IconCheck(#[prop(default = 18)] size: u32, #[prop(default = "")] class: &'static str) -> impl IntoView {
    view! {
        <SvgIcon size=size class=class>
            <path d="M20 6 9 17l-5-5" />
        </SvgIcon>
    }
}

#[component]
pub fn IconPlus(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M5 12h14" />
            <path d="M12 5v14" />
        </SvgIcon>
    }
}

#[component]
pub fn IconMinus(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M5 12h14" />
        </SvgIcon>
    }
}

#[component]
pub fn IconSettings(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <circle cx="12" cy="12" r="3" />
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
        </SvgIcon>
    }
}

#[component]
pub fn IconTimer(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <line x1="10" x2="14" y1="2" y2="2" />
            <line x1="12" x2="15" y1="14" y2="11" />
            <circle cx="12" cy="14" r="8" />
        </SvgIcon>
    }
}

#[component]
pub fn IconTrash(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M3 6h18" />
            <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6" />
            <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" />
        </SvgIcon>
    }
}

#[component]
pub fn IconX(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M18 6 6 18" />
            <path d="m6 6 12 12" />
        </SvgIcon>
    }
}

#[component]
pub fn IconChevronLeft(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="m15 18-6-6 6-6" />
        </SvgIcon>
    }
}

#[component]
pub fn IconChevronRight(#[prop(default = 18)] size: u32, #[prop(default = "")] class: &'static str) -> impl IntoView {
    view! {
        <SvgIcon size=size class=class>
            <path d="m9 18 6-6-6-6" />
        </SvgIcon>
    }
}

#[component]
pub fn IconChevronDown(#[prop(default = 16)] size: u32, #[prop(default = "")] class: &'static str) -> impl IntoView {
    view! {
        <SvgIcon size=size class=class>
            <path d="m6 9 6 6 6-6" />
        </SvgIcon>
    }
}

#[component]
pub fn IconHeartPulse(#[prop(default = 22)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z" />
            <path d="M3.22 12H9.5l.5-1 2 4.5 2-7 1.5 3.5h5.27" />
        </SvgIcon>
    }
}

#[component]
pub fn IconSave(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z" />
            <path d="M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7" />
            <path d="M7 3v4a1 1 0 0 0 1 1h7" />
        </SvgIcon>
    }
}

#[component]
pub fn IconSparkles(#[prop(default = 22)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z" />
        </SvgIcon>
    }
}

#[component]
pub fn IconMail(#[prop(default = 18)] size: u32, #[prop(default = "")] class: &'static str) -> impl IntoView {
    view! {
        <SvgIcon size=size class=class>
            <rect width="20" height="16" x="2" y="4" rx="2" />
            <path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7" />
        </SvgIcon>
    }
}

#[component]
pub fn IconLock(#[prop(default = 18)] size: u32, #[prop(default = "")] class: &'static str) -> impl IntoView {
    view! {
        <SvgIcon size=size class=class>
            <rect width="18" height="11" x="3" y="11" rx="2" ry="2" />
            <path d="M7 11V7a5 5 0 0 1 10 0v4" />
        </SvgIcon>
    }
}

#[component]
pub fn IconEye(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0" />
            <circle cx="12" cy="12" r="3" />
        </SvgIcon>
    }
}

#[component]
pub fn IconEyeOff(#[prop(default = 16)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49" />
            <path d="M14.084 14.158a3 3 0 0 1-4.242-4.242" />
            <path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143" />
            <path d="m2 2 20 20" />
        </SvgIcon>
    }
}

#[component]
pub fn IconAlarmClock(#[prop(default = 14)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <circle cx="12" cy="13" r="8" />
            <path d="M12 9v4l2 2" />
            <path d="M5 3 2 6" />
            <path d="m22 6-3-3" />
        </SvgIcon>
    }
}

#[component]
pub fn IconBell(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9" />
            <path d="M10.3 21a1.94 1.94 0 0 0 3.4 0" />
        </SvgIcon>
    }
}

#[component]
pub fn IconSun(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <circle cx="12" cy="12" r="4" />
            <path d="M12 2v2" />
            <path d="M12 20v2" />
            <path d="m4.93 4.93 1.41 1.41" />
            <path d="m17.66 17.66 1.41 1.41" />
            <path d="M2 12h2" />
            <path d="M20 12h2" />
            <path d="m6.34 17.66-1.41 1.41" />
            <path d="m19.07 4.93-1.41 1.41" />
        </SvgIcon>
    }
}

#[component]
pub fn IconMoon(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
        </SvgIcon>
    }
}

#[component]
pub fn IconGamepad(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <line x1="6" x2="10" y1="11" y2="11" />
            <line x1="8" x2="8" y1="9" y2="13" />
            <line x1="15" x2="15.01" y1="12" y2="12" />
            <line x1="18" x2="18.01" y1="10" y2="10" />
            <path d="M17.32 5H6.68a4 4 0 0 0-3.978 3.59c-.006.052-.01.101-.017.152C2.604 9.416 2 14.456 2 16a3 3 0 0 0 3 3c1 0 1.5-.5 2-1l1.414-1.414A2 2 0 0 1 9.828 16h4.344a2 2 0 0 1 1.414.586L17 18c.5.5 1 1 2 1a3 3 0 0 0 3-3c0-1.545-.604-6.584-.685-7.258-.007-.05-.011-.1-.017-.151A4 4 0 0 0 17.32 5z" />
        </SvgIcon>
    }
}

#[component]
pub fn IconRefresh(#[prop(default = 18)] size: u32, #[prop(default = "")] class: &'static str) -> impl IntoView {
    view! {
        <SvgIcon size=size class=class>
            <path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" />
            <path d="M21 3v5h-5" />
            <path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" />
            <path d="M8 16H3v5" />
        </SvgIcon>
    }
}

#[component]
pub fn IconLogOut(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" />
            <polyline points="16 17 21 12 16 7" />
            <line x1="21" x2="9" y1="12" y2="12" />
        </SvgIcon>
    }
}

#[component]
pub fn IconHardDrive(#[prop(default = 18)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <line x1="22" x2="2" y1="12" y2="12" />
            <path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z" />
        </SvgIcon>
    }
}

#[component]
pub fn IconShieldCheck(#[prop(default = 18)] size: u32, #[prop(default = "")] class: &'static str) -> impl IntoView {
    view! {
        <SvgIcon size=size class=class>
            <path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" />
            <path d="m9 12 2 2 4-4" />
        </SvgIcon>
    }
}

#[component]
pub fn IconDownload(#[prop(default = 14)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
            <polyline points="7 10 12 15 17 10" />
            <line x1="12" x2="12" y1="15" y2="3" />
        </SvgIcon>
    }
}

#[component]
pub fn IconUpload(#[prop(default = 14)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
            <polyline points="17 8 12 3 7 8" />
            <line x1="12" x2="12" y1="3" y2="15" />
        </SvgIcon>
    }
}

#[component]
pub fn IconCloudDownload(#[prop(default = 14)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <path d="M12 13v8l-4-4" />
            <path d="m12 21 4-4" />
            <path d="M4.393 15.269A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.436 8.284" />
        </SvgIcon>
    }
}

#[component]
pub fn IconSwords(#[prop(default = 22)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <polyline points="14.5 17.5 3 6 3 3 6 3 17.5 14.5" />
            <line x1="13" x2="19" y1="19" y2="13" />
            <line x1="16" x2="20" y1="16" y2="20" />
            <polyline points="14.5 6.5 18 3 21 3 21 6 17.5 9.5" />
            <line x1="5" x2="9" y1="14" y2="18" />
            <line x1="7" x2="4" y1="17" y2="20" />
        </SvgIcon>
    }
}

#[component]
pub fn IconCoins(#[prop(default = 13)] size: u32) -> impl IntoView {
    view! {
        <SvgIcon size=size>
            <circle cx="8" cy="8" r="6" />
            <path d="M18.09 10.37A6 6 0 1 1 10.34 18" />
            <path d="M7 6h1v4" />
        </SvgIcon>
    }
}

#[component]
pub fn IconHeartFilled(#[prop(default = 12)] size: u32) -> impl IntoView {
    view! {
        <svg xmlns="http://www.w3.org/2000/svg" width=size height=size viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2">
            <path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z" />
        </svg>
    }
}
