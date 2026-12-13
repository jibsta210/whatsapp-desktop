use std::sync::Arc;
use std::thread;

use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use tokio::sync::mpsc;

const APP_CSS: &str = "
/* Panel backgrounds */
box.chat-list-bg { background-color: alpha(@window_bg_color, 0.96); }
/* chat list header removed — search is inline now */
headerbar.message-pane-hdr { background: transparent; border: none; box-shadow: none; min-height: 72px; }
/* system titlebar — default GTK size */
box.message-pane-bg { background-color: alpha(@window_bg_color, 0.90); }

box.message-bubble-out {
    background-color: #005c4b;
    border-radius: 8px 8px 2px 8px;
}
box.message-bubble-in {
    background-color: @card_bg_color;
    border-radius: 8px 8px 8px 2px;
}
/* Send-mode toggle in the chat header tints itself by current protocol. */
button.send-mode-wa { color: #00d26a; }       /* WhatsApp-green tint */
button.send-mode-sms { color: #007aff; }      /* iOS-blue tint */

/* SMS/MMS/RCS bubbles via Google Messages — iOS-blue out, slate-blue in.
 * Combined with .message-bubble-out / -in so the per-direction shape still
 * applies. */
box.message-bubble-out.message-bubble-sms {
    background-color: #007aff;
}
box.message-bubble-in.message-bubble-sms {
    background-color: #3a506b;
}
box.message-bubble-out label,
box.message-bubble-in.message-bubble-sms label {
    color: #e9edef;
}
box.message-bubble-in label { color: @window_fg_color; }
box.message-bubble-out .dim-label,
box.message-bubble-in .dim-label {
    color: #c3d0cd;
}
box.message-bubble-out .accent,
box.message-bubble-in .accent {
    color: #8fdcff;
}
box.reply-context {
    border-left: 3px solid #53bdeb;
    padding: 4px 8px;
    background-color: alpha(black, 0.04);
    border-radius: 0 4px 4px 0;
}
button.filter-chip,
button.filter-chip:focus,
button.filter-chip:focus-visible,
button.filter-chip:active,
button.filter-chip:backdrop,
button.filter-chip:disabled {
    border-radius: 20px;
    padding: 8px 14px;
    font-size: 0.85em;
    font-weight: 400;
    min-height: 18px;
    min-width: 0;
    margin: 0;
    background-color: transparent;
    background-image: none;
    border: 1px solid rgba(255, 255, 255, 0.25);
    outline: none;
    outline-style: none;
    outline-width: 0;
    outline-offset: 0;
    box-shadow: none;
    -gtk-icon-shadow: none;
    text-shadow: none;
    color: @window_fg_color;
}
button.filter-chip:focus-visible {
    outline-color: @accent_color;
    outline-style: solid;
    outline-width: 2px;
    outline-offset: 2px;
}
button.filter-chip:hover {
    background-color: rgba(255, 255, 255, 0.05);
    background-image: none;
    border-color: rgba(255, 255, 255, 0.25);
    box-shadow: none;
}
button.filter-chip:checked,
button.filter-chip:checked:focus,
button.filter-chip:checked:focus-visible {
    background-color: transparent;
    background-image: none;
    border: 1px solid #00a884;
    box-shadow: none;
    color: #00a884;
    outline-color: @accent_color;
    outline-style: solid;
    outline-width: 2px;
}
button.filter-chip:checked:hover {
    background-color: rgba(0, 168, 132, 0.08);
    background-image: none;
    border-color: #00a884;
    box-shadow: none;
}
label.date-separator {
    color: #667781;
    font-size: 0.78em;
    margin-top: 12px;
    margin-bottom: 4px;
}
window.lightbox {
    background-color: rgba(0, 0, 0, 0.92);
}
box.message-input-frame {
    border-radius: 9999px;
    background-color: rgba(42, 57, 66, 0.2);
    border: 1.5px solid rgba(255, 255, 255, 0.2);
}
button.input-action-btn {
    min-width: 28px;
    min-height: 28px;
    padding: 2px;
    margin: 0 0;
    color: #aebac1;
    -gtk-icon-size: 22px;
}
entry.search-rounded {
    border-radius: 22px;
}
textview.message-input {
    background-color: transparent;
    color: @window_fg_color;
}
box.message-bubble-out .error,
box.message-bubble-in .error {
    color: #ffaba5;
}

/* Typing indicator — springy bouncing dots */
@keyframes typing-bounce {
    0%, 60%, 100% { opacity: 0.3; transform: translateY(0px); }
    30%           { opacity: 1.0; transform: translateY(-4px); }
}
.typing-dot {
    color: #00a884;
    font-size: 0.7em;
    animation: typing-bounce 1.2s infinite cubic-bezier(0.34, 1.56, 0.64, 1);
}
.typing-dot-1 { animation-delay: 0s; }
.typing-dot-2 { animation-delay: 0.18s; }
.typing-dot-3 { animation-delay: 0.36s; }

/* Paseo-style voice dictation bar (in app theme accent colors) */
@keyframes voice-bar-pop {
    0%   { opacity: 0; transform: translateY(8px) scale(0.95); }
    100% { opacity: 1; transform: translateY(0px) scale(1.0); }
}
box.voice-dictation-bar {
    background-color: @accent_bg_color;
    color: @accent_fg_color;
    border-radius: 9999px;
    padding: 5px 10px;
    min-height: 44px;
    animation: voice-bar-pop 0.28s cubic-bezier(0.34, 1.56, 0.64, 1);
}
button.voice-bar-cancel {
    background-color: rgba(0, 0, 0, 0.22);
    color: @accent_fg_color;
    border-radius: 9999px;
    min-width: 36px;
    min-height: 36px;
    padding: 0;
    transition: transform 140ms cubic-bezier(0.34, 1.56, 0.64, 1), background-color 140ms ease;
}
button.voice-bar-cancel:hover {
    background-color: rgba(0, 0, 0, 0.34);
    transform: scale(1.08);
}
button.voice-bar-cancel:active {
    transform: scale(0.92);
}
button.voice-bar-edit {
    background-color: rgba(255, 255, 255, 0.24);
    color: @accent_fg_color;
    border-radius: 9999px;
    min-width: 36px;
    min-height: 36px;
    padding: 0;
    transition: transform 140ms cubic-bezier(0.34, 1.56, 0.64, 1), background-color 140ms ease;
}
button.voice-bar-edit:hover {
    background-color: rgba(255, 255, 255, 0.36);
    transform: scale(1.08);
}
button.voice-bar-edit:active {
    transform: scale(0.92);
}
button.voice-bar-send {
    background-color: @accent_fg_color;
    color: @accent_bg_color;
    border-radius: 9999px;
    min-width: 36px;
    min-height: 36px;
    padding: 0;
    transition: transform 140ms cubic-bezier(0.34, 1.56, 0.64, 1), opacity 140ms ease;
}
button.voice-bar-send:hover {
    opacity: 0.92;
    transform: scale(1.10);
}
button.voice-bar-send:active {
    transform: scale(0.92);
}
@keyframes voice-wave-pulse {
    0%, 100% { opacity: 0.5; transform: scaleY(0.55); }
    50%      { opacity: 1.0; transform: scaleY(1.35); }
}
.voice-wave-dot {
    min-width: 6px;
    min-height: 13px;
    border-radius: 9999px;
    background-color: alpha(@accent_fg_color, 0.9);
    animation: voice-wave-pulse 0.85s infinite ease-in-out;
}
.voice-wave-dot-1 { animation-delay: 0s; }
.voice-wave-dot-2 { animation-delay: 0.16s; }
.voice-wave-dot-3 { animation-delay: 0.32s; }
label.voice-timer-label {
    color: @accent_fg_color;
    font-weight: 700;
    font-size: 1.02em;
    font-variant-numeric: tabular-nums;
}

/* Icon rail (left nav panel) */
box.icon-rail {
    background-color: alpha(@window_bg_color, 0.98);
    border-right: 1px solid alpha(@window_fg_color, 0.10);
}

/* Poll widget */
box.poll-widget {
    padding: 4px 2px;
}
box.poll-widget button.flat {
    padding: 4px 6px;
    border-radius: 8px;
}
box.poll-widget button.flat:hover {
    background-color: rgba(255, 255, 255, 0.06);
}

/* Poll voter avatar stack — overlap via negative margins */
box.poll-voters > .avatar {
    margin-left: -4px;
    border: 1px solid rgba(0, 0, 0, 0.3);
    border-radius: 9999px;
}
box.poll-voters > .avatar:first-child {
    margin-left: 0;
}

/* Poll vote bars */
box.poll-bar-track {
    background-color: rgba(255, 255, 255, 0.08);
    border-radius: 4px;
    min-height: 6px;
    margin-top: -2px;
    margin-bottom: 2px;
}
box.poll-bar-fill {
    background-color: #25D366;
    border-radius: 4px;
    min-height: 6px;
}

/* Pinned message banner */
box.pin-banner {
    background-color: rgba(0, 168, 132, 0.15);
    border-bottom: 1px solid rgba(0, 168, 132, 0.4);
    padding: 8px 12px;
}
box.pin-banner button.flat {
    padding: 2px 8px;
}

/* Flash highlight for scroll-to-message */
@keyframes flash-bg {
    0%   { background-color: rgba(0, 168, 132, 0.3); }
    100% { background-color: transparent; }
}
.flash-highlight {
    animation: flash-bg 1.5s ease-out;
}

/* Quick reply / mention list selection */
listbox.navigation-sidebar row:selected {
    background-color: rgba(0, 168, 132, 0.3);
}

/* Go-to-latest scroll button */
button.goto-latest {
    background-color: #00a884;
    color: white;
    min-width: 36px;
    min-height: 36px;
    border-radius: 50%;
    box-shadow: 0 2px 8px rgba(0,0,0,0.4);
}

/* Unread count badge — green circle with white number */
label.unread-badge {
    background-color: #25D366;
    color: white;
    font-size: 0.75em;
    font-weight: 700;
    border-radius: 9999px;
    min-width: 20px;
    min-height: 20px;
    padding: 0 5px;
}

/* Autocorrect send mode toggle */
button.ac-mode-btn {
    min-width: 16px;
    min-height: 16px;
    padding: 1px 4px;
    font-size: 0.7em;
    border-radius: 4px;
    color: #8696a0;
}
button.ac-mode-btn:checked {
    color: #00a884;
}

/* ── Pilafy: bubble breathes while AC waits, settles into final shape ── */
/* While pulsing, the bubble takes on the libadwaita accent (same teal-
 * blue as the send button) so it reads as waiting-to-send. On settle,
 * it transitions to the final outgoing bubble green (#005c4b).
 * accent_bg_color is the adwaita variable the send button uses, so the
 * two stay in sync if the user theme changes. */
@keyframes pilafy-pulse {
    0%   { opacity: 1.0;  background-color: @accent_bg_color; }
    50%  { opacity: 0.55; background-color: alpha(@accent_bg_color, 0.45); }
    100% { opacity: 1.0;  background-color: @accent_bg_color; }
}
box.bubble-row-out.pilafy box.message-bubble-out {
    background-color: @accent_bg_color;
    /* Slightly more rounded than a normal bubble (asymmetric pill feel)
     * but same physical size — matches outgoing bubble padding so the
     * width and line-height don't change when settle removes the class. */
    border-radius: 18px 18px 6px 18px;
    border: 1px solid rgba(255, 255, 255, 0.18);
    animation: pilafy-pulse 1.0s ease-in-out infinite;
}
box.bubble-row-out.pilafy .dim-label {
    opacity: 0.55;
    transition: opacity 0.2s ease-out;
}

/* Phase 2: settle — fade from accent → final green, radius springs back */
@keyframes pilafy-settle {
    0%   { background-color: @accent_bg_color; opacity: 0.92; }
    100% { background-color: #005c4b;          opacity: 1.0;  }
}
box.bubble-row-out.pilafy-settle box.message-bubble-out {
    border-radius: 8px 8px 2px 8px;
    border: 0;
    animation: pilafy-settle 0.45s ease-out forwards;
}
box.bubble-row-out.pilafy-settle .dim-label {
    opacity: 1.0;
    transition: opacity 0.3s ease-in 0.2s;
}

/* Stealth read popup */
popover.stealth-popover contents {
    background-color: #1a2328;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 12px;
    padding: 8px 0;
    min-width: 320px;
}
box.stealth-message {
    padding: 6px 12px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
}
box.stealth-message:last-child {
    border-bottom: none;
}
label.stealth-sender {
    color: #53bdeb;
    font-size: 0.82em;
    font-weight: 600;
}
label.stealth-text {
    color: #e9edef;
    font-size: 0.88em;
}
label.stealth-time {
    color: #667781;
    font-size: 0.72em;
}
label.stealth-header {
    color: #8696a0;
    font-size: 0.78em;
    font-weight: 600;
    padding: 4px 12px 6px;
}
label.stealth-empty {
    color: #667781;
    font-size: 0.85em;
    font-style: italic;
    padding: 12px;
}

/* Sync progress bar */
progressbar.sync-progress trough {
    min-height: 3px;
    background-color: rgba(255, 255, 255, 0.08);
}
progressbar.sync-progress progress {
    min-height: 3px;
    background-color: #00a884;
    border-radius: 2px;
}

/* GPU-composited springy bubble slide-in animations (zero layout reflow) */
@keyframes bubble-slide-in-right {
    0%   { opacity: 0; transform: translateX(26px) translateY(8px) scale(0.92); }
    100% { opacity: 1; transform: translateX(0px) translateY(0px) scale(1.0); }
}
@keyframes bubble-slide-in-left {
    0%   { opacity: 0; transform: translateX(-26px) translateY(8px) scale(0.92); }
    100% { opacity: 1; transform: translateX(0px) translateY(0px) scale(1.0); }
}
box.bubble-enter.bubble-row-out {
    animation: bubble-slide-in-right 0.38s cubic-bezier(0.34, 1.56, 0.64, 1);
}
box.bubble-enter.bubble-row-in {
    animation: bubble-slide-in-left 0.38s cubic-bezier(0.34, 1.56, 0.64, 1);
}

/* Outgoing send launch: lifts upward out of the composer / Parakeet bar and
 * morphs from the rounded accent pill into the final outgoing bubble. */
@keyframes bubble-launch-up {
    0%   { opacity: 0.15; transform: translateY(48px) scaleX(0.92) scaleY(0.78); }
    65%  { opacity: 1.0;  transform: translateY(-4px) scaleX(1.01) scaleY(1.02); }
    100% { opacity: 1.0;  transform: translateY(0px)  scaleX(1.0)  scaleY(1.0); }
}
@keyframes bubble-morph-pill {
    0%   { background-color: @accent_bg_color; border-radius: 22px; }
    100% { border-radius: 12px; }
}
box.bubble-send-launch {
    animation: bubble-launch-up 0.42s cubic-bezier(0.22, 1, 0.36, 1);
}
box.bubble-send-launch box.message-bubble-out {
    animation: bubble-morph-pill 0.44s cubic-bezier(0.22, 1, 0.36, 1);
}

/* Subtle upward lift/recoil on the composer as a message launches out of it */
@keyframes composer-recoil {
    0%   { transform: translateY(0px); }
    35%  { transform: translateY(-3px); }
    100% { transform: translateY(0px); }
}
box.composer-launch {
    animation: composer-recoil 0.22s cubic-bezier(0.22, 1, 0.36, 1);
}

/* ── Runway / Claude-style luminous sweeping shimmer ───────────────── */
@keyframes shimmer-sweep {
    0%   { background-position: 200% 0%; }
    100% { background-position: -200% 0%; }
}
@keyframes shimmer-text-pulse {
    0%, 100% { opacity: 0.65; }
    50%      { opacity: 1.0; }
}
.shimmer-text {
    animation: shimmer-text-pulse 1.3s ease-in-out infinite;
}
box.voice-dictation-bar.voice-bar-transcribing {
    background-image: linear-gradient(
        110deg,
        transparent 25%,
        rgba(255, 255, 255, 0.28) 50%,
        transparent 75%
    );
    background-size: 250% 100%;
    animation: shimmer-sweep 1.35s linear infinite;
}
box.pilafy box.message-bubble-out {
    background-image: linear-gradient(
        110deg,
        transparent 25%,
        rgba(255, 255, 255, 0.22) 50%,
        transparent 75%
    );
    background-size: 250% 100%;
    animation: shimmer-sweep 1.25s linear infinite;
}

/* Live-fresh one-shot sheen whenever a sidebar row or message bubble updates
 * (new incoming/outgoing message, edit, or reaction). */
@keyframes live-fresh-sheen {
    0%   { background-position: 200% 0%; }
    100% { background-position: -200% 0%; }
}
row.live-fresh-shimmer,
box.live-fresh-shimmer box.message-bubble-in,
box.live-fresh-shimmer box.message-bubble-out {
    background-image: linear-gradient(
        110deg,
        transparent 22%,
        rgba(255, 255, 255, 0.20) 50%,
        transparent 78%
    );
    background-size: 260% 100%;
    animation: live-fresh-sheen 1.25s cubic-bezier(0.22, 1, 0.36, 1) 1;
}
/* System / centered bubbles — gentle bouncy pop up */
@keyframes bubble-fade-in {
    0%   { opacity: 0; transform: translateY(10px) scale(0.94); }
    100% { opacity: 1; transform: translateY(0px) scale(1.0); }
}
box.bubble-enter:not(.bubble-row-out):not(.bubble-row-in) {
    animation: bubble-fade-in 0.32s cubic-bezier(0.34, 1.45, 0.64, 1);
}

/* ── Chat switch slide-in + fade (paint-only GPU transform) ────────── */
@keyframes chat-switch-slide {
    0%   { opacity: 0.18; transform: translateX(22px); }
    100% { opacity: 1.0;  transform: translateX(0px); }
}
.chat-switch-enter {
    animation: chat-switch-slide 0.28s cubic-bezier(0.22, 1, 0.36, 1);
}

/* ── Tactile micro-interactions on buttons, rail, and rows ─────────── */
button.input-action-btn,
button.suggested-action.circular {
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background-color 150ms ease, opacity 150ms ease;
}
button.input-action-btn:hover,
button.suggested-action.circular:hover {
    transform: scale(1.10);
}
button.input-action-btn:active,
button.suggested-action.circular:active {
    transform: scale(0.90);
}
box.icon-rail button {
    transition: transform 150ms cubic-bezier(0.34, 1.56, 0.64, 1), background-color 150ms ease;
}
box.icon-rail button:hover {
    transform: scale(1.08);
}
box.icon-rail button:active {
    transform: scale(0.92);
}
list.navigation-sidebar row {
    transition: background-color 140ms ease, transform 140ms cubic-bezier(0.22, 1, 0.36, 1);
}
list.navigation-sidebar row:active {
    transform: scale(0.985);
}

/* ── Window / dialog / popover bouncy pop-in ───────────────────────── */
@keyframes window-pop-in {
    0%   { opacity: 0; transform: translateY(10px) scale(0.95); }
    100% { opacity: 1; transform: translateY(0px) scale(1.0); }
}
@keyframes popover-pop-in {
    0%   { opacity: 0; transform: scale(0.90); }
    100% { opacity: 1; transform: scale(1.0); }
}
window.modal-fade {
    animation: window-pop-in 0.26s cubic-bezier(0.22, 1, 0.36, 1);
}
popover.fade-popover contents {
    animation: popover-pop-in 0.22s cubic-bezier(0.34, 1.45, 0.64, 1);
}
";

#[cfg(test)]
mod css_tests {
    use super::APP_CSS;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn app_stylesheet_has_no_parser_errors() {
        if gtk4::init().is_err() {
            // Headless CI cannot create GTK objects; runtime startup performs
            // the same parse when a display is available.
            return;
        }
        let errors = Rc::new(RefCell::new(Vec::new()));
        let provider = gtk4::CssProvider::new();
        let captured = errors.clone();
        provider.connect_parsing_error(move |_, section, error| {
            captured.borrow_mut().push(format!(
                "line {}: {}",
                section.start_location().lines() + 1,
                error
            ));
        });
        provider.load_from_string(APP_CSS);
        assert!(errors.borrow().is_empty(), "{}", errors.borrow().join("\n"));
    }
}

use crate::bridge::{Bridge, WaCommand, WaEvent};
use crate::ui::window::MainWindow;

const APP_ID: &str = "com.whatsapp.desktop";

pub struct WhatsAppApp {
    gtk_app: adw::Application,
}

impl WhatsAppApp {
    pub fn new() -> Self {
        let gtk_app = adw::Application::builder()
            .application_id(APP_ID)
            .flags(gio::ApplicationFlags::FLAGS_NONE)
            .build();

        let app = Self { gtk_app };
        app.setup_signals();
        app
    }

    fn setup_signals(&self) {
        // Track whether we've already created the runtime + window.
        // On re-activation (e.g. user clicks dock icon, second instance
        // tries to launch), we just re-show the existing window.
        let initialized = std::cell::Cell::new(false);
        // Store the window so re-activation can show it
        let saved_window: std::cell::RefCell<Option<gtk4::Window>> = std::cell::RefCell::new(None);

        self.gtk_app.connect_activate(move |gtk_app| {
            // Re-activation: just show the existing window
            if initialized.get() {
                if let Some(win) = saved_window.borrow().as_ref() {
                    win.set_visible(true);
                    win.present();
                }
                return;
            }
            initialized.set(true);

            // Load application CSS
            let provider = gtk4::CssProvider::new();
            provider.load_from_string(APP_CSS);
            gtk4::style_context_add_provider_for_display(
                &gtk4::gdk::Display::default().expect("No display"),
                &provider,
                gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );

            // Apply saved theme & Paseo color palette on startup (zoom is applied pre-GTK in main.rs)
            let startup_settings = crate::ui::settings::AppSettings::load();
            crate::ui::settings::apply_theme(&startup_settings.theme);
            crate::ui::settings::apply_color_theme(
                &startup_settings.color_theme,
                &startup_settings.theme,
            );

            // GTK → Tokio: command channel
            let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<WaCommand>();

            // Tokio → GTK: async_channel (unbounded so Tokio never stalls during sync —
            // a bounded channel caused the Tokio runtime to block when GTK was busy
            // rebuilding widgets, which prevented the runtime from receiving WhatsApp
            // sync data and caused self-messages to be dropped at the protocol level)
            let (event_tx, event_rx) = async_channel::unbounded::<WaEvent>();

            // Check for a signed whole-app update after startup settles. The
            // download runs off the GTK thread and is only staged; applying it
            // waits for restart, with the current binary retained for rollback.
            if startup_settings.auto_update && startup_settings.update_channel != "manual" {
                let update_channel = startup_settings.update_channel.clone();
                let update_events = event_tx.clone();
                glib::timeout_add_local_once(std::time::Duration::from_secs(12), move || {
                    crate::updater::check_for_updates(update_channel, false, Some(update_events));
                });
            }

            let bridge = Arc::new(Bridge { cmd_tx });

            // Spawn Tokio runtime in background thread
            let event_tx_clone = event_tx.clone();
            thread::spawn(move || {
                let rt = tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    // Network-heavy desktop work does not benefit from one
                    // worker per CPU (18 on the audited machine). Media bytes
                    // live on the heap, so huge worker stacks only inflate the
                    // process. Blocking media/disk work is separately capped.
                    .worker_threads(4)
                    .max_blocking_threads(32)
                    .thread_stack_size(2 * 1024 * 1024)
                    .build()
                    .expect("Failed to build Tokio runtime");

                rt.block_on(async move {
                    crate::ui::runtime::run_wa_runtime(event_tx_clone, cmd_rx).await;
                });
            });

            // Build main window
            let window = MainWindow::new(gtk_app, bridge);
            window.present();

            // Save the GTK window for re-activation
            *saved_window.borrow_mut() = window.gtk_window();

            // Receive events on the GTK main context.
            // Drain cheap bursts aggressively, but stop after one frame budget
            // even when fewer than MAX_BATCH events were handled. A fixed count
            // made eight expensive history events freeze the UI, while eight
            // tiny receipt events per iteration let the unbounded bridge grow.
            const MAX_BATCH: usize = 64;
            const BATCH_BUDGET: std::time::Duration = std::time::Duration::from_millis(8);
            let win_clone = window.clone();
            glib::MainContext::default().spawn_local(async move {
                loop {
                    // Block until at least one event arrives
                    let first = match event_rx.recv().await {
                        Ok(ev) => ev,
                        Err(_) => break,
                    };
                    let batch_started = std::time::Instant::now();
                    if matches!(&first, WaEvent::Connected { .. }) {
                        crate::updater::mark_healthy();
                    }
                    win_clone.handle_event(first);

                    // Drain queued cheap events until the count or time budget.
                    for _ in 1..MAX_BATCH {
                        if batch_started.elapsed() >= BATCH_BUDGET {
                            break;
                        }
                        match event_rx.try_recv() {
                            Ok(ev) => {
                                if matches!(&ev, WaEvent::Connected { .. }) {
                                    crate::updater::mark_healthy();
                                }
                                win_clone.handle_event(ev);
                            }
                            Err(_) => break,
                        }
                    }

                    // Only yield for a paint cycle when more events are still
                    // queued behind this batch; otherwise go straight back to
                    // awaiting the next event with zero idle timer wakeups.
                    if !event_rx.is_empty() {
                        glib::timeout_future_with_priority(
                            glib::Priority::HIGH_IDLE,
                            std::time::Duration::from_millis(1),
                        )
                        .await;
                    }
                }
            });
        });
    }

    pub fn run(&self) {
        self.gtk_app.run();
    }
}
