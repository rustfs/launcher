use crate::components::toast::ToastMessage;
use crate::i18n::{ActionLabel, Strings};
use crate::types::{
    DEFAULT_ACCESS_KEY, DEFAULT_API_PORT, DEFAULT_CONSOLE_PORT, DEFAULT_SECRET_KEY,
};
use std::net::IpAddr;

/// Loopback address a browser can open. `0.0.0.0` and `::` are bind addresses,
/// not destinations.
const BROWSER_LOOPBACK: &str = "127.0.0.1";

/// Web console path. The console port root answers with an S3 error document.
pub const CONSOLE_UI_PATH: &str = "/rustfs/console/";

/// Host a browser can open. Wildcards become loopback; the listening address
/// the user copies keeps the real bind (see `listening_address`).
pub fn display_host(host: Option<&str>) -> String {
    let Some(host) = host.map(str::trim).filter(|value| !value.is_empty()) else {
        return BROWSER_LOOPBACK.to_string();
    };
    if matches!(host, "0.0.0.0" | "*") {
        return BROWSER_LOOPBACK.to_string();
    }
    let bare = host
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(host);
    match bare.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) if ip.is_unspecified() => BROWSER_LOOPBACK.to_string(),
        Ok(IpAddr::V6(ip)) if ip.is_unspecified() => "[::1]".to_string(),
        _ if host.contains(':') && !host.starts_with('[') => format!("[{host}]"),
        _ => host.to_string(),
    }
}

/// Host passed to backend `get_runtime_status` / `check_tcp_connection`. An
/// empty host in Settings means loopback (`127.0.0.1`), matching `config.rs`.
pub fn probe_target_host(host: Option<&str>) -> String {
    host.map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(BROWSER_LOOPBACK)
        .to_string()
}

/// A saved empty host is the previous loopback fallback. A fresh install sets
/// `0.0.0.0` explicitly, so this does not change that default.
pub fn normalize_saved_host(host: Option<String>) -> Option<String> {
    match host {
        Some(value) if !value.trim().is_empty() => Some(value),
        _ => Some(BROWSER_LOOPBACK.to_string()),
    }
}

fn bind_host_label(host: Option<&str>) -> String {
    let host = host
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(BROWSER_LOOPBACK);
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_string()
    }
}

/// Address RustFS is bound to, including a wildcard such as `0.0.0.0`.
pub fn listening_address(host: Option<&str>, port: u16) -> String {
    format!("http://{}:{port}", bind_host_label(host))
}

/// Credential RustFS is actually using. Empty fields fall back to the
/// published `rustfsadmin` pair; this launcher does not invent a unique key.
pub fn credential_in_use(value: Option<&str>, default: &str) -> String {
    value
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .unwrap_or(default)
        .to_string()
}

/// True when other devices on the network can open the bind address.
pub fn endpoint_is_on_lan(host: Option<&str>) -> bool {
    let host = host
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(BROWSER_LOOPBACK);
    let bare = host
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(host);
    if bare.eq_ignore_ascii_case("localhost") {
        return false;
    }
    match bare.parse::<IpAddr>() {
        Ok(ip) => !ip.is_loopback(),
        Err(_) => true,
    }
}

pub fn reachability_note(host: Option<&str>, t: &Strings) -> &'static str {
    if endpoint_is_on_lan(host) {
        t.reachability_lan
    } else {
        t.reachability_local
    }
}

/// What the post-start screen copies. Captured at launch so a later edit in
/// Settings or Change administrator does not pretend the running process
/// already switched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveEndpoint {
    pub listening_address: String,
    pub management_address: Option<String>,
    pub access_key: String,
    pub secret_key: String,
    pub console_enabled: bool,
    pub browser_host: String,
    pub console_port: u16,
    #[allow(dead_code)]
    pub api_url: String,
    pub console_url: String,
    pub on_lan: bool,
}

pub fn capture_endpoint(
    host: Option<&str>,
    port: Option<u16>,
    console_port: Option<u16>,
    management_host: Option<&str>,
    console_enable: bool,
    access_key: Option<&str>,
    secret_key: Option<&str>,
) -> ActiveEndpoint {
    let port = port.unwrap_or(DEFAULT_API_PORT);
    let console_port = console_port.unwrap_or(DEFAULT_CONSOLE_PORT);
    let browser_host = display_host(management_host);
    ActiveEndpoint {
        listening_address: listening_address(host, port),
        management_address: management_host.map(|host| listening_address(Some(host), console_port)),
        access_key: credential_in_use(access_key, DEFAULT_ACCESS_KEY),
        secret_key: credential_in_use(secret_key, DEFAULT_SECRET_KEY),
        console_enabled: console_enable,
        browser_host: browser_host.clone(),
        console_port,
        api_url: format!("http://{}:{port}", display_host(host)),
        console_url: format!("http://{browser_host}:{console_port}{CONSOLE_UI_PATH}"),
        on_lan: endpoint_is_on_lan(host),
    }
}

/// Open the console once after a launch that succeeded with the console on.
/// Status polls and settings edits must not call this.
pub fn should_open_console_after_launch(success: bool, console_enabled: bool) -> bool {
    success && console_enabled
}

/// Missing data directories returned by preflight validation that require user
/// confirmation before creation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingDirConfirmation {
    pub data_path: String,
    pub missing_dirs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchPreflightDecision {
    LaunchNow,
    ConfirmCreate(MissingDirConfirmation),
}

/// One slice of a directory path for the missing-directory list.
///
/// `text` is copied from the original path. `break_after` is true when that
/// slice ends in `\` or `/`, which is where the list may wrap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathWrapRun {
    pub text: String,
    pub break_after: bool,
}

/// Split `path` so the missing-directory list can wrap at separators.
///
/// A Windows `\` is not a Unicode line-break opportunity, and `-` is, so
/// deleting `word-break: break-all` (or inserting a break only after `\`)
/// still splits names such as `rustfs-accept-e9aa46f-quoted-missing` at a
/// hyphen. Each run is one folder or file name, spaces and hyphens included,
/// plus its trailing separator when it has one. The pieces concatenate back
/// to `path`.
pub fn path_wrap_runs(path: &str) -> Vec<PathWrapRun> {
    let mut runs = Vec::new();
    let mut current = String::new();
    for ch in path.chars() {
        current.push(ch);
        if ch == '\\' || ch == '/' {
            runs.push(PathWrapRun {
                text: std::mem::take(&mut current),
                break_after: true,
            });
        }
    }
    if !current.is_empty() {
        runs.push(PathWrapRun {
            text: current,
            break_after: false,
        });
    }
    runs
}

