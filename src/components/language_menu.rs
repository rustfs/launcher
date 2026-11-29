//! Header language menu. One square Globe button opens the 15 Console locales.

use crate::i18n::{use_i18n, Lang};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

#[component]
pub fn LanguageMenu() -> impl IntoView {
    let i18n = use_i18n();
    let (open, set_open) = signal(false);
    let root_ref = NodeRef::<leptos::html::Div>::new();
    let button_ref = NodeRef::<leptos::html::Button>::new();

    let on_key = move |ev: web_sys::KeyboardEvent| {
        let key = ev.key();
        if !open.get_untracked() {
            if matches!(key.as_str(), "ArrowDown" | "ArrowUp") {
                ev.prevent_default();
                set_open.set(true);
                schedule_focus_item(i18n.lang_untracked().code());
            }
            return;
        }
        let len = Lang::ALL.len();
        let current = focused_menu_index().unwrap_or_else(|| {
            Lang::ALL
                .iter()
                .position(|lang| *lang == i18n.lang_untracked())
                .unwrap_or(0)
        });
        match key.as_str() {
            "ArrowDown" => {
                ev.prevent_default();
                focus_menu_item(Lang::ALL[cycle_index(len, current, 1)].code());
            }
            "ArrowUp" => {
                ev.prevent_default();
                focus_menu_item(Lang::ALL[cycle_index(len, current, -1)].code());
            }
            "Home" => {
                ev.prevent_default();
                focus_menu_item(Lang::ALL[0].code());
            }
            "End" => {
                ev.prevent_default();
                if len > 0 {
                    focus_menu_item(Lang::ALL[len - 1].code());
                }
            }
            "Escape" => {
                ev.prevent_default();
                ev.stop_propagation();
                set_open.set(false);
                schedule_focus_button(button_ref);
            }
            "Tab" => set_open.set(false),
            _ => {}
        }
    };

    let on_focus_out = move |ev: web_sys::FocusEvent| {
        if !open.get_untracked() {
            return;
        }
        let next = ev.related_target();
        let inside = root_ref.get_untracked().is_some_and(|root| {
            next.as_ref()
                .and_then(|target| target.dyn_ref::<web_sys::Node>())
                .is_some_and(|node| root.contains(Some(node)))
        });
        if !inside {
            set_open.set(false);
        }
    };

    view! {
        <div class="lang-menu" node_ref=root_ref on:keydown=on_key on:focusout=on_focus_out>
            <div
                class="lang-menu-backdrop"
                aria-hidden="true"
                hidden=move || !open.get()
                on:click=move |_| set_open.set(false)
            ></div>
            <button
                type="button"
                class="icon-button"
                node_ref=button_ref
                aria-haspopup="menu"
                aria-controls="lang-menu"
                aria-expanded=move || if open.get() { "true" } else { "false" }
                aria-label=move || {
                    let lang = i18n.lang();
                    format!("{}: {}", i18n.t().language, lang.endonym())
                }
                on:click=move |_| {
                    let next = !open.get_untracked();
                    set_open.set(next);
                    if next {
                        schedule_focus_item(i18n.lang_untracked().code());
                    }
                }
            >
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    width="20"
                    height="20"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.5"
                    stroke-linecap="square"
                    stroke-linejoin="miter"
                    aria-hidden="true"
                >
                    <path d="M12 3.75a8.25 8.25 0 1 0 0 16.5 8.25 8.25 0 1 0 0-16.5zM3.75 12h16.5M12 3.75c2.2 2.3 3.25 5 3.25 8.25S14.2 17.95 12 20.25C9.8 17.95 8.75 15.25 8.75 12S9.8 6.05 12 3.75z"></path>
                </svg>
            </button>
            <ul
                id="lang-menu"
                class="lang-menu-panel"
                role="menu"
                hidden=move || !open.get()
                aria-label=move || i18n.t().language
            >
                {Lang::ALL
                    .into_iter()
                    .map(|lang| {
                        view! {
                            <li role="none">
                                <button
                                    type="button"
                                    class="lang-menu-option"
                                    role="menuitemradio"
                                    tabindex="-1"
                                    id=menu_item_id(lang.code())
                                    lang=lang.code()
                                    aria-checked=move || {
                                        if i18n.lang() == lang { "true" } else { "false" }
                                    }
                                    on:click=move |_| {
                                        i18n.set(lang);
                                        set_open.set(false);
                                        schedule_focus_button(button_ref);
                                    }
                                >
                                    <span dir=lang.endonym_dir()>{lang.endonym()}</span>
                                    <span class="lang-menu-mark" aria-hidden="true">
                                        {move || {
                                            (i18n.lang() == lang).then(|| {
                                                view! {
                                                    <svg
                                                        xmlns="http://www.w3.org/2000/svg"
                                                        width="16"
                                                        height="16"
                                                        viewBox="0 0 24 24"
                                                        fill="none"
                                                        stroke="currentColor"
                                                        stroke-width="1.5"
                                                        stroke-linecap="square"
                                                        stroke-linejoin="miter"
                                                        aria-hidden="true"
                                                    >
                                                        <path d="M4.75 12.75l4.5 4.5 10-10.5"></path>
                                                    </svg>
                                                }
                                            })
                                        }}
                                    </span>
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </div>
    }
}

fn menu_item_id(code: &str) -> String {
    format!("lang-option-{code}")
}

fn schedule_focus_item(code: &'static str) {
    request_animation_frame(move || {
        request_animation_frame(move || focus_menu_item(code));
    });
}

fn schedule_focus_button(button_ref: NodeRef<leptos::html::Button>) {
    request_animation_frame(move || {
        if let Some(button) = button_ref.get_untracked() {
            let _ = button.focus();
        }
    });
}

fn focus_menu_item(code: &str) {
    let Some(element) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(&menu_item_id(code)))
    else {
        return;
    };
    let Ok(element) = element.dyn_into::<web_sys::HtmlElement>() else {
        return;
    };
    let _ = element.focus();
    element.scroll_into_view();
}

fn focused_menu_index() -> Option<usize> {
    let id = web_sys::window()?.document()?.active_element()?.id();
    let code = id.strip_prefix("lang-option-")?;
    Lang::ALL.iter().position(|lang| lang.code() == code)
}

fn cycle_index(len: usize, current: usize, step: isize) -> usize {
    let len = len as isize;
    if len == 0 {
        return 0;
    }
    (current as isize + step).rem_euclid(len) as usize
}

#[cfg(test)]
mod tests {
    use super::cycle_index;

    #[test]
    fn menu_index_wraps_in_both_directions() {
        assert_eq!(cycle_index(15, 0, -1), 14);
        assert_eq!(cycle_index(15, 14, 1), 0);
        assert_eq!(cycle_index(15, 3, 1), 4);
        assert_eq!(cycle_index(0, 0, 1), 0);
    }
}
