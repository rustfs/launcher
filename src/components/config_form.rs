use crate::helpers::{
    control_class, external_listener_visible, first_screen_state, primary_action, ControlWeight,
    OperationFailure,
};
use crate::i18n::{use_i18n, Strings};
use crate::types::{RustFsConfig, DEFAULT_API_PORT, DEFAULT_CONSOLE_PORT, DEFAULT_HOST};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use serde_json;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

use std::sync::atomic::{AtomicBool, Ordering};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "dialog"])]
    async fn open(options: JsValue) -> JsValue;
}

/// Kept as a value rather than text so an alert already on screen follows a
/// language switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormError {
    ApiPort,
    ConsolePort,
    PortConflict,
}

impl FormError {
    fn failure(self, t: &Strings) -> OperationFailure {
        let (reason, fix) = match self {
            FormError::ApiPort => (t.api_port_invalid, t.fix_port_number),
            FormError::ConsolePort => (t.console_port_invalid, t.fix_port_number),
            FormError::PortConflict => (t.port_conflict, t.fix_different_ports),
        };
        OperationFailure {
            reason: reason.to_string(),
            fix: fix.to_string(),
        }
    }
}

fn extract_dropped_paths(payload: &JsValue) -> Vec<String> {
    if let Ok(paths) = js_sys::Reflect::get(payload, &"paths".into()) {
        if let Ok(parsed) = serde_wasm_bindgen::from_value::<Vec<String>>(paths) {
            return parsed;
        }
    }

    serde_wasm_bindgen::from_value::<Vec<String>>(payload.clone()).unwrap_or_default()
}

static DRAG_LISTENERS_REGISTERED: AtomicBool = AtomicBool::new(false);

fn parse_port_input(value: &str, error: FormError) -> Result<Option<u16>, FormError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    let Ok(port) = trimmed.parse::<u16>() else {
        return Err(error);
    };

    if port == 0 {
        return Err(error);
    }

    Ok(Some(port))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ValidatedPorts {
    api_port: Option<u16>,
    console_port: Option<u16>,
}

fn evaluate_settings_ports(
    api_input: &str,
    console_input: &str,
    console_enable: bool,
) -> Result<ValidatedPorts, FormError> {
    let api_port = parse_port_input(api_input, FormError::ApiPort)?;
    let console_port = if console_enable {
        parse_port_input(console_input, FormError::ConsolePort)?
    } else {
        parse_port_input(console_input, FormError::ConsolePort)
            .ok()
            .flatten()
    };

    if console_enable {
        let effective_api = api_port.unwrap_or(DEFAULT_API_PORT);
        let effective_console = console_port.unwrap_or(DEFAULT_CONSOLE_PORT);
        if effective_api == effective_console {
            return Err(FormError::PortConflict);
        }
    }

    Ok(ValidatedPorts {
        api_port,
        console_port,
    })
}

/// `Set` writes that port into the saved config. `Keep` leaves the last valid
/// port alone, which is what an illegal or still-empty field must do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SavedPort {
    Keep,
    Set(Option<u16>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PortEdit<'a> {
    api_raw: &'a str,
    console_raw: &'a str,
    console_enable: bool,
    restore_empty_api: bool,
    restore_empty_console: bool,
    saved_api: Option<u16>,
    saved_console: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PortCommit {
    api_draft: String,
    console_draft: String,
    api_port: SavedPort,
    console_port: SavedPort,
    error: Option<FormError>,
}

fn restored_port_draft(
    raw: &str,
    restore_empty: bool,
    saved: Option<u16>,
    default_port: u16,
) -> String {
    if restore_empty && raw.trim().is_empty() {
        saved.unwrap_or(default_port).to_string()
    } else {
        raw.to_string()
    }
}

fn saved_port_for_draft(draft: &str, error: FormError) -> SavedPort {
    if draft.trim().is_empty() {
        return SavedPort::Keep;
    }
    match parse_port_input(draft, error) {
        Ok(port) => SavedPort::Set(port),
        Err(_) => SavedPort::Keep,
    }
}

/// Keep whatever the user typed. An illegal port selects the existing range
/// hint and must not replace the saved port or the visible draft.
fn commit_typed_ports(edit: &PortEdit<'_>) -> PortCommit {
    let api_draft = restored_port_draft(
        edit.api_raw,
        edit.restore_empty_api,
        edit.saved_api,
        DEFAULT_API_PORT,
    );
    let console_draft = restored_port_draft(
        edit.console_raw,
        edit.restore_empty_console,
        edit.saved_console,
        DEFAULT_CONSOLE_PORT,
    );
    let error = evaluate_settings_ports(&api_draft, &console_draft, edit.console_enable).err();
    let api_port = saved_port_for_draft(&api_draft, FormError::ApiPort);
    let console_port = if edit.console_enable {
        saved_port_for_draft(&console_draft, FormError::ConsolePort)
    } else {
        match parse_port_input(&console_draft, FormError::ConsolePort) {
            Ok(Some(port)) => SavedPort::Set(Some(port)),
            _ => SavedPort::Keep,
        }
    };

    PortCommit {
        api_draft,
        console_draft,
        api_port,
        console_port,
        error,
    }
}

fn normalize_credential_input(value: String) -> Option<String> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}