/// Decides whether Launch can proceed immediately or must first list missing
/// directories and ask the user to confirm creating them.
pub fn launch_preflight_decision(
    data_path: &str,
    missing_dirs: Vec<String>,
) -> LaunchPreflightDecision {
    let missing_dirs: Vec<String> = missing_dirs
        .into_iter()
        .map(|dir| dir.trim().to_string())
        .filter(|dir| !dir.is_empty())
        .collect();
    if missing_dirs.is_empty() {
        LaunchPreflightDecision::LaunchNow
    } else {
        LaunchPreflightDecision::ConfirmCreate(MissingDirConfirmation {
            data_path: data_path.trim().to_string(),
            missing_dirs,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimaryAction {
    pub label: ActionLabel,
    pub disabled: bool,
    pub lock_form: bool,
    pub stops_service: bool,
}

/// The launch button shares one control with Stop. While a launch or stop is
/// still in flight the form stays locked, but the click must not start the
/// other operation: a second click used to send Stop before any process
/// existed, toast "RustFS stopped", and then let the original launch succeed.
pub fn primary_action(can_stop: bool, busy: bool, data_path_empty: bool) -> PrimaryAction {
    PrimaryAction {
        label: if busy && !can_stop {
            ActionLabel::Launching
        } else if can_stop {
            ActionLabel::Stop
        } else {
            ActionLabel::Launch
        },
        disabled: busy || data_path_empty,
        lock_form: can_stop || busy,
        stops_service: can_stop && !busy,
    }
}

/// Logs stay closed until the user presses View logs. Startup, update toasts,
/// and failures must not pass `true`.
pub fn logs_open_by_default() -> bool {
    false
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenPhase {
    PreStart,
    PostStart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlWeight {
    Primary,
    Destructive,
    Outline,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirstScreenState {
    pub phase: ScreenPhase,
    pub show_path: bool,
    pub launch_visible: bool,
    pub launch_disabled: bool,
    pub launch_label: ActionLabel,
    pub stop_visible: bool,
    pub stop_disabled: bool,
    /// Stop is the only filled action on the post-start screen.
    pub stop_is_only_primary: bool,
    pub show_network_on_first_screen: bool,
    pub show_credentials_on_first_screen: bool,
    pub show_upgrade_on_first_screen: bool,
    pub upgrade_in_settings: bool,
    pub show_listening_address: bool,
    pub show_current_credentials: bool,
    pub show_secondary_actions: bool,
    pub show_open_console: bool,
    pub show_logs_toggle: bool,
    pub show_change_admin: bool,
    pub settings_is_primary: bool,
    pub settings_is_overlay: bool,
    pub logs_visible: bool,
}

/// Two screens, one primary action each. Host, port, console, and credentials
/// never sit on the pre-start screen. After start, the path field leaves and
/// the listening address plus the keys in use take its place.
pub fn first_screen_state(
    can_stop: bool,
    busy: bool,
    data_path_empty: bool,
    logs_requested: bool,
    _launch_failed: bool,
) -> FirstScreenState {
    let action = primary_action(can_stop, busy, data_path_empty);
    let post_start = can_stop;
    // Pre-start stays strictly Data Path + Launch (plus inline error copy on failure).
    // View logs and Change administrator appear only after start, and logs collapse
    // automatically as soon as RustFS stops.
    let show_logs_toggle = post_start;
    let show_change_admin = post_start;
    FirstScreenState {
        phase: if post_start {
            ScreenPhase::PostStart
        } else {
            ScreenPhase::PreStart
        },
        show_path: !post_start,
        launch_visible: !post_start,
        launch_disabled: !post_start && action.disabled,
        launch_label: if post_start {
            ActionLabel::Launch
        } else {
            action.label
        },
        stop_visible: post_start,
        stop_disabled: post_start && busy,
        stop_is_only_primary: post_start,
        show_network_on_first_screen: false,
        show_credentials_on_first_screen: false,
        show_upgrade_on_first_screen: false,
        upgrade_in_settings: true,
        show_listening_address: post_start,
        show_current_credentials: post_start,
        show_secondary_actions: post_start,
        show_open_console: post_start,
        show_logs_toggle,
        show_change_admin,
        settings_is_primary: false,
        settings_is_overlay: true,
        logs_visible: post_start && logs_requested,
    }
}

/// Inserts a toast while dismissing any lingering in-flight progress toast
/// ("Launching RustFS...", "Stopping RustFS...", etc.) so transient status
/// banners never stack on top of completion or failure messages.
pub fn push_toast_message(toasts: &mut Vec<ToastMessage>, next: ToastMessage) {
    toasts.retain(|existing| !existing.in_flight);
    toasts.push(next);
}

/// Dismisses a single toast by id.
pub fn dismiss_toast_message(toasts: &mut Vec<ToastMessage>, id: u64) {
    toasts.retain(|existing| existing.id != id);
}

pub fn control_class(weight: ControlWeight) -> &'static str {
    match weight {
        ControlWeight::Primary => "button button-primary",
        ControlWeight::Destructive => "button button-destructive",
        ControlWeight::Outline => "button button-outline",
    }
}

/// The header control is a 32×32 icon. It is never a second primary button.
pub fn settings_control_class() -> &'static str {
    "icon-button"
}

pub fn rustfs_idle_message(notes: Option<&str>, up_to_date: &str) -> String {
    notes
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(up_to_date)
        .to_string()
}

/// A status poll is stale once launch, stop, or process exit moves the
/// generation forward. Applying the old result would unlock the form while
/// RustFS is still starting, or mark it running after it has already exited.
pub fn status_poll_is_current(captured: u64, generation: u64) -> bool {
    captured == generation
}

/// Why a runtime-status result may change the external-listener sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListenerRefresh {
    /// Interval poll, or the effect that re-reads status on any config write.
    /// A data-path edit dismisses the sentence; these reads must leave it dismissed.
    Background,
    /// Launch, stop, process exit, or an in-app update asked for a fresh read.
    /// Shows the sentence again when something else is still listening, unless
    /// the user edited the data path after this read started.
    AfterAction,
}

/// Dismiss state for the grey external-listener sentence under Launch.
///
/// `generation` advances on every data-path edit. A status read captures the
/// generation when it starts, so a read that started before the edit cannot
/// clear a newer dismiss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListenerDismiss {
    pub dismissed: bool,
    pub generation: u64,
}

impl ListenerDismiss {
    pub fn observe(dismissed: bool, generation: u64) -> Self {
        Self {
            dismissed,
            generation,
        }
    }

    pub fn dismiss(self) -> Self {
        Self {
            dismissed: true,
            generation: self.generation.wrapping_add(1),
        }
    }

    pub fn apply_refresh(self, refresh: ListenerRefresh, captured_generation: u64) -> Self {
        let dismissed = match refresh {
            ListenerRefresh::AfterAction if captured_generation == self.generation => false,
            ListenerRefresh::AfterAction | ListenerRefresh::Background => self.dismissed,
        };
        Self {
            dismissed,
            generation: self.generation,
        }
    }
}

/// Grey sentence under Launch: something is listening, and this launcher did
/// not start it. `dismissed` is set by editing, browsing, or dropping a data path.
pub fn external_listener_visible(is_running: bool, can_stop: bool, dismissed: bool) -> bool {
    is_running && !can_stop && !dismissed
}

/// Percent for the update progress bar. Accepts both the camelCase fields
/// emitted by serde and the snake_case names the older listener used.
pub fn progress_percent(downloaded: f64, content_length: Option<f64>) -> Option<u32> {
    let total = content_length.filter(|total| *total > 0.0)?;
    if !downloaded.is_finite() || downloaded < 0.0 {
        return None;
    }
    Some(((downloaded / total) * 100.0).min(99.0) as u32)
}

/// Which action failed. Copy only — this does not change how the action runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationKind {
    Launch,
    Stop,
    Upgrade,
    Check,
}

/// Reason and fix shown on the first screen. Displaying this must not open logs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationFailure {
    pub reason: String,
    pub fix: String,
}

/// Turns a start, stop, upgrade, or update-check error into first-screen copy.
/// The log panel stays closed; "See App Logs for details" is never the only text.
///
/// `raw` is matched in English (backend errors and the launcher's own failure
/// notes are English); reasons and fixes the launcher writes itself come from `t`.
/// A sentence taken from a backend error is shown as received.
pub fn operation_failure(kind: OperationKind, raw: &str, t: &Strings) -> OperationFailure {
    let message = peel_operation_message(raw);
    if message.is_empty() {
        return OperationFailure {
            reason: default_reason(kind, t),
            fix: default_fix(kind, t),
        };
    }
    if let Some(failure) = match_known_failure(kind, &message, t) {
        return failure;
    }
    if let Some((reason, fix)) = split_instruction(&message) {
        return OperationFailure { reason, fix };
    }
    OperationFailure {
        reason: ensure_sentence(&message),
        fix: default_fix(kind, t),
    }
}

fn default_reason(kind: OperationKind, t: &Strings) -> String {
    match kind {
        OperationKind::Launch => t.reason_launch_default,
        OperationKind::Stop => t.reason_stop_default,
        OperationKind::Upgrade => t.reason_upgrade_default,
        OperationKind::Check => t.reason_check_default,
    }
    .to_string()
}

fn default_fix(kind: OperationKind, t: &Strings) -> String {
    match kind {
        OperationKind::Launch => t.fix_launch_default,
        OperationKind::Stop => t.fix_stop_default,
        OperationKind::Upgrade => t.fix_upgrade_default,
        OperationKind::Check => t.fix_check_default,
    }
    .to_string()
}

fn peel_operation_message(raw: &str) -> String {
    let flat = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let kept = split_sentences(&flat)
        .into_iter()
        .filter(|sentence| !is_logs_only_hint(sentence))
        .collect::<Vec<_>>()
        .join(" ");
    let mut text = kept.trim().to_string();
    let prefixes = [
        "launcher update check failed:",
        "rustfs update check failed:",
        "launcher update failed:",
        "rustfs update failed:",
        "launch failed:",
        "failed to stop:",
        "update failed:",
        "error:",
    ];
    loop {
        let lower = text.to_ascii_lowercase();
        let Some(prefix) = prefixes.iter().find(|prefix| lower.starts_with(*prefix)) else {
            break;
        };
        let Some(rest) = text.get(prefix.len()..) else {
            break;
        };
        text = rest.trim().to_string();
    }
    text.trim()
        .trim_matches(|ch| ch == '.' || ch == ' ')
        .trim()
        .to_string()
}

fn is_logs_only_hint(sentence: &str) -> bool {
    let normalized = sentence.trim().trim_end_matches('.').trim().to_lowercase();
    normalized == "see app logs for details" || normalized == "see app logs"
}

fn split_sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut start = 0;
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'.' {
            let next = index + 1;
            let boundary = next == bytes.len()
                || bytes[next].is_ascii_whitespace()
                || (next + 1 < bytes.len() && bytes[next] == b'.');
            if boundary {
                let sentence = text[start..=index].trim();
                if !sentence.is_empty() {
                    sentences.push(sentence.to_string());
                }
                start = next;
                while start < bytes.len() && bytes[start].is_ascii_whitespace() {
                    start += 1;
                }
                index = start;
                continue;
            }
        }
        index += 1;
    }
    let tail = text[start..].trim();
    if !tail.is_empty() {
        sentences.push(tail.to_string());
    }
    sentences
}

