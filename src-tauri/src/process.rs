use crate::binaries;
use crate::config::RustFsConfig;
use crate::error::{Error, Result};
use crate::network::{format_bind_address, is_loopback_host, is_port_available};
use crate::state::{
    acquire, add_app_log, add_rustfs_log, is_rustfs_process_running, kill_unregistered_child,
    register_rustfs_process, stop_generation, APP_HANDLE,
};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};
use tauri::Manager;

const EARLY_EXIT_WAIT: Duration = Duration::from_millis(400);
const SERVER_HELP_TIMEOUT: Duration = Duration::from_secs(3);
const MAX_SERVER_HELP_BYTES: usize = 256 * 1024;
const ADMIN_LEGACY_OPTION: &str = "--admin-legacy-on-s3";

#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub(crate) fn is_windows_drive_relative(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && !matches!(bytes.get(2), Some(b'\\') | Some(b'/'))
}

/// Drops one pair of ASCII quotes wrapped around a pasted data path.
///
/// Explorer's "Copy as path" yields `"C:\dir"` or `"C:\dir with spaces"`,
/// sometimes with spaces before or after the quotes. One matching `"` or `'`
/// pair is removed so existence checks see the directory. Unmatched quotes
/// stay. This does not rewrite `..`, relative paths, a leading `-`, or a
/// trailing `\` or `/`.
fn strip_surrounding_path_quotes(path: &str) -> &str {
    let trimmed = path.trim();
    let unquoted = if let Some(inner) = trimmed
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    {
        inner
    } else if let Some(inner) = trimmed
        .strip_prefix('\'')
        .and_then(|rest| rest.strip_suffix('\''))
    {
        inner
    } else {
        return trimmed;
    };
    unquoted.trim()
}

pub(crate) fn validate_data_path(path: &str) -> Result<&str> {
    let trimmed = strip_surrounding_path_quotes(path);
    if trimmed.is_empty() {
        return Err(Error::DataPathRequired);
    }
    if trimmed.starts_with('-') {
        return Err(Error::InvalidDataPath(
            "data path must not start with '-'".to_string(),
        ));
    }
    if trimmed.contains('\0') {
        return Err(Error::InvalidDataPath(
            "data path contains invalid characters".to_string(),
        ));
    }
    #[cfg(windows)]
    if is_windows_drive_relative(trimmed) {
        return Err(Error::InvalidDataPath(
            "Windows drive path must include a root slash (for example C:\\RustFS\\data)"
                .to_string(),
        ));
    }
    Ok(trimmed)
}

fn normalize_data_path(trimmed: &str) -> PathBuf {
    Path::new(trimmed).components().collect()
}

/// Inspects `path` without touching the filesystem and returns every directory
/// that does not exist yet, ordered parent-first so the UI can show what will
/// be created. Returns an empty vector when the directory already exists.
pub(crate) fn missing_directories_for_data_path(path: &str) -> Result<Vec<PathBuf>> {
    let trimmed = validate_data_path(path)?;
    let candidate = normalize_data_path(trimmed);
    if candidate.as_os_str().is_empty() {
        return Err(Error::DataPathRequired);
    }

    match std::fs::metadata(&candidate) {
        Ok(meta) => {
            if meta.is_dir() {
                return Ok(Vec::new());
            }
            return Err(Error::DataPathNotDirectory(
                candidate.to_string_lossy().into_owned(),
            ));
        }
        Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => {
            return Err(Error::Metadata(
                candidate.to_string_lossy().into_owned(),
                err,
            ));
        }
        Err(_) if std::fs::symlink_metadata(&candidate).is_ok() => {
            return Err(Error::DataPathNotDirectory(
                candidate.to_string_lossy().into_owned(),
            ));
        }
        Err(_) => {}
    }

    let mut missing = Vec::new();
    let mut cursor: Option<&Path> = Some(candidate.as_path());
    let mut found_existing_dir = false;

    while let Some(current) = cursor {
        if current.as_os_str().is_empty() {
            found_existing_dir = true;
            break;
        }
        match std::fs::metadata(current) {
            Ok(meta) => {
                if !meta.is_dir() {
                    return Err(Error::DataPathNotDirectory(
                        current.to_string_lossy().into_owned(),
                    ));
                }
                found_existing_dir = true;
                break;
            }
            Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => {
                return Err(Error::Metadata(current.to_string_lossy().into_owned(), err));
            }
            Err(_) if std::fs::symlink_metadata(current).is_ok() => {
                return Err(Error::DataPathNotDirectory(
                    current.to_string_lossy().into_owned(),
                ));
            }
            Err(_) => {
                missing.push(current.to_path_buf());
                cursor = current.parent();
            }
        }
    }

    if !found_existing_dir {
        return Err(Error::InvalidDataPath(format!(
            "root directory does not exist for {}",
            candidate.display()
        )));
    }

    missing.reverse();
    Ok(missing)
}

/// Validates host, port conflict, and data path syntax without requiring the
/// data directory to exist yet. Returns missing directories in creation order
/// and never modifies the filesystem.
pub(crate) fn check_missing_data_directories(config: &RustFsConfig) -> Result<Vec<String>> {
    crate::network::validate_bind_host(config.bind_host()).map_err(Error::InvalidHost)?;
    validate_port_conflict(config)?;
    let missing = missing_directories_for_data_path(&config.data_path)?;
    Ok(missing
        .into_iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect())
}

/// Creates a missing data directory (and any missing parents) after explicit
/// user confirmation.
pub(crate) fn create_data_directory(path: &str) -> Result<PathBuf> {
    let missing = missing_directories_for_data_path(path)?;
    let trimmed = validate_data_path(path)?;
    let candidate = normalize_data_path(trimmed);
    if !missing.is_empty() {
        add_app_log(format!(
            "Creating confirmed data directory: {}",
            candidate.display()
        ));
        std::fs::create_dir_all(&candidate).map_err(|err| {
            Error::DataPathCreateFailed(candidate.to_string_lossy().into_owned(), err)
        })?;
    }
    resolve_data_path(candidate.to_string_lossy().as_ref())
}

