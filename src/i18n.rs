//! UI translations.
//!
//! Every language is one `Strings` value, so a missing translation is a
//! compile error rather than a blank label. The catalog matches the RustFS
//! Console locales (`en`, `ar`, `zh`, `zh-TW`, `ja`, `ko`, `de`, `fr`, `es`,
//! `pt`, `it`, `ru`, `tr`, `id`, `vi`). Known backend errors are localized
//! here while preserving dynamic details (paths, ports, hosts, exit codes, and
//! checksums). Release notes, platform names, and raw log lines stay verbatim.

use leptos::prelude::*;

const STORAGE_KEY: &str = "rustfs_lang";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ar,
    Zh,
    ZhTw,
    Ja,
    Ko,
    De,
    Fr,
    Es,
    Pt,
    It,
    Ru,
    Tr,
    Id,
    Vi,
}

impl Lang {
    /// Console `LOCALE_CODES` order. The language menu renders this sequence.
    pub const ALL: [Lang; 15] = [
        Lang::En,
        Lang::Ar,
        Lang::Zh,
        Lang::ZhTw,
        Lang::Ja,
        Lang::Ko,
        Lang::De,
        Lang::Fr,
        Lang::Es,
        Lang::Pt,
        Lang::It,
        Lang::Ru,
        Lang::Tr,
        Lang::Id,
        Lang::Vi,
    ];

    /// BCP 47 tag stored in `rustfs_lang` and copied onto `<html lang>`.
    /// The original four tags stay `en` / `zh-CN` / `fr` / `ja` so a choice
    /// saved by an older launcher still resolves.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ar => "ar",
            Lang::Zh => "zh-CN",
            Lang::ZhTw => "zh-TW",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::Es => "es",
            Lang::Pt => "pt",
            Lang::It => "it",
            Lang::Ru => "ru",
            Lang::Tr => "tr",
            Lang::Id => "id",
            Lang::Vi => "vi",
        }
    }

    /// Endonym shown in the language menu.
    pub fn endonym(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ar => "العربية",
            Lang::Zh => "简体中文",
            Lang::ZhTw => "繁體中文",
            Lang::Ja => "日本語",
            Lang::Ko => "한국어",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::Es => "Español",
            Lang::Pt => "Português",
            Lang::It => "Italiano",
            Lang::Ru => "Русский",
            Lang::Tr => "Türkçe",
            Lang::Id => "Bahasa Indonesia",
            Lang::Vi => "Tiếng Việt",
        }
    }

    /// Direction of the endonym itself. Menu layout still follows the UI.
    pub fn endonym_dir(self) -> &'static str {
        if self.is_rtl() {
            "rtl"
        } else {
            "ltr"
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Lang::Ar)
    }

    pub fn text_direction(self) -> &'static str {
        if self.is_rtl() {
            "rtl"
        } else {
            "ltr"
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::En => &EN,
            Lang::Ar => &AR,
            Lang::Zh => &ZH,
            Lang::ZhTw => &ZH_TW,
            Lang::Ja => &JA,
            Lang::Ko => &KO,
            Lang::De => &DE,
            Lang::Fr => &FR,
            Lang::Es => &ES,
            Lang::Pt => &PT,
            Lang::It => &IT,
            Lang::Ru => &RU,
            Lang::Tr => &TR,
            Lang::Id => &ID,
            Lang::Vi => &VI,
        }
    }

    /// Matches on the primary subtag, so `fr-CA` and `ja_JP` are recognised.
    /// Traditional Chinese (`zh-Hant`, `zh-TW`, `zh-HK`, `zh-MO`) maps to
    /// `zh-TW`; other Chinese tags stay Simplified.
    fn from_tag(tag: &str) -> Option<Lang> {
        let normalized = tag.trim().replace('_', "-");
        let mut parts = normalized
            .split('-')
            .filter(|part| !part.is_empty())
            .map(|part| part.to_ascii_lowercase());
        let primary = parts.next()?;
        let rest: Vec<String> = parts.collect();
        if primary == "zh" {
            return Some(if traditional_chinese(&rest) {
                Lang::ZhTw
            } else {
                Lang::Zh
            });
        }
        match primary.as_str() {
            "en" => Some(Lang::En),
            "ar" => Some(Lang::Ar),
            "ja" => Some(Lang::Ja),
            "ko" => Some(Lang::Ko),
            "de" => Some(Lang::De),
            "fr" => Some(Lang::Fr),
            "es" => Some(Lang::Es),
            "pt" => Some(Lang::Pt),
            "it" => Some(Lang::It),
            "ru" => Some(Lang::Ru),
            "tr" => Some(Lang::Tr),
            "id" => Some(Lang::Id),
            "vi" => Some(Lang::Vi),
            _ => None,
        }
    }
}

fn traditional_chinese(parts: &[String]) -> bool {
    if parts.iter().any(|part| part == "hant") {
        return true;
    }
    if parts.iter().any(|part| part == "hans") {
        return false;
    }
    parts
        .iter()
        .any(|part| matches!(part.as_str(), "tw" | "hk" | "mo"))
}

/// A language the user picked wins over the system language; anything the
/// launcher has no translation for falls back to English.
pub fn resolve_lang(saved: Option<&str>, system: Option<&str>) -> Lang {
    saved
        .and_then(Lang::from_tag)
        .or_else(|| system.and_then(Lang::from_tag))
        .unwrap_or(Lang::En)
}

fn saved_lang() -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item(STORAGE_KEY)
        .ok()?
}

fn system_lang() -> Option<String> {
    web_sys::window()?.navigator().language()
}

fn apply_document_lang(lang: Lang) {
    if let Some(root) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
    {
        let _ = root.set_attribute("lang", lang.code());
        let _ = root.set_attribute("dir", lang.text_direction());
    }
}

#[derive(Clone, Copy)]
pub struct I18n {
    lang: RwSignal<Lang>,
}

impl I18n {
    pub fn lang(self) -> Lang {
        self.lang.get()
    }

    /// Current language for event handlers that must not subscribe.
    pub fn lang_untracked(self) -> Lang {
        self.lang.get_untracked()
    }

    /// Strings for the current language; tracks the signal so views re-render
    /// when the language changes.
    pub fn t(self) -> &'static Strings {
        self.lang.get().strings()
    }

    /// Strings for event handlers and async tasks that must not subscribe.
    pub fn t_untracked(self) -> &'static Strings {
        self.lang.get_untracked().strings()
    }

    pub fn set(self, lang: Lang) {
        self.lang.set(lang);
        apply_document_lang(lang);
        if let Some(Ok(Some(storage))) = web_sys::window().map(|window| window.local_storage()) {
            let _ = storage.set_item(STORAGE_KEY, lang.code());
        }
    }
}

pub fn provide_i18n() -> I18n {
    let lang = resolve_lang(saved_lang().as_deref(), system_lang().as_deref());
    apply_document_lang(lang);
    let i18n = I18n {
        lang: RwSignal::new(lang),
    };
    provide_context(i18n);
    i18n
}

pub fn use_i18n() -> I18n {
    expect_context::<I18n>()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionLabel {
    Launching,
    Stop,
    Launch,
}

pub struct Strings {
    // Language switcher
    pub language: &'static str,

    // Header and status
    pub service_online: &'static str,
    pub service_offline: &'static str,
    pub settings: &'static str,
    pub close_settings: &'static str,
    pub settings_note: &'static str,

    // Pre-start form and overlays
    pub select_data_dir: &'static str,
    pub data_path: &'static str,
    pub data_path_placeholder: &'static str,
    pub browse: &'static str,
    pub host: &'static str,
    pub api_port: &'static str,
    pub console: &'static str,
    pub console_port: &'static str,
    pub change_admin: &'static str,
    pub close_change_admin: &'static str,
    pub admin_note: &'static str,
    pub access_key: &'static str,
    pub secret_key: &'static str,
    pub launching: &'static str,
    pub stop_rustfs: &'static str,
    pub launch_rustfs: &'static str,
    pub external_listener: &'static str,
    pub api_port_invalid: &'static str,
    pub console_port_invalid: &'static str,
    pub port_conflict: &'static str,
    pub data_path_required: &'static str,

    // Post-start endpoint and secondary actions
    pub endpoint_region: &'static str,
    pub reachability_lan: &'static str,
    pub reachability_local: &'static str,
    pub listening: &'static str,
    pub open_in_browser: &'static str,
    pub copy: &'static str,
    pub copied: &'static str,
    pub copy_failed: &'static str,
    pub open_console: &'static str,
    pub view_logs: &'static str,
    pub hide_logs: &'static str,
    pub logs_region: &'static str,

    // Footer and upgrade overlay
    pub current_version: fn(&str) -> String,
    pub current_version_with_rustfs: fn(&str, &str) -> String,
    pub product_links: &'static str,
    pub upgrade: &'static str,
    pub website: &'static str,
    pub docs: &'static str,
    pub github: &'static str,
    pub checking: &'static str,
    pub check_for_updates: &'static str,
    pub unknown: &'static str,
    pub source_installed: &'static str,
    pub source_bundled: &'static str,
    pub launcher_version: fn(&str) -> String,
    pub rustfs_version: fn(&str, &str) -> String,
    pub no_release_notes: &'static str,
    pub installing: &'static str,
    pub update_launcher: &'static str,
    pub update_rustfs: &'static str,
    pub launcher_up_to_date: &'static str,
    pub rustfs_up_to_date: &'static str,
    pub verified_download: &'static str,
    pub launcher_progress: &'static str,
    pub rustfs_progress: &'static str,

    // Toasts and confirmations
    pub launching_rustfs: &'static str,
    pub launch_succeeded: &'static str,
    pub stopping_rustfs: &'static str,
    pub rustfs_stopped: &'static str,
    pub all_up_to_date: &'static str,
    pub update_available: fn(&str) -> String,
    pub confirm_launcher_update: &'static str,
    pub confirm_rustfs_update: &'static str,
    pub create_dir_title: &'static str,
    pub create_dir_note: &'static str,
    pub create_dir_close: &'static str,
    pub cancel: &'static str,
    pub create_and_launch: &'static str,
    pub installing_launcher_update: &'static str,
    pub installing_rustfs_update: &'static str,
    pub dismiss_notification: &'static str,

    // First-screen failure reasons the launcher writes itself
    pub reason_launch_default: &'static str,
    pub reason_stop_default: &'static str,
    pub reason_upgrade_default: &'static str,
    pub reason_check_default: &'static str,
    pub reason_already_running: &'static str,
    pub reason_no_update: &'static str,
    pub reason_not_connected: &'static str,
    pub reason_unreadable_result: &'static str,
    pub reason_data_path_not_exist: fn(&str) -> String,
    pub reason_data_path_not_directory: fn(&str) -> String,
    pub reason_create_dir_failed: fn(&str) -> String,
    pub reason_invalid_data_path: fn(&str) -> String,
    pub reason_data_path_leading_dash: &'static str,
    pub reason_data_path_invalid_chars: &'static str,
    pub reason_log_dir_failed: fn(&str) -> String,
    pub reason_port_in_use: fn(&str) -> String,
    pub reason_invalid_bind_host: fn(&str) -> String,
    pub reason_binary_not_found: fn(&str) -> String,
    pub reason_binary_exec: fn(&str) -> String,
    pub reason_exit_code: fn(&str) -> String,
    pub reason_checksum_mismatch: fn(&str, &str, &str) -> String,
    pub reason_network_failed: fn(&str) -> String,
    pub reason_asset_not_found: fn(&str) -> String,

    // First-screen fixes
    pub fix_launch_default: &'static str,
    pub fix_stop_default: &'static str,
    pub fix_upgrade_default: &'static str,
    pub fix_check_default: &'static str,
    pub fix_choose_data_folder: &'static str,
    pub fix_create_folder: &'static str,
    pub fix_folder_not_file: &'static str,
    pub fix_pick_local_folder: &'static str,
    pub fix_writable_parent: &'static str,
    pub fix_port_in_use: &'static str,
    pub fix_different_ports: &'static str,
    pub fix_port_number: &'static str,
    pub fix_bind_host: &'static str,
    pub fix_public_credentials: &'static str,
    pub fix_already_running: &'static str,
    pub fix_binary_not_found: &'static str,
    pub fix_binary_exec: &'static str,
    pub fix_launch_exit: &'static str,
    pub fix_retry_rustfs_update: &'static str,
    pub fix_network_update: &'static str,
    pub fix_no_update: &'static str,
    pub fix_asset_missing: &'static str,
    pub fix_open_from_shell: &'static str,

    // Log viewer
    pub log_sources: &'static str,
    pub app_logs: &'static str,
    pub rustfs_output: &'static str,
    pub auto_scroll: &'static str,
    pub clear_logs: &'static str,
    pub clear: &'static str,
    pub no_logs: &'static str,
}

impl Strings {
    pub fn action_label(&self, label: ActionLabel) -> &'static str {
        match label {
            ActionLabel::Launching => self.launching,
            ActionLabel::Stop => self.stop_rustfs,
            ActionLabel::Launch => self.launch_rustfs,
        }
    }
}

pub const EN: Strings = Strings {
    language: "Language",

    service_online: "Service online",
    service_offline: "Service offline",
    settings: "Settings",
    close_settings: "Close settings",
    settings_note: "Host, port, and console apply the next time you launch. A new install fills in 0.0.0.0, so other devices on your network can connect. An empty host stays on this computer.",

    select_data_dir: "Select RustFS Data Directory",
    data_path: "Data path",
    data_path_placeholder: "Select or drop a data folder",
    browse: "Browse",
    host: "Host",
    api_port: "API port",
    console: "Console",
    console_port: "Management port",
    change_admin: "Change administrator",
    close_change_admin: "Close change administrator",
    admin_note: "These keys are used the next time you launch. RustFS keeps the keys shown on the main screen until then. The published default is rustfsadmin.",
    access_key: "Access key",
    secret_key: "Secret key",
    launching: "Launching…",
    stop_rustfs: "Stop RustFS",
    launch_rustfs: "Launch RustFS",
    external_listener: "Something is already listening on this host and port, but this launcher did not start it. Change the port in Settings, or stop that program, then launch.",
    api_port_invalid: "API port must be a number between 1 and 65535.",
    console_port_invalid: "Management port must be a number between 1 and 65535.",
    port_conflict: "API port and management port must be different.",
    data_path_required: "Data path is required.",

    endpoint_region: "Listening address and credentials",
    reachability_lan: "Other devices on your network can reach this endpoint. The keys below are the ones RustFS is using.",
    reachability_local: "Only this computer can reach this endpoint. The keys below are the ones RustFS is using.",
    listening: "Listening",
    open_in_browser: "Open in browser",
    copy: "Copy",
    copied: "Copied",
    copy_failed: "Could not copy. Select the value and copy it manually.",
    open_console: "Open Console",
    view_logs: "View logs",
    hide_logs: "Hide logs",
    logs_region: "Logs",

    current_version: |version| format!("Current version: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("Current version: {launcher} · RustFS {rustfs}")
    },
    product_links: "Product links",
    upgrade: "Upgrade",
    website: "Website",
    docs: "Docs",
    github: "GitHub",
    checking: "Checking…",
    check_for_updates: "Check for Updates",
    unknown: "unknown",
    source_installed: "installed",
    source_bundled: "bundled",
    launcher_version: |version| format!("Launcher {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "No release notes for this version.",
    installing: "Installing…",
    update_launcher: "Update Launcher",
    update_rustfs: "Update RustFS",
    launcher_up_to_date: "Launcher is up to date.",
    rustfs_up_to_date: "RustFS is up to date.",
    verified_download: "Verified download from the RustFS release feed.",
    launcher_progress: "Launcher update progress",
    rustfs_progress: "RustFS update progress",

    launching_rustfs: "Launching RustFS...",
    launch_succeeded: "RustFS launched successfully!",
    stopping_rustfs: "Stopping RustFS...",
    rustfs_stopped: "RustFS stopped",
    all_up_to_date: "You are running the latest versions",
    update_available: |found| format!("Update available: {found}"),
    confirm_launcher_update: "Updating the launcher stops the RustFS service it manages and restarts the app once the update is installed. Continue?",
    confirm_rustfs_update: "Updating RustFS stops the service managed by this launcher. Launch it again afterwards to use the new build. Continue?",
    create_dir_title: "Create missing data directory?",
    create_dir_note: "The following directories do not exist yet. Confirm to create them and continue launching RustFS, or cancel to make no changes.",
    create_dir_close: "Close directory confirmation",
    cancel: "Cancel",
    create_and_launch: "Create and launch",
    installing_launcher_update: "Downloading and installing the launcher update…",
    installing_rustfs_update: "Downloading and installing the RustFS update…",
    dismiss_notification: "Dismiss notification",

    reason_launch_default: "RustFS did not start.",
    reason_stop_default: "RustFS did not stop.",
    reason_upgrade_default: "The update did not finish.",
    reason_check_default: "The update check did not finish.",
    reason_already_running: "RustFS is already running.",
    reason_no_update: "No update is available.",
    reason_not_connected: "The window is not connected to the desktop shell.",
    reason_unreadable_result: "The launcher could not read the result of the action.",
    reason_data_path_not_exist: |path| format!("Data path does not exist: {path}."),
    reason_data_path_not_directory: |path| format!("Data path is not a directory: {path}."),
    reason_create_dir_failed: |detail| format!("Failed to create data directory {detail}."),
    reason_invalid_data_path: |detail| format!("Invalid data path: {detail}."),
    reason_data_path_leading_dash: "Invalid data path: path must not start with '-'.",
    reason_data_path_invalid_chars: "Invalid data path: path contains invalid characters.",
    reason_log_dir_failed: |detail| format!("Could not create the log directory: {detail}."),
    reason_port_in_use: |port| format!("Port {port} is already in use."),
    reason_invalid_bind_host: |host| format!("Invalid bind host: {host}."),
    reason_binary_not_found: |path| format!("RustFS binary not found at {path}."),
    reason_binary_exec: |detail| format!("Failed to execute RustFS binary: {detail}."),
    reason_exit_code: |code| format!("RustFS exited with exit code: {code}."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("Checksum mismatch for {asset}: expected {expected}, got {actual}.")
    },
    reason_network_failed: |detail| format!("Network request failed: {detail}."),
    reason_asset_not_found: |asset| format!("Release asset not found: {asset}."),

    fix_launch_default: "Check the data path and ports, then launch again.",
    fix_stop_default: "Press Stop RustFS again. If the service is still running, quit the launcher from the tray menu.",
    fix_upgrade_default: "Try the update again. A failed update leaves the installed build unchanged.",
    fix_check_default: "Check the network connection, then press Check for Updates again.",
    fix_choose_data_folder: "Choose a folder with Browse, or type the path, then launch again.",
    fix_create_folder: "Create this folder, or confirm creating it when you launch again.",
    fix_folder_not_file: "Choose a folder, not a file, then launch again.",
    fix_pick_local_folder: "Pick a local folder with Browse, then launch again.",
    fix_writable_parent: "Choose a data folder whose parent directory is writable, then launch again.",
    fix_port_in_use: "Choose a different port, or stop the program that is listening on it, then launch again.",
    fix_different_ports: "Set a different API port and management port, then launch again.",
    fix_port_number: "Enter a whole number from 1 to 65535, then launch again.",
    fix_bind_host: "Use 127.0.0.1, localhost, or an IP address such as 0.0.0.0, then launch again.",
    fix_public_credentials: "Bind to 127.0.0.1, or set a unique access key and secret key. Empty credentials also fall back to rustfsadmin.",
    fix_already_running: "Press Stop RustFS if this launcher started it. Otherwise change the port, or stop the other program, then launch again.",
    fix_binary_not_found: "Reinstall RustFS Launcher, or install the RustFS build from Check for Updates, then launch again.",
    fix_binary_exec: "Reinstall RustFS Launcher so the bundled binary is restored, then launch again.",
    fix_launch_exit: "Confirm the data folder exists and the port is free, then launch again. RustFS writes more detail in the logs folder next to the data directory.",
    fix_retry_rustfs_update: "Run the RustFS update again. The current install was left unchanged.",
    fix_network_update: "Check the network connection, then try again. A failed update leaves the installed build unchanged.",
    fix_no_update: "This launcher is already current. Launch RustFS with the installed build.",
    fix_asset_missing: "Try again later. The installed build is unchanged.",
    fix_open_from_shell: "Open RustFS Launcher from the Start menu or the Applications folder, then launch again.",

    log_sources: "Log sources",
    app_logs: "App Logs",
    rustfs_output: "RustFS Output",
    auto_scroll: "Auto-scroll",
    clear_logs: "Clear Logs",
    clear: "Clear",
    no_logs: "No logs available",
};

pub const ZH: Strings = Strings {
    language: "语言",

    service_online: "服务在线",
    service_offline: "服务离线",
    settings: "设置",
    close_settings: "关闭设置",
    settings_note: "监听地址、端口和控制台会在下次启动时生效。全新安装默认填写 0.0.0.0，局域网内的其他设备也可连接；留空则仅在本机监听。",

    select_data_dir: "选择 RustFS 数据目录",
    data_path: "数据路径",
    data_path_placeholder: "选择或拖入数据文件夹",
    browse: "浏览",
    host: "监听地址",
    api_port: "API 端口",
    console: "控制台",
    console_port: "管理端口",
    change_admin: "更改管理员",
    close_change_admin: "关闭更改管理员",
    admin_note: "这些密钥会在下次启动时生效，在此之前 RustFS 仍使用主界面显示的密钥。公开默认值为 rustfsadmin。",
    access_key: "Access Key",
    secret_key: "Secret Key",
    launching: "启动中…",
    stop_rustfs: "停止 RustFS",
    launch_rustfs: "启动 RustFS",
    external_listener:
        "该地址和端口已被其他程序监听，但不是由本启动器启动的。请在“设置”中更换端口，或停止该程序后再启动。",
    api_port_invalid: "API 端口必须是 1 到 65535 之间的数字。",
    console_port_invalid: "管理端口必须是 1 到 65535 之间的数字。",
    port_conflict: "API 端口和管理端口不能相同。",
    data_path_required: "请填写数据路径。",

    endpoint_region: "监听地址与凭证",
    reachability_lan: "同一网络中的其他设备可以访问此地址。下方显示的是 RustFS 当前使用的密钥。",
    reachability_local: "仅本机可以访问此地址。下方显示的是 RustFS 当前使用的密钥。",
    listening: "监听地址",
    open_in_browser: "在浏览器中打开",
    copy: "复制",
    copied: "已复制",
    copy_failed: "无法复制。请手动选中内容并复制。",
    open_console: "打开控制台",
    view_logs: "查看日志",
    hide_logs: "隐藏日志",
    logs_region: "日志",

    current_version: |version| format!("当前版本：{version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("当前版本：{launcher} · RustFS {rustfs}")
    },
    product_links: "产品链接",
    upgrade: "升级",
    website: "官网",
    docs: "文档",
    github: "GitHub",
    checking: "检查中…",
    check_for_updates: "检查更新",
    unknown: "未知",
    source_installed: "应用内安装",
    source_bundled: "内置",
    launcher_version: |version| format!("启动器 {version}"),
    rustfs_version: |version, source| format!("RustFS {version}（{source}）"),
    no_release_notes: "此版本没有更新说明。",
    installing: "安装中…",
    update_launcher: "更新启动器",
    update_rustfs: "更新 RustFS",
    launcher_up_to_date: "启动器已是最新版本。",
    rustfs_up_to_date: "RustFS 已是最新版本。",
    verified_download: "从 RustFS 官方发布源下载并校验。",
    launcher_progress: "启动器更新进度",
    rustfs_progress: "RustFS 更新进度",

    launching_rustfs: "正在启动 RustFS…",
    launch_succeeded: "RustFS 启动成功！",
    stopping_rustfs: "正在停止 RustFS…",
    rustfs_stopped: "RustFS 已停止",
    all_up_to_date: "已是最新版本",
    update_available: |found| format!("有可用更新：{found}"),
    confirm_launcher_update:
        "更新启动器会停止它所管理的 RustFS 服务，并在安装完成后重启应用。是否继续？",
    confirm_rustfs_update:
        "更新 RustFS 会停止由本启动器管理的服务，更新后需要重新启动才能使用新版本。是否继续？",
    create_dir_title: "创建缺失的数据目录？",
    create_dir_note: "以下目录尚不存在。确认后将创建这些目录并继续启动 RustFS；取消则不会创建任何目录。",
    create_dir_close: "关闭创建目录确认",
    cancel: "取消",
    create_and_launch: "创建并启动",
    installing_launcher_update: "正在下载并安装启动器更新…",
    installing_rustfs_update: "正在下载并安装 RustFS 更新…",
    dismiss_notification: "关闭通知",

    reason_launch_default: "RustFS 未能启动。",
    reason_stop_default: "RustFS 未能停止。",
    reason_upgrade_default: "更新未完成。",
    reason_check_default: "更新检查未完成。",
    reason_already_running: "RustFS 已在运行。",
    reason_no_update: "没有可用的更新。",
    reason_not_connected: "窗口没有连接到桌面程序。",
    reason_unreadable_result: "启动器无法读取操作结果。",
    reason_data_path_not_exist: |path| format!("数据路径不存在：{path}。"),
    reason_data_path_not_directory: |path| format!("数据路径不是文件夹：{path}。"),
    reason_create_dir_failed: |detail| format!("无法创建数据目录：{detail}。"),
    reason_invalid_data_path: |detail| format!("无效的数据路径：{detail}。"),
    reason_data_path_leading_dash: "无效的数据路径：路径不能以“-”开头。",
    reason_data_path_invalid_chars: "无效的数据路径：路径包含无效字符。",
    reason_log_dir_failed: |detail| format!("无法创建日志目录：{detail}。"),
    reason_port_in_use: |port| format!("端口 {port} 已被占用。"),
    reason_invalid_bind_host: |host| format!("无效的监听地址：{host}。"),
    reason_binary_not_found: |path| format!("未找到 RustFS 二进制文件：{path}。"),
    reason_binary_exec: |detail| format!("无法启动 RustFS 二进制文件：{detail}。"),
    reason_exit_code: |code| format!("RustFS 异常退出（退出码：{code}）。"),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("文件 {asset} 校验和不匹配：预期 {expected}，实际 {actual}。")
    },
    reason_network_failed: |detail| format!("网络请求失败：{detail}。"),
    reason_asset_not_found: |asset| format!("未找到发布文件：{asset}。"),

    fix_launch_default: "请检查数据路径和端口，然后重新启动。",
    fix_stop_default: "请再次点击“停止 RustFS”。如果服务仍在运行，请从托盘菜单退出启动器。",
    fix_upgrade_default: "请重新尝试更新。更新失败不会改动已安装的版本。",
    fix_check_default: "请检查网络连接，然后再次点击“检查更新”。",
    fix_choose_data_folder: "请点击“浏览”选择文件夹，或直接输入路径，然后重新启动。",
    fix_create_folder: "请创建这个文件夹，或在再次启动时确认创建。",
    fix_folder_not_file: "请选择文件夹而不是文件，然后重新启动。",
    fix_pick_local_folder: "请点击“浏览”选择一个本地文件夹，然后重新启动。",
    fix_writable_parent: "请选择上级目录可写的数据文件夹，然后重新启动。",
    fix_port_in_use: "请换一个端口，或停止正在监听该端口的程序，然后重新启动。",
    fix_different_ports: "请为 API 端口和管理端口设置不同的值，然后重新启动。",
    fix_port_number: "请输入 1 到 65535 之间的整数，然后重新启动。",
    fix_bind_host: "请使用 127.0.0.1、localhost 或 0.0.0.0 这样的 IP 地址，然后重新启动。",
    fix_public_credentials: "请绑定到 127.0.0.1，或设置独立的 Access Key 和 Secret Key。留空同样会回退为 rustfsadmin。",
    fix_already_running: "如果是本启动器启动的，请点击“停止 RustFS”；否则请更换端口或停止另一个程序，然后重新启动。",
    fix_binary_not_found: "请重新安装 RustFS Launcher，或通过“检查更新”安装 RustFS，然后重新启动。",
    fix_binary_exec: "请重新安装 RustFS Launcher 以恢复内置的二进制文件，然后重新启动。",
    fix_launch_exit: "请确认数据文件夹存在且端口未被占用，然后重新启动。RustFS 会把详细信息写入数据目录旁边的 logs 文件夹。",
    fix_retry_rustfs_update: "请重新执行 RustFS 更新。当前安装的版本没有被改动。",
    fix_network_update: "请检查网络连接后重试。更新失败不会改动已安装的版本。",
    fix_no_update: "启动器已是最新版本，请直接用已安装的版本启动 RustFS。",
    fix_asset_missing: "请稍后再试。已安装的版本没有被改动。",
    fix_open_from_shell: "请从开始菜单或“应用程序”文件夹打开 RustFS Launcher，然后重新启动。",

    log_sources: "日志来源",
    app_logs: "应用日志",
    rustfs_output: "RustFS 输出",
    auto_scroll: "自动滚动",
    clear_logs: "清空日志",
    clear: "清空",
    no_logs: "暂无日志",
};