fn match_known_failure(
    kind: OperationKind,
    message: &str,
    t: &Strings,
) -> Option<OperationFailure> {
    let lower = message.to_lowercase();
    let failure = |reason: String, fix: &str| OperationFailure {
        reason,
        fix: fix.to_string(),
    };

    if lower.contains("data path is required") {
        return Some(failure(
            t.data_path_required.into(),
            t.fix_choose_data_folder,
        ));
    }
    if lower.contains("data path does not exist") {
        let sentence = first_sentence(message);
        let reason = extract_after_prefix(&sentence, "data path does not exist:")
            .map(t.reason_data_path_not_exist)
            .unwrap_or(sentence);
        return Some(failure(reason, t.fix_create_folder));
    }
    if lower.contains("failed to create data directory") {
        let sentence = first_sentence(message);
        let reason = extract_after_prefix(&sentence, "failed to create data directory")
            .map(t.reason_create_dir_failed)
            .unwrap_or(sentence);
        return Some(failure(reason, t.fix_writable_parent));
    }
    if lower.contains("not a directory") {
        let sentence = first_sentence(message);
        let reason = extract_after_prefix(&sentence, "data path is not a directory:")
            .map(t.reason_data_path_not_directory)
            .unwrap_or(sentence);
        return Some(failure(reason, t.fix_folder_not_file));
    }
    if lower.contains("invalid data path") {
        let sentence = first_sentence(message);
        let reason = if lower.contains("must not start with '-'") {
            t.reason_data_path_leading_dash.to_string()
        } else if lower.contains("invalid characters") {
            t.reason_data_path_invalid_chars.to_string()
        } else {
            extract_after_prefix(&sentence, "invalid data path:")
                .map(t.reason_invalid_data_path)
                .unwrap_or(sentence)
        };
        return Some(failure(reason, t.fix_pick_local_folder));
    }
    if lower.contains("log directory") {
        let sentence = first_sentence(message);
        let reason = extract_after_prefix(&sentence, "could not create the log directory")
            .map(t.reason_log_dir_failed)
            .unwrap_or(sentence);
        return Some(failure(reason, t.fix_writable_parent));
    }
    if lower.contains("already in use") {
        let sentence = first_sentence(message);
        let reason = extract_port_in_use(&sentence)
            .map(t.reason_port_in_use)
            .unwrap_or(sentence);
        return Some(failure(reason, t.fix_port_in_use));
    }
    if lower.contains("must be different") {
        return Some(failure(t.port_conflict.into(), t.fix_different_ports));
    }
    if lower.contains("must be a number between 1 and 65535") {
        let reason = if lower.contains("console") {
            t.console_port_invalid.to_string()
        } else {
            t.api_port_invalid.to_string()
        };
        return Some(failure(reason, t.fix_port_number));
    }
    if lower.contains("invalid bind host") || lower.contains("invalid host") {
        let sentence = first_sentence(message);
        let reason = extract_after_prefix(&sentence, "invalid bind host:")
            .or_else(|| extract_after_prefix(&sentence, "invalid host:"))
            .map(t.reason_invalid_bind_host)
            .unwrap_or(sentence);
        return Some(failure(reason, t.fix_bind_host));
    }
    if lower.contains("rustfsadmin") || (lower.contains("credential") && lower.contains("default"))
    {
        return Some(failure(first_sentence(message), t.fix_public_credentials));
    }
    if lower.contains("already running") {
        return Some(failure(
            t.reason_already_running.into(),
            t.fix_already_running,
        ));
    }
    if lower.contains("binary not found") {
        let reason = extract_after_prefix(message, "rustfs binary not found at")
            .map(t.reason_binary_not_found)
            .unwrap_or_else(|| ensure_sentence(message));
        return Some(failure(reason, t.fix_binary_not_found));
    }
    if lower.contains("failed to execute") {
        let reason = extract_after_prefix(message, "failed to execute rustfs binary:")
            .map(t.reason_binary_exec)
            .unwrap_or_else(|| ensure_sentence(message));
        return Some(failure(reason, t.fix_binary_exec));
    }
    if lower.contains("exit code") || lower.contains("exited with code") {
        let reason = extract_exit_code(message)
            .map(t.reason_exit_code)
            .unwrap_or_else(|| ensure_sentence(message));
        // A RustFS update smoke-test (`--version`) can also exit non-zero. That
        // check does not use the data folder or the service port.
        let fix = match kind {
            OperationKind::Launch => t.fix_launch_exit,
            OperationKind::Upgrade | OperationKind::Check => t.fix_upgrade_default,
            OperationKind::Stop => return Some(failure(reason, &default_fix(kind, t))),
        };
        return Some(failure(reason, fix));
    }
    if lower.contains("checksum mismatch") {
        let reason = extract_checksum_mismatch(message)
            .map(|(asset, expected, actual)| (t.reason_checksum_mismatch)(asset, expected, actual))
            .unwrap_or_else(|| ensure_sentence(message));
        return Some(failure(reason, t.fix_retry_rustfs_update));
    }
    if lower.contains("network request failed") || lower.contains("timed out") {
        let reason = extract_after_prefix(message, "network request failed:")
            .map(t.reason_network_failed)
            .unwrap_or_else(|| (t.reason_network_failed)(message.trim_end_matches('.').trim()));
        let fix = if matches!(kind, OperationKind::Launch | OperationKind::Stop) {
            default_fix(kind, t)
        } else {
            t.fix_network_update.to_string()
        };
        return Some(OperationFailure { reason, fix });
    }
    if lower.contains("no update is available") {
        return Some(failure(t.reason_no_update.into(), t.fix_no_update));
    }
    if lower.contains("asset not found") || lower.contains("release asset") {
        let reason = extract_after_prefix(message, "release asset not found:")
            .map(t.reason_asset_not_found)
            .unwrap_or_else(|| ensure_sentence(message));
        return Some(failure(reason, t.fix_asset_missing));
    }
    if lower.contains("not runnable")
        || lower.contains("archive did not contain")
        || lower.contains("could not open the archive")
        || lower.contains("could not read the archive")
    {
        return Some(failure(ensure_sentence(message), t.fix_retry_rustfs_update));
    }
    if lower.contains("not running in tauri") {
        return Some(failure(
            t.reason_not_connected.into(),
            t.fix_open_from_shell,
        ));
    }
    if lower.contains("launch command failed")
        || lower.contains("parsing failed")
        || lower.contains("failed to parse")
        || lower.contains("could not read")
    {
        return Some(failure(
            t.reason_unreadable_result.into(),
            &default_fix(kind, t),
        ));
    }
    None
}

