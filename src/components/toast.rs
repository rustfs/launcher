use crate::i18n::use_i18n;
use leptos::prelude::*;

#[derive(Clone, PartialEq, Eq, Copy, Debug)]
pub enum ToastType {
    Success,
    Error,
    Info,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ToastMessage {
    pub message: String,
    pub toast_type: ToastType,
    pub id: u64,
    /// Transient in-flight status (e.g. "Launching RustFS...", "Stopping RustFS...")
    /// that must be dismissed as soon as the operation completes or another toast arrives.
    pub in_flight: bool,
}

#[component]
pub fn Toast(
    #[prop(into)] toasts: Signal<Vec<ToastMessage>>,
    #[prop(into)] remove_toast: Callback<u64>,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="toast-container" role="status" aria-live="polite" aria-atomic="true">
            <For
                each=move || toasts.get()
                key=|toast| toast.id
                let:toast
            >
                <div
                    class="toast-item"
                    class:success=move || toast.toast_type == ToastType::Success
                    class:error=move || toast.toast_type == ToastType::Error
                    class:info=move || toast.toast_type == ToastType::Info
                    on:animationend=move |_| {
                        // Optional: Remove after animation if handled by CSS,
                        // but we use JS timeout usually.
                        // Here we just let CSS handle entrance.
                    }
                >
                    <span class="toast-icon">
                        {match toast.toast_type {
                            ToastType::Success => "✓",
                            ToastType::Error => "✕",
                            ToastType::Info => "ℹ",
                        }}
                    </span>
                    <span class="toast-text">{toast.message}</span>
                    <button
                        class="toast-close"
                        aria-label=move || i18n.t().dismiss_notification
                        on:click=move |_| remove_toast.run(toast.id)
                    >
                        "×"
                    </button>
                </div>
            </For>
        </div>
    }
}
