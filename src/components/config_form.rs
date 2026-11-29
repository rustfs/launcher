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

fn normalize_credential_input(value: String) -> Option<String> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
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

    // Edit, browse, and drop share one write so every path change clears both
    // the red alert and the grey external-listener sentence.
    let apply_data_path = Callback::new(move |path: String| {
        clear_action_failure.run(());
        dismiss_external_listener.run(());
        set_config.update(|c| c.data_path = path);
    });

    let sync_ports_and_errors = move |api_raw: &str, console_raw: &str, console_enable: bool| {
        match evaluate_settings_ports(api_raw, console_raw, console_enable) {
            Ok(validated) => {
                set_config.update(|c| {
                    c.port = validated.api_port;
                    if console_enable || validated.console_port.is_some() {
                        c.console_port = validated.console_port;
                    }
                });
                set_settings_error.set(None);
            }
            Err(error) => {
                // Keep previously saved valid ports in `config` rather than
                // overwriting persisted settings with `None` on a typo.
                if let Ok(valid_api) = parse_port_input(api_raw, FormError::ApiPort) {
                    set_config.update(|c| c.port = valid_api);
                }
                if console_enable {
                    if let Ok(valid_console) = parse_port_input(console_raw, FormError::ConsolePort)
                    {
                        set_config.update(|c| c.console_port = valid_console);
                    }
                }
                set_settings_error.set(Some(error));
            }
        }
    };

    let validate_and_store_api_port = move |value: String| {
        set_port_input.set(value.clone());
        sync_ports_and_errors(
            &value,
            &console_port_input.get_untracked(),
            config.get_untracked().console_enable,
        );
    };

    let validate_and_store_console_port = move |value: String| {
        set_console_port_input.set(value.clone());
        sync_ports_and_errors(
            &port_input.get_untracked(),
            &value,
            config.get_untracked().console_enable,
        );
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

        let validated = match evaluate_settings_ports(
            &port_input.get(),
            &console_port_input.get(),
            current_config.console_enable,
        ) {
            Ok(validated) => validated,
            Err(error) => {
                set_settings_error.set(Some(error));
                set_settings_open.set(true);
                return;
            }
        };

        set_config.update(|c| {
            c.port = validated.api_port;
            if current_config.console_enable {
                c.console_port = validated.console_port;
            }
        });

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
                                type="text"
                                inputmode="numeric"
                                dir="ltr"
                                spellcheck="false"
                                autocomplete="off"
                                placeholder="9000"
                                prop:value=move || port_input.get()
                                on:input=move |ev| validate_and_store_api_port(event_target_value(&ev))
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
                                    if c.console_port.is_none() {
                                        c.console_port = Some(DEFAULT_CONSOLE_PORT);
                                    }
                                });
                                if checked && console_port_input.get_untracked().trim().is_empty() {
                                    let current_console_port = config
                                        .get_untracked()
                                        .console_port
                                        .unwrap_or(DEFAULT_CONSOLE_PORT);
                                    set_console_port_input.set(current_console_port.to_string());
                                }
                                sync_ports_and_errors(
                                    &port_input.get_untracked(),
                                    &console_port_input.get_untracked(),
                                    checked,
                                );
                            }
                        />
                        <span>{move || i18n.t().console}</span>
                    </label>
                    <Show when=move || config.get().console_enable>
                        <div class="form-group">
                            <label for="console-port">{move || i18n.t().console_port}</label>
                            <input
                                id="console-port"
                                type="text"
                                inputmode="numeric"
                                dir="ltr"
                                spellcheck="false"
                                autocomplete="off"
                                placeholder="9001"
                                prop:value=move || console_port_input.get()
                                on:input=move |ev| validate_and_store_console_port(event_target_value(&ev))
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
    use super::{evaluate_settings_ports, normalize_credential_input, FormError, ValidatedPorts};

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