fn split_instruction(message: &str) -> Option<(String, String)> {
    let (reason, fix) = message.split_once(". ")?;
    let reason = ensure_sentence(reason);
    let fix = fix.trim();
    if fix.is_empty() || is_logs_only_hint(fix) {
        return None;
    }
    let first = fix
        .split_whitespace()
        .next()?
        .trim_matches(',')
        .to_lowercase();
    const VERBS: &[&str] = &[
        "bind",
        "change",
        "check",
        "choose",
        "confirm",
        "create",
        "enter",
        "open",
        "pick",
        "press",
        "quit",
        "reinstall",
        "run",
        "set",
        "stop",
        "try",
        "use",
    ];
    if VERBS.contains(&first.as_str()) {
        Some((reason, ensure_sentence(fix)))
    } else {
        None
    }
}

fn first_sentence(message: &str) -> String {
    split_sentences(message)
        .into_iter()
        .next()
        .map(|sentence| ensure_sentence(&sentence))
        .unwrap_or_else(|| ensure_sentence(message))
}

fn extract_after_prefix<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let lower = text.to_ascii_lowercase();
    let idx = lower.find(prefix)?;
    let rest = text
        .get(idx + prefix.len()..)?
        .trim()
        .trim_end_matches('.')
        .trim();
    if rest.is_empty() {
        None
    } else {
        Some(rest)
    }
}

fn extract_port_in_use(text: &str) -> Option<&str> {
    let lower = text.to_ascii_lowercase();
    let start = lower.find("port ")? + "port ".len();
    let tail = text.get(start..)?;
    let port = tail.split_whitespace().next()?;
    if port.chars().all(|ch| ch.is_ascii_digit()) && !port.is_empty() {
        Some(port)
    } else {
        None
    }
}

fn extract_exit_code(text: &str) -> Option<&str> {
    let lower = text.to_ascii_lowercase();
    for marker in ["exit code:", "exited with code:"] {
        if let Some(idx) = lower.find(marker) {
            let rest = text.get(idx + marker.len()..)?.trim();
            let code = rest
                .split_whitespace()
                .next()
                .map(|token| token.trim_end_matches('.'))
                .filter(|token| !token.is_empty())?;
            return Some(code);
        }
    }
    None
}

fn extract_checksum_mismatch(text: &str) -> Option<(&str, &str, &str)> {
    let rest = extract_after_prefix(text, "checksum mismatch for")?;
    let (asset, digests) = rest.split_once(": expected ")?;
    let (expected, actual) = digests.split_once(", got ")?;
    let asset = asset.trim();
    let expected = expected.trim();
    let actual = actual.trim().trim_end_matches('.').trim();
    if asset.is_empty() || expected.is_empty() || actual.is_empty() {
        None
    } else {
        Some((asset, expected, actual))
    }
}

fn ensure_sentence(text: &str) -> String {
    let trimmed = text.trim().trim_end_matches('.').trim();
    if trimmed.is_empty() {
        return String::new();
    }
    format!("{trimmed}.")
}

#[cfg(test)]
mod tests {
    use super::{
        capture_endpoint, control_class, credential_in_use, dismiss_toast_message, display_host,
        endpoint_is_on_lan, external_listener_visible, first_screen_state,
        launch_preflight_decision, listening_address, logs_open_by_default, normalize_saved_host,
        operation_failure, path_wrap_runs, primary_action, progress_percent, push_toast_message,
        reachability_note, rustfs_idle_message, settings_control_class,
        should_open_console_after_launch, status_poll_is_current, ControlWeight,
        LaunchPreflightDecision, ListenerDismiss, ListenerRefresh, MissingDirConfirmation,
        OperationKind, ScreenPhase,
    };
    use crate::components::toast::{ToastMessage, ToastType};
    use crate::i18n::{ActionLabel, Lang, EN};
    use crate::types::RustFsConfig;

    #[test]
    fn display_host_rewrites_wildcards_and_wraps_ipv6() {
        assert_eq!(display_host(None), "127.0.0.1");
        assert_eq!(display_host(Some("")), "127.0.0.1");
        assert_eq!(display_host(Some("0.0.0.0")), "127.0.0.1");
        assert_eq!(display_host(Some("*")), "127.0.0.1");
        assert_eq!(display_host(Some("::")), "[::1]");
        assert_eq!(display_host(Some("[::]")), "[::1]");
        assert_eq!(display_host(Some("::0")), "[::1]");
        assert_eq!(display_host(Some("[::0]")), "[::1]");
        assert_eq!(display_host(Some("0:0:0:0:0:0:0:0")), "[::1]");
        assert_eq!(super::probe_target_host(None), "127.0.0.1");
        assert_eq!(super::probe_target_host(Some("  ")), "127.0.0.1");
        assert_eq!(super::probe_target_host(Some("0.0.0.0")), "0.0.0.0");
        assert_eq!(display_host(Some("2001:db8::1")), "[2001:db8::1]");
        assert_eq!(display_host(Some("[::1]")), "[::1]");
        assert_eq!(display_host(Some("192.168.1.9")), "192.168.1.9");
    }

    #[test]
    fn rustfs_idle_message_prefers_backend_notes() {
        assert_eq!(
            rustfs_idle_message(
                Some("RustFS 1.0.0-rc.4 has no macOS (Intel) build."),
                EN.rustfs_up_to_date
            ),
            "RustFS 1.0.0-rc.4 has no macOS (Intel) build."
        );
        assert_eq!(
            rustfs_idle_message(Some("  "), EN.rustfs_up_to_date),
            "RustFS is up to date."
        );
        assert_eq!(
            rustfs_idle_message(None, EN.rustfs_up_to_date),
            "RustFS is up to date."
        );
    }

    #[test]
    fn a_second_click_cannot_stop_a_launch_that_has_not_finished() {
        let launching = primary_action(false, true, false);
        assert_eq!(launching.label, ActionLabel::Launching);
        assert!(launching.disabled);
        assert!(launching.lock_form);
        assert!(!launching.stops_service);

        let stopping = primary_action(true, true, false);
        assert_eq!(stopping.label, ActionLabel::Stop);
        assert!(stopping.disabled);
        assert!(!stopping.stops_service);

        let running = primary_action(true, false, false);
        assert_eq!(running.label, ActionLabel::Stop);
        assert!(!running.disabled);
        assert!(running.stops_service);

        let idle = primary_action(false, false, true);
        assert_eq!(idle.label, ActionLabel::Launch);
        assert!(idle.disabled);
        assert!(!idle.lock_form);
    }

    #[test]
    fn a_newer_runtime_operation_discards_an_older_status_poll() {
        assert!(status_poll_is_current(4, 4));
        assert!(!status_poll_is_current(4, 5));
    }

    #[test]
    fn external_listener_remains_visible_when_the_data_path_does_not_change() {
        let hint = ListenerDismiss::observe(false, 0);
        assert!(external_listener_visible(true, false, hint.dismissed));

        let captured = hint.generation;
        let hint = hint.apply_refresh(ListenerRefresh::Background, captured);
        assert!(
            !hint.dismissed,
            "a background poll must keep the sentence when the path is unchanged"
        );
        assert!(external_listener_visible(true, false, hint.dismissed));

        let hint = hint.apply_refresh(ListenerRefresh::AfterAction, captured);
        assert!(external_listener_visible(true, false, hint.dismissed));
        assert!(!external_listener_visible(true, true, hint.dismissed));
        assert!(!external_listener_visible(false, false, hint.dismissed));
    }