pub(crate) fn resolve_data_path(path: &str) -> Result<PathBuf> {
    let trimmed = validate_data_path(path)?;
    let candidate: PathBuf = Path::new(trimmed).components().collect();
    if !candidate.exists() {
        return Err(Error::DataPathNotExist(trimmed.to_string()));
    }
    if !candidate.is_dir() {
        return Err(Error::DataPathNotDirectory(trimmed.to_string()));
    }
    Ok(candidate)
}

pub(crate) fn logs_dir_for_data_path(data_path: &Path) -> PathBuf {
    let normalized: PathBuf = data_path.components().collect();
    let target = if normalized.as_os_str().is_empty() {
        data_path
    } else {
        normalized.as_path()
    };
    match target.parent() {
        Some(parent) if is_filesystem_root(parent) || parent.as_os_str().is_empty() => {
            target.join("logs")
        }
        Some(parent) => parent.join("logs"),
        None => target.join("logs"),
    }
}

fn is_filesystem_root(path: &Path) -> bool {
    let mut components = path.components();
    match components.next() {
        Some(std::path::Component::RootDir) => components.next().is_none(),
        Some(std::path::Component::Prefix(_)) => match components.next() {
            None | Some(std::path::Component::RootDir) => components.next().is_none(),
            _ => false,
        },
        _ => false,
    }
}

pub(crate) fn binary_candidates(
    exe_dir: &Path,
    cwd: Option<&Path>,
    env_dir: Option<&Path>,
    resource_dir: Option<&Path>,
    binary_name: &str,
) -> Vec<PathBuf> {
    let mut candidates = Vec::<PathBuf>::new();
    let mut push_candidate = |path: PathBuf| {
        if !candidates.iter().any(|existing| existing == &path) {
            candidates.push(path);
        }
    };

    push_candidate(exe_dir.join("binaries").join(binary_name));
    push_candidate(exe_dir.join("resources").join("binaries").join(binary_name));
    push_candidate(exe_dir.join("../Resources/binaries").join(binary_name));
    push_candidate(exe_dir.join(binary_name));

    if let Some(resource_dir) = resource_dir {
        push_candidate(resource_dir.join("binaries").join(binary_name));
        push_candidate(resource_dir.join(binary_name));
    }

    if let Some(env_dir) = env_dir {
        push_candidate(env_dir.join(binary_name));
    }

    if let Some(cwd) = cwd {
        push_candidate(cwd.join("src-tauri/binaries").join(binary_name));
        push_candidate(cwd.join("binaries").join(binary_name));
    }

    candidates
}

/// Working directory and `RUSTFS_BINARY_DIR` are development fallbacks.
/// Installed builds must not consult them: both are controlled by whoever
/// launches the process, so a missing bundled binary would otherwise run a
/// planted file.
pub(crate) fn unbundled_search_dirs(allow_dev_paths: bool) -> (Option<PathBuf>, Option<PathBuf>) {
    if !allow_dev_paths {
        return (None, None);
    }
    (
        std::env::current_dir().ok(),
        std::env::var_os("RUSTFS_BINARY_DIR").map(PathBuf::from),
    )
}

pub(crate) fn validate_config_for_launch(config: &RustFsConfig) -> Result<()> {
    // The published rustfsadmin pair is allowed on 0.0.0.0. That bind is the
    // default, and refusing it would stop Launch before the server can start.
    // The first screen tells the user the endpoint is on the LAN and how to
    // change the keys.
    crate::network::validate_bind_host(config.bind_host()).map_err(Error::InvalidHost)?;
    resolve_data_path(&config.data_path)?;
    validate_port_conflict(config)
}

fn validate_port_conflict(config: &RustFsConfig) -> Result<()> {
    if config.api_port() == config.console_port()
        && (config.console_enable || supports_separate_admin_port(&launch_binary(config)?)?)
    {
        return Err(Error::PortConflict);
    }
    Ok(())
}

fn resource_dir_from_app() -> Option<PathBuf> {
    let handle = acquire(&APP_HANDLE);
    handle
        .as_ref()
        .and_then(|app| app.path().resource_dir().ok())
}

pub(crate) fn resolve_runtime_binary(
    installed: Option<PathBuf>,
    exe_dir: &Path,
    cwd: Option<&Path>,
    env_dir: Option<&Path>,
    resource_dir: Option<&Path>,
    binary_name: &str,
) -> Result<PathBuf> {
    if let Some(path) = installed.filter(|path| path.is_file()) {
        return Ok(path);
    }

    let candidates = binary_candidates(exe_dir, cwd, env_dir, resource_dir, binary_name);
    for candidate in &candidates {
        add_app_log(format!(
            "Checking RustFS binary candidate: {}",
            candidate.display()
        ));
        if candidate.exists() {
            add_app_log(format!(
                "Using RustFS binary for {}-{} at {}",
                std::env::consts::OS,
                std::env::consts::ARCH,
                candidate.display()
            ));
            return Ok(candidate.clone());
        }
    }

    Err(Error::BinaryNotFound(
        candidates
            .first()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_else(|| "<unknown>".to_string()),
    ))
}

fn get_binary_path() -> Result<PathBuf> {
    // A binary installed through the in-app RustFS update wins over the copy
    // bundled with the launcher, as long as it is not the older of the two.
    let installed = binaries::installed_binary().map(|(path, record)| {
        add_app_log(format!(
            "Using RustFS {} installed by the launcher at {}",
            record.version,
            path.display()
        ));
        path
    });

    let current_exe = std::env::current_exe().map_err(Error::Io)?;
    let exe_dir = current_exe.parent().ok_or_else(|| {
        Error::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Parent directory of executable not found",
        ))
    })?;
    let binary_name = binaries::binary_name()?;
    let (cwd, env_dir) = unbundled_search_dirs(cfg!(debug_assertions));
    let resource_dir = resource_dir_from_app();

    resolve_runtime_binary(
        installed,
        exe_dir,
        cwd.as_deref(),
        env_dir.as_deref(),
        resource_dir.as_deref(),
        binary_name,
    )
}

fn launch_binary(config: &RustFsConfig) -> Result<PathBuf> {
    match &config.binary_path {
        Some(path) => Ok(PathBuf::from(path)),
        None => get_binary_path(),
    }
}

pub(crate) fn selected_binary_has_separate_admin_port() -> Result<bool> {
    supports_separate_admin_port(&get_binary_path()?)
}