fn mounted_port_value(node: NodeRef<leptos::html::Input>, fallback: String) -> String {
    node.get_untracked()
        .map(|element| element.value())
        .unwrap_or(fallback)
}

#[component]
pub fn ConfigForm(
    #[prop(into)] config: Signal<RustFsConfig>,
    #[prop(into)] set_config: WriteSignal<RustFsConfig>,
    #[prop(into)] is_running: Signal<bool>,
    #[prop(into)] can_stop: Signal<bool>,
    #[prop(into)] action_busy: Signal<bool>,
    #[prop(into)] on_launch: Callback<SubmitEvent>,
    #[prop(into)] clear_action_failure: Callback<()>,
    #[prop(into)] dismiss_external_listener: Callback<()>,
    #[prop(into)] external_listener_dismissed: Signal<bool>,
    #[prop(into)] settings_open: Signal<bool>,
    #[prop(into)] set_settings_open: WriteSignal<bool>,
    #[prop(into)] on_dismiss_settings: Callback<()>,
    #[prop(into)] admin_open: Signal<bool>,
    #[prop(into)] on_dismiss_admin: Callback<()>,
    #[prop(into)] settings_updates: ViewFn,
    host_input_ref: NodeRef<leptos::html::Input>,
    access_key_input_ref: NodeRef<leptos::html::Input>,
) -> impl IntoView {
    let i18n = use_i18n();
    let (is_drag_over, set_is_drag_over) = signal(false);
    let (settings_error, set_settings_error) = signal(Option::<FormError>::None);
    let (port_input, set_port_input) = signal(
        config
            .get_untracked()
            .port
            .map(|p| p.to_string())
            .unwrap_or_default(),
    );
    let (console_port_input, set_console_port_input) = signal(
        config
            .get_untracked()
            .console_port
            .map(|p| p.to_string())
            .unwrap_or_default(),
    );
    // The port fields are uncontrolled. `prop:value` assigns the DOM property on
    // every signal refresh and puts the last saved port back over text that
    // UI Automation or the user just entered, so the range hint never appears.
    let api_port_ref = NodeRef::<leptos::html::Input>::new();
    let console_port_ref = NodeRef::<leptos::html::Input>::new();

    // Edit, browse, and drop share one write so every path change clears both
    // the red alert and the grey external-listener sentence.
    let apply_data_path = Callback::new(move |path: String| {
        clear_action_failure.run(());
        dismiss_external_listener.run(());
        set_config.update(|c| c.data_path = path);
    });

    let read_api = move || mounted_port_value(api_port_ref, port_input.get_untracked());
    let read_console =
        move || mounted_port_value(console_port_ref, console_port_input.get_untracked());

    let apply_port_text = move |api_raw: String,
                                console_raw: String,
                                restore_empty_api: bool,
                                restore_empty_console: bool|
          -> Option<FormError> {
        let current = config.get_untracked();
        let commit = commit_typed_ports(&PortEdit {
            api_raw: &api_raw,
            console_raw: &console_raw,
            console_enable: current.console_enable,
            restore_empty_api,
            restore_empty_console,
            saved_api: current.port,
            saved_console: current.console_port,
        });
        if port_input.get_untracked() != commit.api_draft {
            set_port_input.set(commit.api_draft.clone());
        }
        if console_port_input.get_untracked() != commit.console_draft {
            set_console_port_input.set(commit.console_draft.clone());
        }
        if settings_error.get_untracked() != commit.error {
            set_settings_error.set(commit.error);
        }
        let api_changed = matches!(commit.api_port, SavedPort::Set(port) if current.port != port);
        let console_changed =
            matches!(commit.console_port, SavedPort::Set(port) if current.console_port != port);
        if api_changed || console_changed {
            let api_port = commit.api_port;
            let console_port = commit.console_port;
            set_config.update(|c| {
                if let SavedPort::Set(port) = api_port {
                    c.port = port;
                }
                if let SavedPort::Set(port) = console_port {
                    c.console_port = port;
                }
            });
        }
        // Only an empty blur writes the field. Illegal text stays as typed.
        if restore_empty_api && commit.api_draft != api_raw {
            if let Some(element) = api_port_ref.get_untracked() {
                element.set_value(&commit.api_draft);
            }
        }
        if restore_empty_console && commit.console_draft != console_raw {
            if let Some(element) = console_port_ref.get_untracked() {
                element.set_value(&commit.console_draft);
            }
        }
        commit.error
    };

    Effect::new(move |_| {
        if DRAG_LISTENERS_REGISTERED.swap(true, Ordering::SeqCst) {
            return;
        }

        spawn_local(async move {
            if let Some(window) = web_sys::window() {
                if let Ok(tauri) = js_sys::Reflect::get(&window, &"__TAURI__".into()) {
                    if let Ok(event) = js_sys::Reflect::get(&tauri, &"event".into()) {
                        if let Ok(listen) = js_sys::Reflect::get(&event, &"listen".into()) {
                            let listen_fn = js_sys::Function::from(listen);

                            let drop_handler = Closure::wrap(Box::new(move |event: JsValue| {
                                set_is_drag_over.set(false);

                                if primary_action(
                                    can_stop.get_untracked(),
                                    action_busy.get_untracked(),
                                    false,
                                )
                                .lock_form
                                {
                                    return;
                                }

                                if let Ok(payload) = js_sys::Reflect::get(&event, &"payload".into())
                                {
                                    if let Some(first_path) =
                                        extract_dropped_paths(&payload).into_iter().next()
                                    {
                                        apply_data_path.run(first_path);
                                    }
                                }
                            })
                                as Box<dyn FnMut(JsValue)>);

                            let hover_handler = Closure::wrap(Box::new(move |_: JsValue| {
                                if !primary_action(
                                    can_stop.get_untracked(),
                                    action_busy.get_untracked(),
                                    false,
                                )
                                .lock_form
                                {
                                    set_is_drag_over.set(true);
                                }
                            })
                                as Box<dyn FnMut(JsValue)>);

                            let cancel_handler = Closure::wrap(Box::new(move |_: JsValue| {
                                set_is_drag_over.set(false);
                            })
                                as Box<dyn FnMut(JsValue)>);

                            for event_name in ["tauri://drag-drop", "tauri://file-drop"] {
                                let _ = listen_fn.call2(
                                    &event,
                                    &event_name.into(),
                                    drop_handler.as_ref().unchecked_ref(),
                                );
                            }
                            for event_name in [
                                "tauri://drag-over",
                                "tauri://drag-enter",
                                "tauri://file-drop-hover",
                            ] {
                                let _ = listen_fn.call2(
                                    &event,
                                    &event_name.into(),
                                    hover_handler.as_ref().unchecked_ref(),
                                );
                            }
                            for event_name in ["tauri://drag-leave", "tauri://file-drop-cancelled"]
                            {
                                let _ = listen_fn.call2(
                                    &event,
                                    &event_name.into(),
                                    cancel_handler.as_ref().unchecked_ref(),
                                );
                            }

                            drop_handler.forget();
                            hover_handler.forget();
                            cancel_handler.forget();
                        }
                    }
                }
            }
        });
    });

    let select_folder = move |_| {
        if primary_action(can_stop.get(), action_busy.get(), false).lock_form {
            return;
        }

        let title = i18n.t_untracked().select_data_dir;
        spawn_local(async move {
            let options = serde_wasm_bindgen::to_value(&serde_json::json!({
                "directory": true,
                "title": title
            }))
            .unwrap();

            if let Some(result) = open(options).await.as_string() {
                if !result.is_empty() {
                    apply_data_path.run(result);
                }
            }
        });
    };

    let handle_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        clear_action_failure.run(());

        let current_config = config.get();
        let path_empty = current_config.data_path.trim().is_empty();
        let action = primary_action(can_stop.get(), action_busy.get(), path_empty);
        if action_busy.get() || action.stops_service || action.disabled {
            return;
        }

        // Read the live DOM value. A controlled property binding can disagree
        // with what UI Automation typed, and launch must not start on the
        // saved default while that text is still illegal.
        let port_error = apply_port_text(read_api(), read_console(), true, true);
        if port_error.is_some() {
            set_settings_open.set(true);
            return;
        }

        on_launch.run(ev);
    };

    let screen = move || {
        first_screen_state(
            can_stop.get(),
            action_busy.get(),
            config.get().data_path.trim().is_empty(),
            false,
            false,
        )
    };

    view! {
        <form class="config-form" on:submit=handle_submit>
            <Show when=move || screen().show_path>
                <div class="form-group">
                    <label for="data-path">
                        {move || i18n.t().data_path}
                        " "
                        <span class="required">"*"</span>
                    </label>
                    <div
                        class="path-input-group"
                        dir="ltr"
                        class:drag-over=move || is_drag_over.get() && !can_stop.get() && !action_busy.get()
                    >
                        <input
                            id="data-path"
                            type="text"
                            dir="ltr"
                            spellcheck="false"
                            autocomplete="off"
                            placeholder=move || i18n.t().data_path_placeholder
                            prop:value=move || config.get().data_path
                            disabled=move || action_busy.get()
                            on:input=move |ev| {
                                apply_data_path.run(event_target_value(&ev));
                            }
                        />
                        <button
                            type="button"
                            class=control_class(ControlWeight::Outline)
                            disabled=move || action_busy.get()
                            on:click=select_folder
                        >
                            {move || i18n.t().browse}
                        </button>
                    </div>
                </div>
            </Show>

            <Show when=move || screen().launch_visible>
                <div class="form-actions">
                    <button
                        type="submit"
                        class=control_class(ControlWeight::Primary)
                        disabled=move || screen().launch_disabled
                    >
                        {move || i18n.t().action_label(screen().launch_label)}
                    </button>
                </div>
            </Show>

            <Show when=move || {
                external_listener_visible(
                    is_running.get(),
                    can_stop.get(),
                    external_listener_dismissed.get(),
                )
            }>
                <p class="field-hint">
                    {move || i18n.t().external_listener}
                </p>
            </Show>
        </form>

        <Show when=move || settings_open.get()>
            <div class="overlay-layer">
                <div class="overlay-backdrop" on:click=move |_| on_dismiss_settings.run(())></div>
                <div
                    class="overlay-panel overlay-panel-settings"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="settings-title"
                >
                    <div class="overlay-heading">
                        <h2 id="settings-title">{move || i18n.t().settings}</h2>
                        <button
                            type="button"
                            class="icon-button"
                            aria-label=move || i18n.t().close_settings
                            on:click=move |_| on_dismiss_settings.run(())
                        >
                            "×"
                        </button>
                    </div>
                    <p class="overlay-note">
                        {move || i18n.t().settings_note}
                    </p>
                    <div class="form-row">
                        <div class="form-group">
                            <label for="host">{move || i18n.t().host}</label>
                            <input
                                id="host"
                                node_ref=host_input_ref
                                type="text"
                                dir="ltr"
                                spellcheck="false"
                                autocomplete="off"
                                placeholder=DEFAULT_HOST
                                prop:value=move || config.get().host.unwrap_or_default()
                                on:input=move |ev| {
                                    let value = event_target_value(&ev);
                                    let host = if value.trim().is_empty() { None } else { Some(value) };
                                    set_config.update(|c| c.host = host);
                                }
                            />
                        </div>
                        <div class="form-group">
                            <label for="port">{move || i18n.t().api_port}</label>
                            <input
                                id="port"
                                node_ref=api_port_ref
                                type="text"
                                inputmode="numeric"
                                dir="ltr"
                                spellcheck="false"
                                autocomplete="off"
                                placeholder="9000"
                                value=port_input.get_untracked()
                                on:input=move |_| {
                                    apply_port_text(read_api(), read_console(), false, false);
                                }
                                on:change=move |_| {
                                    apply_port_text(read_api(), read_console(), false, false);
                                }
                                on:blur=move |_| {
                                    apply_port_text(read_api(), read_console(), true, false);
                                }
                            />
                        </div>
                    </div>
                    <label class="check-row" for="console-enable">
                        <input
                            id="console-enable"
                            type="checkbox"
                            prop:checked=move || config.get().console_enable
                            on:change=move |ev| {
                                let checked = event_target_checked(&ev);
                                set_config.update(|c| {
                                    c.console_enable = checked;
                                    if checked && c.console_port.is_none() {
                                        c.console_port = Some(DEFAULT_CONSOLE_PORT);
                                    }
                                });
                                let api_raw = read_api();
                                let mut console_raw = read_console();
                                if checked && console_raw.trim().is_empty() {
                                    console_raw = config
                                        .get_untracked()
                                        .console_port
                                        .unwrap_or(DEFAULT_CONSOLE_PORT)
                                        .to_string();
                                }
                                apply_port_text(api_raw, console_raw, false, false);
                            }
                        />
                        <span>{move || i18n.t().console}</span>
                    </label>
                    <Show when=move || config.get().console_enable>
                        <div class="form-group">
                            <label for="console-port">{move || i18n.t().console_port}</label>
                            <input
                                id="console-port"
                                node_ref=console_port_ref
                                type="text"
                                inputmode="numeric"
                                dir="ltr"
                                spellcheck="false"
                                autocomplete="off"
                                placeholder="9001"
                                value=console_port_input.get_untracked()
                                on:input=move |_| {
                                    apply_port_text(read_api(), read_console(), false, false);
                                }
                                on:change=move |_| {
                                    apply_port_text(read_api(), read_console(), false, false);
                                }
                                on:blur=move |_| {
                                    apply_port_text(read_api(), read_console(), false, true);
                                }
                            />
                        </div>
                    </Show>
                    {move || {
                        settings_error.get().map(|error| {
                            let failure = error.failure(i18n.t());
                            view! {
                                <div class="alert-error" role="alert">
                                    <p>{failure.reason}</p>
                                    <p>{failure.fix}</p>
                                </div>
                            }
                        })
                    }}
                    {settings_updates.run()}
                </div>
            </div>
        </Show>

        <Show when=move || admin_open.get()>
            <div class="overlay-layer">
                <div class="overlay-backdrop" on:click=move |_| on_dismiss_admin.run(())></div>
                <div
                    class="overlay-panel"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="admin-title"
                >
                    <div class="overlay-heading">
                        <h2 id="admin-title">{move || i18n.t().change_admin}</h2>
                        <button
                            type="button"
                            class="icon-button"
                            aria-label=move || i18n.t().close_change_admin
                            on:click=move |_| on_dismiss_admin.run(())
                        >
                            "×"
                        </button>
                    </div>
                    <p class="overlay-note">
                        {move || i18n.t().admin_note}
                    </p>
                    <div class="form-group">
                        <label for="access-key">{move || i18n.t().access_key}</label>
                        <input
                            id="access-key"
                            node_ref=access_key_input_ref
                            type="text"
                            dir="ltr"
                            spellcheck="false"
                            autocomplete="off"
                            placeholder="rustfsadmin"
                            prop:value=move || config.get().access_key.unwrap_or_default()
                            on:input=move |ev| {
                                let value = event_target_value(&ev);
                                set_config.update(|c| c.access_key = normalize_credential_input(value));
                            }
                        />
                    </div>
                    <div class="form-group">
                        <label for="secret-key">{move || i18n.t().secret_key}</label>
                        <input
                            id="secret-key"
                            type="text"
                            dir="ltr"
                            spellcheck="false"
                            autocomplete="off"
                            placeholder="rustfsadmin"
                            prop:value=move || config.get().secret_key.unwrap_or_default()
                            on:input=move |ev| {
                                let value = event_target_value(&ev);
                                set_config.update(|c| c.secret_key = normalize_credential_input(value));
                            }
                        />
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::{
        commit_typed_ports, evaluate_settings_ports, normalize_credential_input, FormError,
        PortEdit, SavedPort, ValidatedPorts,
    };
    use crate::i18n::ZH;

    #[test]
    fn non_numeric_and_out_of_range_ports_are_rejected_without_falling_back() {
        assert_eq!(
            evaluate_settings_ports("abc", "9001", true),
            Err(FormError::ApiPort)
        );
        assert_eq!(
            evaluate_settings_ports("9000a", "9001", true),
            Err(FormError::ApiPort)
        );
        assert_eq!(
            evaluate_settings_ports("0", "9001", true),
            Err(FormError::ApiPort)
        );
        assert_eq!(
            evaluate_settings_ports("99999", "9001", true),
            Err(FormError::ApiPort)
        );
        assert_eq!(
            evaluate_settings_ports("9000", "1e4", true),
            Err(FormError::ConsolePort)
        );
    }

    fn sample_edit<'a>(
        api_raw: &'a str,
        console_raw: &'a str,
        restore_empty_api: bool,
        restore_empty_console: bool,
    ) -> PortEdit<'a> {
        PortEdit {
            api_raw,
            console_raw,
            console_enable: true,
            restore_empty_api,
            restore_empty_console,
            saved_api: Some(9000),
            saved_console: Some(9001),
        }
    }

    #[test]
    fn illegal_port_text_stays_visible_and_selects_the_existing_range_hint() {
        for sample in ["abc", "9000a", "0", "65536", "99999"] {
            let api = commit_typed_ports(&sample_edit(sample, "9001", false, false));
            assert_eq!(api.api_draft, sample, "API field must keep {sample}");
            assert_eq!(api.console_draft, "9001");
            assert_eq!(api.error, Some(FormError::ApiPort));
            assert_eq!(
                api.api_port,
                SavedPort::Keep,
                "illegal API text must not replace the saved port"
            );
            let failure = api.error.unwrap().failure(&ZH);
            assert_eq!(failure.reason, ZH.api_port_invalid);
            assert_eq!(failure.fix, ZH.fix_port_number);
            assert_eq!(failure.reason, "API 端口必须是 1 到 65535 之间的数字。");
            assert_eq!(failure.fix, "请输入 1 到 65535 之间的整数，然后重新启动。");

            let console = commit_typed_ports(&sample_edit("9000", sample, false, false));
            assert_eq!(
                console.console_draft, sample,
                "console field must keep {sample}"
            );
            assert_eq!(console.api_draft, "9000");
            assert_eq!(console.error, Some(FormError::ConsolePort));
            assert_eq!(console.console_port, SavedPort::Keep);
            let failure = console.error.unwrap().failure(&ZH);
            assert_eq!(failure.reason, ZH.console_port_invalid);
            assert_eq!(failure.fix, ZH.fix_port_number);
            assert_eq!(failure.reason, "控制台端口必须是 1 到 65535 之间的数字。");
        }
    }

    #[test]
    fn valid_ports_clear_the_hint_and_empty_blur_restores_the_last_valid_port() {
        let valid = commit_typed_ports(&sample_edit("9000", "9001", false, false));
        assert_eq!(valid.error, None);
        assert_eq!(valid.api_draft, "9000");
        assert_eq!(valid.console_draft, "9001");
        assert_eq!(valid.api_port, SavedPort::Set(Some(9000)));
        assert_eq!(valid.console_port, SavedPort::Set(Some(9001)));

        let boundaries = commit_typed_ports(&sample_edit("1", "65535", false, false));
        assert_eq!(boundaries.error, None);
        assert_eq!(boundaries.api_port, SavedPort::Set(Some(1)));
        assert_eq!(boundaries.console_port, SavedPort::Set(Some(65535)));

        let empty = commit_typed_ports(&sample_edit("", "9001", false, false));
        assert_eq!(empty.api_draft, "");
        assert_eq!(empty.error, None);
        assert_eq!(empty.api_port, SavedPort::Keep);

        let restored = commit_typed_ports(&sample_edit("", "9001", true, false));
        assert_eq!(restored.api_draft, "9000");
        assert_eq!(restored.error, None);
        assert_eq!(restored.api_port, SavedPort::Set(Some(9000)));

        let custom = commit_typed_ports(&PortEdit {
            api_raw: "   ",
            console_raw: "",
            console_enable: true,
            restore_empty_api: true,
            restore_empty_console: true,
            saved_api: Some(9005),
            saved_console: Some(9006),
        });
        assert_eq!(custom.api_draft, "9005");
        assert_eq!(custom.console_draft, "9006");
        assert_eq!(custom.error, None);
    }

    #[test]
    fn launch_is_blocked_while_a_port_field_still_holds_illegal_text() {
        let src = include_str!("config_form.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        for id in ["port", "console-port"] {
            let start = src.find(&format!("id=\"{id}\"")).unwrap();
            let input_start = src[..start].rfind("<input").unwrap();
            let end = src[start..].find("/>").unwrap() + start + 2;
            let markup = &src[input_start..end];
            assert!(
                markup.contains(r#"type="text""#),
                "{id} must stay type=text so WebView does not coerce illegal text"
            );
            assert!(markup.contains(r#"inputmode="numeric""#));
            assert!(
                !markup.contains("prop:value"),
                "{id} must not bind prop:value; that writes the last valid port back over the typed text"
            );
            assert!(markup.contains("on:input"));
            assert!(markup.contains("on:blur"));
        }

        let blocked = commit_typed_ports(&sample_edit("65536", "9001", true, true));
        assert_eq!(blocked.api_draft, "65536");
        assert_eq!(blocked.error, Some(FormError::ApiPort));
        assert_eq!(blocked.api_port, SavedPort::Keep);

        let submit = src
            .split("let handle_submit")
            .nth(1)
            .unwrap()
            .split("let screen")
            .next()
            .unwrap();
        let error_gate = submit
            .find("port_error.is_some()")
            .expect("launch must check the port commit");
        let launch = submit.find("on_launch.run").expect("launch call");
        assert!(
            error_gate < launch,
            "an illegal port must return before RustFS is started"
        );
    }

    #[test]
    fn toggling_console_preserves_api_port_errors_and_rechecks_port_conflict() {
        // Disabling console must not clear an invalid API port error.
        assert_eq!(
            evaluate_settings_ports("99999", "9001", false),
            Err(FormError::ApiPort)
        );

        // API port 9001 is valid while console is off, and immediately conflicts when console turns back on.
        assert_eq!(
            evaluate_settings_ports("9001", "9001", false),
            Ok(ValidatedPorts {
                api_port: Some(9001),
                console_port: Some(9001),
            })
        );
        assert_eq!(
            evaluate_settings_ports("9001", "9001", true),
            Err(FormError::PortConflict)
        );
        assert_eq!(
            evaluate_settings_ports("9001", "", true),
            Err(FormError::PortConflict),
            "blank console port defaults to 9001 and must conflict with API port 9001"
        );
    }

    #[test]
    fn whitespace_only_credentials_normalize_to_none_and_port_inputs_use_text_numeric() {
        assert_eq!(normalize_credential_input(String::new()), None);
        assert_eq!(normalize_credential_input("   ".into()), None);
        assert_eq!(
            normalize_credential_input("my-secret".into()).as_deref(),
            Some("my-secret")
        );

        let src = include_str!("config_form.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(
            !src.contains(r#"type="number""#),
            "port inputs must use text + inputmode=numeric so WebView does not coerce badInput to empty string"
        );
        assert!(src.contains(r#"inputmode="numeric""#));
    }

    #[test]
    fn data_path_edit_browse_and_drop_dismiss_the_external_listener() {
        let src = include_str!("config_form.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert_eq!(
            src.matches("c.data_path =").count(),
            1,
            "typing, browse, and drop must share one data-path write"
        );
        assert_eq!(
            src.matches("apply_data_path.run").count(),
            3,
            "typing, browse, and drop must each apply the shared path update"
        );
        let apply = src
            .split("let apply_data_path")
            .nth(1)
            .expect("apply_data_path")
            .split("let handle_submit")
            .next()
            .unwrap();
        assert!(apply.contains("dismiss_external_listener.run"));
        assert!(apply.contains("clear_action_failure.run"));
        assert!(
            src.contains("external_listener_visible("),
            "the grey sentence must follow the dismiss flag"
        );
        assert!(
            !src.contains("is_running.get() && !can_stop.get()"),
            "the grey sentence must not ignore a data-path dismiss"
        );

        let submit = src
            .split("let handle_submit")
            .nth(1)
            .unwrap()
            .split("let screen")
            .next()
            .unwrap();
        assert!(submit.contains("clear_action_failure.run"));
        assert!(
            !submit.contains("dismiss_external_listener"),
            "launching must not dismiss the external-listener sentence before the new result"
        );
        assert!(!submit.contains("apply_data_path"));
    }
}