    #[test]
    fn data_path_change_hides_external_listener_until_the_next_launch_status() {
        // Port occupied, launcher did not start it: the grey sentence is showing.
        let mut hint = ListenerDismiss::observe(false, 0);
        assert!(external_listener_visible(true, false, hint.dismissed));

        // Typing, browse, and drop each dismiss it while the port stays occupied.
        for _ in 0..3 {
            hint = hint.dismiss();
            assert!(hint.dismissed);
            assert!(
                !external_listener_visible(true, false, hint.dismissed),
                "a data-path edit must hide the stale external-listener sentence"
            );
        }

        let captured_before_edit = hint.generation.wrapping_sub(1);
        hint = hint.apply_refresh(ListenerRefresh::Background, hint.generation);
        assert!(
            hint.dismissed,
            "a background poll that still sees the listener must not restore the sentence"
        );
        assert!(!external_listener_visible(true, false, hint.dismissed));

        hint = hint.apply_refresh(ListenerRefresh::AfterAction, captured_before_edit);
        assert!(
            hint.dismissed,
            "a status read that started before the path edit must not clear the dismiss"
        );
        assert!(!external_listener_visible(true, false, hint.dismissed));

        // Launching again while the port is still occupied shows the sentence.
        let captured = hint.generation;
        hint = hint.apply_refresh(ListenerRefresh::AfterAction, captured);
        assert!(!hint.dismissed);
        assert!(external_listener_visible(true, false, hint.dismissed));
        assert_eq!(hint.generation, captured);
    }

    #[test]
    fn progress_percent_caps_below_one_hundred_until_finished() {
        assert_eq!(progress_percent(0.0, Some(100.0)), Some(0));
        assert_eq!(progress_percent(50.0, Some(100.0)), Some(50));
        assert_eq!(progress_percent(100.0, Some(100.0)), Some(99));
        assert_eq!(progress_percent(10.0, Some(0.0)), None);
        assert_eq!(progress_percent(10.0, None), None);
        assert_eq!(progress_percent(f64::NAN, Some(100.0)), None);
    }

    #[test]
    fn fresh_screen_shows_only_path_and_a_disabled_launch() {
        let state = first_screen_state(false, false, true, logs_open_by_default(), false);
        assert_eq!(state.phase, ScreenPhase::PreStart);
        assert!(state.show_path);
        assert!(state.launch_visible);
        assert!(state.launch_disabled);
        assert_eq!(state.launch_label, ActionLabel::Launch);
        assert!(!state.stop_visible);
        assert!(!state.show_network_on_first_screen);
        assert!(!state.show_credentials_on_first_screen);
        assert!(!state.show_upgrade_on_first_screen);
        assert!(state.upgrade_in_settings);
        assert!(!state.show_listening_address);
        assert!(!state.show_current_credentials);
        assert!(!state.show_secondary_actions);
        assert!(!state.logs_visible);
        assert!(!state.settings_is_primary);
        assert!(state.settings_is_overlay);
        assert_eq!(
            control_class(ControlWeight::Primary),
            "button button-primary"
        );
        assert!(!settings_control_class().contains("button-primary"));
    }

    #[test]
    fn choosing_a_path_enables_launch_without_opening_logs() {
        let state = first_screen_state(false, false, false, false, false);
        assert!(state.launch_visible);
        assert!(!state.launch_disabled);
        assert!(!state.logs_visible);
        assert!(!state.show_logs_toggle);
        assert!(!state.show_change_admin);

        let launching = first_screen_state(false, true, false, false, false);
        assert_eq!(launching.phase, ScreenPhase::PreStart);
        assert_eq!(launching.launch_label, ActionLabel::Launching);
        assert!(launching.launch_disabled);
        assert!(launching.show_path);
        assert!(!launching.logs_visible);
    }

    #[test]
    fn post_start_replaces_launch_with_stop_and_shows_the_endpoint() {
        let state = first_screen_state(true, false, false, false, false);
        assert_eq!(state.phase, ScreenPhase::PostStart);
        assert!(!state.show_path);
        assert!(!state.launch_visible);
        assert!(state.stop_visible);
        assert!(!state.stop_disabled);
        assert!(state.stop_is_only_primary);
        assert!(state.show_listening_address);
        assert!(state.show_current_credentials);
        assert!(state.show_secondary_actions);
        assert!(!state.show_network_on_first_screen);
        assert!(!state.show_credentials_on_first_screen);
        assert!(!state.show_upgrade_on_first_screen);
        assert!(state.upgrade_in_settings);
        assert!(!state.logs_visible);
        assert_eq!(
            control_class(ControlWeight::Destructive),
            "button button-destructive"
        );
        assert_eq!(
            control_class(ControlWeight::Outline),
            "button button-outline"
        );

        let stopping = first_screen_state(true, true, false, false, false);
        assert!(stopping.stop_visible);
        assert!(stopping.stop_disabled);
        assert!(!stopping.launch_visible);
    }

    /// The shell is a client-side Leptos view. Both screens stay on the
    /// two-state model, and none of the sources that view is built from
    /// still contain the desktop production warning.
    #[test]
    fn neither_screen_renders_a_production_warning_banner() {
        let pre = first_screen_state(false, false, true, logs_open_by_default(), false);
        let post = first_screen_state(true, false, false, false, false);
        assert_eq!(pre.phase, ScreenPhase::PreStart);
        assert_eq!(post.phase, ScreenPhase::PostStart);
        assert!(pre.launch_visible && !pre.stop_visible);
        assert!(post.stop_visible && !post.launch_visible);

        let sources = [
            ("src/app.rs", include_str!("app.rs")),
            ("src/i18n.rs", include_str!("i18n.rs")),
            ("src/main.rs", include_str!("main.rs")),
            ("src/types.rs", include_str!("types.rs")),
            ("src/logs.css", include_str!("logs.css")),
            (
                "src/components/config_form.rs",
                include_str!("components/config_form.rs"),
            ),
            (
                "src/components/log_viewer.rs",
                include_str!("components/log_viewer.rs"),
            ),
            (
                "src/components/toast.rs",
                include_str!("components/toast.rs"),
            ),
            ("src/components/mod.rs", include_str!("components/mod.rs")),
            ("styles.css", include_str!("../styles.css")),
            ("index.html", include_str!("../index.html")),
        ];

        const MARKERS: &[&str] = &[
            "tips-banner",
            "banner_text",
            "banner_close",
            "show_tips",
            "not recommended for production",
            "不建议在生产使用",
            "recommandée en production",
            "本番環境での使用を推奨しません",
            "Dismiss notice",
            "关闭提示",
            "Fermer l'avertissement",
        ];

        for (name, source) in sources {
            for marker in MARKERS {
                assert!(
                    !source.contains(marker),
                    "{name} still contains the production warning banner ({marker})"
                );
            }
        }
    }

    #[test]
    fn view_logs_is_the_only_way_the_panel_opens_and_stopping_collapses_it() {
        assert!(!logs_open_by_default());
        assert!(!first_screen_state(true, false, false, false, false).logs_visible);
        assert!(first_screen_state(true, false, false, true, false).logs_visible);
        let failure = operation_failure(OperationKind::Launch, "See App Logs for details.", &EN);
        assert!(!failure.reason.to_lowercase().contains("see app logs"));
        assert!(!first_screen_state(false, false, false, false, false).logs_visible);

        // Even after a launch failure, pre-start hides View logs and Change administrator.
        let failed = first_screen_state(false, false, false, false, true);
        assert!(!failed.logs_visible);
        assert!(!failed.show_logs_toggle);
        assert!(!failed.show_change_admin);
        assert!(!failed.show_secondary_actions);
        assert!(!failed.show_open_console);

        // Stopping collapses an open log panel and removes the Hide logs button.
        let after_stop = first_screen_state(false, false, false, true, false);
        assert!(!after_stop.logs_visible);
        assert!(!after_stop.show_logs_toggle);
        assert!(!after_stop.show_change_admin);
        assert!(!after_stop.show_secondary_actions);
    }