pub const FR: Strings = Strings {
    language: "Langue",

    service_online: "Service en ligne",
    service_offline: "Service hors ligne",
    settings: "Paramètres",
    close_settings: "Fermer les paramètres",
    settings_note: "L'hôte, le port et la console s'appliquent au prochain démarrage. Une nouvelle installation renseigne 0.0.0.0 afin que les autres appareils du réseau puissent se connecter. Un hôte vide reste sur cet ordinateur.",

    select_data_dir: "Sélectionner le répertoire de données RustFS",
    data_path: "Chemin des données",
    data_path_placeholder: "Sélectionnez ou déposez un dossier de données",
    browse: "Parcourir",
    host: "Hôte",
    api_port: "Port API",
    console: "Console",
    console_port: "Port de gestion",
    change_admin: "Changer l'administrateur",
    close_change_admin: "Fermer le changement d'administrateur",
    admin_note: "Ces clés seront utilisées au prochain démarrage. D'ici là, RustFS conserve les clés affichées sur l'écran principal. La valeur publique par défaut est rustfsadmin.",
    access_key: "Clé d'accès",
    secret_key: "Clé secrète",
    launching: "Démarrage…",
    stop_rustfs: "Arrêter RustFS",
    launch_rustfs: "Démarrer RustFS",
    external_listener: "Un autre programme écoute déjà sur cet hôte et ce port, mais ce lanceur ne l'a pas démarré. Changez le port dans Paramètres ou arrêtez ce programme, puis démarrez.",
    api_port_invalid: "Le port API doit être un nombre compris entre 1 et 65535.",
    console_port_invalid: "Le port de gestion doit être un nombre compris entre 1 et 65535.",
    port_conflict: "Le port API et le port de gestion doivent être différents.",
    data_path_required: "Le chemin des données est obligatoire.",

    endpoint_region: "Adresse d'écoute et identifiants",
    reachability_lan: "Les autres appareils de votre réseau peuvent joindre ce point d'accès. Les clés ci-dessous sont celles utilisées par RustFS.",
    reachability_local: "Seul cet ordinateur peut joindre ce point d'accès. Les clés ci-dessous sont celles utilisées par RustFS.",
    listening: "Écoute",
    open_in_browser: "Ouvrir dans le navigateur",
    copy: "Copier",
    copied: "Copié",
    copy_failed: "Impossible de copier. Sélectionnez la valeur et copiez-la manuellement.",
    open_console: "Ouvrir la console",
    view_logs: "Voir les journaux",
    hide_logs: "Masquer les journaux",
    logs_region: "Journaux",

    current_version: |version| format!("Version actuelle : {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("Version actuelle : {launcher} · RustFS {rustfs}")
    },
    product_links: "Liens du produit",
    upgrade: "Mise à jour",
    website: "Site web",
    docs: "Docs",
    github: "GitHub",
    checking: "Vérification…",
    check_for_updates: "Vérifier",
    unknown: "inconnue",
    source_installed: "installée",
    source_bundled: "intégrée",
    launcher_version: |version| format!("Lanceur {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "Aucune note de version pour cette version.",
    installing: "Installation…",
    update_launcher: "Mettre à jour le lanceur",
    update_rustfs: "Mettre à jour RustFS",
    launcher_up_to_date: "Le lanceur est à jour.",
    rustfs_up_to_date: "RustFS est à jour.",
    verified_download: "Téléchargement vérifié depuis le flux de versions RustFS.",
    launcher_progress: "Progression de la mise à jour du lanceur",
    rustfs_progress: "Progression de la mise à jour de RustFS",

    launching_rustfs: "Démarrage de RustFS…",
    launch_succeeded: "RustFS a démarré avec succès !",
    stopping_rustfs: "Arrêt de RustFS…",
    rustfs_stopped: "RustFS est arrêté",
    all_up_to_date: "Vous utilisez les dernières versions",
    update_available: |found| format!("Mise à jour disponible : {found}"),
    confirm_launcher_update: "La mise à jour du lanceur arrête le service RustFS qu'il gère et redémarre l'application une fois l'installation terminée. Continuer ?",
    confirm_rustfs_update: "La mise à jour de RustFS arrête le service géré par ce lanceur. Redémarrez-le ensuite pour utiliser la nouvelle version. Continuer ?",
    create_dir_title: "Créer le dossier de données manquant ?",
    create_dir_note: "Les dossiers suivants n'existent pas encore. Confirmez pour les créer et poursuivre le démarrage de RustFS, ou annulez pour ne rien modifier.",
    create_dir_close: "Fermer la confirmation de création",
    cancel: "Annuler",
    create_and_launch: "Créer et démarrer",
    installing_launcher_update: "Téléchargement et installation de la mise à jour du lanceur…",
    installing_rustfs_update: "Téléchargement et installation de la mise à jour de RustFS…",
    dismiss_notification: "Fermer la notification",

    reason_launch_default: "RustFS n'a pas démarré.",
    reason_stop_default: "RustFS ne s'est pas arrêté.",
    reason_upgrade_default: "La mise à jour ne s'est pas terminée.",
    reason_check_default: "La recherche de mises à jour ne s'est pas terminée.",
    reason_already_running: "RustFS est déjà en cours d'exécution.",
    reason_no_update: "Aucune mise à jour n'est disponible.",
    reason_not_connected: "La fenêtre n'est pas connectée à l'application de bureau.",
    reason_unreadable_result: "Le lanceur n'a pas pu lire le résultat de l'action.",
    reason_data_path_not_exist: |path| format!("Le chemin des données n'existe pas : {path}."),
    reason_data_path_not_directory: |path| format!("Le chemin des données n'est pas un dossier : {path}."),
    reason_create_dir_failed: |detail| format!("Impossible de créer le dossier de données : {detail}."),
    reason_invalid_data_path: |detail| format!("Chemin des données invalide : {detail}."),
    reason_data_path_leading_dash: "Chemin des données invalide : le chemin ne doit pas commencer par « - ».",
    reason_data_path_invalid_chars: "Chemin des données invalide : le chemin contient des caractères non valides.",
    reason_log_dir_failed: |detail| format!("Impossible de créer le dossier des journaux : {detail}."),
    reason_port_in_use: |port| format!("Le port {port} est déjà utilisé."),
    reason_invalid_bind_host: |host| format!("Hôte d'écoute invalide : {host}."),
    reason_binary_not_found: |path| format!("Binaire RustFS introuvable à {path}."),
    reason_binary_exec: |detail| format!("Impossible d'exécuter le binaire RustFS : {detail}."),
    reason_exit_code: |code| format!("RustFS s'est arrêté avec le code de sortie : {code}."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("Somme de contrôle incorrecte pour {asset} : attendu {expected}, obtenu {actual}.")
    },
    reason_network_failed: |detail| format!("Échec de la requête réseau : {detail}."),
    reason_asset_not_found: |asset| format!("Fichier de version introuvable : {asset}."),

    fix_launch_default: "Vérifiez le chemin des données et les ports, puis relancez.",
    fix_stop_default: "Cliquez à nouveau sur « Arrêter RustFS ». Si le service tourne toujours, quittez le lanceur depuis le menu de la barre d'état.",
    fix_upgrade_default: "Relancez la mise à jour. Une mise à jour échouée ne modifie pas la version installée.",
    fix_check_default: "Vérifiez la connexion réseau, puis cliquez à nouveau sur « Vérifier ».",
    fix_choose_data_folder: "Choisissez un dossier avec « Parcourir » ou saisissez le chemin, puis relancez.",
    fix_create_folder: "Créez ce dossier, ou confirmez sa création lors du prochain démarrage.",
    fix_folder_not_file: "Choisissez un dossier, pas un fichier, puis relancez.",
    fix_pick_local_folder: "Choisissez un dossier local avec « Parcourir », puis relancez.",
    fix_writable_parent: "Choisissez un dossier de données dont le répertoire parent est accessible en écriture, puis relancez.",
    fix_port_in_use: "Choisissez un autre port ou arrêtez le programme qui l'écoute, puis relancez.",
    fix_different_ports: "Définissez des ports différents pour l'API et la console, puis relancez.",
    fix_port_number: "Saisissez un nombre entier entre 1 et 65535, puis relancez.",
    fix_bind_host: "Utilisez 127.0.0.1, localhost ou une adresse IP comme 0.0.0.0, puis relancez.",
    fix_public_credentials: "Liez le service à 127.0.0.1 ou définissez une clé d'accès et une clé secrète uniques. Des identifiants vides reviennent aussi à rustfsadmin.",
    fix_already_running: "Cliquez sur « Arrêter RustFS » si ce lanceur l'a démarré. Sinon, changez de port ou arrêtez l'autre programme, puis relancez.",
    fix_binary_not_found: "Réinstallez RustFS Launcher, ou installez RustFS via « Vérifier », puis relancez.",
    fix_binary_exec: "Réinstallez RustFS Launcher pour restaurer le binaire intégré, puis relancez.",
    fix_launch_exit: "Vérifiez que le dossier de données existe et que le port est libre, puis relancez. RustFS écrit plus de détails dans le dossier logs à côté du répertoire de données.",
    fix_retry_rustfs_update: "Relancez la mise à jour de RustFS. L'installation actuelle n'a pas été modifiée.",
    fix_network_update: "Vérifiez la connexion réseau, puis réessayez. Une mise à jour échouée ne modifie pas la version installée.",
    fix_no_update: "Ce lanceur est déjà à jour. Démarrez RustFS avec la version installée.",
    fix_asset_missing: "Réessayez plus tard. La version installée n'a pas été modifiée.",
    fix_open_from_shell: "Ouvrez RustFS Launcher depuis le menu Démarrer ou le dossier Applications, puis relancez.",

    log_sources: "Sources des journaux",
    app_logs: "Journaux",
    rustfs_output: "Sortie RustFS",
    auto_scroll: "Défilement auto",
    clear_logs: "Effacer les journaux",
    clear: "Effacer",
    no_logs: "Aucun journal disponible",
};

pub const JA: Strings = Strings {
    language: "言語",

    service_online: "サービス稼働中",
    service_offline: "サービス停止中",
    settings: "設定",
    close_settings: "設定を閉じる",
    settings_note: "ホスト、ポート、コンソールは次回起動時に反映されます。新規インストール時は 0.0.0.0 が設定され、同じネットワークの他の端末からも接続できます。空欄にするとこのコンピューターのみになります。",

    select_data_dir: "RustFS のデータディレクトリを選択",
    data_path: "データパス",
    data_path_placeholder: "データフォルダーを選択またはドロップ",
    browse: "参照",
    host: "ホスト",
    api_port: "API ポート",
    console: "コンソール",
    console_port: "管理ポート",
    change_admin: "管理者を変更",
    close_change_admin: "管理者の変更を閉じる",
    admin_note: "これらのキーは次回起動時に使われます。それまで RustFS はメイン画面に表示されているキーを使い続けます。公開されている既定値は rustfsadmin です。",
    access_key: "アクセスキー",
    secret_key: "シークレットキー",
    launching: "起動中…",
    stop_rustfs: "RustFS を停止",
    launch_rustfs: "RustFS を起動",
    external_listener: "このホストとポートは別のプログラムが使用中ですが、このランチャーが起動したものではありません。「設定」でポートを変更するか、そのプログラムを停止してから起動してください。",
    api_port_invalid: "API ポートには 1〜65535 の数値を指定してください。",
    console_port_invalid: "管理ポートには 1〜65535 の数値を指定してください。",
    port_conflict: "API ポートと管理ポートには異なる値を指定してください。",
    data_path_required: "データパスを入力してください。",

    endpoint_region: "リッスンアドレスと認証情報",
    reachability_lan: "同じネットワーク上の他の端末からもこのエンドポイントに接続できます。下のキーは RustFS が現在使用しているものです。",
    reachability_local: "このコンピューターからのみこのエンドポイントに接続できます。下のキーは RustFS が現在使用しているものです。",
    listening: "リッスン",
    open_in_browser: "ブラウザーで開く",
    copy: "コピー",
    copied: "コピーしました",
    copy_failed: "コピーできませんでした。値を選択して手動でコピーしてください。",
    open_console: "コンソールを開く",
    view_logs: "ログを表示",
    hide_logs: "ログを隠す",
    logs_region: "ログ",

    current_version: |version| format!("現在のバージョン：{version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("現在のバージョン：{launcher} · RustFS {rustfs}")
    },
    product_links: "製品リンク",
    upgrade: "アップグレード",
    website: "公式サイト",
    docs: "ドキュメント",
    github: "GitHub",
    checking: "確認中…",
    check_for_updates: "更新を確認",
    unknown: "不明",
    source_installed: "アプリ内でインストール",
    source_bundled: "同梱",
    launcher_version: |version| format!("ランチャー {version}"),
    rustfs_version: |version, source| format!("RustFS {version}（{source}）"),
    no_release_notes: "このバージョンのリリースノートはありません。",
    installing: "インストール中…",
    update_launcher: "ランチャーを更新",
    update_rustfs: "RustFS を更新",
    launcher_up_to_date: "ランチャーは最新です。",
    rustfs_up_to_date: "RustFS は最新です。",
    verified_download: "RustFS のリリースフィードから取得し、検証済みです。",
    launcher_progress: "ランチャーの更新の進行状況",
    rustfs_progress: "RustFS の更新の進行状況",

    launching_rustfs: "RustFS を起動しています…",
    launch_succeeded: "RustFS を起動しました",
    stopping_rustfs: "RustFS を停止しています…",
    rustfs_stopped: "RustFS を停止しました",
    all_up_to_date: "すべて最新バージョンです",
    update_available: |found| format!("更新があります：{found}"),
    confirm_launcher_update: "ランチャーを更新すると、管理中の RustFS サービスが停止し、インストール完了後にアプリが再起動します。続行しますか？",
    confirm_rustfs_update: "RustFS を更新すると、このランチャーが管理するサービスが停止します。新しいバージョンを使うには、更新後にもう一度起動してください。続行しますか？",
    create_dir_title: "不足しているデータディレクトリを作成しますか？",
    create_dir_note: "次のディレクトリはまだ存在しません。確認するとこれらを作成して RustFS の起動を続行します。キャンセルすると何も作成されません。",
    create_dir_close: "ディレクトリ作成の確認を閉じる",
    cancel: "キャンセル",
    create_and_launch: "作成して起動",
    installing_launcher_update: "ランチャーの更新をダウンロードしてインストールしています…",
    installing_rustfs_update: "RustFS の更新をダウンロードしてインストールしています…",
    dismiss_notification: "通知を閉じる",

    reason_launch_default: "RustFS を起動できませんでした。",
    reason_stop_default: "RustFS を停止できませんでした。",
    reason_upgrade_default: "更新が完了しませんでした。",
    reason_check_default: "更新の確認が完了しませんでした。",
    reason_already_running: "RustFS はすでに実行中です。",
    reason_no_update: "利用できる更新はありません。",
    reason_not_connected: "ウィンドウがデスクトップアプリに接続されていません。",
    reason_unreadable_result: "ランチャーが操作の結果を読み取れませんでした。",
    reason_data_path_not_exist: |path| format!("データパスが存在しません：{path}。"),
    reason_data_path_not_directory: |path| format!("データパスはフォルダーではありません：{path}。"),
    reason_create_dir_failed: |detail| format!("データディレクトリを作成できませんでした：{detail}。"),
    reason_invalid_data_path: |detail| format!("無効なデータパス：{detail}。"),
    reason_data_path_leading_dash: "無効なデータパス：パスは「-」で始められません。",
    reason_data_path_invalid_chars: "無効なデータパス：パスに無効な文字が含まれています。",
    reason_log_dir_failed: |detail| format!("ログディレクトリを作成できませんでした：{detail}。"),
    reason_port_in_use: |port| format!("ポート {port} はすでに使用されています。"),
    reason_invalid_bind_host: |host| format!("無効なホストです：{host}。"),
    reason_binary_not_found: |path| format!("RustFS バイナリが見つかりません：{path}。"),
    reason_binary_exec: |detail| format!("RustFS バイナリを実行できませんでした：{detail}。"),
    reason_exit_code: |code| format!("RustFS が終了しました（終了コード：{code}）。"),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("{asset} のチェックサムが一致しません（期待値：{expected}、実際：{actual}）。")
    },
    reason_network_failed: |detail| format!("ネットワークリクエストに失敗しました：{detail}。"),
    reason_asset_not_found: |asset| format!("リリースアセットが見つかりません：{asset}。"),

    fix_launch_default: "データパスとポートを確認してから、もう一度起動してください。",
    fix_stop_default: "もう一度「RustFS を停止」を押してください。サービスが動き続ける場合は、トレイメニューからランチャーを終了してください。",
    fix_upgrade_default: "もう一度更新してください。更新に失敗しても、インストール済みのバージョンは変更されません。",
    fix_check_default: "ネットワーク接続を確認してから、もう一度「更新を確認」を押してください。",
    fix_choose_data_folder: "「参照」でフォルダーを選ぶかパスを入力してから、もう一度起動してください。",
    fix_create_folder: "このフォルダーを作成するか、次回起動時に作成を確認してください。",
    fix_folder_not_file: "ファイルではなくフォルダーを選んでから、もう一度起動してください。",
    fix_pick_local_folder: "「参照」でローカルのフォルダーを選んでから、もう一度起動してください。",
    fix_writable_parent: "親ディレクトリに書き込みできるデータフォルダーを選んでから、もう一度起動してください。",
    fix_port_in_use: "別のポートを選ぶか、そのポートを使っているプログラムを停止してから、もう一度起動してください。",
    fix_different_ports: "API ポートと管理ポートに異なる値を設定してから、もう一度起動してください。",
    fix_port_number: "1〜65535 の整数を入力してから、もう一度起動してください。",
    fix_bind_host: "127.0.0.1、localhost、または 0.0.0.0 のような IP アドレスを指定してから、もう一度起動してください。",
    fix_public_credentials: "127.0.0.1 にバインドするか、固有のアクセスキーとシークレットキーを設定してください。空欄の場合も rustfsadmin が使われます。",
    fix_already_running: "このランチャーで起動した場合は「RustFS を停止」を押してください。そうでない場合は、ポートを変更するか別のプログラムを停止してから、もう一度起動してください。",
    fix_binary_not_found: "RustFS Launcher を再インストールするか、「更新を確認」から RustFS をインストールしてから、もう一度起動してください。",
    fix_binary_exec: "RustFS Launcher を再インストールして同梱のバイナリを復元してから、もう一度起動してください。",
    fix_launch_exit: "データフォルダーが存在し、ポートが空いていることを確認してから、もう一度起動してください。詳しい情報はデータディレクトリの隣にある logs フォルダーに出力されます。",
    fix_retry_rustfs_update: "もう一度 RustFS を更新してください。現在のインストールは変更されていません。",
    fix_network_update: "ネットワーク接続を確認してから、もう一度お試しください。更新に失敗しても、インストール済みのバージョンは変更されません。",
    fix_no_update: "ランチャーはすでに最新です。インストール済みのバージョンで RustFS を起動してください。",
    fix_asset_missing: "しばらくしてからもう一度お試しください。インストール済みのバージョンは変更されていません。",
    fix_open_from_shell: "スタートメニューまたは「アプリケーション」フォルダーから RustFS Launcher を開いてから、もう一度起動してください。",

    log_sources: "ログの種類",
    app_logs: "アプリログ",
    rustfs_output: "RustFS 出力",
    auto_scroll: "自動スクロール",
    clear_logs: "ログを消去",
    clear: "消去",
    no_logs: "ログはありません",
};