fn supports_separate_admin_port(binary_path: &Path) -> Result<bool> {
    let mut cmd = Command::new(binary_path);
    cmd.args(["server", "--help"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    apply_no_window(&mut cmd);

    let mut child = cmd.spawn().map_err(Error::BinaryExecution)?;
    let stdout = child.stdout.take().expect("server help stdout is piped");
    let (send_help, receive_help) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let mut output = String::new();
        let result = stdout
            .take(MAX_SERVER_HELP_BYTES as u64 + 1)
            .read_to_string(&mut output)
            .map(|_| output);
        let _ = send_help.send(result);
    });
    let deadline = Instant::now() + SERVER_HELP_TIMEOUT;
    let timeout = || {
        std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "RustFS server --help timed out",
        )
    };
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(status)) => {
                return Err(Error::BinaryExecution(std::io::Error::other(format!(
                    "server --help returned {status}"
                ))))
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                kill_unregistered_child(&mut child);
                return Err(Error::BinaryExecution(timeout()));
            }
            Err(error) => {
                kill_unregistered_child(&mut child);
                return Err(Error::BinaryExecution(error));
            }
        }
    }
    let help = receive_help
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|error| {
            Error::BinaryExecution(match error {
                RecvTimeoutError::Timeout => timeout(),
                RecvTimeoutError::Disconnected => {
                    std::io::Error::other("could not read server help")
                }
            })
        })?
        .map_err(Error::BinaryExecution)?;
    if help.len() > MAX_SERVER_HELP_BYTES {
        return Err(Error::BinaryExecution(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "RustFS server --help output exceeded the size limit",
        )));
    }
    Ok(help
        .lines()
        .any(|line| line.split_whitespace().next() == Some(ADMIN_LEGACY_OPTION)))
}

pub(crate) fn apply_no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let _ = cmd;
}

#[cfg(unix)]
fn ensure_executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = std::fs::metadata(path)
        .map_err(|err| Error::Metadata(path.to_string_lossy().to_string(), err))?;
    if !metadata.is_file() {
        return Err(Error::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Path is not a regular file",
        )));
    }
    let mut permissions = metadata.permissions();
    add_app_log(format!(
        "File permissions for {}: {:o}",
        path.display(),
        permissions.mode()
    ));

    if permissions.mode() & 0o100 == 0 {
        add_app_log(format!(
            "Binary is not executable, attempting to set +x: {}",
            path.display()
        ));
        permissions.set_mode(permissions.mode() | 0o100);
        std::fs::set_permissions(path, permissions).map_err(Error::Io)?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn ensure_executable(path: &Path) -> Result<()> {
    let metadata = std::fs::metadata(path)
        .map_err(|err| Error::Metadata(path.to_string_lossy().to_string(), err))?;

    add_app_log(format!("File size: {} bytes", metadata.len()));

    if !metadata.is_file() {
        return Err(Error::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Path is not a regular file",
        )));
    }

    match path.extension().and_then(|ext| ext.to_str()) {
        Some(ext) if ext.eq_ignore_ascii_case("exe") || ext.eq_ignore_ascii_case("cmd") => {}
        Some(ext) => add_app_log(format!(
            "WARNING: File does not have a Windows executable extension: {ext}"
        )),
        None => add_app_log("WARNING: File has no extension".to_string()),
    }

    Ok(())
}

pub fn diagnose_binary() -> Result<String> {
    add_app_log("Starting RustFS binary diagnosis...".to_string());
    let binary_path = get_binary_path()?;
    ensure_executable(&binary_path)?;

    add_app_log(format!(
        "Testing binary with --help: {}",
        binary_path.display()
    ));
    let mut cmd = Command::new(&binary_path);
    cmd.arg("--help");
    apply_no_window(&mut cmd);
    let output = cmd.output().map_err(Error::BinaryExecution)?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    add_app_log(format!(
        "Binary --help stdout (first 200 chars): {}",
        stdout.chars().take(200).collect::<String>()
    ));

    if output.status.success() {
        Ok("RustFS binary appears to be working".to_string())
    } else {
        Err(Error::BinaryFailed(output.status.to_string()))
    }
}

fn explicit_credential(value: Option<&str>, default: &str) -> String {
    value
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .unwrap_or(default)
        .to_string()
}