    #[test]
    fn listening_address_keeps_the_wildcard_and_published_keys() {
        assert_eq!(
            listening_address(Some("0.0.0.0"), 9000),
            "http://0.0.0.0:9000"
        );
        assert_eq!(display_host(Some("0.0.0.0")), "127.0.0.1");
        assert!(endpoint_is_on_lan(Some("0.0.0.0")));
        assert!(!endpoint_is_on_lan(Some("127.0.0.1")));
        assert!(reachability_note(Some("0.0.0.0"), &EN).contains("network"));

        let defaults = RustFsConfig::default();
        let endpoint = capture_endpoint(
            defaults.host.as_deref(),
            defaults.port,
            defaults.console_port,
            Some("127.0.0.1"),
            defaults.console_enable,
            defaults.access_key.as_deref(),
            defaults.secret_key.as_deref(),
        );
        assert_eq!(endpoint.listening_address, "http://0.0.0.0:9000");
        assert_eq!(endpoint.access_key, "rustfsadmin");
        assert_eq!(endpoint.secret_key, "rustfsadmin");
        assert!(endpoint.console_enabled);
        assert!(endpoint.on_lan);
        assert_eq!(endpoint.api_url, "http://127.0.0.1:9000");
        assert_eq!(
            endpoint.console_url,
            "http://127.0.0.1:9001/rustfs/console/"
        );
        assert_ne!(endpoint.console_url, endpoint.listening_address);
        assert!(should_open_console_after_launch(true, true));
        assert!(!should_open_console_after_launch(true, false));
        assert!(!should_open_console_after_launch(false, true));
        assert_eq!(EN.open_in_browser, "Open in browser");
        assert_eq!(credential_in_use(None, "rustfsadmin"), "rustfsadmin");
        assert_eq!(
            credential_in_use(Some("  custom  "), "rustfsadmin"),
            "custom"
        );
        assert_eq!(normalize_saved_host(None).as_deref(), Some("127.0.0.1"));
        assert_eq!(
            normalize_saved_host(Some("  ".into())).as_deref(),
            Some("127.0.0.1")
        );
        assert_eq!(
            normalize_saved_host(Some("0.0.0.0".into())).as_deref(),
            Some("0.0.0.0")
        );
        assert!(!endpoint_is_on_lan(None));
    }

    #[test]
    fn controls_stay_square_and_a_disabled_launch_is_forty_percent() {
        let css = include_str!("../styles.css");
        let logs = include_str!("logs.css");
        assert!(css.contains("opacity: 0.4"));
        assert!(css.contains(".button-primary"));
        assert!(css.contains(".button-destructive"));
        assert!(css.contains(".icon-button"));
        assert!(css.contains("inset-inline-end"));
        assert!(css.contains(".lang-menu"));
        assert!(css.contains("inset-inline-end: 0"));
        assert!(!css.contains(".lang-switch"));
        assert!(!css.contains(".lang-option {"));
        assert!(
            !css.contains("999px"),
            "pill radii are not part of this screen"
        );
        assert!(!logs.contains("999px"));
        assert!(!css.contains("linear-gradient(135deg, var(--brand-blue)"));
    }

    #[test]
    fn header_is_the_official_wordmark_alone() {
        let css = include_str!("../styles.css");
        let app = include_str!("app.rs");

        assert!(app.contains("src=\"/public/rustfs-wordmark.svg\""));
        assert!(app.contains("alt=\"RustFS\""));
        assert!(app.contains("class=\"brand-lockup\" dir=\"ltr\""));
        assert!(
            !app.contains("\"Launcher\""),
            "the navbar does not write the product name beside the wordmark"
        );
        assert!(!app.contains("lockup-product"));
        assert!(!app.contains("lockup-rule"));
        assert!(
            !app.contains("rustfs-stripe.svg"),
            "the EC 4+2 stripe is a sign-off, not part of the header"
        );
        assert!(
            !app.contains(">\"RustFS Launcher\"<"),
            "the wordmark must not be retyped as the logo"
        );
        assert!(
            !app.contains(">\"RustFS\"<") && !app.contains(">\"RUSTFS\"<"),
            "the official SVG is the word RustFS"
        );
        assert!(css.contains("width: 120px"));
        assert!(css.contains("120px * 60.6 / 360"));
        assert!(css.contains("flex-wrap: nowrap"));
        assert!(!css.contains(".lockup-rule"));
        assert!(!css.contains(".lockup-product"));
        assert!(!css.contains(".stripe-signature"));
    }

    fn rejects_logs_only_copy(kind: OperationKind, raw: &str) {
        let failure = operation_failure(kind, raw, &EN);
        let combined = format!("{} {}", failure.reason, failure.fix).to_lowercase();
        assert!(!failure.reason.trim().is_empty(), "{raw}");
        assert!(!failure.fix.trim().is_empty(), "{raw}");
        assert_ne!(failure.reason.to_lowercase(), "see app logs for details.");
        assert_ne!(failure.fix.to_lowercase(), "see app logs for details.");
        assert!(
            !combined.contains("see app logs"),
            "logs must not be the only feedback for {raw}: {combined}"
        );
    }

    #[test]
    fn a_logs_only_failure_still_states_a_reason_and_a_fix() {
        for kind in [
            OperationKind::Launch,
            OperationKind::Stop,
            OperationKind::Upgrade,
            OperationKind::Check,
        ] {
            rejects_logs_only_copy(kind, "See App Logs for details.");
            rejects_logs_only_copy(kind, "Launcher update failed. See App Logs for details.");
        }
    }

    #[test]
    fn start_failures_name_the_path_or_port_and_how_to_fix_them() {
        let missing = operation_failure(
            OperationKind::Launch,
            "Data path does not exist: D:\\RustFS\\data. Create this folder, then launch again",
            &EN,
        );
        assert!(missing.reason.contains("D:\\RustFS\\data"));
        assert!(missing.fix.to_lowercase().contains("create this folder"));
        rejects_logs_only_copy(OperationKind::Launch, &missing.reason);

        let port = operation_failure(
            OperationKind::Launch,
            "Port 9000 is already in use. Choose a different port, or stop the program that is listening on it",
            &EN,
        );
        assert!(port.reason.contains("9000"));
        assert!(port.fix.to_lowercase().contains("different port"));

        let required = operation_failure(OperationKind::Launch, "Data path is required", &EN);
        assert!(required.reason.contains("Data path is required"));
        assert!(required.fix.to_lowercase().contains("browse"));
    }

    #[test]
    fn upgrade_failures_keep_the_installed_build_and_name_the_fix() {
        let network = operation_failure(
            OperationKind::Upgrade,
            "RustFS update failed: Network request failed: timed out",
            &EN,
        );
        assert!(network.reason.to_lowercase().contains("timed out"));
        assert!(network.fix.to_lowercase().contains("network"));
        assert!(network.fix.to_lowercase().contains("unchanged"));

        let checksum = operation_failure(
            OperationKind::Upgrade,
            "Checksum mismatch for rustfs.zip: expected aaa, got bbb",
            &EN,
        );
        assert!(checksum.reason.contains("aaa"));
        assert!(checksum.reason.contains("bbb"));
        assert!(checksum.fix.to_lowercase().contains("again"));
        assert!(checksum.fix.to_lowercase().contains("unchanged"));

        let exit = operation_failure(OperationKind::Launch, "RustFS exited with code: 1", &EN);
        assert!(exit.reason.contains("1"));
        assert!(exit.fix.to_lowercase().contains("logs folder"));
        rejects_logs_only_copy(OperationKind::Launch, "RustFS exited with code: 1");

        let smoke = operation_failure(
            OperationKind::Upgrade,
            "RustFS update failed: Downloaded RustFS binary exited with exit code: 1 when asked for its version",
            &EN,
        );
        assert!(smoke.reason.to_lowercase().contains("exit code"));
        assert!(smoke.fix.to_lowercase().contains("unchanged"));
        assert!(!smoke.fix.to_lowercase().contains("data folder"));
        assert!(!smoke.fix.to_lowercase().contains("port is free"));
    }