pub const AR: Strings = Strings {
    language: "اللغة",

    service_online: "الخدمة متصلة",
    service_offline: "الخدمة غير متصلة",
    settings: "الإعدادات",
    close_settings: "إغلاق الإعدادات",
    settings_note: "يُطبَّق المضيف والمنفذ و Console عند التشغيل التالي. يملأ التثبيت الجديد القيمة 0.0.0.0 حتى تتمكن الأجهزة الأخرى على الشبكة من الاتصال. إذا تُرك المضيف فارغًا، يبقى الاستماع على هذا الحاسوب.",

    select_data_dir: "اختيار دليل بيانات RustFS",
    data_path: "مسار البيانات",
    data_path_placeholder: "اختر مجلد بيانات أو أفلتْه هنا",
    browse: "استعراض",
    host: "المضيف",
    api_port: "منفذ API",
    console: "Console",
    console_port: "منفذ الإدارة",
    change_admin: "تغيير المسؤول",
    close_change_admin: "إغلاق تغيير المسؤول",
    admin_note: "تُستخدم هذه المفاتيح عند التشغيل التالي. حتى ذلك الحين يُبقي RustFS المفاتيح المعروضة في الشاشة الرئيسية. القيمة العامة الافتراضية هي rustfsadmin.",
    access_key: "مفتاح الوصول",
    secret_key: "المفتاح السري",
    launching: "جارٍ التشغيل…",
    stop_rustfs: "إيقاف RustFS",
    launch_rustfs: "تشغيل RustFS",
    external_listener: "هناك برنامج آخر يستمع بالفعل على هذا المضيف والمنفذ، لكن هذا المُشغّل لم يبدأه. غيّر المنفذ من الإعدادات، أو أوقف ذلك البرنامج، ثم شغّل من جديد.",
    api_port_invalid: "يجب أن يكون منفذ API عددًا بين 1 و 65535.",
    console_port_invalid: "يجب أن يكون منفذ الإدارة عددًا بين 1 و 65535.",
    port_conflict: "يجب أن يختلف منفذ API عن منفذ الإدارة.",
    data_path_required: "مسار البيانات مطلوب.",

    endpoint_region: "عنوان الاستماع وبيانات الاعتماد",
    reachability_lan: "يمكن للأجهزة الأخرى على شبكتك الوصول إلى نقطة النهاية هذه. المفاتيح أدناه هي التي يستخدمها RustFS الآن.",
    reachability_local: "هذا الحاسوب وحده يستطيع الوصول إلى نقطة النهاية هذه. المفاتيح أدناه هي التي يستخدمها RustFS الآن.",
    listening: "الاستماع",
    open_in_browser: "فتح في المتصفح",
    copy: "نسخ",
    copied: "تم النسخ",
    copy_failed: "تعذر النسخ. حدد القيمة وانسخها يدويًا.",
    open_console: "فتح Console",
    view_logs: "عرض السجلات",
    hide_logs: "إخفاء السجلات",
    logs_region: "السجلات",

    current_version: |version| format!("الإصدار الحالي: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("الإصدار الحالي: {launcher} · RustFS {rustfs}")
    },
    product_links: "روابط المنتج",
    upgrade: "الترقية",
    website: "الموقع",
    docs: "المستندات",
    github: "GitHub",
    checking: "جارٍ التحقق…",
    check_for_updates: "التحقق من التحديثات",
    unknown: "غير معروف",
    source_installed: "مثبّت من التطبيق",
    source_bundled: "مضمّن",
    launcher_version: |version| format!("المُشغّل {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "لا توجد ملاحظات إصدار لهذا الإصدار.",
    installing: "جارٍ التثبيت…",
    update_launcher: "تحديث المُشغّل",
    update_rustfs: "تحديث RustFS",
    launcher_up_to_date: "المُشغّل محدَّث.",
    rustfs_up_to_date: "RustFS محدَّث.",
    verified_download: "تنزيل تم التحقق منه من موجز إصدارات RustFS.",
    launcher_progress: "تقدم تحديث المُشغّل",
    rustfs_progress: "تقدم تحديث RustFS",

    launching_rustfs: "جارٍ تشغيل RustFS…",
    launch_succeeded: "تم تشغيل RustFS بنجاح.",
    stopping_rustfs: "جارٍ إيقاف RustFS…",
    rustfs_stopped: "تم إيقاف RustFS",
    all_up_to_date: "أنت تستخدم أحدث الإصدارات",
    update_available: |found| format!("يتوفر تحديث: {found}"),
    confirm_launcher_update: "يؤدي تحديث المُشغّل إلى إيقاف خدمة RustFS التي يديرها، ثم إعادة تشغيل التطبيق بعد اكتمال التثبيت. هل تريد المتابعة؟",
    confirm_rustfs_update: "يؤدي تحديث RustFS إلى إيقاف الخدمة التي يديرها هذا المُشغّل. شغّله مرة أخرى بعد ذلك لاستخدام الإصدار الجديد. هل تريد المتابعة؟",
    create_dir_title: "إنشاء دليل البيانات الناقص؟",
    create_dir_note: "الأدلة التالية غير موجودة بعد. أكّد لإنشائها ومتابعة تشغيل RustFS، أو ألغِ لكي لا يُنشأ أي دليل.",
    create_dir_close: "إغلاق تأكيد إنشاء الدليل",
    cancel: "إلغاء",
    create_and_launch: "إنشاء وتشغيل",
    installing_launcher_update: "جارٍ تنزيل تحديث المُشغّل وتثبيته…",
    installing_rustfs_update: "جارٍ تنزيل تحديث RustFS وتثبيته…",
    dismiss_notification: "إغلاق الإشعار",

    reason_launch_default: "لم يبدأ RustFS.",
    reason_stop_default: "لم يتوقف RustFS.",
    reason_upgrade_default: "لم يكتمل التحديث.",
    reason_check_default: "لم يكتمل التحقق من التحديثات.",
    reason_already_running: "RustFS يعمل بالفعل.",
    reason_no_update: "لا يتوفر أي تحديث.",
    reason_not_connected: "النافذة غير متصلة بغلاف سطح المكتب.",
    reason_unreadable_result: "تعذر على المُشغّل قراءة نتيجة الإجراء.",
    reason_data_path_not_exist: |path| format!("مسار البيانات غير موجود: {path}."),
    reason_data_path_not_directory: |path| format!("مسار البيانات ليس مجلدًا: {path}."),
    reason_create_dir_failed: |detail| format!("تعذر إنشاء دليل البيانات: {detail}."),
    reason_invalid_data_path: |detail| format!("مسار بيانات غير صالح: {detail}."),
    reason_data_path_leading_dash: "مسار بيانات غير صالح: يجب ألا يبدأ المسار بـ «-».",
    reason_data_path_invalid_chars: "مسار بيانات غير صالح: يحتوي المسار على محارف غير صالحة.",
    reason_log_dir_failed: |detail| format!("تعذر إنشاء دليل السجلات: {detail}."),
    reason_port_in_use: |port| format!("المنفذ {port} مستخدم بالفعل."),
    reason_invalid_bind_host: |host| format!("مضيف ربط غير صالح: {host}."),
    reason_binary_not_found: |path| format!("لم يُعثر على ثنائي RustFS في {path}."),
    reason_binary_exec: |detail| format!("تعذر تنفيذ ثنائي RustFS: {detail}."),
    reason_exit_code: |code| format!("خرج RustFS برمز الخروج: {code}."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("عدم تطابق المجموع الاختباري للملف {asset}: المتوقع {expected}، والناتج {actual}.")
    },
    reason_network_failed: |detail| format!("فشل طلب الشبكة: {detail}."),
    reason_asset_not_found: |asset| format!("لم يُعثر على ملف الإصدار: {asset}."),

    fix_launch_default: "تحقق من مسار البيانات والمنافذ، ثم أعد التشغيل.",
    fix_stop_default: "اضغط «إيقاف RustFS» مرة أخرى. إذا بقيت الخدمة تعمل، فاخرج من المُشغّل عبر قائمة العلبة.",
    fix_upgrade_default: "حاول التحديث مرة أخرى. التحديث الفاشل يُبقي الإصدار المثبت كما هو.",
    fix_check_default: "تحقق من اتصال الشبكة، ثم اضغط «التحقق من التحديثات» مرة أخرى.",
    fix_choose_data_folder: "اختر مجلدًا عبر «استعراض»، أو اكتب المسار، ثم أعد التشغيل.",
    fix_create_folder: "أنشئ هذا المجلد، أو أكّد إنشاءه عند التشغيل التالي.",
    fix_folder_not_file: "اختر مجلدًا لا ملفًا، ثم أعد التشغيل.",
    fix_pick_local_folder: "اختر مجلدًا محليًا عبر «استعراض»، ثم أعد التشغيل.",
    fix_writable_parent: "اختر مجلد بيانات يمكن الكتابة في مجلده الأب، ثم أعد التشغيل.",
    fix_port_in_use: "اختر منفذًا آخر، أو أوقف البرنامج الذي يستمع عليه، ثم أعد التشغيل.",
    fix_different_ports: "عيّن منفذ API ومنفذ الإدارة مختلفين، ثم أعد التشغيل.",
    fix_port_number: "أدخل عددًا صحيحًا من 1 إلى 65535، ثم أعد التشغيل.",
    fix_bind_host: "استخدم 127.0.0.1 أو localhost أو عنوان IP مثل 0.0.0.0، ثم أعد التشغيل.",
    fix_public_credentials: "اربط بـ 127.0.0.1، أو عيّن مفتاح وصول ومفتاحًا سريًا فريدين. بيانات الاعتماد الفارغة تعود أيضًا إلى rustfsadmin.",
    fix_already_running: "اضغط «إيقاف RustFS» إذا كان هذا المُشغّل هو من بدأ التشغيل. وإلا فغيّر المنفذ أو أوقف البرنامج الآخر، ثم أعد التشغيل.",
    fix_binary_not_found: "أعد تثبيت RustFS Launcher، أو ثبّت إصدار RustFS من «التحقق من التحديثات»، ثم أعد التشغيل.",
    fix_binary_exec: "أعد تثبيت RustFS Launcher لاستعادة الثنائي المضمّن، ثم أعد التشغيل.",
    fix_launch_exit: "تأكد من وجود مجلد البيانات ومن أن المنفذ غير مستخدم، ثم أعد التشغيل. يكتب RustFS مزيدًا من التفاصيل في مجلد logs بجانب دليل البيانات.",
    fix_retry_rustfs_update: "أعد تحديث RustFS. لم يتغير التثبيت الحالي.",
    fix_network_update: "تحقق من اتصال الشبكة ثم حاول مرة أخرى. التحديث الفاشل يُبقي الإصدار المثبت كما هو.",
    fix_no_update: "هذا المُشغّل محدَّث بالفعل. شغّل RustFS بالإصدار المثبت.",
    fix_asset_missing: "حاول لاحقًا. الإصدار المثبت لم يتغير.",
    fix_open_from_shell: "افتح RustFS Launcher من قائمة ابدأ أو مجلد التطبيقات، ثم أعد التشغيل.",

    log_sources: "مصادر السجلات",
    app_logs: "سجلات التطبيق",
    rustfs_output: "مخرجات RustFS",
    auto_scroll: "تمرير تلقائي",
    clear_logs: "مسح السجلات",
    clear: "مسح",
    no_logs: "لا توجد سجلات",
};

pub const ZH_TW: Strings = Strings {
    language: "語言",

    service_online: "服務在線",
    service_offline: "服務離線",
    settings: "設定",
    close_settings: "關閉設定",
    settings_note: "監聽位址、連接埠和控制台會在下次啟動時生效。全新安裝預設填入 0.0.0.0，區域網路內的其他裝置也能連線；留空則只在這部電腦監聽。",

    select_data_dir: "選擇 RustFS 資料目錄",
    data_path: "資料路徑",
    data_path_placeholder: "選擇或拖入資料夾",
    browse: "瀏覽",
    host: "監聽位址",
    api_port: "API 連接埠",
    console: "控制台",
    console_port: "管理連接埠",
    change_admin: "變更管理員",
    close_change_admin: "關閉變更管理員",
    admin_note: "這些金鑰會在下次啟動時生效。在此之前，RustFS 仍使用主畫面顯示的金鑰。公開預設值是 rustfsadmin。",
    access_key: "存取金鑰",
    secret_key: "私密金鑰",
    launching: "啟動中…",
    stop_rustfs: "停止 RustFS",
    launch_rustfs: "啟動 RustFS",
    external_listener: "這個位址和連接埠已由其他程式監聽，但不是這個啟動器啟動的。請在「設定」中更換連接埠，或停止該程式後再啟動。",
    api_port_invalid: "API 連接埠必須是 1 到 65535 之間的數字。",
    console_port_invalid: "管理連接埠必須是 1 到 65535 之間的數字。",
    port_conflict: "API 連接埠和管理連接埠不能相同。",
    data_path_required: "請填寫資料路徑。",

    endpoint_region: "監聽位址與認證",
    reachability_lan: "同一網路中的其他裝置可以連到這個位址。下方顯示的是 RustFS 目前使用的金鑰。",
    reachability_local: "只有這部電腦可以連到這個位址。下方顯示的是 RustFS 目前使用的金鑰。",
    listening: "監聽位址",
    open_in_browser: "在瀏覽器中開啟",
    copy: "複製",
    copied: "已複製",
    copy_failed: "無法複製。請手動選取內容再複製。",
    open_console: "開啟控制台",
    view_logs: "檢視日誌",
    hide_logs: "隱藏日誌",
    logs_region: "日誌",

    current_version: |version| format!("目前版本：{version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("目前版本：{launcher} · RustFS {rustfs}")
    },
    product_links: "產品連結",
    upgrade: "升級",
    website: "官網",
    docs: "文件",
    github: "GitHub",
    checking: "檢查中…",
    check_for_updates: "檢查更新",
    unknown: "未知",
    source_installed: "應用內安裝",
    source_bundled: "內建",
    launcher_version: |version| format!("啟動器 {version}"),
    rustfs_version: |version, source| format!("RustFS {version}（{source}）"),
    no_release_notes: "此版本沒有更新說明。",
    installing: "安裝中…",
    update_launcher: "更新啟動器",
    update_rustfs: "更新 RustFS",
    launcher_up_to_date: "啟動器已是最新版本。",
    rustfs_up_to_date: "RustFS 已是最新版本。",
    verified_download: "從 RustFS 官方發布來源下載並完成校驗。",
    launcher_progress: "啟動器更新進度",
    rustfs_progress: "RustFS 更新進度",

    launching_rustfs: "正在啟動 RustFS…",
    launch_succeeded: "RustFS 啟動成功！",
    stopping_rustfs: "正在停止 RustFS…",
    rustfs_stopped: "RustFS 已停止",
    all_up_to_date: "已是最新版本",
    update_available: |found| format!("有可用更新：{found}"),
    confirm_launcher_update: "更新啟動器會停止它所管理的 RustFS 服務，並在安裝完成後重新啟動應用程式。是否繼續？",
    confirm_rustfs_update: "更新 RustFS 會停止由這個啟動器管理的服務。更新後需要重新啟動，才能使用新版本。是否繼續？",
    create_dir_title: "建立缺少的資料目錄？",
    create_dir_note: "下列目錄還不存在。確認後會建立這些目錄並繼續啟動 RustFS；取消則不會建立任何目錄。",
    create_dir_close: "關閉建立目錄確認",
    cancel: "取消",
    create_and_launch: "建立並啟動",
    installing_launcher_update: "正在下載並安裝啟動器更新…",
    installing_rustfs_update: "正在下載並安裝 RustFS 更新…",
    dismiss_notification: "關閉通知",

    reason_launch_default: "RustFS 未能啟動。",
    reason_stop_default: "RustFS 未能停止。",
    reason_upgrade_default: "更新未完成。",
    reason_check_default: "更新檢查未完成。",
    reason_already_running: "RustFS 已在執行。",
    reason_no_update: "沒有可用的更新。",
    reason_not_connected: "視窗沒有連線到桌面程式。",
    reason_unreadable_result: "啟動器無法讀取操作結果。",
    reason_data_path_not_exist: |path| format!("資料路徑不存在：{path}。"),
    reason_data_path_not_directory: |path| format!("資料路徑不是資料夾：{path}。"),
    reason_create_dir_failed: |detail| format!("無法建立資料目錄：{detail}。"),
    reason_invalid_data_path: |detail| format!("無效的資料路徑：{detail}。"),
    reason_data_path_leading_dash: "無效的資料路徑：路徑不能以「-」開頭。",
    reason_data_path_invalid_chars: "無效的資料路徑：路徑包含無效字元。",
    reason_log_dir_failed: |detail| format!("無法建立日誌目錄：{detail}。"),
    reason_port_in_use: |port| format!("連接埠 {port} 已被占用。"),
    reason_invalid_bind_host: |host| format!("無效的監聽位址：{host}。"),
    reason_binary_not_found: |path| format!("找不到 RustFS 二進位檔案：{path}。"),
    reason_binary_exec: |detail| format!("無法啟動 RustFS 二進位檔案：{detail}。"),
    reason_exit_code: |code| format!("RustFS 異常結束（結束碼：{code}）。"),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("檔案 {asset} 的校驗碼不符：預期 {expected}，實際 {actual}。")
    },
    reason_network_failed: |detail| format!("網路請求失敗：{detail}。"),
    reason_asset_not_found: |asset| format!("找不到發布檔案：{asset}。"),

    fix_launch_default: "請檢查資料路徑和連接埠，然後重新啟動。",
    fix_stop_default: "請再按一次「停止 RustFS」。如果服務仍在執行，請從系統匣選單結束啟動器。",
    fix_upgrade_default: "請再試一次更新。更新失敗不會改動已安裝的版本。",
    fix_check_default: "請檢查網路連線，然後再按一次「檢查更新」。",
    fix_choose_data_folder: "請按「瀏覽」選擇資料夾，或直接輸入路徑，然後重新啟動。",
    fix_create_folder: "請建立這個資料夾，或在下次啟動時確認建立。",
    fix_folder_not_file: "請選擇資料夾而不是檔案，然後重新啟動。",
    fix_pick_local_folder: "請按「瀏覽」選擇一個本機資料夾，然後重新啟動。",
    fix_writable_parent: "請選擇上層目錄可寫入的資料夾，然後重新啟動。",
    fix_port_in_use: "請換一個連接埠，或停止正在監聽該連接埠的程式，然後重新啟動。",
    fix_different_ports: "請為 API 連接埠和管理連接埠設定不同的值，然後重新啟動。",
    fix_port_number: "請輸入 1 到 65535 之間的整數，然後重新啟動。",
    fix_bind_host: "請使用 127.0.0.1、localhost，或 0.0.0.0 這類 IP 位址，然後重新啟動。",
    fix_public_credentials: "請繫結到 127.0.0.1，或設定獨立的存取金鑰和私密金鑰。留空同樣會回到 rustfsadmin。",
    fix_already_running: "如果是這個啟動器啟動的，請按「停止 RustFS」；否則請更換連接埠或停止另一個程式，然後重新啟動。",
    fix_binary_not_found: "請重新安裝 RustFS Launcher，或透過「檢查更新」安裝 RustFS，然後重新啟動。",
    fix_binary_exec: "請重新安裝 RustFS Launcher，以還原內建的二進位檔案，然後重新啟動。",
    fix_launch_exit: "請確認資料夾存在且連接埠未被占用，然後重新啟動。RustFS 會把詳細資訊寫入資料目錄旁邊的 logs 資料夾。",
    fix_retry_rustfs_update: "請重新執行 RustFS 更新。目前安裝的版本沒有被改動。",
    fix_network_update: "請檢查網路連線後再試一次。更新失敗不會改動已安裝的版本。",
    fix_no_update: "啟動器已是最新版本。請直接用已安裝的版本啟動 RustFS。",
    fix_asset_missing: "請稍後再試。已安裝的版本沒有被改動。",
    fix_open_from_shell: "請從開始功能表或「應用程式」資料夾開啟 RustFS Launcher，然後重新啟動。",

    log_sources: "日誌來源",
    app_logs: "應用程式日誌",
    rustfs_output: "RustFS 輸出",
    auto_scroll: "自動捲動",
    clear_logs: "清除日誌",
    clear: "清除",
    no_logs: "暫無日誌",
};