pub(crate) struct LaunchPlan {
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

fn management_host(config: &RustFsConfig, separate_admin_port: bool) -> Option<&str> {
    let host = config.bind_host();
    if separate_admin_port && !is_loopback_host(host) {
        return Some(crate::config::UNSPECIFIED_HOST);
    }
    (separate_admin_port || config.console_enable).then_some(host)
}

pub(crate) fn build_launch_plan(
    config: &RustFsConfig,
    logs_dir: &Path,
    separate_admin_port: bool,
) -> LaunchPlan {
    let mut args = Vec::new();
    let mut env = vec![
        (
            "RUSTFS_OBS_LOG_DIRECTORY".to_string(),
            logs_dir.to_string_lossy().into_owned(),
        ),
        (
            "RUSTFS_CONSOLE_ENABLE".to_string(),
            config.console_enable.to_string(),
        ),
    ];

    if separate_admin_port {
        args.extend([
            "server".to_string(),
            ADMIN_LEGACY_OPTION.to_string(),
            "false".to_string(),
        ]);
    }

    let address = format_bind_address(config.bind_host(), config.api_port());
    args.push("--address".to_string());
    args.push(address);

    if config.console_enable {
        args.push("--console-enable".to_string());
    }
    if let Some(host) = management_host(config, separate_admin_port) {
        args.push("--console-address".to_string());
        args.push(format_bind_address(host, config.console_port()));
    }

    // Always set both keys. An empty field means the published rustfsadmin
    // pair. Leaving the variable unset would let the launcher's own
    // environment leak a different key into the child process.
    env.push((
        "RUSTFS_ACCESS_KEY".to_string(),
        explicit_credential(
            config.access_key.as_deref(),
            crate::config::DEFAULT_ACCESS_KEY,
        ),
    ));
    env.push((
        "RUSTFS_SECRET_KEY".to_string(),
        explicit_credential(
            config.secret_key.as_deref(),
            crate::config::DEFAULT_SECRET_KEY,
        ),
    ));

    args.push("--".to_string());
    args.push(config.data_path.clone());

    LaunchPlan { args, env }
}

#[derive(Debug)]
pub(crate) struct LaunchOutcome {
    pub message: String,
    pub management_host: Option<String>,
}

pub(crate) fn launch(config: RustFsConfig) -> Result<LaunchOutcome> {
    add_app_log("Launch command received".to_string());
    add_app_log(format!(
        "Config: data_path={}, port={:?}, host={:?}",
        config.data_path, config.port, config.host
    ));

    crate::network::validate_bind_host(config.bind_host()).map_err(Error::InvalidHost)?;
    let data_path = resolve_data_path(&config.data_path)?;
    if config.console_enable && config.api_port() == config.console_port() {
        return Err(Error::PortConflict);
    }
    let mut config = config;
    config.data_path = data_path.to_string_lossy().into_owned();

    let expected_stop = stop_generation();
    if is_rustfs_process_running() {
        return Err(Error::AlreadyRunning);
    }

    let api_port = config.api_port();
    let console_port = config.console_port();

    if !is_port_available(config.bind_host(), api_port) {
        return Err(Error::PortInUse(api_port));
    }
    let binary_path = launch_binary(&config)?;
    ensure_executable(&binary_path)?;
    let separate_admin_port = supports_separate_admin_port(&binary_path)?;
    let management_host = management_host(&config, separate_admin_port);
    if let Some(host) = management_host {
        if api_port == console_port {
            return Err(Error::PortConflict);
        }
        if !is_port_available(host, console_port) {
            return Err(Error::PortInUse(console_port));
        }
    }

    let logs_dir = logs_dir_for_data_path(&data_path);
    add_app_log(format!(
        "Creating logs directory at: {}",
        logs_dir.display()
    ));
    std::fs::create_dir_all(&logs_dir).map_err(|error| {
        Error::Io(std::io::Error::new(
            error.kind(),
            format!(
                "could not create the log directory {}: {error}. Choose a data folder whose parent directory is writable",
                logs_dir.display()
            ),
        ))
    })?;

    let plan = build_launch_plan(&config, &logs_dir, separate_admin_port);
    let mut cmd = Command::new(&binary_path);
    for (key, value) in &plan.env {
        cmd.env(key, value);
    }
    cmd.args(&plan.args);
    apply_no_window(&mut cmd);

    add_app_log(format!(
        "Spawning RustFS: binary={}, args={}, env_keys={}, access_key_set={}, secret_key_set={}",
        binary_path.display(),
        plan.args.join(" "),
        plan.env
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>()
            .join(","),
        config.access_key.is_some(),
        config.secret_key.is_some()
    ));

    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(Error::BinaryExecution)?;

    let pid = child.id();
    add_app_log(format!("RustFS launched successfully with PID: {pid}"));
    add_rustfs_log("RustFS process started, capturing output...".to_string());

    if let Some(stdout) = child.stdout.take() {
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(|line| line.ok()) {
                if line.is_empty() {
                    continue;
                }
                add_rustfs_log(format!("[STDOUT] {line}"));
            }
        });
    }

    if let Some(stderr) = child.stderr.take() {
        thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(|line| line.ok()) {
                if line.is_empty() {
                    continue;
                }
                add_rustfs_log(format!("[STDERR] {line}"));
            }
        });
    }

    let deadline = Instant::now() + EARLY_EXIT_WAIT;
    while Instant::now() < deadline {
        if stop_generation() != expected_stop {
            kill_unregistered_child(&mut child);
            return Err(Error::Io(std::io::Error::new(
                std::io::ErrorKind::Interrupted,
                "RustFS launch canceled because stop was requested",
            )));
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                return Err(Error::BinaryFailed(status.to_string()));
            }
            Ok(None) => thread::sleep(Duration::from_millis(50)),
            Err(err) => {
                kill_unregistered_child(&mut child);
                return Err(Error::BinaryExecution(err));
            }
        }
    }

    if !register_rustfs_process(child, expected_stop) {
        return Err(Error::Io(std::io::Error::new(
            std::io::ErrorKind::Interrupted,
            "RustFS launch canceled because stop was requested",
        )));
    }
    Ok(LaunchOutcome {
        message: format!("RustFS launched with PID: {pid}"),
        management_host: management_host.map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::RustFsConfig;
    use std::fs;
    use std::net::TcpListener;
    use std::path::PathBuf;

    #[test]
    fn rejects_flag_like_data_paths() {
        assert!(matches!(
            validate_data_path(""),
            Err(Error::DataPathRequired)
        ));
        assert!(matches!(
            validate_data_path("--help"),
            Err(Error::InvalidDataPath(_))
        ));
        assert!(validate_data_path("/tmp/rustfs-data").is_ok());

        assert!(is_windows_drive_relative("C:"));
        assert!(is_windows_drive_relative("C:rustfs-data"));
        assert!(is_windows_drive_relative(r"d:sub\dir"));
        assert!(!is_windows_drive_relative(r"C:\"));
        assert!(!is_windows_drive_relative(r"C:\rustfs-data"));
        assert!(!is_windows_drive_relative("C:/rustfs-data"));
        assert!(!is_windows_drive_relative(r"\\server\share\data"));
        assert!(!is_windows_drive_relative("/tmp/rustfs-data"));
    }

    #[test]
    fn strips_one_pair_of_quotes_around_a_pasted_data_path() {
        assert_eq!(
            validate_data_path(r#""C:\Users\kaiwe\AppData\Local\Temp\some-existing-dir""#).unwrap(),
            r"C:\Users\kaiwe\AppData\Local\Temp\some-existing-dir"
        );
        // A path with spaces keeps the closing quote as the wrapper, not as a name.
        assert_eq!(
            validate_data_path(r#""C:\Users\kaiwe\My Data""#).unwrap(),
            r"C:\Users\kaiwe\My Data"
        );
        assert_eq!(
            validate_data_path(r"'C:\Users\kaiwe\My Data'").unwrap(),
            r"C:\Users\kaiwe\My Data"
        );
        // Spaces sit around the quotes, and a trailing separator inside them stays.
        assert_eq!(
            validate_data_path("  \"C:\\Users\\kaiwe\\My Data\\\"  ").unwrap(),
            r"C:\Users\kaiwe\My Data\"
        );
        assert_eq!(
            validate_data_path("\t'C:\\Users\\kaiwe\\My Data'\n").unwrap(),
            r"C:\Users\kaiwe\My Data"
        );
        assert_eq!(
            validate_data_path(r#""  C:\Users\kaiwe\My Data  ""#).unwrap(),
            r"C:\Users\kaiwe\My Data"
        );

        // One pair only. A second pair, an unmatched quote, or a quote in the
        // middle is left for the existing path rules.
        assert_eq!(validate_data_path(r#""'C:\data'""#).unwrap(), r"'C:\data'");
        assert_eq!(
            validate_data_path(r#""C:\only-open"#).unwrap(),
            r#""C:\only-open"#
        );
        assert_eq!(
            validate_data_path(r#"C:\only-close""#).unwrap(),
            r#"C:\only-close""#
        );
        assert_eq!(
            validate_data_path(r#"C:\mid"dle"#).unwrap(),
            r#"C:\mid"dle"#
        );

        assert_eq!(validate_data_path("..").unwrap(), "..");
        assert_eq!(validate_data_path(r#""..""#).unwrap(), "..");
        assert_eq!(
            validate_data_path(r"..\relative\data").unwrap(),
            r"..\relative\data"
        );
        assert_eq!(
            validate_data_path(r#""..\relative\data""#).unwrap(),
            r"..\relative\data"
        );
        assert_eq!(
            validate_data_path("relative/data").unwrap(),
            "relative/data"
        );
        assert_eq!(validate_data_path(r"C:\data\").unwrap(), r"C:\data\");
        assert_eq!(validate_data_path(r#""C:\data\""#).unwrap(), r"C:\data\");
        assert_eq!(validate_data_path("/tmp/data/").unwrap(), "/tmp/data/");
        assert_eq!(validate_data_path(r#""/tmp/data/""#).unwrap(), "/tmp/data/");
        assert_eq!(validate_data_path(r"C:\data/").unwrap(), r"C:\data/");

        assert!(matches!(
            validate_data_path("-data"),
            Err(Error::InvalidDataPath(_))
        ));
        assert!(matches!(
            validate_data_path("--help"),
            Err(Error::InvalidDataPath(_))
        ));
        assert!(matches!(
            validate_data_path(r#""-data""#),
            Err(Error::InvalidDataPath(message)) if message.contains("must not start with '-'")
        ));
        assert!(matches!(
            validate_data_path("\"\""),
            Err(Error::DataPathRequired)
        ));
        assert!(matches!(
            validate_data_path("''"),
            Err(Error::DataPathRequired)
        ));
        assert!(matches!(
            validate_data_path("  \"   \"  "),
            Err(Error::DataPathRequired)
        ));
    }

    #[test]
    fn quoted_existing_directory_is_not_reported_missing() {
        let dir = tempfile::tempdir().unwrap();
        let existing = dir.path().join("some dir");
        fs::create_dir(&existing).unwrap();
        let display = existing.display().to_string();

        let quoted_forms = [
            format!("\"{display}\""),
            format!("'{display}'"),
            format!("  \"{display}\"  "),
            format!("\t'{display}'\n"),
            format!("\"  {display}  \""),
            format!("\"{display}/\""),
        ];
        for quoted in &quoted_forms {
            let missing = missing_directories_for_data_path(quoted).unwrap();
            assert!(
                missing.is_empty(),
                "{quoted:?} should not be reported missing, got {missing:?}"
            );
            assert_eq!(resolve_data_path(quoted).unwrap(), existing);
        }

        let config = RustFsConfig {
            data_path: format!("\"{display}\""),
            ..RustFsConfig::default()
        };
        assert!(check_missing_data_directories(&config).unwrap().is_empty());
    }

    #[test]
    fn quoted_missing_directory_is_listed_without_quotes_until_confirmed() {
        let dir = tempfile::tempdir().unwrap();
        let parent = dir.path().join("new parent");
        let leaf = parent.join("data");
        let quoted = format!("\"{}\"", leaf.display());

        let listed = missing_directories_for_data_path(&quoted).unwrap();
        assert_eq!(listed, vec![parent.clone(), leaf.clone()]);
        assert!(
            listed.iter().all(|path| {
                let text = path.to_string_lossy();
                !text.contains('"') && !text.contains('\'')
            }),
            "listed paths must not keep the paste quotes: {listed:?}"
        );
        assert!(
            !parent.exists(),
            "checking a quoted path must not create it"
        );

        let single = format!(" '{}'", leaf.display());
        let config = RustFsConfig {
            data_path: single,
            ..RustFsConfig::default()
        };
        assert_eq!(
            check_missing_data_directories(&config).unwrap(),
            vec![
                parent.to_string_lossy().into_owned(),
                leaf.to_string_lossy().into_owned(),
            ]
        );
        assert!(!parent.exists(), "cancel still creates nothing");

        let created = create_data_directory(&quoted).unwrap();
        assert_eq!(created, leaf);
        assert!(leaf.is_dir());
        assert!(missing_directories_for_data_path(&quoted)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn rejects_a_file_as_the_data_path() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("not-a-directory");
        fs::write(&file, b"data").unwrap();

        assert!(matches!(
            resolve_data_path(file.to_str().unwrap()),
            Err(Error::DataPathNotDirectory(path)) if path == file.to_string_lossy()
        ));
    }

    #[test]
    fn missing_directories_lists_missing_ancestors_parent_first_without_creating_them() {
        let dir = tempfile::tempdir().unwrap();
        let existing = dir.path();
        assert!(
            missing_directories_for_data_path(existing.to_str().unwrap())
                .unwrap()
                .is_empty()
        );

        let leaf = existing.join("new-data");
        assert_eq!(
            missing_directories_for_data_path(leaf.to_str().unwrap()).unwrap(),
            vec![leaf.clone()]
        );
        assert!(!leaf.exists(), "checking missing dirs must not create them");

        let nested = existing.join("a").join("b").join("c");
        let with_trailing_sep = format!("{}{}", nested.display(), std::path::MAIN_SEPARATOR);
        assert_eq!(
            missing_directories_for_data_path(&with_trailing_sep).unwrap(),
            vec![
                existing.join("a"),
                existing.join("a").join("b"),
                nested.clone(),
            ]
        );
        assert!(!existing.join("a").exists());
    }

    #[test]
    fn missing_directories_rejects_file_or_file_ancestor() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("blocking-file");
        fs::write(&file, b"data").unwrap();

        assert!(matches!(
            missing_directories_for_data_path(file.to_str().unwrap()),
            Err(Error::DataPathNotDirectory(path)) if path == file.to_string_lossy()
        ));

        let child_under_file = file.join("nested").join("data");
        assert!(matches!(
            missing_directories_for_data_path(child_under_file.to_str().unwrap()),
            Err(Error::DataPathNotDirectory(path)) if path == file.to_string_lossy()
        ));
    }

    #[cfg(unix)]
    #[test]
    fn missing_directories_rejects_broken_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let broken = dir.path().join("broken-link");
        std::os::unix::fs::symlink(dir.path().join("does-not-exist"), &broken).unwrap();

        assert!(matches!(
            missing_directories_for_data_path(broken.to_str().unwrap()),
            Err(Error::DataPathNotDirectory(path)) if path == broken.to_string_lossy()
        ));
    }

    #[test]
    fn check_missing_data_directories_validates_host_and_ports_before_prompting() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing-data");

        let bad_host = RustFsConfig {
            data_path: missing.to_string_lossy().into_owned(),
            host: Some("127.0.0.1/bad".into()),
            ..RustFsConfig::default()
        };
        assert!(matches!(
            check_missing_data_directories(&bad_host),
            Err(Error::InvalidHost(_))
        ));

        let port_conflict = RustFsConfig {
            data_path: missing.to_string_lossy().into_owned(),
            port: Some(9000),
            console_port: Some(9000),
            console_enable: true,
            ..RustFsConfig::default()
        };
        assert!(matches!(
            check_missing_data_directories(&port_conflict),
            Err(Error::PortConflict)
        ));

        let valid = RustFsConfig {
            data_path: missing.to_string_lossy().into_owned(),
            ..RustFsConfig::default()
        };
        assert_eq!(
            check_missing_data_directories(&valid).unwrap(),
            vec![missing.to_string_lossy().into_owned()]
        );
        assert!(!missing.exists());
    }

    #[test]
    fn create_data_directory_creates_nested_folder_and_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("level1").join("level2");
        assert!(!nested.exists());

        let created = create_data_directory(nested.to_str().unwrap()).unwrap();
        assert_eq!(created, nested);
        assert!(nested.is_dir());

        // Calling again when it already exists succeeds without error.
        let again = create_data_directory(nested.to_str().unwrap()).unwrap();
        assert_eq!(again, nested);
    }

    #[test]
    fn create_data_directory_rejects_flag_like_paths_and_existing_files() {
        assert!(matches!(
            create_data_directory("--help"),
            Err(Error::InvalidDataPath(_))
        ));

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("not-a-dir");
        fs::write(&file, b"x").unwrap();
        assert!(matches!(
            create_data_directory(file.to_str().unwrap()),
            Err(Error::DataPathNotDirectory(_))
        ));
    }

    #[test]
    fn missing_dir_must_be_confirmed_and_created_before_launch_succeeds() {
        let _guard = crate::state::lock_process_for_test();
        crate::state::terminate_rustfs_process();

        let dir = tempfile::tempdir().unwrap();
        let data_dir = dir.path().join("new-parent").join("rustfs-data");
        let stub = create_sleep_stub(dir.path(), false);
        let port = {
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            listener.local_addr().unwrap().port()
        };

        let config = RustFsConfig {
            binary_path: Some(stub.to_string_lossy().into_owned()),
            data_path: data_dir.to_string_lossy().into_owned(),
            host: Some("127.0.0.1".into()),
            port: Some(port),
            console_enable: false,
            ..RustFsConfig::default()
        };

        // 1. Preflight lists both missing folders without creating them.
        let missing = check_missing_data_directories(&config).unwrap();
        assert_eq!(
            missing,
            vec![
                dir.path().join("new-parent").to_string_lossy().into_owned(),
                data_dir.to_string_lossy().into_owned(),
            ]
        );
        assert!(!dir.path().join("new-parent").exists());

        // 2. Launching without confirming creation is still rejected and creates nothing.
        assert!(matches!(
            launch(config.clone()),
            Err(Error::DataPathNotExist(_))
        ));
        assert!(!dir.path().join("new-parent").exists());

        // 3. After confirmation creates the directory, launch succeeds.
        create_data_directory(&config.data_path).unwrap();
        assert!(data_dir.is_dir());
        assert!(check_missing_data_directories(&config).unwrap().is_empty());

        let result = launch(config);
        crate::state::terminate_rustfs_process();
        assert!(
            result.is_ok(),
            "expected launch after directory creation to succeed: {result:?}"
        );
    }

    #[test]
    fn places_logs_inside_volume_when_parent_is_root() {
        let unix_root_child = PathBuf::from("/data");
        assert_eq!(
            logs_dir_for_data_path(&unix_root_child),
            PathBuf::from("/data/logs")
        );

        let nested = PathBuf::from("/home/user/rustfs/data");
        assert_eq!(
            logs_dir_for_data_path(&nested),
            PathBuf::from("/home/user/rustfs/logs")
        );

        let trailing_dot = PathBuf::from("/home/user/rustfs/data/.");
        assert_eq!(
            logs_dir_for_data_path(&trailing_dot),
            PathBuf::from("/home/user/rustfs/logs"),
            "trailing '/.' must not place logs inside the S3 data directory"
        );
    }

    #[test]
    fn includes_windows_and_macos_resource_candidates() {
        let exe_dir = PathBuf::from("/Applications/RustFS Launcher.app/Contents/MacOS");
        let resource_dir = PathBuf::from("/Applications/RustFS Launcher.app/Contents/Resources");
        let candidates = binary_candidates(
            &exe_dir,
            None,
            None,
            Some(&resource_dir),
            "rustfs-macos-aarch64",
        );

        assert!(candidates
            .iter()
            .any(|path| path.ends_with("Contents/Resources/binaries/rustfs-macos-aarch64")));

        let win_exe = PathBuf::from(r"C:\Program Files\RustFS Launcher");
        let win_resource = win_exe.join("resources");
        let win_candidates = binary_candidates(
            &win_exe,
            None,
            None,
            Some(&win_resource),
            "rustfs-windows-x86_64.exe",
        );
        assert!(win_candidates.iter().any(|path| path
            .to_string_lossy()
            .contains(r"resources\binaries\rustfs-windows-x86_64.exe")
            || path
                .to_string_lossy()
                .contains("resources/binaries/rustfs-windows-x86_64.exe")));
    }

    #[test]
    fn bundled_search_ignores_the_working_directory_unless_it_is_passed_in() {
        let exe_dir = PathBuf::from("/Applications/RustFS Launcher.app/Contents/MacOS");
        let candidates = binary_candidates(&exe_dir, None, None, None, "rustfs-macos-aarch64");
        assert!(candidates.iter().all(|path| path.starts_with(&exe_dir)));
        assert!(candidates
            .iter()
            .all(|path| !path.ends_with("src-tauri/binaries/rustfs-macos-aarch64")));

        let (cwd, env_dir) = unbundled_search_dirs(false);
        assert!(cwd.is_none());
        assert!(env_dir.is_none());
    }

    #[test]
    fn resolve_runtime_binary_prefers_an_installed_file() {
        let dir = tempfile::tempdir().unwrap();
        let installed = dir.path().join("installed");
        let bundled = dir.path().join("binaries").join("rustfs-macos-aarch64");
        std::fs::create_dir_all(bundled.parent().unwrap()).unwrap();
        std::fs::write(&installed, b"new").unwrap();
        std::fs::write(&bundled, b"old").unwrap();

        let resolved = resolve_runtime_binary(
            Some(installed.clone()),
            dir.path(),
            None,
            None,
            None,
            "rustfs-macos-aarch64",
        )
        .unwrap();
        assert_eq!(resolved, installed);

        let missing_install = dir.path().join("gone");
        let fallback = resolve_runtime_binary(
            Some(missing_install),
            dir.path(),
            None,
            None,
            None,
            "rustfs-macos-aarch64",
        )
        .unwrap();
        assert_eq!(fallback, bundled);
    }

    #[test]
    fn resolve_runtime_binary_reports_the_first_candidate_when_missing() {
        let dir = tempfile::tempdir().unwrap();
        let error = resolve_runtime_binary(
            None,
            dir.path(),
            None,
            None,
            None,
            "rustfs-windows-x86_64.exe",
        )
        .unwrap_err();
        assert!(matches!(error, Error::BinaryNotFound(_)));
        assert!(error.to_string().contains("rustfs-windows-x86_64.exe"));
    }

    #[test]
    fn credentials_go_to_env_not_argv() {
        let config = RustFsConfig {
            data_path: "/tmp/data".into(),
            access_key: Some("ak-secret".into()),
            secret_key: Some("sk-secret".into()),
            console_enable: true,
            ..RustFsConfig::default()
        };
        let plan = build_launch_plan(&config, Path::new("/tmp/logs"), false);

        assert!(plan.args.iter().any(|arg| arg == "--"));
        assert!(plan.args.contains(&"/tmp/data".to_string()));
        assert!(!plan.args.iter().any(|arg| arg.contains("ak-secret")));
        assert!(!plan.args.iter().any(|arg| arg.contains("sk-secret")));
        assert!(plan
            .env
            .iter()
            .any(|(key, value)| key == "RUSTFS_ACCESS_KEY" && value == "ak-secret"));
        assert!(plan
            .env
            .iter()
            .any(|(key, value)| key == "RUSTFS_SECRET_KEY" && value == "sk-secret"));
        assert!(plan.args.contains(&"--console-enable".to_string()));
        assert!(plan
            .env
            .iter()
            .any(|(key, value)| key == "RUSTFS_CONSOLE_ENABLE" && value == "true"));
    }

    #[test]
    fn disabled_console_is_explicit_in_the_environment() {
        let config = RustFsConfig {
            data_path: "/tmp/data".into(),
            console_enable: false,
            ..RustFsConfig::default()
        };
        let plan = build_launch_plan(&config, Path::new("/tmp/logs"), false);

        assert!(!plan.args.iter().any(|arg| arg == "--console-enable"));
        assert!(!plan.args.iter().any(|arg| arg == "--console-address"));
        assert!(plan
            .env
            .iter()
            .any(|(key, value)| key == "RUSTFS_CONSOLE_ENABLE" && value == "false"));
    }

    #[test]
    fn modern_binary_binds_management_with_console_off() {
        let mut config = RustFsConfig {
            data_path: "/tmp/data".into(),
            console_port: Some(9123),
            console_enable: false,
            ..RustFsConfig::default()
        };
        let plan = build_launch_plan(&config, Path::new("/tmp/logs"), true);
        assert_eq!(plan.args[..3], ["server", ADMIN_LEGACY_OPTION, "false"]);
        assert!(plan
            .args
            .windows(2)
            .any(|args| args == ["--address", "0.0.0.0:9000"]));
        assert!(plan
            .args
            .windows(2)
            .any(|args| args == ["--console-address", "127.0.0.1:9123"]));
        assert!(!plan.args.iter().any(|arg| arg == "--console-enable"));

        config.host = Some("[::1]".into());
        let plan = build_launch_plan(&config, Path::new("/tmp/logs"), true);
        assert!(plan
            .args
            .windows(2)
            .any(|args| args == ["--console-address", "[::1]:9123"]));
    }

    #[test]
    fn empty_credentials_are_published_explicitly() {
        let config = RustFsConfig {
            data_path: "/tmp/data".into(),
            access_key: None,
            secret_key: Some("  ".into()),
            ..RustFsConfig::default()
        };
        let plan = build_launch_plan(&config, Path::new("/tmp/logs"), false);

        assert!(plan
            .env
            .iter()
            .any(|(key, value)| key == "RUSTFS_ACCESS_KEY" && value == "rustfsadmin"));
        assert!(plan
            .env
            .iter()
            .any(|(key, value)| key == "RUSTFS_SECRET_KEY" && value == "rustfsadmin"));
    }

    #[cfg(unix)]
    #[test]
    fn making_a_binary_executable_preserves_other_permission_bits() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let binary = dir.path().join("rustfs");
        fs::write(&binary, b"binary").unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o640)).unwrap();

        ensure_executable(&binary).unwrap();

        let mode = fs::metadata(&binary).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o740);
    }

    #[test]
    fn rejects_a_directory_as_the_binary_path() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            ensure_executable(dir.path()),
            Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::InvalidInput
        ));
    }

    #[test]
    fn launch_accepts_published_credentials_on_every_interface() {
        let dir = tempfile::tempdir().unwrap();
        let defaults = RustFsConfig {
            data_path: dir.path().to_string_lossy().into_owned(),
            host: Some("0.0.0.0".into()),
            access_key: Some("rustfsadmin".into()),
            secret_key: Some("rustfsadmin".into()),
            ..RustFsConfig::default()
        };
        assert!(validate_config_for_launch(&defaults).is_ok());
        assert!(defaults.console_enable);

        let cleared = RustFsConfig {
            access_key: None,
            secret_key: None,
            ..defaults.clone()
        };
        assert!(validate_config_for_launch(&cleared).is_ok());

        let loopback = RustFsConfig {
            host: Some("localhost".into()),
            ..defaults
        };
        assert!(validate_config_for_launch(&loopback).is_ok());
    }

    #[test]
    fn launch_rejects_hosts_that_cannot_be_bound_or_opened() {
        let dir = tempfile::tempdir().unwrap();
        let config = RustFsConfig {
            data_path: dir.path().to_string_lossy().into_owned(),
            host: Some("127.0.0.1\n--help".into()),
            ..RustFsConfig::default()
        };
        assert!(matches!(
            launch(config),
            Err(Error::InvalidHost(host)) if host.contains("127.0.0.1")
        ));
    }

    #[test]
    fn launch_rejects_empty_and_conflicting_ports() {
        let empty = RustFsConfig {
            data_path: String::new(),
            ..RustFsConfig::default()
        };
        assert!(matches!(launch(empty), Err(Error::DataPathRequired)));

        let dir = tempfile::tempdir().unwrap();
        let conflict = RustFsConfig {
            data_path: dir.path().to_string_lossy().into_owned(),
            port: Some(9000),
            console_port: Some(9000),
            console_enable: true,
            ..RustFsConfig::default()
        };
        assert!(matches!(launch(conflict), Err(Error::PortConflict)));
    }

    fn create_sleep_stub(dir: &Path, separate_admin_port: bool) -> PathBuf {
        let src = dir.join("stub.rs");
        fs::write(
            &src,
            r#"
                fn main() {
                    let args: Vec<_> = std::env::args().skip(1).collect();
                    if args == ["server", "--help"] {
                        if cfg!(separate_admin_port) {
                            println!("      --admin-legacy-on-s3 <ADMIN_LEGACY_ON_S3>");
                        }
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_secs(20));
                }
            "#,
        )
        .unwrap();
        let exe = dir.join(format!("stub{}", std::env::consts::EXE_SUFFIX));
        let mut command = Command::new("rustc");
        if separate_admin_port {
            command.args(["--cfg", "separate_admin_port"]);
        }
        let status = command
            .arg(&src)
            .arg("-o")
            .arg(&exe)
            .status()
            .expect("rustc should be available to build the process stub");
        assert!(
            status.success(),
            "failed to compile process stub with rustc"
        );
        exe
    }

    #[test]
    fn modern_binary_rejects_conflicting_or_occupied_management_port_with_ui_off() {
        let _guard = crate::state::lock_process_for_test();
        let dir = tempfile::tempdir().unwrap();
        let stub = create_sleep_stub(dir.path(), true);
        let api = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let management = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let api_port = api.local_addr().unwrap().port();
        let management_port = management.local_addr().unwrap().port();
        drop(api);

        let mut config = RustFsConfig {
            binary_path: Some(stub.to_string_lossy().into_owned()),
            data_path: dir.path().to_string_lossy().into_owned(),
            port: Some(api_port),
            console_port: Some(api_port),
            console_enable: false,
            ..RustFsConfig::default()
        };
        assert!(matches!(
            check_missing_data_directories(&config),
            Err(Error::PortConflict)
        ));
        assert!(matches!(launch(config.clone()), Err(Error::PortConflict)));

        config.console_port = Some(management_port);
        assert!(matches!(launch(config), Err(Error::PortInUse(port)) if port == management_port));
    }

    #[test]
    fn launch_and_terminate_stub_binary() {
        let _guard = crate::state::lock_process_for_test();
        crate::state::terminate_rustfs_process();

        let dir = tempfile::tempdir().unwrap();
        let data_dir = dir.path().join("data");
        fs::create_dir(&data_dir).unwrap();
        let stub = create_sleep_stub(dir.path(), false);
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);

        let config = RustFsConfig {
            binary_path: Some(stub.to_string_lossy().into_owned()),
            data_path: data_dir.to_string_lossy().into_owned(),
            port: Some(port),
            console_port: Some(port),
            console_enable: false,
            host: Some("127.0.0.1".into()),
            ..RustFsConfig::default()
        };

        launch(config).expect("stub process should launch");
        assert!(is_rustfs_process_running());
        crate::state::terminate_rustfs_process();
        assert!(!is_rustfs_process_running());
    }
    #[test]
    fn stop_during_startup_window_cancels_launch_and_leaves_no_orphan_process() {
        let _guard = crate::state::lock_process_for_test();
        crate::state::terminate_rustfs_process();

        let dir = tempfile::tempdir().unwrap();
        let data_dir = dir.path().join("data");
        fs::create_dir_all(&data_dir).unwrap();
        let stub = create_sleep_stub(dir.path(), false);
        let port = {
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            listener.local_addr().unwrap().port()
        };

        let config = RustFsConfig {
            binary_path: Some(stub.to_string_lossy().into_owned()),
            data_path: data_dir.to_string_lossy().into_owned(),
            host: Some("127.0.0.1".into()),
            port: Some(port),
            console_enable: false,
            ..RustFsConfig::default()
        };

        let stopper = thread::spawn(|| {
            // Trigger stop right inside EARLY_EXIT_WAIT (400ms).
            thread::sleep(Duration::from_millis(120));
            crate::state::terminate_rustfs_process();
        });

        let result = launch(config);
        stopper.join().unwrap();

        assert!(
            matches!(result, Err(Error::Io(ref err)) if err.kind() == std::io::ErrorKind::Interrupted),
            "expected launch interrupted by concurrent stop, got: {result:?}"
        );
        assert!(
            !crate::state::is_rustfs_process_running(),
            "concurrent stop must not leave a running child registered"
        );
    }
}