    #[test]
    fn known_backend_errors_are_localized_without_mixing_english_boilerplate() {
        let zh = Lang::Zh.strings();
        let missing = operation_failure(
            OperationKind::Launch,
            r"Data path does not exist: C:\Users\kaiwe\AppData\Local\Temp\rustfs-accept-data-dda74dd. Create this folder, then launch again",
            zh,
        );
        assert!(missing
            .reason
            .contains(r"C:\Users\kaiwe\AppData\Local\Temp\rustfs-accept-data-dda74dd"));
        assert!(!missing.reason.contains("Data path does not exist"));
        assert!(missing.reason.contains("数据路径不存在"));
        assert_eq!(missing.fix, zh.fix_create_folder);

        let port = operation_failure(
            OperationKind::Launch,
            "Port 9000 is already in use. Choose a different port, or stop the program that is listening on it",
            zh,
        );
        assert!(port.reason.contains("9000"));
        assert!(!port.reason.contains("Port 9000"));
        assert!(port.reason.contains("端口"));

        let not_dir = operation_failure(
            OperationKind::Launch,
            "Data path is not a directory: /tmp/file.txt",
            zh,
        );
        assert!(not_dir.reason.contains("/tmp/file.txt"));
        assert!(!not_dir.reason.contains("not a directory"));

        let host = operation_failure(
            OperationKind::Launch,
            "Invalid bind host: bad/host. Use 127.0.0.1, localhost, or an IP address such as 0.0.0.0",
            zh,
        );
        assert!(host.reason.contains("bad/host"));
        assert!(!host.reason.contains("Invalid bind host"));

        let dash = operation_failure(
            OperationKind::Launch,
            "Invalid data path: data path must not start with '-'",
            zh,
        );
        assert_eq!(dash.reason, zh.reason_data_path_leading_dash);

        let log_dir = operation_failure(
            OperationKind::Launch,
            "could not create the log directory /readonly/logs: permission denied. Choose a data folder whose parent directory is writable",
            zh,
        );
        assert!(log_dir.reason.contains("/readonly/logs"));
        assert!(!log_dir
            .reason
            .contains("could not create the log directory"));

        let bin_missing = operation_failure(
            OperationKind::Launch,
            "RustFS binary not found at /opt/rustfs",
            zh,
        );
        assert!(bin_missing.reason.contains("/opt/rustfs"));
        assert!(!bin_missing.reason.contains("binary not found"));

        let exit_zh = operation_failure(OperationKind::Launch, "RustFS exited with code: 1", zh);
        assert!(exit_zh.reason.contains('1'));
        assert!(!exit_zh.reason.contains("exited with code"));

        let checksum_zh = operation_failure(
            OperationKind::Upgrade,
            "Checksum mismatch for rustfs.zip: expected aaa, got bbb",
            zh,
        );
        assert!(checksum_zh.reason.contains("rustfs.zip"));
        assert!(checksum_zh.reason.contains("aaa"));
        assert!(checksum_zh.reason.contains("bbb"));
        assert!(!checksum_zh.reason.contains("Checksum mismatch"));

        let create_failed_zh = operation_failure(
            OperationKind::Launch,
            r"Failed to create data directory C:\Users\İbrahim\rustfs: permission denied",
            zh,
        );
        assert!(create_failed_zh.reason.contains(r"C:\Users\İbrahim\rustfs"));
        assert!(!create_failed_zh
            .reason
            .contains("Failed to create data directory"));

        // Non-ASCII characters whose Unicode lowercase changes byte length (such as 'İ' -> "i\u{307}")
        // before a matched ASCII marker must never panic or mis-slice UTF-8 boundaries.
        let unicode_exit = operation_failure(
            OperationKind::Launch,
            r"Child at C:\Users\İbrahim\İzmir\rustfs.exe exited with code: 42",
            zh,
        );
        assert!(unicode_exit.reason.contains("42"));
        assert!(!unicode_exit.reason.contains("exited with code"));

        let required = operation_failure(OperationKind::Launch, "Data path is required", zh);
        assert_eq!(required.reason, zh.data_path_required);

        for lang in Lang::ALL {
            let t = lang.strings();
            let failure = operation_failure(OperationKind::Upgrade, "See App Logs for details.", t);
            assert_eq!(failure.reason, t.reason_upgrade_default);
            assert_eq!(failure.fix, t.fix_upgrade_default);

            let localized_missing = operation_failure(
                OperationKind::Launch,
                "Data path does not exist: /tmp/rustfs.v1/data. Create this folder, then launch again",
                t,
            );
            assert!(localized_missing.reason.contains("/tmp/rustfs.v1/data"));
            if lang != Lang::En {
                assert!(
                    !localized_missing
                        .reason
                        .contains("Data path does not exist"),
                    "non-English locale {:?} mixed English error copy: {}",
                    lang,
                    localized_missing.reason
                );
            }
        }
    }

    #[test]
    fn in_flight_progress_toasts_are_replaced_when_outcomes_arrive() {
        let mut toasts = Vec::new();
        push_toast_message(
            &mut toasts,
            ToastMessage {
                message: "Launching RustFS...".into(),
                toast_type: ToastType::Info,
                id: 1,
                in_flight: true,
            },
        );
        assert_eq!(toasts.len(), 1);

        // Result toast replaces the in-flight progress toast instead of stacking.
        push_toast_message(
            &mut toasts,
            ToastMessage {
                message: "RustFS launched successfully!".into(),
                toast_type: ToastType::Success,
                id: 2,
                in_flight: false,
            },
        );
        assert_eq!(toasts.len(), 1);
        assert_eq!(toasts[0].id, 2);
        assert_eq!(toasts[0].toast_type, ToastType::Success);

        // Explicit dismissal removes only the targeted toast.
        push_toast_message(
            &mut toasts,
            ToastMessage {
                message: "Stopping RustFS...".into(),
                toast_type: ToastType::Info,
                id: 3,
                in_flight: true,
            },
        );
        dismiss_toast_message(&mut toasts, 3);
        assert_eq!(toasts.len(), 1);
        assert_eq!(toasts[0].id, 2);
    }

    #[test]
    fn toasts_stay_clear_of_header_and_log_tabs_never_wrap_mid_word() {
        let css = include_str!("../styles.css");
        let logs = include_str!("logs.css");
        let app = include_str!("app.rs");

        // Toast container sits above the footer rather than top-center over the header wordmark.
        let toast_start = css
            .find(".toast-container {")
            .expect("toast-container rule");
        let toast_end = css[toast_start..]
            .find('}')
            .map(|offset| toast_start + offset)
            .expect("toast-container closes");
        let toast_rule = &css[toast_start..toast_end];
        assert!(toast_rule.contains("inset-block-end"));
        assert!(!toast_rule.contains("top: 22px"));

        // Log header wraps cleanly between tab group and actions, keeping each tab/control nowrap.
        assert!(logs.contains("flex-wrap: wrap"));
        assert!(logs.contains("white-space: nowrap"));

        let menu = include_str!("components/language_menu.rs");
        assert!(app.contains("<LanguageMenu"));
        assert!(!app.contains("lang-switch"));
        assert!(!app.contains("class=\"lang-option\""));
        assert!(menu.contains("role=\"menu\""));
        assert!(menu.contains("menuitemradio"));
        assert!(menu.contains("M12 3.75a8.25 8.25 0 1 0 0 16.5"));
        assert!(menu.contains("stroke-linecap=\"square\""));

        // Stopping collapses open logs.
        assert!(app.contains("set_logs_open.set(false)"));
    }

    #[test]
    fn launch_preflight_prompts_with_missing_directories_and_skips_when_present() {
        assert_eq!(
            launch_preflight_decision("/tmp/existing", vec![]),
            LaunchPreflightDecision::LaunchNow
        );
        assert_eq!(
            launch_preflight_decision("/tmp/existing", vec!["  ".to_string()]),
            LaunchPreflightDecision::LaunchNow
        );

        let decision = launch_preflight_decision(
            " /tmp/parent/data ",
            vec!["/tmp/parent".to_string(), "/tmp/parent/data".to_string()],
        );
        assert_eq!(
            decision,
            LaunchPreflightDecision::ConfirmCreate(MissingDirConfirmation {
                data_path: "/tmp/parent/data".to_string(),
                missing_dirs: vec!["/tmp/parent".to_string(), "/tmp/parent/data".to_string()],
            })
        );
    }

    #[test]
    fn create_directory_failure_names_the_path_and_suggests_a_writable_parent() {
        let failure = operation_failure(
            OperationKind::Launch,
            "Failed to create data directory /readonly/rustfs-data: permission denied",
            &EN,
        );
        assert!(failure.reason.contains("/readonly/rustfs-data"));
        assert_eq!(failure.fix, EN.fix_writable_parent);
        rejects_logs_only_copy(OperationKind::Launch, &failure.reason);
    }