pub const KO: Strings = Strings {
    language: "언어",

    service_online: "서비스 온라인",
    service_offline: "서비스 오프라인",
    settings: "설정",
    close_settings: "설정 닫기",
    settings_note: "호스트, 포트, Console은 다음에 시작할 때 적용됩니다. 새로 설치하면 0.0.0.0이 채워져 네트워크의 다른 기기에서도 연결할 수 있습니다. 호스트를 비우면 이 컴퓨터에서만 수신합니다.",

    select_data_dir: "RustFS 데이터 디렉터리 선택",
    data_path: "데이터 경로",
    data_path_placeholder: "데이터 폴더를 선택하거나 끌어다 놓기",
    browse: "찾아보기",
    host: "호스트",
    api_port: "API 포트",
    console: "Console",
    console_port: "관리 포트",
    change_admin: "관리자 변경",
    close_change_admin: "관리자 변경 닫기",
    admin_note: "이 키는 다음에 시작할 때 사용됩니다. 그때까지 RustFS는 주 화면에 표시된 키를 유지합니다. 공개된 기본값은 rustfsadmin입니다.",
    access_key: "액세스 키",
    secret_key: "시크릿 키",
    launching: "시작하는 중…",
    stop_rustfs: "RustFS 중지",
    launch_rustfs: "RustFS 시작",
    external_listener: "이 호스트와 포트에서 다른 프로그램이 이미 수신 중이지만, 이 런처가 시작한 프로세스가 아닙니다. 설정에서 포트를 바꾸거나 그 프로그램을 중지한 뒤 시작하세요.",
    api_port_invalid: "API 포트는 1에서 65535 사이의 숫자여야 합니다.",
    console_port_invalid: "관리 포트는 1에서 65535 사이의 숫자여야 합니다.",
    port_conflict: "API 포트와 관리 포트는 달라야 합니다.",
    data_path_required: "데이터 경로를 입력하세요.",

    endpoint_region: "수신 주소와 자격 증명",
    reachability_lan: "같은 네트워크의 다른 기기에서도 이 엔드포인트에 연결할 수 있습니다. 아래 키는 RustFS가 현재 사용하는 키입니다.",
    reachability_local: "이 컴퓨터에서만 이 엔드포인트에 연결할 수 있습니다. 아래 키는 RustFS가 현재 사용하는 키입니다.",
    listening: "수신 중",
    open_in_browser: "브라우저에서 열기",
    copy: "복사",
    copied: "복사됨",
    copy_failed: "복사하지 못했습니다. 값을 선택한 뒤 직접 복사하세요.",
    open_console: "Console 열기",
    view_logs: "로그 보기",
    hide_logs: "로그 숨기기",
    logs_region: "로그",

    current_version: |version| format!("현재 버전: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("현재 버전: {launcher} · RustFS {rustfs}")
    },
    product_links: "제품 링크",
    upgrade: "업그레이드",
    website: "웹사이트",
    docs: "문서",
    github: "GitHub",
    checking: "확인 중…",
    check_for_updates: "업데이트 확인",
    unknown: "알 수 없음",
    source_installed: "앱에서 설치",
    source_bundled: "기본 포함",
    launcher_version: |version| format!("런처 {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "이 버전의 릴리스 정보가 없습니다.",
    installing: "설치 중…",
    update_launcher: "런처 업데이트",
    update_rustfs: "RustFS 업데이트",
    launcher_up_to_date: "런처가 최신 버전입니다.",
    rustfs_up_to_date: "RustFS가 최신 버전입니다.",
    verified_download: "RustFS 릴리스 피드에서 받아 검증한 다운로드입니다.",
    launcher_progress: "런처 업데이트 진행률",
    rustfs_progress: "RustFS 업데이트 진행률",

    launching_rustfs: "RustFS를 시작하는 중…",
    launch_succeeded: "RustFS를 시작했습니다.",
    stopping_rustfs: "RustFS를 중지하는 중…",
    rustfs_stopped: "RustFS가 중지되었습니다",
    all_up_to_date: "최신 버전을 사용하고 있습니다",
    update_available: |found| format!("사용 가능한 업데이트: {found}"),
    confirm_launcher_update: "런처를 업데이트하면 관리 중인 RustFS 서비스가 중지되고, 설치가 끝나면 앱이 다시 시작됩니다. 계속할까요?",
    confirm_rustfs_update: "RustFS를 업데이트하면 이 런처가 관리하는 서비스가 중지됩니다. 새 빌드를 쓰려면 이후에 다시 시작하세요. 계속할까요?",
    create_dir_title: "없는 데이터 디렉터리를 만들까요?",
    create_dir_note: "다음 디렉터리는 아직 없습니다. 확인하면 디렉터리를 만들고 RustFS 시작을 계속합니다. 취소하면 아무것도 만들지 않습니다.",
    create_dir_close: "디렉터리 만들기 확인 닫기",
    cancel: "취소",
    create_and_launch: "만들고 시작",
    installing_launcher_update: "런처 업데이트를 받아 설치하는 중…",
    installing_rustfs_update: "RustFS 업데이트를 받아 설치하는 중…",
    dismiss_notification: "알림 닫기",

    reason_launch_default: "RustFS가 시작되지 않았습니다.",
    reason_stop_default: "RustFS가 중지되지 않았습니다.",
    reason_upgrade_default: "업데이트가 끝나지 않았습니다.",
    reason_check_default: "업데이트 확인이 끝나지 않았습니다.",
    reason_already_running: "RustFS가 이미 실행 중입니다.",
    reason_no_update: "사용할 수 있는 업데이트가 없습니다.",
    reason_not_connected: "창이 데스크톱 셸에 연결되어 있지 않습니다.",
    reason_unreadable_result: "런처가 작업 결과를 읽지 못했습니다.",
    reason_data_path_not_exist: |path| format!("데이터 경로가 없습니다: {path}."),
    reason_data_path_not_directory: |path| format!("데이터 경로가 디렉터리가 아닙니다: {path}."),
    reason_create_dir_failed: |detail| format!("데이터 디렉터리를 만들지 못했습니다: {detail}."),
    reason_invalid_data_path: |detail| format!("잘못된 데이터 경로: {detail}."),
    reason_data_path_leading_dash: "잘못된 데이터 경로: 경로는 '-'로 시작할 수 없습니다.",
    reason_data_path_invalid_chars: "잘못된 데이터 경로: 경로에 사용할 수 없는 문자가 있습니다.",
    reason_log_dir_failed: |detail| format!("로그 디렉터리를 만들지 못했습니다: {detail}."),
    reason_port_in_use: |port| format!("포트 {port}은(는) 이미 사용 중입니다."),
    reason_invalid_bind_host: |host| format!("잘못된 바인드 호스트: {host}."),
    reason_binary_not_found: |path| format!("{path}에서 RustFS 바이너리를 찾지 못했습니다."),
    reason_binary_exec: |detail| format!("RustFS 바이너리를 실행하지 못했습니다: {detail}."),
    reason_exit_code: |code| format!("RustFS가 종료 코드 {code}(으)로 종료되었습니다."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("{asset}의 체크섬이 일치하지 않습니다. 예상 {expected}, 실제 {actual}.")
    },
    reason_network_failed: |detail| format!("네트워크 요청에 실패했습니다: {detail}."),
    reason_asset_not_found: |asset| format!("릴리스 파일을 찾지 못했습니다: {asset}."),

    fix_launch_default: "데이터 경로와 포트를 확인한 뒤 다시 시작하세요.",
    fix_stop_default: "「RustFS 중지」를 다시 누르세요. 서비스가 계속 실행되면 트레이 메뉴에서 런처를 종료하세요.",
    fix_upgrade_default: "업데이트를 다시 시도하세요. 실패한 업데이트는 설치된 빌드를 바꾸지 않습니다.",
    fix_check_default: "네트워크 연결을 확인한 뒤 「업데이트 확인」을 다시 누르세요.",
    fix_choose_data_folder: "「찾아보기」로 폴더를 고르거나 경로를 입력한 뒤 다시 시작하세요.",
    fix_create_folder: "이 폴더를 만들거나, 다음에 시작할 때 만들기를 확인하세요.",
    fix_folder_not_file: "파일이 아닌 폴더를 고른 뒤 다시 시작하세요.",
    fix_pick_local_folder: "「찾아보기」로 로컬 폴더를 고른 뒤 다시 시작하세요.",
    fix_writable_parent: "상위 디렉터리에 쓸 수 있는 데이터 폴더를 고른 뒤 다시 시작하세요.",
    fix_port_in_use: "다른 포트를 고르거나, 그 포트를 수신 중인 프로그램을 중지한 뒤 다시 시작하세요.",
    fix_different_ports: "API 포트와 관리 포트를 서로 다르게 설정한 뒤 다시 시작하세요.",
    fix_port_number: "1에서 65535 사이의 정수를 입력한 뒤 다시 시작하세요.",
    fix_bind_host: "127.0.0.1, localhost, 또는 0.0.0.0 같은 IP 주소를 사용한 뒤 다시 시작하세요.",
    fix_public_credentials: "127.0.0.1에 바인드하거나, 고유한 액세스 키와 시크릿 키를 설정하세요. 자격 증명을 비워 두어도 rustfsadmin으로 돌아갑니다.",
    fix_already_running: "이 런처가 시작했다면 「RustFS 중지」를 누르세요. 그렇지 않으면 포트를 바꾸거나 다른 프로그램을 중지한 뒤 다시 시작하세요.",
    fix_binary_not_found: "RustFS Launcher를 다시 설치하거나 「업데이트 확인」에서 RustFS를 설치한 뒤 다시 시작하세요.",
    fix_binary_exec: "포함된 바이너리를 복원하려면 RustFS Launcher를 다시 설치한 뒤 다시 시작하세요.",
    fix_launch_exit: "데이터 폴더가 있고 포트가 비어 있는지 확인한 뒤 다시 시작하세요. RustFS는 데이터 디렉터리 옆의 logs 폴더에 자세한 내용을 기록합니다.",
    fix_retry_rustfs_update: "RustFS 업데이트를 다시 실행하세요. 현재 설치는 바뀌지 않았습니다.",
    fix_network_update: "네트워크 연결을 확인한 뒤 다시 시도하세요. 실패한 업데이트는 설치된 빌드를 바꾸지 않습니다.",
    fix_no_update: "이 런처는 이미 최신입니다. 설치된 빌드로 RustFS를 시작하세요.",
    fix_asset_missing: "나중에 다시 시도하세요. 설치된 빌드는 바뀌지 않았습니다.",
    fix_open_from_shell: "시작 메뉴 또는 응용 프로그램 폴더에서 RustFS Launcher를 연 뒤 다시 시작하세요.",

    log_sources: "로그 원본",
    app_logs: "앱 로그",
    rustfs_output: "RustFS 출력",
    auto_scroll: "자동 스크롤",
    clear_logs: "로그 지우기",
    clear: "지우기",
    no_logs: "로그가 없습니다",
};

pub const DE: Strings = Strings {
    language: "Sprache",

    service_online: "Dienst online",
    service_offline: "Dienst offline",
    settings: "Einstellungen",
    close_settings: "Einstellungen schließen",
    settings_note: "Host, Port und Console gelten beim nächsten Start. Eine Neuinstallation trägt 0.0.0.0 ein, damit andere Geräte im Netzwerk eine Verbindung herstellen können. Ein leerer Host bleibt auf diesem Computer.",

    select_data_dir: "RustFS-Datenverzeichnis auswählen",
    data_path: "Datenpfad",
    data_path_placeholder: "Datenordner auswählen oder hierher ziehen",
    browse: "Durchsuchen",
    host: "Host",
    api_port: "API-Port",
    console: "Console",
    console_port: "Verwaltungsport",
    change_admin: "Administrator ändern",
    close_change_admin: "Administrator ändern schließen",
    admin_note: "Diese Schlüssel werden beim nächsten Start verwendet. Bis dahin behält RustFS die auf dem Hauptbildschirm gezeigten Schlüssel. Der veröffentlichte Standard ist rustfsadmin.",
    access_key: "Zugriffsschlüssel",
    secret_key: "Geheimer Schlüssel",
    launching: "Wird gestartet…",
    stop_rustfs: "RustFS stoppen",
    launch_rustfs: "RustFS starten",
    external_listener: "Ein anderes Programm lauscht bereits auf diesem Host und Port, aber dieser Launcher hat es nicht gestartet. Ändern Sie den Port in den Einstellungen oder beenden Sie das Programm, und starten Sie dann erneut.",
    api_port_invalid: "Der API-Port muss eine Zahl zwischen 1 und 65535 sein.",
    console_port_invalid: "Der Verwaltungsport muss eine Zahl zwischen 1 und 65535 sein.",
    port_conflict: "API-Port und Verwaltungsport müssen verschieden sein.",
    data_path_required: "Der Datenpfad ist erforderlich.",

    endpoint_region: "Dienstadresse und Zugangsdaten",
    reachability_lan: "Andere Geräte in Ihrem Netzwerk können diesen Endpunkt erreichen. Die Schlüssel unten sind die, die RustFS gerade verwendet.",
    reachability_local: "Nur dieser Computer kann diesen Endpunkt erreichen. Die Schlüssel unten sind die, die RustFS gerade verwendet.",
    listening: "Lauscht",
    open_in_browser: "Im Browser öffnen",
    copy: "Kopieren",
    copied: "Kopiert",
    copy_failed: "Kopieren nicht möglich. Markieren Sie den Wert und kopieren Sie ihn manuell.",
    open_console: "Console öffnen",
    view_logs: "Protokolle anzeigen",
    hide_logs: "Protokolle ausblenden",
    logs_region: "Protokolle",

    current_version: |version| format!("Aktuelle Version: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("Aktuelle Version: {launcher} · RustFS {rustfs}")
    },
    product_links: "Produktlinks",
    upgrade: "Upgrade",
    website: "Website",
    docs: "Dokumentation",
    github: "GitHub",
    checking: "Wird geprüft…",
    check_for_updates: "Nach Updates suchen",
    unknown: "unbekannt",
    source_installed: "in der App installiert",
    source_bundled: "mitgeliefert",
    launcher_version: |version| format!("Launcher {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "Keine Versionshinweise für diese Version.",
    installing: "Wird installiert…",
    update_launcher: "Launcher aktualisieren",
    update_rustfs: "RustFS aktualisieren",
    launcher_up_to_date: "Der Launcher ist aktuell.",
    rustfs_up_to_date: "RustFS ist aktuell.",
    verified_download: "Geprüfter Download aus dem RustFS-Release-Feed.",
    launcher_progress: "Fortschritt der Launcher-Aktualisierung",
    rustfs_progress: "Fortschritt der RustFS-Aktualisierung",

    launching_rustfs: "RustFS wird gestartet…",
    launch_succeeded: "RustFS wurde erfolgreich gestartet.",
    stopping_rustfs: "RustFS wird gestoppt…",
    rustfs_stopped: "RustFS wurde gestoppt",
    all_up_to_date: "Sie verwenden die neuesten Versionen",
    update_available: |found| format!("Update verfügbar: {found}"),
    confirm_launcher_update: "Beim Aktualisieren des Launchers wird der von ihm verwaltete RustFS-Dienst gestoppt und die App nach der Installation neu gestartet. Fortfahren?",
    confirm_rustfs_update: "Beim Aktualisieren von RustFS wird der von diesem Launcher verwaltete Dienst gestoppt. Starten Sie ihn danach erneut, um den neuen Build zu verwenden. Fortfahren?",
    create_dir_title: "Fehlendes Datenverzeichnis erstellen?",
    create_dir_note: "Die folgenden Verzeichnisse gibt es noch nicht. Bestätigen Sie, um sie zu erstellen und RustFS weiter zu starten, oder brechen Sie ab, damit nichts erstellt wird.",
    create_dir_close: "Bestätigung zum Erstellen schließen",
    cancel: "Abbrechen",
    create_and_launch: "Erstellen und starten",
    installing_launcher_update: "Launcher-Update wird heruntergeladen und installiert…",
    installing_rustfs_update: "RustFS-Update wird heruntergeladen und installiert…",
    dismiss_notification: "Hinweis schließen",

    reason_launch_default: "RustFS wurde nicht gestartet.",
    reason_stop_default: "RustFS wurde nicht gestoppt.",
    reason_upgrade_default: "Das Update wurde nicht abgeschlossen.",
    reason_check_default: "Die Updateprüfung wurde nicht abgeschlossen.",
    reason_already_running: "RustFS läuft bereits.",
    reason_no_update: "Es ist kein Update verfügbar.",
    reason_not_connected: "Das Fenster ist nicht mit der Desktop-Hülle verbunden.",
    reason_unreadable_result: "Der Launcher konnte das Ergebnis der Aktion nicht lesen.",
    reason_data_path_not_exist: |path| format!("Der Datenpfad existiert nicht: {path}."),
    reason_data_path_not_directory: |path| format!("Der Datenpfad ist kein Verzeichnis: {path}."),
    reason_create_dir_failed: |detail| format!("Das Datenverzeichnis konnte nicht erstellt werden: {detail}."),
    reason_invalid_data_path: |detail| format!("Ungültiger Datenpfad: {detail}."),
    reason_data_path_leading_dash: "Ungültiger Datenpfad: Der Pfad darf nicht mit „-“ beginnen.",
    reason_data_path_invalid_chars: "Ungültiger Datenpfad: Der Pfad enthält ungültige Zeichen.",
    reason_log_dir_failed: |detail| format!("Das Protokollverzeichnis konnte nicht erstellt werden: {detail}."),
    reason_port_in_use: |port| format!("Port {port} wird bereits verwendet."),
    reason_invalid_bind_host: |host| format!("Ungültiger Bind-Host: {host}."),
    reason_binary_not_found: |path| format!("RustFS-Binärdatei nicht gefunden unter {path}."),
    reason_binary_exec: |detail| format!("RustFS-Binärdatei konnte nicht ausgeführt werden: {detail}."),
    reason_exit_code: |code| format!("RustFS wurde mit dem Exitcode {code} beendet."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("Prüfsumme für {asset} stimmt nicht: erwartet {expected}, erhalten {actual}.")
    },
    reason_network_failed: |detail| format!("Netzwerkanfrage fehlgeschlagen: {detail}."),
    reason_asset_not_found: |asset| format!("Release-Datei nicht gefunden: {asset}."),

    fix_launch_default: "Prüfen Sie Datenpfad und Ports, und starten Sie dann erneut.",
    fix_stop_default: "Klicken Sie erneut auf „RustFS stoppen“. Wenn der Dienst weiterläuft, beenden Sie den Launcher über das Menü in der Taskleiste.",
    fix_upgrade_default: "Versuchen Sie das Update erneut. Ein fehlgeschlagenes Update lässt den installierten Build unverändert.",
    fix_check_default: "Prüfen Sie die Netzwerkverbindung, und klicken Sie dann erneut auf „Nach Updates suchen“.",
    fix_choose_data_folder: "Wählen Sie mit „Durchsuchen“ einen Ordner oder geben Sie den Pfad ein, und starten Sie dann erneut.",
    fix_create_folder: "Erstellen Sie diesen Ordner, oder bestätigen Sie das Erstellen beim nächsten Start.",
    fix_folder_not_file: "Wählen Sie einen Ordner, keine Datei, und starten Sie dann erneut.",
    fix_pick_local_folder: "Wählen Sie mit „Durchsuchen“ einen lokalen Ordner, und starten Sie dann erneut.",
    fix_writable_parent: "Wählen Sie einen Datenordner, dessen übergeordnetes Verzeichnis beschreibbar ist, und starten Sie dann erneut.",
    fix_port_in_use: "Wählen Sie einen anderen Port oder beenden Sie das Programm, das darauf lauscht, und starten Sie dann erneut.",
    fix_different_ports: "Legen Sie unterschiedliche Ports für API und Console fest, und starten Sie dann erneut.",
    fix_port_number: "Geben Sie eine ganze Zahl von 1 bis 65535 ein, und starten Sie dann erneut.",
    fix_bind_host: "Verwenden Sie 127.0.0.1, localhost oder eine IP-Adresse wie 0.0.0.0, und starten Sie dann erneut.",
    fix_public_credentials: "Binden Sie an 127.0.0.1, oder legen Sie einen eigenen Zugriffsschlüssel und einen geheimen Schlüssel fest. Leere Zugangsdaten fallen ebenfalls auf rustfsadmin zurück.",
    fix_already_running: "Klicken Sie auf „RustFS stoppen“, wenn dieser Launcher den Dienst gestartet hat. Andernfalls ändern Sie den Port oder beenden Sie das andere Programm, und starten Sie dann erneut.",
    fix_binary_not_found: "Installieren Sie RustFS Launcher neu, oder installieren Sie den RustFS-Build über „Nach Updates suchen“, und starten Sie dann erneut.",
    fix_binary_exec: "Installieren Sie RustFS Launcher neu, damit die mitgelieferte Binärdatei wiederhergestellt wird, und starten Sie dann erneut.",
    fix_launch_exit: "Prüfen Sie, ob der Datenordner vorhanden und der Port frei ist, und starten Sie dann erneut. RustFS schreibt weitere Einzelheiten in den Ordner logs neben dem Datenverzeichnis.",
    fix_retry_rustfs_update: "Führen Sie das RustFS-Update erneut aus. Die aktuelle Installation wurde nicht verändert.",
    fix_network_update: "Prüfen Sie die Netzwerkverbindung, und versuchen Sie es erneut. Ein fehlgeschlagenes Update lässt den installierten Build unverändert.",
    fix_no_update: "Dieser Launcher ist bereits aktuell. Starten Sie RustFS mit dem installierten Build.",
    fix_asset_missing: "Versuchen Sie es später erneut. Der installierte Build ist unverändert.",
    fix_open_from_shell: "Öffnen Sie RustFS Launcher über das Startmenü oder den Ordner Programme, und starten Sie dann erneut.",

    log_sources: "Protokollquellen",
    app_logs: "App-Protokolle",
    rustfs_output: "RustFS-Ausgabe",
    auto_scroll: "Automatisch scrollen",
    clear_logs: "Protokolle leeren",
    clear: "Leeren",
    no_logs: "Keine Protokolle vorhanden",
};

pub const ES: Strings = Strings {
    language: "Idioma",

    service_online: "Servicio en línea",
    service_offline: "Servicio fuera de línea",
    settings: "Ajustes",
    close_settings: "Cerrar ajustes",
    settings_note: "El host, el puerto y Console se aplican en el próximo inicio. Una instalación nueva rellena 0.0.0.0 para que otros dispositivos de la red puedan conectarse. Un host vacío permanece en este equipo.",

    select_data_dir: "Seleccionar el directorio de datos de RustFS",
    data_path: "Ruta de datos",
    data_path_placeholder: "Seleccione o suelte una carpeta de datos",
    browse: "Examinar",
    host: "Host",
    api_port: "Puerto de API",
    console: "Console",
    console_port: "Puerto de administración",
    change_admin: "Cambiar administrador",
    close_change_admin: "Cerrar cambio de administrador",
    admin_note: "Estas claves se usarán en el próximo inicio. Hasta entonces, RustFS conserva las claves que se muestran en la pantalla principal. El valor público predeterminado es rustfsadmin.",
    access_key: "Clave de acceso",
    secret_key: "Clave secreta",
    launching: "Iniciando…",
    stop_rustfs: "Detener RustFS",
    launch_rustfs: "Iniciar RustFS",
    external_listener: "Otro programa ya escucha en este host y puerto, pero este iniciador no lo arrancó. Cambie el puerto en Ajustes o detenga ese programa y vuelva a iniciar.",
    api_port_invalid: "El puerto de API debe ser un número entre 1 y 65535.",
    console_port_invalid: "El puerto de administración debe ser un número entre 1 y 65535.",
    port_conflict: "El puerto de API y el puerto de administración deben ser distintos.",
    data_path_required: "La ruta de datos es obligatoria.",

    endpoint_region: "Dirección de escucha y credenciales",
    reachability_lan: "Otros dispositivos de la red pueden llegar a este punto de conexión. Las claves de abajo son las que RustFS está usando.",
    reachability_local: "Solo este equipo puede llegar a este punto de conexión. Las claves de abajo son las que RustFS está usando.",
    listening: "Escuchando",
    open_in_browser: "Abrir en el navegador",
    copy: "Copiar",
    copied: "Copiado",
    copy_failed: "No se pudo copiar. Seleccione el valor y cópielo manualmente.",
    open_console: "Abrir Console",
    view_logs: "Ver registros",
    hide_logs: "Ocultar registros",
    logs_region: "Registros",

    current_version: |version| format!("Versión actual: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("Versión actual: {launcher} · RustFS {rustfs}")
    },
    product_links: "Enlaces del producto",
    upgrade: "Actualización",
    website: "Sitio web",
    docs: "Documentación",
    github: "GitHub",
    checking: "Comprobando…",
    check_for_updates: "Buscar actualizaciones",
    unknown: "desconocida",
    source_installed: "instalada en la app",
    source_bundled: "incluida",
    launcher_version: |version| format!("Iniciador {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "No hay notas de la versión para esta versión.",
    installing: "Instalando…",
    update_launcher: "Actualizar el iniciador",
    update_rustfs: "Actualizar RustFS",
    launcher_up_to_date: "El iniciador está actualizado.",
    rustfs_up_to_date: "RustFS está actualizado.",
    verified_download: "Descarga verificada desde el canal de versiones de RustFS.",
    launcher_progress: "Progreso de la actualización del iniciador",
    rustfs_progress: "Progreso de la actualización de RustFS",

    launching_rustfs: "Iniciando RustFS…",
    launch_succeeded: "RustFS se inició correctamente.",
    stopping_rustfs: "Deteniendo RustFS…",
    rustfs_stopped: "RustFS se detuvo",
    all_up_to_date: "Está usando las versiones más recientes",
    update_available: |found| format!("Actualización disponible: {found}"),
    confirm_launcher_update: "Actualizar el iniciador detiene el servicio RustFS que administra y reinicia la aplicación cuando termina la instalación. ¿Continuar?",
    confirm_rustfs_update: "Actualizar RustFS detiene el servicio que administra este iniciador. Vuelva a iniciarlo después para usar la compilación nueva. ¿Continuar?",
    create_dir_title: "¿Crear el directorio de datos que falta?",
    create_dir_note: "Estos directorios todavía no existen. Confirme para crearlos y seguir iniciando RustFS, o cancele para no crear nada.",
    create_dir_close: "Cerrar la confirmación de creación",
    cancel: "Cancelar",
    create_and_launch: "Crear e iniciar",
    installing_launcher_update: "Descargando e instalando la actualización del iniciador…",
    installing_rustfs_update: "Descargando e instalando la actualización de RustFS…",
    dismiss_notification: "Cerrar la notificación",

    reason_launch_default: "RustFS no se inició.",
    reason_stop_default: "RustFS no se detuvo.",
    reason_upgrade_default: "La actualización no terminó.",
    reason_check_default: "La búsqueda de actualizaciones no terminó.",
    reason_already_running: "RustFS ya se está ejecutando.",
    reason_no_update: "No hay ninguna actualización disponible.",
    reason_not_connected: "La ventana no está conectada al entorno de escritorio.",
    reason_unreadable_result: "El iniciador no pudo leer el resultado de la acción.",
    reason_data_path_not_exist: |path| format!("La ruta de datos no existe: {path}."),
    reason_data_path_not_directory: |path| format!("La ruta de datos no es una carpeta: {path}."),
    reason_create_dir_failed: |detail| format!("No se pudo crear el directorio de datos: {detail}."),
    reason_invalid_data_path: |detail| format!("Ruta de datos no válida: {detail}."),
    reason_data_path_leading_dash: "Ruta de datos no válida: la ruta no debe empezar por «-».",
    reason_data_path_invalid_chars: "Ruta de datos no válida: la ruta contiene caracteres no válidos.",
    reason_log_dir_failed: |detail| format!("No se pudo crear el directorio de registros: {detail}."),
    reason_port_in_use: |port| format!("El puerto {port} ya está en uso."),
    reason_invalid_bind_host: |host| format!("Host de enlace no válido: {host}."),
    reason_binary_not_found: |path| format!("No se encontró el binario de RustFS en {path}."),
    reason_binary_exec: |detail| format!("No se pudo ejecutar el binario de RustFS: {detail}."),
    reason_exit_code: |code| format!("RustFS finalizó con el código de salida: {code}."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("La suma de comprobación de {asset} no coincide: se esperaba {expected} y se obtuvo {actual}.")
    },
    reason_network_failed: |detail| format!("Error en la solicitud de red: {detail}."),
    reason_asset_not_found: |asset| format!("No se encontró el archivo de la versión: {asset}."),

    fix_launch_default: "Compruebe la ruta de datos y los puertos, y vuelva a iniciar.",
    fix_stop_default: "Pulse «Detener RustFS» otra vez. Si el servicio sigue en ejecución, salga del iniciador desde el menú de la bandeja.",
    fix_upgrade_default: "Intente la actualización de nuevo. Una actualización fallida deja sin cambios la compilación instalada.",
    fix_check_default: "Compruebe la conexión de red y pulse otra vez «Buscar actualizaciones».",
    fix_choose_data_folder: "Elija una carpeta con «Examinar» o escriba la ruta, y vuelva a iniciar.",
    fix_create_folder: "Cree esta carpeta, o confirme su creación al volver a iniciar.",
    fix_folder_not_file: "Elija una carpeta, no un archivo, y vuelva a iniciar.",
    fix_pick_local_folder: "Elija una carpeta local con «Examinar» y vuelva a iniciar.",
    fix_writable_parent: "Elija una carpeta de datos cuyo directorio superior se pueda escribir, y vuelva a iniciar.",
    fix_port_in_use: "Elija otro puerto o detenga el programa que lo está usando, y vuelva a iniciar.",
    fix_different_ports: "Defina un puerto de API y un puerto de administración distintos, y vuelva a iniciar.",
    fix_port_number: "Escriba un número entero del 1 al 65535 y vuelva a iniciar.",
    fix_bind_host: "Use 127.0.0.1, localhost o una dirección IP como 0.0.0.0, y vuelva a iniciar.",
    fix_public_credentials: "Enlace a 127.0.0.1, o defina una clave de acceso y una clave secreta propias. Las credenciales vacías también vuelven a rustfsadmin.",
    fix_already_running: "Pulse «Detener RustFS» si lo inició este iniciador. Si no, cambie el puerto o detenga el otro programa, y vuelva a iniciar.",
    fix_binary_not_found: "Vuelva a instalar RustFS Launcher, o instale la compilación de RustFS desde «Buscar actualizaciones», y vuelva a iniciar.",
    fix_binary_exec: "Vuelva a instalar RustFS Launcher para restaurar el binario incluido, y vuelva a iniciar.",
    fix_launch_exit: "Confirme que la carpeta de datos existe y que el puerto está libre, y vuelva a iniciar. RustFS escribe más detalles en la carpeta logs junto al directorio de datos.",
    fix_retry_rustfs_update: "Ejecute de nuevo la actualización de RustFS. La instalación actual no se modificó.",
    fix_network_update: "Compruebe la conexión de red e inténtelo de nuevo. Una actualización fallida deja sin cambios la compilación instalada.",
    fix_no_update: "Este iniciador ya está actualizado. Inicie RustFS con la compilación instalada.",
    fix_asset_missing: "Inténtelo más tarde. La compilación instalada no cambió.",
    fix_open_from_shell: "Abra RustFS Launcher desde el menú Inicio o la carpeta Aplicaciones, y vuelva a iniciar.",

    log_sources: "Orígenes de los registros",
    app_logs: "Registros de la app",
    rustfs_output: "Salida de RustFS",
    auto_scroll: "Desplazamiento automático",
    clear_logs: "Borrar registros",
    clear: "Borrar",
    no_logs: "No hay registros",
};

pub const PT: Strings = Strings {
    language: "Idioma",

    service_online: "Serviço online",
    service_offline: "Serviço offline",
    settings: "Configurações",
    close_settings: "Fechar configurações",
    settings_note: "O host, a porta e o Console valem na próxima inicialização. Uma instalação nova preenche 0.0.0.0 para que outros dispositivos da rede possam se conectar. Um host vazio permanece neste computador.",

    select_data_dir: "Selecionar o diretório de dados do RustFS",
    data_path: "Caminho dos dados",
    data_path_placeholder: "Selecione ou solte uma pasta de dados",
    browse: "Procurar",
    host: "Host",
    api_port: "Porta da API",
    console: "Console",
    console_port: "Porta de gerenciamento",
    change_admin: "Alterar administrador",
    close_change_admin: "Fechar alteração de administrador",
    admin_note: "Estas chaves serão usadas na próxima inicialização. Até lá, o RustFS mantém as chaves exibidas na tela principal. O padrão publicado é rustfsadmin.",
    access_key: "Chave de acesso",
    secret_key: "Chave secreta",
    launching: "Iniciando…",
    stop_rustfs: "Parar RustFS",
    launch_rustfs: "Iniciar RustFS",
    external_listener: "Outro programa já está escutando neste host e nesta porta, mas este iniciador não o iniciou. Altere a porta em Configurações ou pare esse programa e inicie de novo.",
    api_port_invalid: "A porta da API deve ser um número entre 1 e 65535.",
    console_port_invalid: "A porta de gerenciamento deve ser um número entre 1 e 65535.",
    port_conflict: "A porta da API e a porta de gerenciamento devem ser diferentes.",
    data_path_required: "O caminho dos dados é obrigatório.",

    endpoint_region: "Endereço de escuta e credenciais",
    reachability_lan: "Outros dispositivos da sua rede podem acessar este endpoint. As chaves abaixo são as que o RustFS está usando.",
    reachability_local: "Somente este computador pode acessar este endpoint. As chaves abaixo são as que o RustFS está usando.",
    listening: "Escutando",
    open_in_browser: "Abrir no navegador",
    copy: "Copiar",
    copied: "Copiado",
    copy_failed: "Não foi possível copiar. Selecione o valor e copie manualmente.",
    open_console: "Abrir Console",
    view_logs: "Ver logs",
    hide_logs: "Ocultar logs",
    logs_region: "Logs",

    current_version: |version| format!("Versão atual: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("Versão atual: {launcher} · RustFS {rustfs}")
    },
    product_links: "Links do produto",
    upgrade: "Atualização",
    website: "Site",
    docs: "Documentação",
    github: "GitHub",
    checking: "Verificando…",
    check_for_updates: "Verificar atualizações",
    unknown: "desconhecida",
    source_installed: "instalada no app",
    source_bundled: "incluída",
    launcher_version: |version| format!("Iniciador {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "Não há notas desta versão.",
    installing: "Instalando…",
    update_launcher: "Atualizar o iniciador",
    update_rustfs: "Atualizar RustFS",
    launcher_up_to_date: "O iniciador está atualizado.",
    rustfs_up_to_date: "O RustFS está atualizado.",
    verified_download: "Download verificado a partir do feed de versões do RustFS.",
    launcher_progress: "Progresso da atualização do iniciador",
    rustfs_progress: "Progresso da atualização do RustFS",

    launching_rustfs: "Iniciando o RustFS…",
    launch_succeeded: "RustFS iniciado com sucesso.",
    stopping_rustfs: "Parando o RustFS…",
    rustfs_stopped: "RustFS parado",
    all_up_to_date: "Você está usando as versões mais recentes",
    update_available: |found| format!("Atualização disponível: {found}"),
    confirm_launcher_update: "Atualizar o iniciador interrompe o serviço RustFS que ele gerencia e reinicia o aplicativo quando a instalação termina. Continuar?",
    confirm_rustfs_update: "Atualizar o RustFS interrompe o serviço gerenciado por este iniciador. Inicie-o de novo depois para usar a nova compilação. Continuar?",
    create_dir_title: "Criar o diretório de dados ausente?",
    create_dir_note: "Os diretórios a seguir ainda não existem. Confirme para criá-los e continuar a iniciar o RustFS, ou cancele para não criar nada.",
    create_dir_close: "Fechar a confirmação de criação",
    cancel: "Cancelar",
    create_and_launch: "Criar e iniciar",
    installing_launcher_update: "Baixando e instalando a atualização do iniciador…",
    installing_rustfs_update: "Baixando e instalando a atualização do RustFS…",
    dismiss_notification: "Dispensar notificação",

    reason_launch_default: "O RustFS não iniciou.",
    reason_stop_default: "O RustFS não parou.",
    reason_upgrade_default: "A atualização não foi concluída.",
    reason_check_default: "A verificação de atualizações não foi concluída.",
    reason_already_running: "O RustFS já está em execução.",
    reason_no_update: "Não há atualização disponível.",
    reason_not_connected: "A janela não está conectada ao ambiente de área de trabalho.",
    reason_unreadable_result: "O iniciador não conseguiu ler o resultado da ação.",
    reason_data_path_not_exist: |path| format!("O caminho dos dados não existe: {path}."),
    reason_data_path_not_directory: |path| format!("O caminho dos dados não é uma pasta: {path}."),
    reason_create_dir_failed: |detail| format!("Falha ao criar o diretório de dados: {detail}."),
    reason_invalid_data_path: |detail| format!("Caminho de dados inválido: {detail}."),
    reason_data_path_leading_dash: "Caminho de dados inválido: o caminho não pode começar com “-”.",
    reason_data_path_invalid_chars: "Caminho de dados inválido: o caminho contém caracteres inválidos.",
    reason_log_dir_failed: |detail| format!("Não foi possível criar o diretório de logs: {detail}."),
    reason_port_in_use: |port| format!("A porta {port} já está em uso."),
    reason_invalid_bind_host: |host| format!("Host de vinculação inválido: {host}."),
    reason_binary_not_found: |path| format!("Binário do RustFS não encontrado em {path}."),
    reason_binary_exec: |detail| format!("Falha ao executar o binário do RustFS: {detail}."),
    reason_exit_code: |code| format!("O RustFS encerrou com o código de saída: {code}."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("Soma de verificação incompatível para {asset}: esperado {expected}, obtido {actual}.")
    },
    reason_network_failed: |detail| format!("Falha na solicitação de rede: {detail}."),
    reason_asset_not_found: |asset| format!("Arquivo da versão não encontrado: {asset}."),

    fix_launch_default: "Verifique o caminho dos dados e as portas e inicie novamente.",
    fix_stop_default: "Pressione “Parar RustFS” outra vez. Se o serviço continuar em execução, saia do iniciador pelo menu da bandeja.",
    fix_upgrade_default: "Tente a atualização de novo. Uma atualização com falha deixa a compilação instalada inalterada.",
    fix_check_default: "Verifique a conexão de rede e pressione “Verificar atualizações” outra vez.",
    fix_choose_data_folder: "Escolha uma pasta com “Procurar” ou digite o caminho e inicie novamente.",
    fix_create_folder: "Crie esta pasta ou confirme a criação na próxima inicialização.",
    fix_folder_not_file: "Escolha uma pasta, não um arquivo, e inicie novamente.",
    fix_pick_local_folder: "Escolha uma pasta local com “Procurar” e inicie novamente.",
    fix_writable_parent: "Escolha uma pasta de dados cujo diretório pai possa ser gravado e inicie novamente.",
    fix_port_in_use: "Escolha outra porta ou pare o programa que está escutando nela e inicie novamente.",
    fix_different_ports: "Defina portas diferentes para a API e para o Console e inicie novamente.",
    fix_port_number: "Digite um número inteiro de 1 a 65535 e inicie novamente.",
    fix_bind_host: "Use 127.0.0.1, localhost ou um endereço IP como 0.0.0.0 e inicie novamente.",
    fix_public_credentials: "Vincule a 127.0.0.1 ou defina uma chave de acesso e uma chave secreta exclusivas. Credenciais vazias também voltam para rustfsadmin.",
    fix_already_running: "Pressione “Parar RustFS” se este iniciador o tiver iniciado. Caso contrário, mude a porta ou pare o outro programa e inicie novamente.",
    fix_binary_not_found: "Reinstale o RustFS Launcher ou instale a compilação do RustFS em “Verificar atualizações” e inicie novamente.",
    fix_binary_exec: "Reinstale o RustFS Launcher para restaurar o binário incluído e inicie novamente.",
    fix_launch_exit: "Confirme que a pasta de dados existe e que a porta está livre e inicie novamente. O RustFS grava mais detalhes na pasta logs ao lado do diretório de dados.",
    fix_retry_rustfs_update: "Execute a atualização do RustFS outra vez. A instalação atual não foi alterada.",
    fix_network_update: "Verifique a conexão de rede e tente de novo. Uma atualização com falha deixa a compilação instalada inalterada.",
    fix_no_update: "Este iniciador já está atualizado. Inicie o RustFS com a compilação instalada.",
    fix_asset_missing: "Tente mais tarde. A compilação instalada não foi alterada.",
    fix_open_from_shell: "Abra o RustFS Launcher pelo menu Iniciar ou pela pasta Aplicativos e inicie novamente.",

    log_sources: "Fontes de log",
    app_logs: "Logs do app",
    rustfs_output: "Saída do RustFS",
    auto_scroll: "Rolagem automática",
    clear_logs: "Limpar logs",
    clear: "Limpar",
    no_logs: "Nenhum log disponível",
};

pub const IT: Strings = Strings {
    language: "Lingua",

    service_online: "Servizio online",
    service_offline: "Servizio offline",
    settings: "Impostazioni",
    close_settings: "Chiudi impostazioni",
    settings_note: "Host, porta e Console si applicano al prossimo avvio. Una nuova installazione inserisce 0.0.0.0, così gli altri dispositivi della rete possono connettersi. Un host vuoto resta su questo computer.",

    select_data_dir: "Seleziona la directory dati di RustFS",
    data_path: "Percorso dati",
    data_path_placeholder: "Seleziona o rilascia una cartella dati",
    browse: "Sfoglia",
    host: "Host",
    api_port: "Porta API",
    console: "Console",
    console_port: "Porta di gestione",
    change_admin: "Cambia amministratore",
    close_change_admin: "Chiudi modifica amministratore",
    admin_note: "Queste chiavi verranno usate al prossimo avvio. Fino ad allora RustFS mantiene le chiavi mostrate nella schermata principale. Il valore pubblico predefinito è rustfsadmin.",
    access_key: "Chiave di accesso",
    secret_key: "Chiave segreta",
    launching: "Avvio…",
    stop_rustfs: "Arresta RustFS",
    launch_rustfs: "Avvia RustFS",
    external_listener: "Un altro programma è già in ascolto su questo host e questa porta, ma non è stato avviato da questo launcher. Cambia la porta in Impostazioni oppure arresta quel programma, quindi avvia di nuovo.",
    api_port_invalid: "La porta API deve essere un numero compreso tra 1 e 65535.",
    console_port_invalid: "La porta di gestione deve essere un numero compreso tra 1 e 65535.",
    port_conflict: "La porta API e la porta di gestione devono essere diverse.",
    data_path_required: "Il percorso dati è obbligatorio.",

    endpoint_region: "Indirizzo in ascolto e credenziali",
    reachability_lan: "Gli altri dispositivi della rete possono raggiungere questo endpoint. Le chiavi sotto sono quelle che RustFS sta usando.",
    reachability_local: "Solo questo computer può raggiungere questo endpoint. Le chiavi sotto sono quelle che RustFS sta usando.",
    listening: "In ascolto",
    open_in_browser: "Apri nel browser",
    copy: "Copia",
    copied: "Copiato",
    copy_failed: "Impossibile copiare. Seleziona il valore e copialo manualmente.",
    open_console: "Apri Console",
    view_logs: "Mostra registri",
    hide_logs: "Nascondi registri",
    logs_region: "Registri",

    current_version: |version| format!("Versione attuale: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("Versione attuale: {launcher} · RustFS {rustfs}")
    },
    product_links: "Collegamenti del prodotto",
    upgrade: "Aggiornamento",
    website: "Sito web",
    docs: "Documentazione",
    github: "GitHub",
    checking: "Verifica…",
    check_for_updates: "Controlla aggiornamenti",
    unknown: "sconosciuta",
    source_installed: "installata nell'app",
    source_bundled: "inclusa",
    launcher_version: |version| format!("Launcher {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "Nessuna nota di versione per questa versione.",
    installing: "Installazione…",
    update_launcher: "Aggiorna il launcher",
    update_rustfs: "Aggiorna RustFS",
    launcher_up_to_date: "Il launcher è aggiornato.",
    rustfs_up_to_date: "RustFS è aggiornato.",
    verified_download: "Download verificato dal feed delle versioni di RustFS.",
    launcher_progress: "Avanzamento dell'aggiornamento del launcher",
    rustfs_progress: "Avanzamento dell'aggiornamento di RustFS",

    launching_rustfs: "Avvio di RustFS…",
    launch_succeeded: "RustFS è stato avviato.",
    stopping_rustfs: "Arresto di RustFS…",
    rustfs_stopped: "RustFS è stato arrestato",
    all_up_to_date: "Stai usando le versioni più recenti",
    update_available: |found| format!("Aggiornamento disponibile: {found}"),
    confirm_launcher_update: "Aggiornare il launcher arresta il servizio RustFS che gestisce e riavvia l'app al termine dell'installazione. Continuare?",
    confirm_rustfs_update: "Aggiornare RustFS arresta il servizio gestito da questo launcher. Avvialo di nuovo dopo per usare la nuova build. Continuare?",
    create_dir_title: "Creare la directory dati mancante?",
    create_dir_note: "Le directory seguenti non esistono ancora. Conferma per crearle e continuare l'avvio di RustFS, oppure annulla per non creare nulla.",
    create_dir_close: "Chiudi la conferma di creazione",
    cancel: "Annulla",
    create_and_launch: "Crea e avvia",
    installing_launcher_update: "Download e installazione dell'aggiornamento del launcher…",
    installing_rustfs_update: "Download e installazione dell'aggiornamento di RustFS…",
    dismiss_notification: "Chiudi la notifica",

    reason_launch_default: "RustFS non è stato avviato.",
    reason_stop_default: "RustFS non è stato arrestato.",
    reason_upgrade_default: "L'aggiornamento non è stato completato.",
    reason_check_default: "Il controllo degli aggiornamenti non è stato completato.",
    reason_already_running: "RustFS è già in esecuzione.",
    reason_no_update: "Nessun aggiornamento disponibile.",
    reason_not_connected: "La finestra non è connessa alla shell desktop.",
    reason_unreadable_result: "Il launcher non è riuscito a leggere il risultato dell'azione.",
    reason_data_path_not_exist: |path| format!("Il percorso dati non esiste: {path}."),
    reason_data_path_not_directory: |path| format!("Il percorso dati non è una cartella: {path}."),
    reason_create_dir_failed: |detail| format!("Impossibile creare la directory dati: {detail}."),
    reason_invalid_data_path: |detail| format!("Percorso dati non valido: {detail}."),
    reason_data_path_leading_dash: "Percorso dati non valido: il percorso non deve iniziare con «-».",
    reason_data_path_invalid_chars: "Percorso dati non valido: il percorso contiene caratteri non validi.",
    reason_log_dir_failed: |detail| format!("Impossibile creare la directory dei registri: {detail}."),
    reason_port_in_use: |port| format!("La porta {port} è già in uso."),
    reason_invalid_bind_host: |host| format!("Host di associazione non valido: {host}."),
    reason_binary_not_found: |path| format!("Binario di RustFS non trovato in {path}."),
    reason_binary_exec: |detail| format!("Impossibile eseguire il binario di RustFS: {detail}."),
    reason_exit_code: |code| format!("RustFS è terminato con il codice di uscita: {code}."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("Checksum non corrispondente per {asset}: atteso {expected}, ottenuto {actual}.")
    },
    reason_network_failed: |detail| format!("Richiesta di rete non riuscita: {detail}."),
    reason_asset_not_found: |asset| format!("File della versione non trovato: {asset}."),

    fix_launch_default: "Controlla il percorso dati e le porte, quindi avvia di nuovo.",
    fix_stop_default: "Premi di nuovo «Arresta RustFS». Se il servizio è ancora in esecuzione, esci dal launcher dal menu della barra.",
    fix_upgrade_default: "Riprova l'aggiornamento. Un aggiornamento non riuscito lascia invariata la build installata.",
    fix_check_default: "Controlla la connessione di rete, quindi premi di nuovo «Controlla aggiornamenti».",
    fix_choose_data_folder: "Scegli una cartella con «Sfoglia» oppure digita il percorso, quindi avvia di nuovo.",
    fix_create_folder: "Crea questa cartella, oppure conferma la creazione al prossimo avvio.",
    fix_folder_not_file: "Scegli una cartella, non un file, quindi avvia di nuovo.",
    fix_pick_local_folder: "Scegli una cartella locale con «Sfoglia», quindi avvia di nuovo.",
    fix_writable_parent: "Scegli una cartella dati la cui directory superiore sia scrivibile, quindi avvia di nuovo.",
    fix_port_in_use: "Scegli un'altra porta oppure arresta il programma in ascolto, quindi avvia di nuovo.",
    fix_different_ports: "Imposta una porta API e una porta di gestione diverse, quindi avvia di nuovo.",
    fix_port_number: "Inserisci un numero intero da 1 a 65535, quindi avvia di nuovo.",
    fix_bind_host: "Usa 127.0.0.1, localhost o un indirizzo IP come 0.0.0.0, quindi avvia di nuovo.",
    fix_public_credentials: "Associa a 127.0.0.1, oppure imposta una chiave di accesso e una chiave segreta univoche. Anche le credenziali vuote tornano a rustfsadmin.",
    fix_already_running: "Premi «Arresta RustFS» se lo ha avviato questo launcher. Altrimenti cambia porta o arresta l'altro programma, quindi avvia di nuovo.",
    fix_binary_not_found: "Reinstalla RustFS Launcher, oppure installa la build di RustFS da «Controlla aggiornamenti», quindi avvia di nuovo.",
    fix_binary_exec: "Reinstalla RustFS Launcher per ripristinare il binario incluso, quindi avvia di nuovo.",
    fix_launch_exit: "Verifica che la cartella dati esista e che la porta sia libera, quindi avvia di nuovo. RustFS scrive altri dettagli nella cartella logs accanto alla directory dati.",
    fix_retry_rustfs_update: "Esegui di nuovo l'aggiornamento di RustFS. L'installazione attuale non è stata modificata.",
    fix_network_update: "Controlla la connessione di rete e riprova. Un aggiornamento non riuscito lascia invariata la build installata.",
    fix_no_update: "Questo launcher è già aggiornato. Avvia RustFS con la build installata.",
    fix_asset_missing: "Riprova più tardi. La build installata è invariata.",
    fix_open_from_shell: "Apri RustFS Launcher dal menu Start o dalla cartella Applicazioni, quindi avvia di nuovo.",

    log_sources: "Origini dei registri",
    app_logs: "Registri dell'app",
    rustfs_output: "Output di RustFS",
    auto_scroll: "Scorrimento automatico",
    clear_logs: "Cancella registri",
    clear: "Cancella",
    no_logs: "Nessun registro disponibile",
};

pub const RU: Strings = Strings {
    language: "Язык",

    service_online: "Служба в сети",
    service_offline: "Служба не в сети",
    settings: "Настройки",
    close_settings: "Закрыть настройки",
    settings_note: "Хост, порт и Console применяются при следующем запуске. При новой установке указывается 0.0.0.0, чтобы другие устройства в сети могли подключиться. Пустой хост остаётся только на этом компьютере.",

    select_data_dir: "Выберите каталог данных RustFS",
    data_path: "Путь к данным",
    data_path_placeholder: "Выберите или перетащите папку данных",
    browse: "Обзор",
    host: "Хост",
    api_port: "Порт API",
    console: "Console",
    console_port: "Порт управления",
    change_admin: "Сменить администратора",
    close_change_admin: "Закрыть смену администратора",
    admin_note: "Эти ключи будут использованы при следующем запуске. До тех пор RustFS сохраняет ключи, показанные на главном экране. Опубликованное значение по умолчанию — rustfsadmin.",
    access_key: "Ключ доступа",
    secret_key: "Секретный ключ",
    launching: "Запуск…",
    stop_rustfs: "Остановить RustFS",
    launch_rustfs: "Запустить RustFS",
    external_listener: "Другая программа уже слушает этот хост и порт, но её запустил не этот лаунчер. Смените порт в настройках или остановите ту программу, затем запустите снова.",
    api_port_invalid: "Порт API должен быть числом от 1 до 65535.",
    console_port_invalid: "Порт управления должен быть числом от 1 до 65535.",
    port_conflict: "Порт API и порт управления должны различаться.",
    data_path_required: "Укажите путь к данным.",

    endpoint_region: "Адрес прослушивания и учётные данные",
    reachability_lan: "Другие устройства в вашей сети могут обратиться к этой конечной точке. Ключи ниже — те, которые сейчас использует RustFS.",
    reachability_local: "Только этот компьютер может обратиться к этой конечной точке. Ключи ниже — те, которые сейчас использует RustFS.",
    listening: "Прослушивание",
    open_in_browser: "Открыть в браузере",
    copy: "Копировать",
    copied: "Скопировано",
    copy_failed: "Не удалось скопировать. Выделите значение и скопируйте его вручную.",
    open_console: "Открыть Console",
    view_logs: "Показать журналы",
    hide_logs: "Скрыть журналы",
    logs_region: "Журналы",

    current_version: |version| format!("Текущая версия: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("Текущая версия: {launcher} · RustFS {rustfs}")
    },
    product_links: "Ссылки на продукт",
    upgrade: "Обновление",
    website: "Сайт",
    docs: "Документация",
    github: "GitHub",
    checking: "Проверка…",
    check_for_updates: "Проверить обновления",
    unknown: "неизвестно",
    source_installed: "установлено в приложении",
    source_bundled: "в комплекте",
    launcher_version: |version| format!("Лаунчер {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "Для этой версии нет примечаний к выпуску.",
    installing: "Установка…",
    update_launcher: "Обновить лаунчер",
    update_rustfs: "Обновить RustFS",
    launcher_up_to_date: "Лаунчер обновлён.",
    rustfs_up_to_date: "RustFS обновлён.",
    verified_download: "Проверенная загрузка из ленты выпусков RustFS.",
    launcher_progress: "Ход обновления лаунчера",
    rustfs_progress: "Ход обновления RustFS",

    launching_rustfs: "Запуск RustFS…",
    launch_succeeded: "RustFS успешно запущен.",
    stopping_rustfs: "Остановка RustFS…",
    rustfs_stopped: "RustFS остановлен",
    all_up_to_date: "Установлены последние версии",
    update_available: |found| format!("Доступно обновление: {found}"),
    confirm_launcher_update: "Обновление лаунчера останавливает управляемую им службу RustFS и перезапускает приложение после установки. Продолжить?",
    confirm_rustfs_update: "Обновление RustFS останавливает службу, которой управляет этот лаунчер. Запустите её снова, чтобы использовать новую сборку. Продолжить?",
    create_dir_title: "Создать отсутствующий каталог данных?",
    create_dir_note: "Следующих каталогов ещё нет. Подтвердите, чтобы создать их и продолжить запуск RustFS, или отмените, чтобы ничего не создавать.",
    create_dir_close: "Закрыть подтверждение создания каталога",
    cancel: "Отмена",
    create_and_launch: "Создать и запустить",
    installing_launcher_update: "Загрузка и установка обновления лаунчера…",
    installing_rustfs_update: "Загрузка и установка обновления RustFS…",
    dismiss_notification: "Закрыть уведомление",

    reason_launch_default: "RustFS не запустился.",
    reason_stop_default: "RustFS не остановился.",
    reason_upgrade_default: "Обновление не завершилось.",
    reason_check_default: "Проверка обновлений не завершилась.",
    reason_already_running: "RustFS уже запущен.",
    reason_no_update: "Нет доступных обновлений.",
    reason_not_connected: "Окно не подключено к оболочке рабочего стола.",
    reason_unreadable_result: "Лаунчер не смог прочитать результат действия.",
    reason_data_path_not_exist: |path| format!("Путь к данным не существует: {path}."),
    reason_data_path_not_directory: |path| format!("Путь к данным не является папкой: {path}."),
    reason_create_dir_failed: |detail| format!("Не удалось создать каталог данных: {detail}."),
    reason_invalid_data_path: |detail| format!("Недопустимый путь к данным: {detail}."),
    reason_data_path_leading_dash: "Недопустимый путь к данным: путь не должен начинаться с «-».",
    reason_data_path_invalid_chars: "Недопустимый путь к данным: путь содержит недопустимые символы.",
    reason_log_dir_failed: |detail| format!("Не удалось создать каталог журналов: {detail}."),
    reason_port_in_use: |port| format!("Порт {port} уже занят."),
    reason_invalid_bind_host: |host| format!("Недопустимый хост привязки: {host}."),
    reason_binary_not_found: |path| format!("Двоичный файл RustFS не найден: {path}."),
    reason_binary_exec: |detail| format!("Не удалось запустить двоичный файл RustFS: {detail}."),
    reason_exit_code: |code| format!("RustFS завершился с кодом выхода: {code}."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("Не совпала контрольная сумма {asset}: ожидалось {expected}, получено {actual}.")
    },
    reason_network_failed: |detail| format!("Сетевой запрос не выполнен: {detail}."),
    reason_asset_not_found: |asset| format!("Файл выпуска не найден: {asset}."),

    fix_launch_default: "Проверьте путь к данным и порты, затем запустите снова.",
    fix_stop_default: "Нажмите «Остановить RustFS» ещё раз. Если служба всё ещё работает, выйдите из лаунчера через меню в трее.",
    fix_upgrade_default: "Повторите обновление. Неудачное обновление не изменяет установленную сборку.",
    fix_check_default: "Проверьте подключение к сети, затем снова нажмите «Проверить обновления».",
    fix_choose_data_folder: "Выберите папку через «Обзор» или введите путь, затем запустите снова.",
    fix_create_folder: "Создайте эту папку или подтвердите создание при следующем запуске.",
    fix_folder_not_file: "Выберите папку, а не файл, затем запустите снова.",
    fix_pick_local_folder: "Выберите локальную папку через «Обзор», затем запустите снова.",
    fix_writable_parent: "Выберите папку данных, в родительский каталог которой можно записывать, затем запустите снова.",
    fix_port_in_use: "Выберите другой порт или остановите программу, которая его слушает, затем запустите снова.",
    fix_different_ports: "Задайте разные порты API и Console, затем запустите снова.",
    fix_port_number: "Введите целое число от 1 до 65535, затем запустите снова.",
    fix_bind_host: "Используйте 127.0.0.1, localhost или IP-адрес вроде 0.0.0.0, затем запустите снова.",
    fix_public_credentials: "Привяжите к 127.0.0.1 или задайте уникальные ключ доступа и секретный ключ. Пустые учётные данные также заменяются на rustfsadmin.",
    fix_already_running: "Нажмите «Остановить RustFS», если службу запустил этот лаунчер. Иначе смените порт или остановите другую программу, затем запустите снова.",
    fix_binary_not_found: "Переустановите RustFS Launcher или установите сборку RustFS через «Проверить обновления», затем запустите снова.",
    fix_binary_exec: "Переустановите RustFS Launcher, чтобы восстановить встроенный двоичный файл, затем запустите снова.",
    fix_launch_exit: "Убедитесь, что папка данных существует и порт свободен, затем запустите снова. RustFS записывает подробности в папку logs рядом с каталогом данных.",
    fix_retry_rustfs_update: "Запустите обновление RustFS ещё раз. Текущая установка не изменилась.",
    fix_network_update: "Проверьте подключение к сети и повторите попытку. Неудачное обновление не изменяет установленную сборку.",
    fix_no_update: "Этот лаунчер уже обновлён. Запустите RustFS установленной сборкой.",
    fix_asset_missing: "Повторите попытку позже. Установленная сборка не изменилась.",
    fix_open_from_shell: "Откройте RustFS Launcher из меню «Пуск» или папки «Программы», затем запустите снова.",

    log_sources: "Источники журналов",
    app_logs: "Журналы приложения",
    rustfs_output: "Вывод RustFS",
    auto_scroll: "Автопрокрутка",
    clear_logs: "Очистить журналы",
    clear: "Очистить",
    no_logs: "Журналов нет",
};

pub const TR: Strings = Strings {
    language: "Dil",

    service_online: "Hizmet çevrimiçi",
    service_offline: "Hizmet çevrimdışı",
    settings: "Ayarlar",
    close_settings: "Ayarları kapat",
    settings_note: "Ana bilgisayar, bağlantı noktası ve Console bir sonraki başlatmada uygulanır. Yeni kurulum 0.0.0.0 yazar; böylece ağınızdaki diğer aygıtlar bağlanabilir. Boş bir ana bilgisayar yalnızca bu bilgisayarda kalır.",

    select_data_dir: "RustFS veri dizinini seçin",
    data_path: "Veri yolu",
    data_path_placeholder: "Bir veri klasörü seçin veya bırakın",
    browse: "Gözat",
    host: "Ana bilgisayar",
    api_port: "API bağlantı noktası",
    console: "Console",
    console_port: "Yönetim bağlantı noktası",
    change_admin: "Yöneticiyi değiştir",
    close_change_admin: "Yönetici değişikliğini kapat",
    admin_note: "Bu anahtarlar bir sonraki başlatmada kullanılır. O zamana kadar RustFS, ana ekranda görünen anahtarları korur. Yayımlanan varsayılan rustfsadmin değeridir.",
    access_key: "Erişim anahtarı",
    secret_key: "Gizli anahtar",
    launching: "Başlatılıyor…",
    stop_rustfs: "RustFS'yi durdur",
    launch_rustfs: "RustFS'yi başlat",
    external_listener: "Bu ana bilgisayar ve bağlantı noktasında başka bir program dinliyor, ancak onu bu başlatıcı başlatmadı. Ayarlar'dan bağlantı noktasını değiştirin veya o programı durdurun, sonra yeniden başlatın.",
    api_port_invalid: "API bağlantı noktası 1 ile 65535 arasında bir sayı olmalıdır.",
    console_port_invalid: "Yönetim bağlantı noktası 1 ile 65535 arasında bir sayı olmalıdır.",
    port_conflict: "API bağlantı noktası ile Yönetim bağlantı noktası farklı olmalıdır.",
    data_path_required: "Veri yolu zorunludur.",

    endpoint_region: "Dinleme adresi ve kimlik bilgileri",
    reachability_lan: "Ağınızdaki diğer aygıtlar bu uç noktaya erişebilir. Aşağıdaki anahtarlar RustFS'nin şu anda kullandıklarıdır.",
    reachability_local: "Bu uç noktaya yalnızca bu bilgisayar erişebilir. Aşağıdaki anahtarlar RustFS'nin şu anda kullandıklarıdır.",
    listening: "Dinleniyor",
    open_in_browser: "Tarayıcıda aç",
    copy: "Kopyala",
    copied: "Kopyalandı",
    copy_failed: "Kopyalanamadı. Değeri seçip el ile kopyalayın.",
    open_console: "Console'u aç",
    view_logs: "Günlükleri göster",
    hide_logs: "Günlükleri gizle",
    logs_region: "Günlükler",

    current_version: |version| format!("Geçerli sürüm: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("Geçerli sürüm: {launcher} · RustFS {rustfs}")
    },
    product_links: "Ürün bağlantıları",
    upgrade: "Yükseltme",
    website: "Web sitesi",
    docs: "Belgeler",
    github: "GitHub",
    checking: "Denetleniyor…",
    check_for_updates: "Güncellemeleri denetle",
    unknown: "bilinmiyor",
    source_installed: "uygulama içinden kuruldu",
    source_bundled: "pakete dahil",
    launcher_version: |version| format!("Başlatıcı {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "Bu sürüm için sürüm notu yok.",
    installing: "Yükleniyor…",
    update_launcher: "Başlatıcıyı güncelle",
    update_rustfs: "RustFS'yi güncelle",
    launcher_up_to_date: "Başlatıcı güncel.",
    rustfs_up_to_date: "RustFS güncel.",
    verified_download: "RustFS yayın akışından doğrulanmış indirme.",
    launcher_progress: "Başlatıcı güncelleme ilerleme durumu",
    rustfs_progress: "RustFS güncelleme ilerleme durumu",

    launching_rustfs: "RustFS başlatılıyor…",
    launch_succeeded: "RustFS başarıyla başlatıldı.",
    stopping_rustfs: "RustFS durduruluyor…",
    rustfs_stopped: "RustFS durduruldu",
    all_up_to_date: "En son sürümleri kullanıyorsunuz",
    update_available: |found| format!("Güncelleme var: {found}"),
    confirm_launcher_update: "Başlatıcıyı güncellemek, yönettiği RustFS hizmetini durdurur ve kurulum bitince uygulamayı yeniden başlatır. Devam edilsin mi?",
    confirm_rustfs_update: "RustFS'yi güncellemek, bu başlatıcının yönettiği hizmeti durdurur. Yeni yapıyı kullanmak için ardından yeniden başlatın. Devam edilsin mi?",
    create_dir_title: "Eksik veri dizini oluşturulsun mu?",
    create_dir_note: "Aşağıdaki dizinler henüz yok. Bunları oluşturup RustFS başlatmaya devam etmek için onaylayın; hiçbir şey oluşturulmasın istiyorsanız iptal edin.",
    create_dir_close: "Dizin oluşturma onayını kapat",
    cancel: "İptal",
    create_and_launch: "Oluştur ve başlat",
    installing_launcher_update: "Başlatıcı güncellemesi indirilip yükleniyor…",
    installing_rustfs_update: "RustFS güncellemesi indirilip yükleniyor…",
    dismiss_notification: "Bildirimi kapat",

    reason_launch_default: "RustFS başlamadı.",
    reason_stop_default: "RustFS durmadı.",
    reason_upgrade_default: "Güncelleme tamamlanmadı.",
    reason_check_default: "Güncelleme denetimi tamamlanmadı.",
    reason_already_running: "RustFS zaten çalışıyor.",
    reason_no_update: "Kullanılabilir güncelleme yok.",
    reason_not_connected: "Pencere masaüstü kabuğuna bağlı değil.",
    reason_unreadable_result: "Başlatıcı, işlemin sonucunu okuyamadı.",
    reason_data_path_not_exist: |path| format!("Veri yolu yok: {path}."),
    reason_data_path_not_directory: |path| format!("Veri yolu bir klasör değil: {path}."),
    reason_create_dir_failed: |detail| format!("Veri dizini oluşturulamadı: {detail}."),
    reason_invalid_data_path: |detail| format!("Geçersiz veri yolu: {detail}."),
    reason_data_path_leading_dash: "Geçersiz veri yolu: yol '-' ile başlayamaz.",
    reason_data_path_invalid_chars: "Geçersiz veri yolu: yol geçersiz karakterler içeriyor.",
    reason_log_dir_failed: |detail| format!("Günlük dizini oluşturulamadı: {detail}."),
    reason_port_in_use: |port| format!("{port} bağlantı noktası zaten kullanımda."),
    reason_invalid_bind_host: |host| format!("Geçersiz bağlama ana bilgisayarı: {host}."),
    reason_binary_not_found: |path| format!("RustFS ikili dosyası bulunamadı: {path}."),
    reason_binary_exec: |detail| format!("RustFS ikili dosyası çalıştırılamadı: {detail}."),
    reason_exit_code: |code| format!("RustFS şu çıkış koduyla kapandı: {code}."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("{asset} için sağlama toplamı uyuşmuyor: beklenen {expected}, alınan {actual}.")
    },
    reason_network_failed: |detail| format!("Ağ isteği başarısız oldu: {detail}."),
    reason_asset_not_found: |asset| format!("Yayın dosyası bulunamadı: {asset}."),

    fix_launch_default: "Veri yolunu ve bağlantı noktalarını denetleyip yeniden başlatın.",
    fix_stop_default: "“RustFS'yi durdur”a yeniden basın. Hizmet çalışmaya devam ederse başlatıcıdan tepsi menüsüyle çıkın.",
    fix_upgrade_default: "Güncellemeyi yeniden deneyin. Başarısız bir güncelleme kurulu yapıyı değiştirmez.",
    fix_check_default: "Ağ bağlantısını denetleyip “Güncellemeleri denetle”ye yeniden basın.",
    fix_choose_data_folder: "“Gözat” ile bir klasör seçin veya yolu yazın, sonra yeniden başlatın.",
    fix_create_folder: "Bu klasörü oluşturun veya bir sonraki başlatmada oluşturmayı onaylayın.",
    fix_folder_not_file: "Dosya değil klasör seçin, sonra yeniden başlatın.",
    fix_pick_local_folder: "“Gözat” ile yerel bir klasör seçin, sonra yeniden başlatın.",
    fix_writable_parent: "Üst dizini yazılabilir olan bir veri klasörü seçin, sonra yeniden başlatın.",
    fix_port_in_use: "Başka bir bağlantı noktası seçin veya onu dinleyen programı durdurun, sonra yeniden başlatın.",
    fix_different_ports: "API ve Console için farklı bağlantı noktaları ayarlayın, sonra yeniden başlatın.",
    fix_port_number: "1 ile 65535 arasında bir tam sayı girin, sonra yeniden başlatın.",
    fix_bind_host: "127.0.0.1, localhost veya 0.0.0.0 gibi bir IP adresi kullanın, sonra yeniden başlatın.",
    fix_public_credentials: "127.0.0.1 adresine bağlayın veya benzersiz bir erişim anahtarı ile gizli anahtar ayarlayın. Boş kimlik bilgileri de rustfsadmin değerine döner.",
    fix_already_running: "Bu başlatıcı başlattıysa “RustFS'yi durdur”a basın. Aksi halde bağlantı noktasını değiştirin veya diğer programı durdurun, sonra yeniden başlatın.",
    fix_binary_not_found: "RustFS Launcher'ı yeniden kurun veya “Güncellemeleri denetle” üzerinden RustFS yapısını kurun, sonra yeniden başlatın.",
    fix_binary_exec: "Paketteki ikili dosyayı geri yüklemek için RustFS Launcher'ı yeniden kurun, sonra yeniden başlatın.",
    fix_launch_exit: "Veri klasörünün var olduğunu ve bağlantı noktasının boş olduğunu doğrulayın, sonra yeniden başlatın. RustFS ayrıntıları veri dizininin yanındaki logs klasörüne yazar.",
    fix_retry_rustfs_update: "RustFS güncellemesini yeniden çalıştırın. Geçerli kurulum değişmedi.",
    fix_network_update: "Ağ bağlantısını denetleyip yeniden deneyin. Başarısız bir güncelleme kurulu yapıyı değiştirmez.",
    fix_no_update: "Bu başlatıcı zaten güncel. RustFS'yi kurulu yapıyla başlatın.",
    fix_asset_missing: "Daha sonra yeniden deneyin. Kurulu yapı değişmedi.",
    fix_open_from_shell: "RustFS Launcher'ı Başlat menüsünden veya Uygulamalar klasöründen açın, sonra yeniden başlatın.",

    log_sources: "Günlük kaynakları",
    app_logs: "Uygulama günlükleri",
    rustfs_output: "RustFS çıktısı",
    auto_scroll: "Otomatik kaydır",
    clear_logs: "Günlükleri temizle",
    clear: "Temizle",
    no_logs: "Günlük yok",
};

pub const ID: Strings = Strings {
    language: "Bahasa",

    service_online: "Layanan daring",
    service_offline: "Layanan luring",
    settings: "Pengaturan",
    close_settings: "Tutup pengaturan",
    settings_note: "Host, port, dan Console diterapkan pada peluncuran berikutnya. Pemasangan baru mengisi 0.0.0.0 agar perangkat lain di jaringan dapat terhubung. Host yang kosong tetap di komputer ini.",

    select_data_dir: "Pilih direktori data RustFS",
    data_path: "Jalur data",
    data_path_placeholder: "Pilih atau jatuhkan folder data",
    browse: "Telusuri",
    host: "Host",
    api_port: "Port API",
    console: "Console",
    console_port: "Port manajemen",
    change_admin: "Ubah administrator",
    close_change_admin: "Tutup ubah administrator",
    admin_note: "Kunci ini dipakai pada peluncuran berikutnya. Sampai saat itu RustFS mempertahankan kunci yang tampil di layar utama. Nilai bawaan yang dipublikasikan adalah rustfsadmin.",
    access_key: "Kunci akses",
    secret_key: "Kunci rahasia",
    launching: "Meluncurkan…",
    stop_rustfs: "Hentikan RustFS",
    launch_rustfs: "Luncurkan RustFS",
    external_listener: "Program lain sudah mendengarkan host dan port ini, tetapi peluncur ini tidak memulainya. Ubah port di Pengaturan, atau hentikan program itu, lalu luncurkan lagi.",
    api_port_invalid: "Port API harus berupa angka antara 1 dan 65535.",
    console_port_invalid: "Port manajemen harus berupa angka antara 1 dan 65535.",
    port_conflict: "Port API dan port manajemen harus berbeda.",
    data_path_required: "Jalur data wajib diisi.",

    endpoint_region: "Alamat pendengaran dan kredensial",
    reachability_lan: "Perangkat lain di jaringan Anda dapat menjangkau titik akhir ini. Kunci di bawah adalah kunci yang sedang dipakai RustFS.",
    reachability_local: "Hanya komputer ini yang dapat menjangkau titik akhir ini. Kunci di bawah adalah kunci yang sedang dipakai RustFS.",
    listening: "Mendengarkan",
    open_in_browser: "Buka di browser",
    copy: "Salin",
    copied: "Disalin",
    copy_failed: "Tidak dapat menyalin. Pilih nilainya dan salin secara manual.",
    open_console: "Buka Console",
    view_logs: "Lihat log",
    hide_logs: "Sembunyikan log",
    logs_region: "Log",

    current_version: |version| format!("Versi saat ini: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("Versi saat ini: {launcher} · RustFS {rustfs}")
    },
    product_links: "Tautan produk",
    upgrade: "Peningkatan",
    website: "Situs",
    docs: "Dokumentasi",
    github: "GitHub",
    checking: "Memeriksa…",
    check_for_updates: "Periksa pembaruan",
    unknown: "tidak diketahui",
    source_installed: "dipasang dari aplikasi",
    source_bundled: "disertakan",
    launcher_version: |version| format!("Peluncur {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "Tidak ada catatan rilis untuk versi ini.",
    installing: "Memasang…",
    update_launcher: "Perbarui peluncur",
    update_rustfs: "Perbarui RustFS",
    launcher_up_to_date: "Peluncur sudah yang terbaru.",
    rustfs_up_to_date: "RustFS sudah yang terbaru.",
    verified_download: "Unduhan terverifikasi dari umpan rilis RustFS.",
    launcher_progress: "Kemajuan pembaruan peluncur",
    rustfs_progress: "Kemajuan pembaruan RustFS",

    launching_rustfs: "Meluncurkan RustFS…",
    launch_succeeded: "RustFS berhasil diluncurkan.",
    stopping_rustfs: "Menghentikan RustFS…",
    rustfs_stopped: "RustFS dihentikan",
    all_up_to_date: "Anda memakai versi terbaru",
    update_available: |found| format!("Pembaruan tersedia: {found}"),
    confirm_launcher_update: "Memperbarui peluncur akan menghentikan layanan RustFS yang dikelolanya dan memulai ulang aplikasi setelah pemasangan selesai. Lanjutkan?",
    confirm_rustfs_update: "Memperbarui RustFS akan menghentikan layanan yang dikelola peluncur ini. Luncurkan lagi sesudahnya untuk memakai build baru. Lanjutkan?",
    create_dir_title: "Buat direktori data yang belum ada?",
    create_dir_note: "Direktori berikut belum ada. Konfirmasi untuk membuatnya dan melanjutkan peluncuran RustFS, atau batalkan agar tidak ada yang dibuat.",
    create_dir_close: "Tutup konfirmasi pembuatan direktori",
    cancel: "Batal",
    create_and_launch: "Buat dan luncurkan",
    installing_launcher_update: "Mengunduh dan memasang pembaruan peluncur…",
    installing_rustfs_update: "Mengunduh dan memasang pembaruan RustFS…",
    dismiss_notification: "Tutup pemberitahuan",

    reason_launch_default: "RustFS tidak dimulai.",
    reason_stop_default: "RustFS tidak berhenti.",
    reason_upgrade_default: "Pembaruan tidak selesai.",
    reason_check_default: "Pemeriksaan pembaruan tidak selesai.",
    reason_already_running: "RustFS sudah berjalan.",
    reason_no_update: "Tidak ada pembaruan yang tersedia.",
    reason_not_connected: "Jendela tidak terhubung ke cangkang desktop.",
    reason_unreadable_result: "Peluncur tidak dapat membaca hasil tindakan.",
    reason_data_path_not_exist: |path| format!("Jalur data tidak ada: {path}."),
    reason_data_path_not_directory: |path| format!("Jalur data bukan folder: {path}."),
    reason_create_dir_failed: |detail| format!("Gagal membuat direktori data: {detail}."),
    reason_invalid_data_path: |detail| format!("Jalur data tidak valid: {detail}."),
    reason_data_path_leading_dash: "Jalur data tidak valid: jalur tidak boleh diawali '-'.",
    reason_data_path_invalid_chars: "Jalur data tidak valid: jalur berisi karakter yang tidak valid.",
    reason_log_dir_failed: |detail| format!("Direktori log tidak dapat dibuat: {detail}."),
    reason_port_in_use: |port| format!("Port {port} sudah dipakai."),
    reason_invalid_bind_host: |host| format!("Host pengikatan tidak valid: {host}."),
    reason_binary_not_found: |path| format!("Biner RustFS tidak ditemukan di {path}."),
    reason_binary_exec: |detail| format!("Gagal menjalankan biner RustFS: {detail}."),
    reason_exit_code: |code| format!("RustFS berhenti dengan kode keluar: {code}."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("Checksum tidak cocok untuk {asset}: diharapkan {expected}, yang didapat {actual}.")
    },
    reason_network_failed: |detail| format!("Permintaan jaringan gagal: {detail}."),
    reason_asset_not_found: |asset| format!("Berkas rilis tidak ditemukan: {asset}."),

    fix_launch_default: "Periksa jalur data dan port, lalu luncurkan lagi.",
    fix_stop_default: "Tekan “Hentikan RustFS” lagi. Jika layanan masih berjalan, keluar dari peluncur lewat menu baki.",
    fix_upgrade_default: "Coba pembaruan lagi. Pembaruan yang gagal tidak mengubah build yang terpasang.",
    fix_check_default: "Periksa sambungan jaringan, lalu tekan “Periksa pembaruan” lagi.",
    fix_choose_data_folder: "Pilih folder dengan “Telusuri”, atau ketik jalurnya, lalu luncurkan lagi.",
    fix_create_folder: "Buat folder ini, atau konfirmasi pembuatannya saat peluncuran berikutnya.",
    fix_folder_not_file: "Pilih folder, bukan berkas, lalu luncurkan lagi.",
    fix_pick_local_folder: "Pilih folder lokal dengan “Telusuri”, lalu luncurkan lagi.",
    fix_writable_parent: "Pilih folder data yang direktori induknya dapat ditulisi, lalu luncurkan lagi.",
    fix_port_in_use: "Pilih port lain, atau hentikan program yang mendengarkan port itu, lalu luncurkan lagi.",
    fix_different_ports: "Atur port API dan port manajemen yang berbeda, lalu luncurkan lagi.",
    fix_port_number: "Masukkan bilangan bulat dari 1 sampai 65535, lalu luncurkan lagi.",
    fix_bind_host: "Gunakan 127.0.0.1, localhost, atau alamat IP seperti 0.0.0.0, lalu luncurkan lagi.",
    fix_public_credentials: "Ikat ke 127.0.0.1, atau atur kunci akses dan kunci rahasia yang unik. Kredensial kosong juga kembali ke rustfsadmin.",
    fix_already_running: "Tekan “Hentikan RustFS” jika peluncur ini yang memulainya. Jika tidak, ubah port atau hentikan program lain, lalu luncurkan lagi.",
    fix_binary_not_found: "Pasang ulang RustFS Launcher, atau pasang build RustFS dari “Periksa pembaruan”, lalu luncurkan lagi.",
    fix_binary_exec: "Pasang ulang RustFS Launcher agar biner yang disertakan dipulihkan, lalu luncurkan lagi.",
    fix_launch_exit: "Pastikan folder data ada dan portnya kosong, lalu luncurkan lagi. RustFS menulis rincian lebih lanjut di folder logs di samping direktori data.",
    fix_retry_rustfs_update: "Jalankan lagi pembaruan RustFS. Pemasangan saat ini tidak diubah.",
    fix_network_update: "Periksa sambungan jaringan, lalu coba lagi. Pembaruan yang gagal tidak mengubah build yang terpasang.",
    fix_no_update: "Peluncur ini sudah yang terbaru. Luncurkan RustFS dengan build yang terpasang.",
    fix_asset_missing: "Coba lagi nanti. Build yang terpasang tidak berubah.",
    fix_open_from_shell: "Buka RustFS Launcher dari menu Mulai atau folder Aplikasi, lalu luncurkan lagi.",

    log_sources: "Sumber log",
    app_logs: "Log aplikasi",
    rustfs_output: "Keluaran RustFS",
    auto_scroll: "Gulir otomatis",
    clear_logs: "Bersihkan log",
    clear: "Bersihkan",
    no_logs: "Tidak ada log",
};

pub const VI: Strings = Strings {
    language: "Ngôn ngữ",

    service_online: "Dịch vụ đang trực tuyến",
    service_offline: "Dịch vụ đang ngoại tuyến",
    settings: "Cài đặt",
    close_settings: "Đóng cài đặt",
    settings_note: "Máy chủ, cổng và Console được áp dụng vào lần khởi chạy sau. Bản cài đặt mới điền 0.0.0.0 để các thiết bị khác trong mạng có thể kết nối. Máy chủ để trống sẽ chỉ lắng nghe trên máy này.",

    select_data_dir: "Chọn thư mục dữ liệu RustFS",
    data_path: "Đường dẫn dữ liệu",
    data_path_placeholder: "Chọn hoặc thả một thư mục dữ liệu",
    browse: "Duyệt",
    host: "Máy chủ",
    api_port: "Cổng API",
    console: "Console",
    console_port: "Cổng quản lý",
    change_admin: "Đổi quản trị viên",
    close_change_admin: "Đóng đổi quản trị viên",
    admin_note: "Các khóa này được dùng ở lần khởi chạy sau. Trước đó RustFS giữ các khóa đang hiện trên màn hình chính. Giá trị mặc định được công bố là rustfsadmin.",
    access_key: "Khóa truy cập",
    secret_key: "Khóa bí mật",
    launching: "Đang khởi chạy…",
    stop_rustfs: "Dừng RustFS",
    launch_rustfs: "Khởi chạy RustFS",
    external_listener: "Một chương trình khác đang lắng nghe trên máy chủ và cổng này, nhưng không phải do trình khởi chạy này khởi động. Hãy đổi cổng trong Cài đặt, hoặc dừng chương trình đó, rồi khởi chạy lại.",
    api_port_invalid: "Cổng API phải là một số từ 1 đến 65535.",
    console_port_invalid: "Cổng quản lý phải là một số từ 1 đến 65535.",
    port_conflict: "Cổng API và cổng quản lý phải khác nhau.",
    data_path_required: "Cần có đường dẫn dữ liệu.",

    endpoint_region: "Địa chỉ lắng nghe và thông tin xác thực",
    reachability_lan: "Các thiết bị khác trong mạng của bạn có thể truy cập điểm cuối này. Các khóa bên dưới là khóa RustFS đang dùng.",
    reachability_local: "Chỉ máy tính này truy cập được điểm cuối này. Các khóa bên dưới là khóa RustFS đang dùng.",
    listening: "Đang lắng nghe",
    open_in_browser: "Mở trong trình duyệt",
    copy: "Sao chép",
    copied: "Đã sao chép",
    copy_failed: "Không sao chép được. Hãy chọn giá trị và sao chép thủ công.",
    open_console: "Mở Console",
    view_logs: "Xem nhật ký",
    hide_logs: "Ẩn nhật ký",
    logs_region: "Nhật ký",

    current_version: |version| format!("Phiên bản hiện tại: {version}"),
    current_version_with_rustfs: |launcher, rustfs| {
        format!("Phiên bản hiện tại: {launcher} · RustFS {rustfs}")
    },
    product_links: "Liên kết sản phẩm",
    upgrade: "Nâng cấp",
    website: "Trang web",
    docs: "Tài liệu",
    github: "GitHub",
    checking: "Đang kiểm tra…",
    check_for_updates: "Kiểm tra bản cập nhật",
    unknown: "không rõ",
    source_installed: "cài từ ứng dụng",
    source_bundled: "đi kèm",
    launcher_version: |version| format!("Trình khởi chạy {version}"),
    rustfs_version: |version, source| format!("RustFS {version} ({source})"),
    no_release_notes: "Không có ghi chú phát hành cho phiên bản này.",
    installing: "Đang cài đặt…",
    update_launcher: "Cập nhật trình khởi chạy",
    update_rustfs: "Cập nhật RustFS",
    launcher_up_to_date: "Trình khởi chạy đã là bản mới nhất.",
    rustfs_up_to_date: "RustFS đã là bản mới nhất.",
    verified_download: "Bản tải đã được kiểm tra từ nguồn phát hành RustFS.",
    launcher_progress: "Tiến trình cập nhật trình khởi chạy",
    rustfs_progress: "Tiến trình cập nhật RustFS",

    launching_rustfs: "Đang khởi chạy RustFS…",
    launch_succeeded: "Đã khởi chạy RustFS thành công.",
    stopping_rustfs: "Đang dừng RustFS…",
    rustfs_stopped: "Đã dừng RustFS",
    all_up_to_date: "Bạn đang dùng các phiên bản mới nhất",
    update_available: |found| format!("Có bản cập nhật: {found}"),
    confirm_launcher_update: "Cập nhật trình khởi chạy sẽ dừng dịch vụ RustFS mà nó quản lý và khởi động lại ứng dụng sau khi cài xong. Tiếp tục?",
    confirm_rustfs_update: "Cập nhật RustFS sẽ dừng dịch vụ do trình khởi chạy này quản lý. Hãy khởi chạy lại sau đó để dùng bản dựng mới. Tiếp tục?",
    create_dir_title: "Tạo thư mục dữ liệu còn thiếu?",
    create_dir_note: "Các thư mục sau chưa tồn tại. Xác nhận để tạo chúng và tiếp tục khởi chạy RustFS, hoặc hủy để không tạo gì cả.",
    create_dir_close: "Đóng hộp xác nhận tạo thư mục",
    cancel: "Hủy",
    create_and_launch: "Tạo và khởi chạy",
    installing_launcher_update: "Đang tải xuống và cài bản cập nhật trình khởi chạy…",
    installing_rustfs_update: "Đang tải xuống và cài bản cập nhật RustFS…",
    dismiss_notification: "Đóng thông báo",

    reason_launch_default: "RustFS không khởi chạy.",
    reason_stop_default: "RustFS không dừng.",
    reason_upgrade_default: "Bản cập nhật chưa hoàn tất.",
    reason_check_default: "Việc kiểm tra bản cập nhật chưa hoàn tất.",
    reason_already_running: "RustFS đang chạy.",
    reason_no_update: "Không có bản cập nhật nào.",
    reason_not_connected: "Cửa sổ không kết nối với lớp vỏ máy tính.",
    reason_unreadable_result: "Trình khởi chạy không đọc được kết quả của thao tác.",
    reason_data_path_not_exist: |path| format!("Đường dẫn dữ liệu không tồn tại: {path}."),
    reason_data_path_not_directory: |path| format!("Đường dẫn dữ liệu không phải là thư mục: {path}."),
    reason_create_dir_failed: |detail| format!("Không tạo được thư mục dữ liệu: {detail}."),
    reason_invalid_data_path: |detail| format!("Đường dẫn dữ liệu không hợp lệ: {detail}."),
    reason_data_path_leading_dash: "Đường dẫn dữ liệu không hợp lệ: đường dẫn không được bắt đầu bằng «-».",
    reason_data_path_invalid_chars: "Đường dẫn dữ liệu không hợp lệ: đường dẫn chứa ký tự không hợp lệ.",
    reason_log_dir_failed: |detail| format!("Không tạo được thư mục nhật ký: {detail}."),
    reason_port_in_use: |port| format!("Cổng {port} đang được dùng."),
    reason_invalid_bind_host: |host| format!("Máy chủ gắn không hợp lệ: {host}."),
    reason_binary_not_found: |path| format!("Không tìm thấy tệp nhị phân RustFS tại {path}."),
    reason_binary_exec: |detail| format!("Không chạy được tệp nhị phân RustFS: {detail}."),
    reason_exit_code: |code| format!("RustFS thoát với mã thoát: {code}."),
    reason_checksum_mismatch: |asset, expected, actual| {
        format!("Tổng kiểm của {asset} không khớp: mong đợi {expected}, nhận được {actual}.")
    },
    reason_network_failed: |detail| format!("Yêu cầu mạng thất bại: {detail}."),
    reason_asset_not_found: |asset| format!("Không tìm thấy tệp phát hành: {asset}."),

    fix_launch_default: "Kiểm tra đường dẫn dữ liệu và các cổng, rồi khởi chạy lại.",
    fix_stop_default: "Nhấn «Dừng RustFS» một lần nữa. Nếu dịch vụ vẫn chạy, hãy thoát trình khởi chạy từ menu khay.",
    fix_upgrade_default: "Hãy thử cập nhật lại. Bản cập nhật thất bại không thay đổi bản dựng đã cài.",
    fix_check_default: "Kiểm tra kết nối mạng, rồi nhấn «Kiểm tra bản cập nhật» một lần nữa.",
    fix_choose_data_folder: "Chọn thư mục bằng «Duyệt», hoặc nhập đường dẫn, rồi khởi chạy lại.",
    fix_create_folder: "Hãy tạo thư mục này, hoặc xác nhận việc tạo khi khởi chạy lần sau.",
    fix_folder_not_file: "Hãy chọn thư mục, không phải tệp, rồi khởi chạy lại.",
    fix_pick_local_folder: "Chọn một thư mục cục bộ bằng «Duyệt», rồi khởi chạy lại.",
    fix_writable_parent: "Chọn thư mục dữ liệu có thư mục cha cho phép ghi, rồi khởi chạy lại.",
    fix_port_in_use: "Chọn cổng khác, hoặc dừng chương trình đang lắng nghe cổng đó, rồi khởi chạy lại.",
    fix_different_ports: "Đặt cổng API và cổng quản lý khác nhau, rồi khởi chạy lại.",
    fix_port_number: "Nhập một số nguyên từ 1 đến 65535, rồi khởi chạy lại.",
    fix_bind_host: "Dùng 127.0.0.1, localhost hoặc một địa chỉ IP như 0.0.0.0, rồi khởi chạy lại.",
    fix_public_credentials: "Gắn vào 127.0.0.1, hoặc đặt khóa truy cập và khóa bí mật riêng. Thông tin xác thực để trống cũng trở về rustfsadmin.",
    fix_already_running: "Nhấn «Dừng RustFS» nếu trình khởi chạy này đã khởi động nó. Nếu không, hãy đổi cổng hoặc dừng chương trình kia, rồi khởi chạy lại.",
    fix_binary_not_found: "Cài lại RustFS Launcher, hoặc cài bản dựng RustFS từ «Kiểm tra bản cập nhật», rồi khởi chạy lại.",
    fix_binary_exec: "Cài lại RustFS Launcher để khôi phục tệp nhị phân đi kèm, rồi khởi chạy lại.",
    fix_launch_exit: "Xác nhận thư mục dữ liệu tồn tại và cổng đang trống, rồi khởi chạy lại. RustFS ghi thêm chi tiết vào thư mục logs cạnh thư mục dữ liệu.",
    fix_retry_rustfs_update: "Chạy lại bản cập nhật RustFS. Bản cài hiện tại không bị thay đổi.",
    fix_network_update: "Kiểm tra kết nối mạng rồi thử lại. Bản cập nhật thất bại không thay đổi bản dựng đã cài.",
    fix_no_update: "Trình khởi chạy này đã là bản mới nhất. Hãy khởi chạy RustFS bằng bản dựng đã cài.",
    fix_asset_missing: "Hãy thử lại sau. Bản dựng đã cài không thay đổi.",
    fix_open_from_shell: "Mở RustFS Launcher từ menu Bắt đầu hoặc thư mục Ứng dụng, rồi khởi chạy lại.",

    log_sources: "Nguồn nhật ký",
    app_logs: "Nhật ký ứng dụng",
    rustfs_output: "Đầu ra RustFS",
    auto_scroll: "Tự động cuộn",
    clear_logs: "Xóa nhật ký",
    clear: "Xóa",
    no_logs: "Không có nhật ký",
};

#[cfg(test)]
mod tests {
    use super::{resolve_lang, ActionLabel, Lang};

    #[test]
    fn saved_choice_wins_over_the_system_language() {
        assert_eq!(resolve_lang(Some("en"), Some("zh-CN")), Lang::En);
        assert_eq!(resolve_lang(Some("zh-CN"), Some("en-US")), Lang::Zh);
        assert_eq!(resolve_lang(Some("fr"), Some("de-DE")), Lang::Fr);
        assert_eq!(resolve_lang(Some("ja"), Some("ko-KR")), Lang::Ja);
        assert_eq!(resolve_lang(Some("zh-TW"), Some("zh-CN")), Lang::ZhTw);
    }

    #[test]
    fn system_language_matches_on_the_primary_subtag() {
        assert_eq!(resolve_lang(None, Some("zh-CN")), Lang::Zh);
        assert_eq!(resolve_lang(None, Some("zh-Hans")), Lang::Zh);
        assert_eq!(resolve_lang(None, Some("ZH")), Lang::Zh);
        assert_eq!(resolve_lang(None, Some("zh-Hant-TW")), Lang::ZhTw);
        assert_eq!(resolve_lang(None, Some("zh-Hant")), Lang::ZhTw);
        assert_eq!(resolve_lang(None, Some("zh-TW")), Lang::ZhTw);
        assert_eq!(resolve_lang(None, Some("zh-HK")), Lang::ZhTw);
        assert_eq!(resolve_lang(None, Some("zh-MO")), Lang::ZhTw);
        assert_eq!(resolve_lang(None, Some("zh_Hant_HK")), Lang::ZhTw);
        assert_eq!(resolve_lang(None, Some("en-GB")), Lang::En);
        assert_eq!(resolve_lang(None, Some("en-US")), Lang::En);
        assert_eq!(resolve_lang(None, Some("fr-CA")), Lang::Fr);
        assert_eq!(resolve_lang(None, Some("ja_JP")), Lang::Ja);
        assert_eq!(resolve_lang(None, Some("ja")), Lang::Ja);
        assert_eq!(resolve_lang(None, Some("de-DE")), Lang::De);
        assert_eq!(resolve_lang(None, Some("ko-KR")), Lang::Ko);
        assert_eq!(resolve_lang(None, Some("ar-MA")), Lang::Ar);
        assert_eq!(resolve_lang(None, Some("es-MX")), Lang::Es);
        assert_eq!(resolve_lang(None, Some("pt-BR")), Lang::Pt);
        assert_eq!(resolve_lang(None, Some("it-IT")), Lang::It);
        assert_eq!(resolve_lang(None, Some("ru-RU")), Lang::Ru);
        assert_eq!(resolve_lang(None, Some("tr-TR")), Lang::Tr);
        assert_eq!(resolve_lang(None, Some("id-ID")), Lang::Id);
        assert_eq!(resolve_lang(None, Some("vi-VN")), Lang::Vi);
    }

    #[test]
    fn unknown_or_missing_languages_fall_back_to_english() {
        assert_eq!(resolve_lang(None, Some("hi-IN")), Lang::En);
        assert_eq!(resolve_lang(None, Some("sv-SE")), Lang::En);
        assert_eq!(resolve_lang(Some("garbage"), Some("ko")), Lang::Ko);
        assert_eq!(resolve_lang(Some("garbage"), Some("hi")), Lang::En);
        assert_eq!(resolve_lang(None, Some("frisian")), Lang::En);
        assert_eq!(resolve_lang(Some("garbage"), Some("zh-CN")), Lang::Zh);
        assert_eq!(resolve_lang(None, None), Lang::En);
        assert_eq!(resolve_lang(Some("   "), Some("")), Lang::En);
    }

    #[test]
    fn codes_round_trip_through_storage() {
        assert_eq!(Lang::ALL.len(), 15);
        let mut seen = Vec::new();
        for lang in Lang::ALL {
            assert_eq!(resolve_lang(Some(lang.code()), None), lang);
            assert!(!lang.endonym().trim().is_empty());
            assert!(!seen.contains(&lang.endonym()));
            seen.push(lang.endonym());
            let direction = if lang == Lang::Ar { "rtl" } else { "ltr" };
            assert_eq!(lang.text_direction(), direction);
            assert_eq!(lang.endonym_dir(), direction);
        }
    }

    #[test]
    fn formatted_messages_keep_their_arguments() {
        for strings in Lang::ALL.map(Lang::strings) {
            assert!((strings.current_version)("1.0.6").contains("1.0.6"));
            let combined = (strings.current_version_with_rustfs)("1.0.6", "1.0.1");
            assert!(combined.contains("1.0.6"));
            assert!(combined.contains("1.0.1"));
            assert!((strings.rustfs_version)("1.0.1", "x").contains("1.0.1"));
            assert!((strings.update_available)("1.0.7").contains("1.0.7"));
        }
    }

    #[test]
    fn action_labels_follow_the_language() {
        assert_eq!(
            Lang::En.strings().action_label(ActionLabel::Stop),
            "Stop RustFS"
        );
        assert_eq!(
            Lang::Zh.strings().action_label(ActionLabel::Launch),
            "启动 RustFS"
        );
        assert_eq!(
            Lang::Zh.strings().action_label(ActionLabel::Launching),
            "启动中…"
        );
        assert_eq!(
            Lang::Fr.strings().action_label(ActionLabel::Stop),
            "Arrêter RustFS"
        );
        assert_eq!(
            Lang::Ja.strings().action_label(ActionLabel::Launch),
            "RustFS を起動"
        );
    }

    #[test]
    fn every_language_translates_the_full_catalog() {
        let english = Lang::En.strings();
        for lang in Lang::ALL {
            let t = lang.strings();
            assert!(!t.language.is_empty(), "{lang:?}");
            if lang == Lang::En {
                continue;
            }
            assert_ne!(t.data_path_required, english.data_path_required, "{lang:?}");
            assert_ne!(t.create_dir_note, english.create_dir_note, "{lang:?}");
            assert_ne!(t.settings_note, english.settings_note, "{lang:?}");
            assert_ne!(t.external_listener, english.external_listener, "{lang:?}");
            assert_ne!(t.fix_launch_default, english.fix_launch_default, "{lang:?}");
            assert_ne!(t.launch_succeeded, english.launch_succeeded, "{lang:?}");
            assert_ne!(
                t.reason_already_running, english.reason_already_running,
                "{lang:?}"
            );
            assert_ne!(t.cancel, english.cancel, "{lang:?}");
            let missing = (t.reason_data_path_not_exist)("/tmp/rustfs-data");
            assert!(missing.contains("/tmp/rustfs-data"), "{lang:?} {missing}");
            assert!(
                !missing.contains("Data path does not exist"),
                "{lang:?} {missing}"
            );
            let checksum = (t.reason_checksum_mismatch)("rustfs.zip", "aaa", "bbb");
            assert!(checksum.contains("rustfs.zip"), "{lang:?}");
            assert!(
                checksum.contains("aaa") && checksum.contains("bbb"),
                "{lang:?}"
            );
        }
        assert_ne!(Lang::Zh.strings().settings, Lang::ZhTw.strings().settings);
        assert!(Lang::ZhTw.strings().create_dir_title.contains('建'));
        assert!(Lang::Ar
            .strings()
            .cancel
            .chars()
            .any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)));
        assert!(Lang::Ko
            .strings()
            .cancel
            .chars()
            .any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c)));
        assert!(Lang::Ru
            .strings()
            .cancel
            .chars()
            .any(|c| ('\u{0400}'..='\u{04FF}').contains(&c)));
        assert!(Lang::Ja
            .strings()
            .cancel
            .chars()
            .any(|c| ('\u{3040}'..='\u{30FF}').contains(&c)));
    }
}