    #[test]
    fn missing_directory_dialog_keeps_paths_ltr_mono_and_localized_across_locales() {
        let app = include_str!("app.rs");
        let css = include_str!("../styles.css");
        assert!(app.contains("check_missing_data_directories"));
        assert!(app.contains("create_data_directory"));
        assert!(app.contains(r#"class="missing-dir-list""#));
        assert!(app.contains(r#"dir="ltr""#));
        assert!(css.contains(".missing-dir-list"));
        assert!(css.contains(".overlay-panel-confirm"));

        for lang in Lang::ALL {
            let t = lang.strings();
            assert!(!t.create_dir_title.is_empty());
            assert!(!t.create_dir_note.is_empty());
            assert!(!t.cancel.is_empty());
            assert!(!t.create_and_launch.is_empty());
        }
    }

    #[test]
    fn upgrade_action_is_off_the_footer_and_inside_settings_overlay() {
        let app = include_str!("app.rs");
        let config_form = include_str!("components/config_form.rs");
        let css = include_str!("../styles.css");

        let footer_start = app
            .find(r#"<footer class="footer">"#)
            .expect("footer exists");
        let footer_end = app[footer_start..]
            .find("</footer>")
            .map(|offset| footer_start + offset)
            .expect("footer closes");
        let footer = &app[footer_start..footer_end];

        assert!(
            !footer.contains("upgrade"),
            "footer must not contain an Upgrade action"
        );
        assert!(footer.contains("WEBSITE_URL"));
        assert!(footer.contains("DOCS_URL"));
        assert!(footer.contains("GITHUB_URL"));

        assert!(!app.contains("upgrade_open"));
        assert!(!app.contains("overlay-panel-upgrade"));
        assert!(!css.contains(".overlay-panel-upgrade"));

        assert!(config_form.contains("overlay-panel-settings"));
        assert!(config_form.contains("settings_updates.run()"));
        assert!(app.contains("settings_updates=move ||"));
        assert!(app.contains(r#"id="settings-updates-title""#));
        assert!(app.contains("check_for_updates"));
        assert!(app.contains("update_launcher"));
        assert!(app.contains("update_rustfs"));
        let updates_start = app
            .find("settings_updates=move ||")
            .expect("settings updates slot exists");
        let updates_end = app[updates_start..]
            .find("host_input_ref=")
            .map(|offset| updates_start + offset)
            .expect("settings updates slot ends");
        let updates_slot = &app[updates_start..updates_end];
        assert!(
            !updates_slot.contains("ControlWeight::Primary"),
            "updates inside settings must not add a second primary button"
        );
        assert!(css.contains(".settings-section"));
    }

    #[test]
    fn settings_update_button_label_stays_on_one_line() {
        let css = include_str!("../styles.css");
        let app = include_str!("app.rs");

        let column_start = css
            .find(".update-available > div {")
            .expect("update copy column");
        let column_end = css[column_start..]
            .find('}')
            .map(|offset| column_start + offset)
            .expect("update copy column closes");
        let column = &css[column_start..column_end];
        assert!(
            column.contains("min-width: 0"),
            "release notes must yield width so the button can stay intact"
        );

        let rule_start = css
            .find(".update-available .button {")
            .expect("update button rule");
        let rule_end = css[rule_start..]
            .find('}')
            .map(|offset| rule_start + offset)
            .expect("update button rule closes");
        let rule = &css[rule_start..rule_end];
        assert!(
            rule.contains("flex-shrink: 0"),
            "the update button must not shrink below its label"
        );
        assert!(
            rule.contains("white-space: nowrap"),
            "the update button label must stay on one line"
        );
        assert!(
            !rule.contains("border-radius"),
            "the update button stays on the square outline control"
        );

        let updates_start = app
            .find("settings_updates=move ||")
            .expect("settings updates slot exists");
        let updates_end = app[updates_start..]
            .find("host_input_ref=")
            .map(|offset| updates_start + offset)
            .expect("settings updates slot ends");
        let updates_slot = &app[updates_start..updates_end];
        assert!(updates_slot.contains("update_launcher"));
        assert!(
            !updates_slot.contains("ControlWeight::Primary"),
            "the one-line label must stay an outline button"
        );
    }

    fn css_block<'a>(css: &'a str, selector: &str) -> &'a str {
        let needle = format!("{selector} {{");
        let start = css
            .find(&needle)
            .unwrap_or_else(|| panic!("missing {selector}"));
        let end = css[start..]
            .find('}')
            .map(|offset| start + offset)
            .unwrap_or_else(|| panic!("{selector} does not close"));
        &css[start..end]
    }

    #[test]
    fn missing_directory_paths_wrap_at_separators_not_inside_names() {
        let quoted = r"C:\Users\kaiwe\AppData\Local\Temp\rustfs-accept-e9aa46f-quoted-missing";
        let quoted_runs = path_wrap_runs(quoted);
        assert_eq!(
            quoted_runs
                .iter()
                .map(|run| run.text.as_str())
                .collect::<Vec<_>>(),
            vec![
                r"C:\",
                r"Users\",
                r"kaiwe\",
                r"AppData\",
                r"Local\",
                r"Temp\",
                "rustfs-accept-e9aa46f-quoted-missing",
            ]
        );
        assert!(quoted_runs.iter().take(6).all(|run| run.break_after));
        assert!(!quoted_runs.last().unwrap().break_after);

        let cancel = path_wrap_runs(
            r"C:\Users\kaiwe\AppData\Local\Temp\rustfs-accept-e9aa46f-mkdir-cancel\data",
        );
        assert_eq!(
            cancel[cancel.len() - 2].text,
            "rustfs-accept-e9aa46f-mkdir-cancel\\"
        );
        assert!(cancel[cancel.len() - 2].break_after);
        assert_eq!(cancel.last().unwrap().text, "data");
        assert!(!cancel.last().unwrap().break_after);

        let posix = path_wrap_runs("/tmp/rustfs-accept-e9aa46f-mkdir-cancel/data");
        assert_eq!(
            posix
                .iter()
                .map(|run| run.text.as_str())
                .collect::<Vec<_>>(),
            vec!["/", "tmp/", "rustfs-accept-e9aa46f-mkdir-cancel/", "data",]
        );
        assert!(posix.iter().take(3).all(|run| run.break_after));
        assert!(!posix.last().unwrap().break_after);

        // Spaces and hyphens stay inside the folder name.
        let spaced = path_wrap_runs(r"C:\Program Files\RustFS Data");
        assert_eq!(
            spaced
                .iter()
                .map(|run| run.text.as_str())
                .collect::<Vec<_>>(),
            vec![r"C:\", "Program Files\\", "RustFS Data"]
        );
        assert!(spaced[1].break_after);
        assert!(!spaced[2].break_after);

        for path in [
            quoted,
            r"\\server\share\folder",
            "/tmp//double",
            "relative/no/root",
            "",
            r"C:\",
            "nosep",
            r"C:\名前\データ",
        ] {
            let runs = path_wrap_runs(path);
            let joined: String = runs.iter().map(|run| run.text.as_str()).collect();
            assert_eq!(joined, path, "runs must rebuild the path");
            assert!(runs.iter().all(|run| !run.text.is_empty()));
            assert!(runs.iter().all(|run| {
                run.break_after == (run.text.ends_with('\\') || run.text.ends_with('/'))
            }));
        }

        let css = include_str!("../styles.css");
        let app = include_str!("app.rs");
        let list = css_block(css, ".missing-dir-list");
        let item = css_block(css, ".missing-dir-item");
        let seg = css_block(css, ".missing-dir-seg");

        assert!(
            !css.contains("break-all"),
            "breaking anywhere splits a folder name"
        );
        assert!(list.contains("overflow: auto"), "the list stays scrollable");
        assert!(list.contains("max-height: 180px"));
        assert!(list.contains("font-family: var(--font-mono)"));
        assert!(list.contains("direction: ltr"));
        assert!(item.contains("min-width: 0"));
        assert!(seg.contains("display: inline-block"));
        assert!(seg.contains("max-width: 100%"));
        assert!(
            seg.contains("overflow-wrap: break-word"),
            "a name wider than the list may break as a last resort"
        );
        assert!(seg.contains("word-break: normal"));

        assert!(app.contains("path_wrap_runs"));
        assert!(app.contains(r#"class="missing-dir-seg""#));
        assert!(app.contains("<wbr/>"));
        assert!(app.contains(r#"class="missing-dir-list""#));
        assert!(app.contains(r#"dir="ltr""#));
        assert!(
            app.contains("missing_dir_list_item"),
            "the list must render separator breaks instead of one unbreakable string"
        );
    }
}
