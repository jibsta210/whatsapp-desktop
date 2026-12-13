//! App settings — persisted as JSON, exposed to the UI via a preferences window.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{Align, Box, Label, Orientation};
use libadwaita as adw;
use libadwaita::prelude::*;
use serde::{Deserialize, Serialize};

const SETTINGS_FILE: &str = "wa_settings.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// Show OS notification banners for new messages
    #[serde(default = "default_true")]
    pub notifications_enabled: bool,
    /// Play a sound on new messages
    #[serde(default = "default_true")]
    pub notification_sound: bool,
    /// Show message preview text in notifications
    #[serde(default = "default_true")]
    pub notification_preview: bool,
    /// Notify even when the window is focused (but different chat is open)
    #[serde(default)]
    pub notify_when_focused: bool,
    /// Mute all notifications temporarily (do-not-disturb)
    #[serde(default)]
    pub do_not_disturb: bool,
    /// Auto-copy verification codes from incoming SMS to the clipboard and show
    /// a brief OSD. Off = no auto-copy and no 2FA notification at all.
    #[serde(default = "default_true")]
    pub twofa_autocopy: bool,
    // ── AI Autocorrect ──
    /// Gemini API key (used when ai_model = "gemini").
    #[serde(default)]
    pub ai_api_key: String,
    /// DeepSeek API key (used when ai_model = "deepseek"). DeepSeek is an
    /// OpenAI-compatible provider that is far cheaper than Gemini.
    #[serde(default)]
    pub deepseek_api_key: String,
    /// Which AI provider to use: "gemini", "deepseek", or "none".
    #[serde(default = "default_ai_model")]
    pub ai_model: String,
    // ── Appearance ──
    /// Theme: "dark", "light", or "system"
    #[serde(default = "default_theme")]
    pub theme: String,
    /// Paseo-style color theme palette (e.g. "zinc", "slate", "default", "blue", ...)
    #[serde(default = "default_color_theme")]
    pub color_theme: String,
    /// UI zoom level: 0.0 = auto-detect, otherwise 0.75 – 3.0
    #[serde(default)]
    pub zoom_level: f64,
    /// Preferred width of the chat-list pane in logical pixels. `None` means
    /// the user has not moved the divider yet, so the UI uses its comfortable
    /// first-run default.
    #[serde(default)]
    pub sidebar_width: Option<i32>,
    // ── Behaviour ──
    /// Close to tray instead of quitting
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    // ── Application updates ──
    /// Download signed application updates in the background.
    #[serde(default = "default_true")]
    pub auto_update: bool,
    /// Update channel: "stable", "canary", or "manual".
    #[serde(default = "default_update_channel")]
    pub update_channel: String,
    // ── Audio ──
    /// PulseAudio/PipeWire source name for voice recording (empty = "default")
    #[serde(default)]
    pub audio_input: String,
}

fn default_ai_model() -> String {
    "gemini".to_string()
}

fn default_theme() -> String {
    "dark".to_string()
}

fn default_color_theme() -> String {
    "ghostty".to_string()
}

fn default_update_channel() -> String {
    "stable".to_string()
}

fn default_true() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            notifications_enabled: true,
            notification_sound: true,
            notification_preview: true,
            notify_when_focused: false,
            do_not_disturb: false,
            twofa_autocopy: true,
            ai_api_key: String::new(),
            deepseek_api_key: String::new(),
            ai_model: "gemini".to_string(),
            theme: "dark".to_string(),
            color_theme: "ghostty".to_string(),
            zoom_level: 0.0, // 0.0 = auto-detect
            sidebar_width: None,
            close_to_tray: true,
            auto_update: true,
            update_channel: "stable".to_string(),
            audio_input: String::new(),
        }
    }
}

impl AppSettings {
    /// Pre-fill the API key from environment/files if not already set.
    pub fn prefill_ai_key(&mut self) {
        let mut changed = false;
        // Gemini key from env vars / files in priority order.
        if self.ai_api_key.is_empty() {
            let key = std::env::var("GEMINI_API_KEY")
                .ok()
                .filter(|k| !k.is_empty())
                .or_else(|| {
                    std::env::var("GOOGLE_API_KEY")
                        .ok()
                        .filter(|k| !k.is_empty())
                })
                .or_else(|| {
                    std::fs::read_to_string("gemini_key.txt")
                        .ok()
                        .map(|s| s.trim().to_string())
                        .filter(|k| !k.is_empty())
                })
                .or_else(|| {
                    let home = std::env::var("HOME").unwrap_or_default();
                    std::fs::read_to_string(
                        std::path::PathBuf::from(home).join(".config/whatsapp-desktop/gemini_key"),
                    )
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|k| !k.is_empty())
                });
            if let Some(k) = key {
                self.ai_api_key = k;
                changed = true;
            }
        }
        // DeepSeek key from env var.
        if self.deepseek_api_key.is_empty()
            && let Ok(k) = std::env::var("DEEPSEEK_API_KEY")
            && !k.is_empty()
        {
            self.deepseek_api_key = k;
            changed = true;
        }
        if changed {
            self.save();
        }
    }

    pub fn load() -> Self {
        let path = PathBuf::from(SETTINGS_FILE);
        if path.exists() {
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            Self::default()
        }
    }

    pub fn save(&self) {
        if let Ok(data) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(SETTINGS_FILE, data);
        }
    }
}

/// Shared settings handle — clone-friendly, auto-saves on changes.
#[derive(Clone)]
pub struct SettingsHandle {
    inner: Rc<RefCell<AppSettings>>,
}

impl SettingsHandle {
    pub fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(AppSettings::load())),
        }
    }

    pub fn get(&self) -> AppSettings {
        self.inner.borrow().clone()
    }

    fn update(&self, f: impl FnOnce(&mut AppSettings)) {
        let mut s = self.inner.borrow_mut();
        f(&mut s);
        s.save();
    }

    pub fn should_notify(&self, is_window_active: bool, is_current_chat: bool) -> bool {
        let s = self.inner.borrow();
        if s.do_not_disturb || !s.notifications_enabled {
            return false;
        }
        if is_current_chat && is_window_active {
            return false;
        }
        if is_window_active && !s.notify_when_focused {
            // Window is focused but different chat — skip notification
            // unless notify_when_focused is on
            return false;
        }
        true
    }

    pub fn should_play_sound(&self) -> bool {
        let s = self.inner.borrow();
        s.notification_sound && s.notifications_enabled && !s.do_not_disturb
    }

    pub fn twofa_autocopy_enabled(&self) -> bool {
        self.inner.borrow().twofa_autocopy
    }

    pub fn show_preview(&self) -> bool {
        self.inner.borrow().notification_preview
    }

    /// Persist the user's preferred chat-list width. Callers sanitize the
    /// value against the layout limits before storing it.
    pub fn set_sidebar_width(&self, width: i32) {
        if self.inner.borrow().sidebar_width == Some(width) {
            return;
        }
        self.update(|settings| settings.sidebar_width = Some(width));
    }
}

/// Show the settings/preferences window.
pub fn show_settings_window(
    settings: &SettingsHandle,
    parent: Option<&gtk4::Window>,
    bridge: &std::sync::Arc<crate::bridge::Bridge>,
) {
    let window = adw::PreferencesWindow::new();
    window.set_title(Some("Settings"));
    // 800×700 fits the QR widget (280px) + page chrome without resizing,
    // and works at every supported zoom level.
    window.set_default_size(800, 700);
    window.set_modal(true);
    if let Some(p) = parent {
        window.set_transient_for(Some(p));
    }

    // ── Notifications page ──────────────────────────────────────────────
    let page = adw::PreferencesPage::new();
    page.set_title("Notifications");
    page.set_icon_name(Some("preferences-system-notifications-symbolic"));

    let group = adw::PreferencesGroup::new();
    group.set_title("Notification Settings");
    group.set_description(Some("Control how you're notified about new messages"));

    // Enable notifications
    let row_enable = adw::SwitchRow::new();
    row_enable.set_title("Desktop Notifications");
    row_enable.set_subtitle("Show banner notifications for new messages");
    row_enable.set_active(settings.get().notifications_enabled);
    let sh = settings.clone();
    row_enable.connect_active_notify(move |row| {
        sh.update(|s| s.notifications_enabled = row.is_active());
    });
    group.add(&row_enable);

    // Sound
    let row_sound = adw::SwitchRow::new();
    row_sound.set_title("Notification Sound");
    row_sound.set_subtitle("Play a sound when a message arrives");
    row_sound.set_active(settings.get().notification_sound);
    let sh = settings.clone();
    row_sound.connect_active_notify(move |row| {
        sh.update(|s| s.notification_sound = row.is_active());
    });
    group.add(&row_sound);

    // Preview
    let row_preview = adw::SwitchRow::new();
    row_preview.set_title("Message Preview");
    row_preview.set_subtitle("Show message text in notification banners");
    row_preview.set_active(settings.get().notification_preview);
    let sh = settings.clone();
    row_preview.connect_active_notify(move |row| {
        sh.update(|s| s.notification_preview = row.is_active());
    });
    group.add(&row_preview);

    // Notify when focused
    let row_focused = adw::SwitchRow::new();
    row_focused.set_title("Notify When Focused");
    row_focused.set_subtitle("Show notifications even when the app window is active");
    row_focused.set_active(settings.get().notify_when_focused);
    let sh = settings.clone();
    row_focused.connect_active_notify(move |row| {
        sh.update(|s| s.notify_when_focused = row.is_active());
    });
    group.add(&row_focused);

    // Do not disturb
    let row_dnd = adw::SwitchRow::new();
    row_dnd.set_title("Do Not Disturb");
    row_dnd.set_subtitle("Mute all notifications");
    row_dnd.set_active(settings.get().do_not_disturb);
    let sh = settings.clone();
    row_dnd.connect_active_notify(move |row| {
        sh.update(|s| s.do_not_disturb = row.is_active());
    });
    group.add(&row_dnd);

    // Auto-copy verification codes (2FA OSD)
    let row_2fa = adw::SwitchRow::new();
    row_2fa.set_title("Auto-copy verification codes");
    row_2fa.set_subtitle("Copy 2FA codes from SMS to the clipboard and show a brief notification");
    row_2fa.set_active(settings.get().twofa_autocopy);
    let sh = settings.clone();
    row_2fa.connect_active_notify(move |row| {
        sh.update(|s| s.twofa_autocopy = row.is_active());
    });
    group.add(&row_2fa);

    page.add(&group);
    window.add(&page);

    // ── AI Autocorrect page ────────────────────────────────────────────
    let ai_page = adw::PreferencesPage::new();
    ai_page.set_title("AI Autocorrect");
    ai_page.set_icon_name(Some("preferences-other-symbolic"));

    let ai_group = adw::PreferencesGroup::new();
    ai_group.set_title("AI Provider");
    ai_group.set_description(Some("Configure the AI model used for autocorrect"));

    // Model selector dropdown
    let model_row = adw::ComboRow::new();
    model_row.set_title("AI Provider");
    model_row.set_subtitle("Gemini, or DeepSeek (much cheaper)");
    let models = gtk4::StringList::new(&["Gemini", "DeepSeek", "None"]);
    model_row.set_model(Some(&models));
    let current_model = settings.get().ai_model.clone();
    let active_idx = match current_model.as_str() {
        "gemini" => 0,
        "deepseek" => 1,
        _ => 2,
    };
    model_row.set_selected(active_idx);
    let sh = settings.clone();
    model_row.connect_selected_notify(move |row| {
        let model = match row.selected() {
            0 => "gemini",
            1 => "deepseek",
            _ => "none",
        };
        sh.update(|s| s.ai_model = model.to_string());
    });
    ai_group.add(&model_row);

    // Gemini API key — masked by default, eye icon to reveal.
    let key_row = adw::PasswordEntryRow::new();
    key_row.set_title("Gemini API Key");
    key_row.set_text(&settings.get().ai_api_key);
    let sh = settings.clone();
    key_row.connect_changed(move |row| {
        let key = row.text().to_string();
        sh.update(|s| s.ai_api_key = key);
    });
    ai_group.add(&key_row);

    // DeepSeek API key — OpenAI-compatible, far cheaper than Gemini.
    let deepseek_key_row = adw::PasswordEntryRow::new();
    deepseek_key_row.set_title("DeepSeek API Key");
    deepseek_key_row.set_text(&settings.get().deepseek_api_key);
    let sh = settings.clone();
    deepseek_key_row.connect_changed(move |row| {
        let key = row.text().to_string();
        sh.update(|s| s.deepseek_api_key = key);
    });
    ai_group.add(&deepseek_key_row);

    ai_page.add(&ai_group);
    window.add(&ai_page);

    // ── Appearance page ───────────────────────────────────────────────
    let appear_page = adw::PreferencesPage::new();
    appear_page.set_title("Appearance");
    appear_page.set_icon_name(Some("applications-graphics-symbolic"));

    let appear_group = adw::PreferencesGroup::new();
    appear_group.set_title("Theme");
    appear_group.set_description(Some("Choose a colour scheme for the app"));

    let theme_row = adw::ComboRow::new();
    theme_row.set_title("Theme");
    theme_row.set_subtitle("Dark, Light, or follow system settings");
    let themes = gtk4::StringList::new(&["Dark", "Light", "System"]);
    theme_row.set_model(Some(&themes));
    let current_theme = settings.get().theme.clone();
    let theme_idx = match current_theme.as_str() {
        "dark" => 0,
        "light" => 1,
        _ => 2,
    };
    theme_row.set_selected(theme_idx);
    let sh = settings.clone();
    theme_row.connect_selected_notify(move |row| {
        let theme = match row.selected() {
            0 => "dark",
            1 => "light",
            _ => "system",
        };
        sh.update(|s| s.theme = theme.to_string());
        let color = sh.get().color_theme.clone();
        apply_theme(theme);
        apply_color_theme(&color, theme);
    });
    appear_group.add(&theme_row);

    // Paseo-style Color Theme palette selector (live-applied, no restart)
    let color_row = adw::ComboRow::new();
    color_row.set_title("Color Theme");
    color_row.set_subtitle("Paseo-inspired color palettes (applies instantly)");
    let color_labels: Vec<&str> = COLOR_THEMES.iter().map(|(_, label)| *label).collect();
    let color_model = gtk4::StringList::new(&color_labels);
    color_row.set_model(Some(&color_model));
    let current_color = settings.get().color_theme.clone();
    let color_idx = COLOR_THEMES
        .iter()
        .position(|(id, _)| *id == current_color.as_str())
        .unwrap_or(0) as u32;
    color_row.set_selected(color_idx);
    let sh_color = settings.clone();
    color_row.connect_selected_notify(move |row| {
        let idx = row.selected() as usize;
        if let Some((id, _)) = COLOR_THEMES.get(idx) {
            let mode = sh_color.get().theme.clone();
            sh_color.update(|s| s.color_theme = (*id).to_string());
            apply_color_theme(id, &mode);
        }
    });
    appear_group.add(&color_row);
    appear_page.add(&appear_group);

    // ── Zoom / Scale ──
    let zoom_group = adw::PreferencesGroup::new();
    zoom_group.set_title("Zoom");
    zoom_group.set_description(Some(
        "Scales the entire UI — text, spacing, icons, everything. Restart required.",
    ));

    // Current effective zoom display
    let effective = current_effective_zoom();
    let zoom_info = adw::ActionRow::new();
    zoom_info.set_title("Current Scale");
    zoom_info.set_subtitle(&format!("{:.0}%", effective * 100.0));

    zoom_group.add(&zoom_info);

    // Zoom level row with a Scale (slider) widget
    let zoom_row = adw::ActionRow::new();
    zoom_row.set_title("Zoom Level");
    let current_zoom = settings.get().zoom_level;
    zoom_row.set_subtitle(&zoom_label(current_zoom));

    let scale = gtk4::Scale::with_range(Orientation::Horizontal, 0.75, 3.0, 0.25);
    scale.set_width_request(200);
    scale.set_valign(Align::Center);
    scale.set_draw_value(false);
    // Snap positions at 0.25 increments
    for v in (3..=12).map(|i| i as f64 * 0.25) {
        scale.add_mark(v, gtk4::PositionType::Bottom, None);
    }
    // Special "Auto" mark at the left edge
    scale.add_mark(0.75, gtk4::PositionType::Top, Some("Auto"));
    // If zoom_level is 0 (auto), show the slider at the auto-detect position
    let display_val = if current_zoom <= 0.0 {
        0.75_f64 // "Auto" position at left edge
    } else {
        current_zoom
    };
    scale.set_value(display_val);

    // Restart hint label (hidden until changed)
    let restart_hint = Label::new(Some("Restart app to apply new zoom level"));
    restart_hint.add_css_class("dim-label");
    restart_hint.set_visible(false);
    restart_hint.set_halign(Align::Start);
    restart_hint.set_margin_top(4);

    let sh = settings.clone();
    let row_weak = zoom_row.downgrade();
    let hint_weak = restart_hint.downgrade();
    scale.connect_value_changed(move |s| {
        let val = s.value();
        // Snap: if within 0.1 of 0.75, treat as "auto"
        let level = if val < 0.85 {
            0.0
        } else {
            (val * 4.0).round() / 4.0
        };
        sh.update(|settings| settings.zoom_level = level);
        if let Some(row) = row_weak.upgrade() {
            row.set_subtitle(&zoom_label(level));
        }
        if let Some(hint) = hint_weak.upgrade() {
            hint.set_visible(true);
        }
    });
    zoom_row.add_suffix(&scale);
    zoom_group.add(&zoom_row);

    // Restart now button
    let restart_box = Box::new(Orientation::Horizontal, 8);
    restart_box.set_halign(Align::Start);
    restart_box.set_margin_top(4);

    let auto_btn = gtk4::Button::with_label("Reset to Auto");
    let sh = settings.clone();
    let scale_ref = scale.clone();
    let hint_ref2 = restart_hint.clone();
    auto_btn.connect_clicked(move |_| {
        sh.update(|s| s.zoom_level = 0.0);
        scale_ref.set_value(0.75);
        hint_ref2.set_visible(true);
    });

    let restart_btn = gtk4::Button::with_label("Restart Now");
    restart_btn.add_css_class("suggested-action");
    restart_btn.connect_clicked(move |_| {
        // Re-exec the process so GDK_DPI_SCALE takes effect
        let exe = std::env::current_exe().unwrap_or_default();
        let _ = std::process::Command::new(&exe).spawn();
        std::process::exit(0);
    });

    restart_box.append(&auto_btn);
    restart_box.append(&restart_btn);
    zoom_group.add(&restart_hint);
    zoom_group.add(&restart_box);

    appear_page.add(&zoom_group);
    window.add(&appear_page);

    // ── Behaviour page ────────────────────────────────────────────────
    let behave_page = adw::PreferencesPage::new();
    behave_page.set_title("Behaviour");
    behave_page.set_icon_name(Some("preferences-system-symbolic"));

    let behave_group = adw::PreferencesGroup::new();
    behave_group.set_title("Window");

    let tray_row = adw::SwitchRow::new();
    tray_row.set_title("Close to Tray");
    tray_row.set_subtitle("Keep running in background when window is closed");
    tray_row.set_active(settings.get().close_to_tray);
    let sh = settings.clone();
    tray_row.connect_active_notify(move |row| {
        sh.update(|s| s.close_to_tray = row.is_active());
    });
    behave_group.add(&tray_row);
    behave_page.add(&behave_group);

    // ── Audio input group ──
    let audio_group = adw::PreferencesGroup::new();
    audio_group.set_title("Audio");
    audio_group.set_description(Some("Microphone for voice notes"));

    // Detect available audio sources from PulseAudio/PipeWire
    let sources: Vec<String> = {
        let mut srcs = vec!["default".to_string()];
        if let Ok(output) = std::process::Command::new("pactl")
            .args(["list", "short", "sources"])
            .output()
        {
            if let Ok(text) = String::from_utf8(output.stdout) {
                for line in text.lines() {
                    let parts: Vec<&str> = line.split('\t').collect();
                    if parts.len() >= 2 {
                        let name = parts[1].to_string();
                        // Skip monitor sources (output loopbacks)
                        if !name.contains(".monitor") {
                            srcs.push(name);
                        }
                    }
                }
            }
        }
        srcs
    };

    let audio_row = adw::ComboRow::new();
    audio_row.set_title("Microphone");
    audio_row.set_subtitle("Audio input device for voice note recording");
    let source_list =
        gtk4::StringList::new(&sources.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    audio_row.set_model(Some(&source_list));

    // Select current setting
    let current_input = settings.get().audio_input.clone();
    let active_idx = sources
        .iter()
        .position(|s| s == &current_input)
        .unwrap_or(0) as u32;
    audio_row.set_selected(active_idx);

    let sources_c = sources.clone();
    let sh = settings.clone();
    audio_row.connect_selected_notify(move |row| {
        let idx = row.selected() as usize;
        let input = sources_c.get(idx).cloned().unwrap_or_default();
        let input = if input == "default" {
            String::new()
        } else {
            input
        };
        sh.update(|s| s.audio_input = input);
    });
    audio_group.add(&audio_row);
    behave_page.add(&audio_group);

    // ── Account group: log out / unlink this device ──
    let account_group = adw::PreferencesGroup::new();
    account_group.set_title("Account");
    let logout_row = adw::ActionRow::new();
    logout_row.set_title("Unlink this device");
    logout_row.set_subtitle(
        "Removes this desktop from your phone's linked devices and shows a new QR \
         to relink. Use this after changing phones.",
    );
    let logout_btn = gtk4::Button::with_label("Unlink & relink");
    logout_btn.set_valign(gtk4::Align::Center);
    logout_btn.add_css_class("destructive-action");
    {
        let bridge = bridge.clone();
        let window_weak = window.downgrade();
        logout_btn.connect_clicked(move |_| {
            let Some(window) = window_weak.upgrade() else {
                return;
            };
            // Honest copy: this only disconnects the current session. The
            // device remains linked on the phone and the app reconnects on
            // next launch — a true unlink (remove-device IQ + local session
            // wipe) is not yet implemented (see runtime.rs Logout handler).
            let dialog = adw::AlertDialog::new(
                Some("Unlink this device?"),
                Some(
                    "This removes the desktop from your phone's linked devices \
                     and shows a new QR code to relink. Chats and messages stay \
                     on disk.",
                ),
            );
            dialog.add_response("cancel", "Cancel");
            dialog.add_response("logout", "Unlink");
            dialog.set_response_appearance("logout", adw::ResponseAppearance::Destructive);
            dialog.set_close_response("cancel");
            let bridge = bridge.clone();
            dialog.connect_response(None, move |dlg, resp| {
                if resp == "logout" {
                    bridge.send_command(crate::bridge::WaCommand::Logout);
                    // Keep the settings window; the QR appears behind it in
                    // the main window and closing would hide the context.
                }
                dlg.close();
            });
            dialog.present(Some(&window));
        });
    }
    logout_row.add_suffix(&logout_btn);
    account_group.add(&logout_row);
    behave_page.add(&account_group);

    window.add(&behave_page);

    // ── Application updates page ───────────────────────────────────────
    let updates_page = adw::PreferencesPage::new();
    updates_page.set_title("Updates");
    updates_page.set_icon_name(Some("software-update-available-symbolic"));

    let updates_group = adw::PreferencesGroup::new();
    updates_group.set_title("Automatic Updates");
    updates_group.set_description(Some(
        "Signed releases download in the background, install on restart, and retain the previous build for automatic rollback.",
    ));

    let version_row = adw::ActionRow::new();
    version_row.set_title("Installed Version");
    version_row.set_subtitle(&crate::updater::current_version_label());
    updates_group.add(&version_row);

    let auto_row = adw::SwitchRow::new();
    auto_row.set_title("Automatic Downloads");
    auto_row.set_subtitle("Check silently and stage verified updates for the next restart");
    auto_row.set_active(settings.get().auto_update);
    let sh = settings.clone();
    auto_row.connect_active_notify(move |row| {
        sh.update(|s| s.auto_update = row.is_active());
    });
    updates_group.add(&auto_row);

    let channel_row = adw::ComboRow::new();
    channel_row.set_title("Update Channel");
    channel_row.set_subtitle("Stable is recommended; Canary receives protocol fixes earlier");
    let channels = gtk4::StringList::new(&["Stable", "Canary", "Manual"]);
    channel_row.set_model(Some(&channels));
    channel_row.set_selected(match settings.get().update_channel.as_str() {
        "canary" => 1,
        "manual" => 2,
        _ => 0,
    });
    let sh = settings.clone();
    channel_row.connect_selected_notify(move |row| {
        let channel = match row.selected() {
            1 => "canary",
            2 => "manual",
            _ => "stable",
        };
        sh.update(|s| s.update_channel = channel.to_string());
    });
    updates_group.add(&channel_row);

    let status_row = adw::ActionRow::new();
    status_row.set_title("Update Status");
    status_row.set_subtitle(&crate::updater::status().message);

    let check_btn = gtk4::Button::with_label("Check Now");
    check_btn.set_valign(gtk4::Align::Center);
    {
        let settings = settings.clone();
        let status_weak = status_row.downgrade();
        check_btn.connect_clicked(move |_| {
            let channel = match settings.get().update_channel.as_str() {
                "canary" => "canary",
                _ => "stable",
            };
            crate::updater::check_for_updates(channel.to_string(), true, None);
            if let Some(row) = status_weak.upgrade() {
                row.set_subtitle("Checking for updates…");
            }
        });
    }
    status_row.add_suffix(&check_btn);

    let restart_update_btn = gtk4::Button::with_label("Restart & Install");
    restart_update_btn.set_valign(gtk4::Align::Center);
    restart_update_btn.add_css_class("suggested-action");
    restart_update_btn.set_visible(crate::updater::status().ready);
    {
        let status_weak = status_row.downgrade();
        restart_update_btn.connect_clicked(move |_| {
            if let Err(error) = crate::updater::restart_to_apply()
                && let Some(row) = status_weak.upgrade()
            {
                row.set_subtitle(&format!("Could not restart: {error}"));
            }
        });
    }
    status_row.add_suffix(&restart_update_btn);
    updates_group.add(&status_row);
    updates_page.add(&updates_group);
    window.add(&updates_page);

    // Refresh status while the preferences window exists. Update work runs on
    // a worker thread; this polling keeps GTK ownership on the main thread.
    {
        let status_weak = status_row.downgrade();
        let check_weak = check_btn.downgrade();
        let restart_weak = restart_update_btn.downgrade();
        gtk4::glib::timeout_add_local(std::time::Duration::from_millis(500), move || {
            let (Some(row), Some(check), Some(restart)) = (
                status_weak.upgrade(),
                check_weak.upgrade(),
                restart_weak.upgrade(),
            ) else {
                return gtk4::glib::ControlFlow::Break;
            };
            let status = crate::updater::status();
            row.set_subtitle(&status.message);
            check.set_sensitive(!status.checking);
            restart.set_visible(status.ready);
            gtk4::glib::ControlFlow::Continue
        });
    }

    // ── Google Messages page (optional) ─────────────────────────────────
    // Hidden unless the user has set GMESSAGES_ENABLE=1 (during the
    // experimental phase) — once we're confident in the integration this
    // gate goes away.
    if std::env::var("GMESSAGES_ENABLE").as_deref() == Ok("1") {
        let gm_page = build_gmessages_page();
        window.add(&gm_page);
    }

    window.present();
}

/// Build the Google Messages settings page. Renders a scannable QR in-app
/// when pairing is required; status text + send-routing toggle otherwise.
fn build_gmessages_page() -> adw::PreferencesPage {
    use gtk4::prelude::*;

    let page = adw::PreferencesPage::new();
    page.set_title("SMS / Google Messages");
    page.set_icon_name(Some("phone-symbolic"));

    // ── Status group ────────────────────────────────────────────────────
    let status = adw::PreferencesGroup::new();
    status.set_title("Status");
    status.set_description(Some(
        "Pairs your desktop with the Google Messages app on your phone, \
         relaying SMS, MMS, and RCS through it.",
    ));

    let auth_path = std::path::PathBuf::from("gmessages-auth.json");
    let is_paired = std::fs::metadata(&auth_path)
        .map(|m| m.len() > 100)
        .unwrap_or(false);
    let qr_url = crate::gm_qr_state::get();

    let pair_row = adw::ActionRow::new();
    pair_row.set_title("Pairing");
    pair_row.set_subtitle(if qr_url.is_some() {
        "Pairing required — scan the QR code below with Google Messages on your phone"
    } else if crate::gm_qr_state::needs_repair() {
        "Disconnected — Google ended this session. Re-pair to resume SMS."
    } else if is_paired {
        "Paired — phone is relaying SMS to this desktop"
    } else {
        "Not paired"
    });
    let pair_btn = gtk4::Button::with_label(if is_paired { "Re-pair…" } else { "Pair…" });
    pair_btn.set_valign(gtk4::Align::Center);
    pair_btn.add_css_class("suggested-action");
    pair_btn.connect_clicked(|_btn| {
        // The auth file is left alone: a successful pair overwrites it, and
        // deleting it first meant a failed attempt left nothing to fall
        // back on. The runtime publishes a fresh QR URL into gm_qr_state,
        // which the polling loop above renders into the QR row here.
        crate::gm_qr_state::request_repair();
    });
    pair_row.add_suffix(&pair_btn);
    pair_row.set_activatable_widget(Some(&pair_btn));
    status.add(&pair_row);

    // Persistent (Gaia) pairing row — uses Firefox cookies for a months-long
    // session that doesn't need a phone scan. Falls back to QR (above) if
    // the user isn't logged into messages.google.com in Firefox.
    let gaia_row = adw::ActionRow::new();
    gaia_row.set_title("Persistent login (Firefox cookies)");
    // Pull the paired account's email out of the auth file (Gaia path
    // stamps it on AuthData.gaia_account_email) so the row says "Paired
    // with foo@gmail.com" instead of a generic "Paired".
    let gaia_email = read_gaia_account_email();
    let gaia_subtitle: String = match &gaia_email {
        Some(email) => format!(
            "Paired with {email}. Stays signed in as long as your Firefox \
             session does — no QR scans needed."
        ),
        None => "Pairs without scanning a QR. Requires being signed into \
             messages.google.com in Firefox. Stays logged in for months."
            .to_string(),
    };
    gaia_row.set_subtitle(&gaia_subtitle);
    let gaia_btn = gtk4::Button::with_label(if gaia_email.is_some() {
        "Re-pair…"
    } else {
        "Pair via Firefox"
    });
    gaia_btn.set_valign(gtk4::Align::Center);
    gaia_btn.connect_clicked(move |btn| {
        // Reset ALL stale gaia state from any previous attempt so the
        // dialog can't accidentally render a leftover Success / emoji /
        // account list from before. Without these resets, e.g. a prior
        // attempt that ended in Success would leak its status into the
        // first poll tick of the new dialog and the user would briefly
        // see "Paired ✓" before the runtime even picked up our request.
        crate::gm_qr_state::set_gaia_status(crate::gm_qr_state::GaiaStatus::Starting);
        crate::gm_qr_state::set_gaia_emoji(None);
        crate::gm_qr_state::set_available_accounts(None);
        // Drain any stale answer bits.
        let _ = crate::gm_qr_state::take_chosen_authuser();
        let _ = crate::gm_qr_state::take_gaia_confirmation();
        crate::gm_qr_state::request_gaia_pair();
        log::info!("gaia: click → resetting status to Starting; opening dialog");
        if let Some(win) = btn.root().and_then(|r| r.downcast::<gtk4::Window>().ok()) {
            start_gaia_status_dialog(win);
        } else {
            log::warn!("gaia: couldn't find parent window for status dialog");
        }
    });
    gaia_row.add_suffix(&gaia_btn);
    gaia_row.set_activatable_widget(Some(&gaia_btn));
    status.add(&gaia_row);

    // QR row that auto-updates: when the gm runtime publishes a fresh QR
    // URL into `gm_qr_state`, we re-render. Polled because the runtime
    // lives in another thread and dispatching glib idle callbacks back to
    // the GTK main loop from there would require more plumbing.
    let qr_row = adw::ActionRow::new();
    qr_row.set_title("QR code");
    qr_row.set_subtitle("Scan with Google Messages → Settings → Device pairing → QR code scanner");
    let qr_holder = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    qr_holder.set_size_request(280, 280);
    qr_holder.set_valign(gtk4::Align::Center);
    qr_row.add_suffix(&qr_holder);
    status.add(&qr_row);
    page.add(&status);

    // Initial render + 1Hz refresh until the page is destroyed.
    let last_url = std::rc::Rc::new(std::cell::RefCell::new(qr_url.clone()));
    refresh_qr_holder(&qr_holder, &qr_row, qr_url.as_deref());
    {
        let qr_holder_weak = qr_holder.downgrade();
        let qr_row_weak = qr_row.downgrade();
        let last_url = last_url.clone();
        gtk4::glib::timeout_add_local(std::time::Duration::from_secs(1), move || {
            let (Some(qr_holder), Some(qr_row)) = (qr_holder_weak.upgrade(), qr_row_weak.upgrade())
            else {
                return gtk4::glib::ControlFlow::Break;
            };
            let cur = crate::gm_qr_state::get();
            if cur != *last_url.borrow() {
                refresh_qr_holder(&qr_holder, &qr_row, cur.as_deref());
                *last_url.borrow_mut() = cur;
            }
            gtk4::glib::ControlFlow::Continue
        });
    }

    // ── Send-routing group ──────────────────────────────────────────────
    let routing = adw::PreferencesGroup::new();
    routing.set_title("Send routing");
    routing.set_description(Some(
        "When a contact is reachable on both WhatsApp and SMS, \
         choose which protocol to use by default.",
    ));

    let row_default_wa = adw::SwitchRow::new();
    row_default_wa.set_title("Prefer WhatsApp when available");
    row_default_wa.set_subtitle(
        "Off: send via SMS even if the contact has WhatsApp. \
         On: send via WhatsApp if available, fall back to SMS otherwise.",
    );
    // Read from a simple config file in CWD (data dir). Default true.
    let pref_path = std::path::PathBuf::from("gmessages-prefer-whatsapp");
    let prefer_wa =
        !pref_path.exists() || std::fs::read_to_string(&pref_path).unwrap_or_default() != "0";
    row_default_wa.set_active(prefer_wa);
    row_default_wa.connect_active_notify(move |row| {
        let v = if row.is_active() { "1" } else { "0" };
        let _ = std::fs::write(&pref_path, v);
    });
    routing.add(&row_default_wa);
    page.add(&routing);

    // ── Storage group ──────────────────────────────────────────────────
    let storage = adw::PreferencesGroup::new();
    storage.set_title("Storage");

    let purge_row = adw::ActionRow::new();
    purge_row.set_title("Clear SMS cache");
    purge_row.set_subtitle(
        "Wipes locally cached SMS history and chat list (gm_*.bin). \
         Messages re-download from your phone on next connect.",
    );
    let purge_btn = gtk4::Button::with_label("Clear");
    purge_btn.set_valign(gtk4::Align::Center);
    purge_btn.add_css_class("destructive-action");
    purge_btn.connect_clicked(|_| {
        let dir = std::path::PathBuf::from("wa_messages");
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for e in entries.flatten() {
                if let Some(name) = e.file_name().to_str()
                    && name.starts_with("gm_")
                {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        let _ = std::fs::remove_file("gm_chats.bin");
    });
    purge_row.add_suffix(&purge_btn);
    storage.add(&purge_row);
    page.add(&storage);

    page
}

/// Replace the contents of `holder` with either a QR widget for `url`, or
/// an "already paired" placeholder when `url` is None.
fn refresh_qr_holder(holder: &gtk4::Box, row: &adw::ActionRow, url: Option<&str>) {
    use gtk4::prelude::*;
    while let Some(child) = holder.first_child() {
        holder.remove(&child);
    }
    if let Some(u) = url {
        row.set_subtitle("Scan with Google Messages → Settings → Device pairing → QR code scanner");
        holder.append(&render_qr_widget(u, 280));
    } else {
        row.set_subtitle("Already paired — no QR needed");
        let label = gtk4::Label::new(Some("✓ Paired"));
        label.add_css_class("dim-label");
        label.set_valign(gtk4::Align::Center);
        holder.append(&label);
    }
}

/// Render a scannable QR code as a `gtk4::DrawingArea` of `size`×`size` px.
/// Black-on-white with a 2-module quiet zone. Cairo draws each module as a
/// filled rectangle; suitable for being scanned directly off a screen.
fn render_qr_widget(url: &str, size: i32) -> gtk4::DrawingArea {
    use gtk4::prelude::*;
    use qrcode::{Color, QrCode};

    let area = gtk4::DrawingArea::new();
    area.set_content_width(size);
    area.set_content_height(size);
    area.set_valign(gtk4::Align::Center);
    area.set_halign(gtk4::Align::Center);

    // Encode once; if the URL is malformed, leave the area blank.
    let code = match QrCode::new(url.as_bytes()) {
        Ok(c) => c,
        Err(e) => {
            log::warn!("settings: failed to encode QR: {e}");
            return area;
        }
    };
    let modules = code.to_colors();
    let width = code.width(); // # of modules per side
    let quiet = 2_usize;
    let total = width + quiet * 2;

    area.set_draw_func(move |_, cr, w, h| {
        let cell = (w.min(h) as f64) / total as f64;
        // Background: white.
        cr.set_source_rgb(1.0, 1.0, 1.0);
        let _ = cr.paint();
        // Modules: black.
        cr.set_source_rgb(0.0, 0.0, 0.0);
        for y in 0..width {
            for x in 0..width {
                if modules[y * width + x] == Color::Dark {
                    let xx = (x + quiet) as f64 * cell;
                    let yy = (y + quiet) as f64 * cell;
                    cr.rectangle(xx, yy, cell, cell);
                }
            }
        }
        let _ = cr.fill();
    });
    area
}

/// All available Paseo-inspired color themes: (id, display_name).
pub const COLOR_THEMES: &[(&str, &str)] = &[
    ("ghostty", "Ghostty"),
    ("zinc", "Zinc"),
    ("claude", "Claude"),
    ("midnight", "Midnight"),
    ("jade", "Jade"),
    ("pure-black", "Pure Black"),
    ("slate", "Slate"),
    ("neutral", "Neutral"),
    ("stone", "Stone"),
    ("default", "WhatsApp Green"),
    ("blue", "Blue"),
    ("indigo", "Indigo"),
    ("violet", "Violet"),
    ("rose", "Rose"),
    ("amber", "Amber"),
    ("emerald", "Emerald"),
    ("catppuccin", "Catppuccin Mocha"),
    ("tokyo-night", "Tokyo Night"),
    ("nord", "Nord"),
    ("dracula", "Dracula"),
    ("gruvbox", "Gruvbox"),
];

struct ThemePalette {
    window_bg: &'static str,
    view_bg: &'static str,
    header_bg: &'static str,
    card_bg: &'static str,
    popover_bg: &'static str,
    accent_bg: &'static str,
    accent_fg: &'static str,
    bubble_out: &'static str,
    bubble_out_fg: &'static str,
    bubble_in: &'static str,
    bubble_in_fg: &'static str,
    input_bg: &'static str,
    border: &'static str,
}

fn palette_for(id: &str, dark: bool) -> Option<ThemePalette> {
    if id == "default" {
        return None;
    }
    if !dark {
        let (accent_bg, accent_fg, bubble_out, bubble_out_fg) = match id {
            "ghostty" => ("#35568e", "#ffffff", "#4a6ba8", "#ffffff"),
            "zinc" => ("#18181b", "#fafafa", "#27272a", "#fafafa"),
            "claude" => ("#d97757", "#ffffff", "#c46243", "#ffffff"),
            "midnight" => ("#35568e", "#ffffff", "#35568e", "#ffffff"),
            "jade" => ("#047857", "#ffffff", "#059669", "#ffffff"),
            "pure-black" => ("#000000", "#ffffff", "#111111", "#ffffff"),
            "slate" => ("#0f172a", "#f8fafc", "#1e293b", "#f8fafc"),
            "neutral" => ("#171717", "#fafafa", "#262626", "#fafafa"),
            "stone" => ("#1c1917", "#fafaf9", "#292524", "#fafaf9"),
            "blue" => ("#2563eb", "#ffffff", "#2563eb", "#ffffff"),
            "indigo" => ("#4f46e5", "#ffffff", "#4f46e5", "#ffffff"),
            "violet" => ("#7c3aed", "#ffffff", "#7c3aed", "#ffffff"),
            "rose" => ("#e11d48", "#ffffff", "#e11d48", "#ffffff"),
            "amber" => ("#d97706", "#ffffff", "#d97706", "#ffffff"),
            "emerald" => ("#059669", "#ffffff", "#059669", "#ffffff"),
            "catppuccin" => ("#8839ef", "#ffffff", "#8839ef", "#ffffff"),
            "tokyo-night" => ("#3d59a1", "#ffffff", "#3d59a1", "#ffffff"),
            "nord" => ("#5e81ac", "#ffffff", "#5e81ac", "#ffffff"),
            "dracula" => ("#7c3aed", "#ffffff", "#7c3aed", "#ffffff"),
            "gruvbox" => ("#b57614", "#ffffff", "#b57614", "#ffffff"),
            _ => return None,
        };
        return Some(ThemePalette {
            window_bg: "#ffffff",
            view_bg: "#fafafa",
            header_bg: "#f4f4f5",
            card_bg: "#f4f4f5",
            popover_bg: "#ffffff",
            accent_bg,
            accent_fg,
            bubble_out,
            bubble_out_fg,
            bubble_in: "#f4f4f5",
            bubble_in_fg: "#18181b",
            input_bg: "rgba(24, 24, 27, 0.05)",
            border: "rgba(24, 24, 27, 0.12)",
        });
    }

    let p = match id {
        "ghostty" => ThemePalette {
            window_bg: "#232730",
            view_bg: "#282c36",
            header_bg: "#2c313c",
            card_bg: "#343a47",
            popover_bg: "#2c313c",
            accent_bg: "#8caaee",
            accent_fg: "#1a1e26",
            bubble_out: "#3a4d70",
            bubble_out_fg: "#eef3ff",
            bubble_in: "#333845",
            bubble_in_fg: "#e4e8f0",
            input_bg: "#313643",
            border: "rgba(140, 170, 238, 0.22)",
        },
        "claude" => ThemePalette {
            window_bg: "#191715",
            view_bg: "#1e1b18",
            header_bg: "#24201c",
            card_bg: "#2d2823",
            popover_bg: "#24201c",
            accent_bg: "#d97757",
            accent_fg: "#ffffff",
            bubble_out: "#6e3826",
            bubble_out_fg: "#fff5f0",
            bubble_in: "#2b2621",
            bubble_in_fg: "#f0e8e0",
            input_bg: "#26221e",
            border: "rgba(217, 119, 87, 0.24)",
        },
        "midnight" => ThemePalette {
            window_bg: "#0b101b",
            view_bg: "#0f1626",
            header_bg: "#131c30",
            card_bg: "#1a2640",
            popover_bg: "#131c30",
            accent_bg: "#91b2e9",
            accent_fg: "#0b101b",
            bubble_out: "#263b63",
            bubble_out_fg: "#eef4ff",
            bubble_in: "#182338",
            bubble_in_fg: "#dce6f7",
            input_bg: "#151f33",
            border: "rgba(145, 178, 233, 0.22)",
        },
        "jade" => ThemePalette {
            window_bg: "#09120f",
            view_bg: "#0c1814",
            header_bg: "#10201b",
            card_bg: "#162b24",
            popover_bg: "#10201b",
            accent_bg: "#34d399",
            accent_fg: "#052e22",
            bubble_out: "#0d5943",
            bubble_out_fg: "#ecfdf5",
            bubble_in: "#142720",
            bubble_in_fg: "#d1fae5",
            input_bg: "#11221c",
            border: "rgba(52, 211, 153, 0.22)",
        },
        "pure-black" => ThemePalette {
            window_bg: "#000000",
            view_bg: "#000000",
            header_bg: "#050505",
            card_bg: "#111111",
            popover_bg: "#0a0a0a",
            accent_bg: "#ffffff",
            accent_fg: "#000000",
            bubble_out: "#1f1f1f",
            bubble_out_fg: "#ffffff",
            bubble_in: "#121212",
            bubble_in_fg: "#e5e5e5",
            input_bg: "#0e0e0e",
            border: "rgba(255, 255, 255, 0.14)",
        },
        "zinc" => ThemePalette {
            window_bg: "#09090b",
            view_bg: "#0c0c0f",
            header_bg: "#111114",
            card_bg: "#18181b",
            popover_bg: "#18181b",
            accent_bg: "#e4e4e7",
            accent_fg: "#09090b",
            bubble_out: "#27272a",
            bubble_out_fg: "#fafafa",
            bubble_in: "#18181b",
            bubble_in_fg: "#e4e4e7",
            input_bg: "#18181b",
            border: "rgba(255, 255, 255, 0.11)",
        },
        "slate" => ThemePalette {
            window_bg: "#020617",
            view_bg: "#080f1e",
            header_bg: "#0f172a",
            card_bg: "#1e293b",
            popover_bg: "#0f172a",
            accent_bg: "#cbd5e1",
            accent_fg: "#0f172a",
            bubble_out: "#1e293b",
            bubble_out_fg: "#f8fafc",
            bubble_in: "#0f172a",
            bubble_in_fg: "#e2e8f0",
            input_bg: "#0f172a",
            border: "rgba(148, 163, 184, 0.16)",
        },
        "neutral" => ThemePalette {
            window_bg: "#0a0a0a",
            view_bg: "#0e0e0e",
            header_bg: "#141414",
            card_bg: "#1c1c1c",
            popover_bg: "#171717",
            accent_bg: "#e5e5e5",
            accent_fg: "#0a0a0a",
            bubble_out: "#262626",
            bubble_out_fg: "#fafafa",
            bubble_in: "#171717",
            bubble_in_fg: "#e5e5e5",
            input_bg: "#171717",
            border: "rgba(255, 255, 255, 0.10)",
        },
        "stone" => ThemePalette {
            window_bg: "#0c0a09",
            view_bg: "#110f0d",
            header_bg: "#171412",
            card_bg: "#1c1917",
            popover_bg: "#1c1917",
            accent_bg: "#e7e5e4",
            accent_fg: "#1c1917",
            bubble_out: "#292524",
            bubble_out_fg: "#fafaf9",
            bubble_in: "#1c1917",
            bubble_in_fg: "#e7e5e4",
            input_bg: "#1c1917",
            border: "rgba(231, 229, 228, 0.11)",
        },
        "blue" => ThemePalette {
            window_bg: "#090d16",
            view_bg: "#0b1120",
            header_bg: "#0f172a",
            card_bg: "#172033",
            popover_bg: "#111827",
            accent_bg: "#3b82f6",
            accent_fg: "#ffffff",
            bubble_out: "#1d4ed8",
            bubble_out_fg: "#ffffff",
            bubble_in: "#172033",
            bubble_in_fg: "#e2e8f0",
            input_bg: "#111827",
            border: "rgba(59, 130, 246, 0.22)",
        },
        "indigo" => ThemePalette {
            window_bg: "#0b0b18",
            view_bg: "#0f1021",
            header_bg: "#14152b",
            card_bg: "#1c1e3a",
            popover_bg: "#161730",
            accent_bg: "#6366f1",
            accent_fg: "#ffffff",
            bubble_out: "#4338ca",
            bubble_out_fg: "#ffffff",
            bubble_in: "#1c1e3a",
            bubble_in_fg: "#e0e7ff",
            input_bg: "#161730",
            border: "rgba(99, 102, 241, 0.24)",
        },
        "violet" => ThemePalette {
            window_bg: "#0d0914",
            view_bg: "#120c1c",
            header_bg: "#181026",
            card_bg: "#211634",
            popover_bg: "#1a112a",
            accent_bg: "#8b5cf6",
            accent_fg: "#ffffff",
            bubble_out: "#6d28d9",
            bubble_out_fg: "#ffffff",
            bubble_in: "#211634",
            bubble_in_fg: "#ede9fe",
            input_bg: "#1a112a",
            border: "rgba(139, 92, 246, 0.24)",
        },
        "rose" => ThemePalette {
            window_bg: "#12090d",
            view_bg: "#170c11",
            header_bg: "#1f1017",
            card_bg: "#29151f",
            popover_bg: "#201118",
            accent_bg: "#f43f5e",
            accent_fg: "#ffffff",
            bubble_out: "#be123c",
            bubble_out_fg: "#ffffff",
            bubble_in: "#29151f",
            bubble_in_fg: "#ffe4e6",
            input_bg: "#201118",
            border: "rgba(244, 63, 94, 0.22)",
        },
        "amber" => ThemePalette {
            window_bg: "#110d08",
            view_bg: "#16110a",
            header_bg: "#1d170e",
            card_bg: "#261e12",
            popover_bg: "#1e170e",
            accent_bg: "#f59e0b",
            accent_fg: "#110d08",
            bubble_out: "#92400e",
            bubble_out_fg: "#fef3c7",
            bubble_in: "#261e12",
            bubble_in_fg: "#fde68a",
            input_bg: "#1e170e",
            border: "rgba(245, 158, 11, 0.22)",
        },
        "emerald" => ThemePalette {
            window_bg: "#07110d",
            view_bg: "#091611",
            header_bg: "#0d1f18",
            card_bg: "#122a21",
            popover_bg: "#0e221a",
            accent_bg: "#10b981",
            accent_fg: "#042f2e",
            bubble_out: "#065f46",
            bubble_out_fg: "#ecfdf5",
            bubble_in: "#122a21",
            bubble_in_fg: "#d1fae5",
            input_bg: "#0e221a",
            border: "rgba(16, 185, 129, 0.22)",
        },
        "catppuccin" => ThemePalette {
            window_bg: "#11111b",
            view_bg: "#181825",
            header_bg: "#1e1e2e",
            card_bg: "#242437",
            popover_bg: "#1e1e2e",
            accent_bg: "#cba6f7",
            accent_fg: "#11111b",
            bubble_out: "#313244",
            bubble_out_fg: "#cdd6f4",
            bubble_in: "#242437",
            bubble_in_fg: "#cdd6f4",
            input_bg: "#1e1e2e",
            border: "rgba(203, 166, 247, 0.18)",
        },
        "tokyo-night" => ThemePalette {
            window_bg: "#16161e",
            view_bg: "#1a1b26",
            header_bg: "#1f2335",
            card_bg: "#24283b",
            popover_bg: "#1f2335",
            accent_bg: "#7aa2f7",
            accent_fg: "#16161e",
            bubble_out: "#2e3c64",
            bubble_out_fg: "#c0caf5",
            bubble_in: "#24283b",
            bubble_in_fg: "#c0caf5",
            input_bg: "#1f2335",
            border: "rgba(122, 162, 247, 0.20)",
        },
        "nord" => ThemePalette {
            window_bg: "#242933",
            view_bg: "#2e3440",
            header_bg: "#2e3440",
            card_bg: "#3b4252",
            popover_bg: "#3b4252",
            accent_bg: "#88c0d0",
            accent_fg: "#242933",
            bubble_out: "#4c566a",
            bubble_out_fg: "#eceff4",
            bubble_in: "#3b4252",
            bubble_in_fg: "#e5e9f0",
            input_bg: "#3b4252",
            border: "rgba(136, 192, 208, 0.18)",
        },
        "dracula" => ThemePalette {
            window_bg: "#1e1f29",
            view_bg: "#282a36",
            header_bg: "#21222c",
            card_bg: "#343746",
            popover_bg: "#282a36",
            accent_bg: "#bd93f9",
            accent_fg: "#1e1f29",
            bubble_out: "#44475a",
            bubble_out_fg: "#f8f8f2",
            bubble_in: "#343746",
            bubble_in_fg: "#f8f8f2",
            input_bg: "#21222c",
            border: "rgba(189, 147, 249, 0.22)",
        },
        "gruvbox" => ThemePalette {
            window_bg: "#1d2021",
            view_bg: "#282828",
            header_bg: "#242424",
            card_bg: "#32302f",
            popover_bg: "#282828",
            accent_bg: "#fabd2f",
            accent_fg: "#1d2021",
            bubble_out: "#504945",
            bubble_out_fg: "#ebdbb2",
            bubble_in: "#32302f",
            bubble_in_fg: "#ebdbb2",
            input_bg: "#32302f",
            border: "rgba(250, 189, 47, 0.20)",
        },
        _ => return None,
    };
    Some(p)
}

/// Apply the selected Paseo color theme palette via a live GTK4 CssProvider.
pub fn apply_color_theme(color_theme: &str, mode: &str) {
    thread_local! {
        static THEME_PROVIDER: std::cell::RefCell<Option<gtk4::CssProvider>> =
            const { std::cell::RefCell::new(None) };
    }
    let Some(display) = gtk4::gdk::Display::default() else {
        return;
    };
    let dark = match mode {
        "light" => false,
        "dark" => true,
        _ => adw::StyleManager::default().is_dark(),
    };

    let css = if let Some(p) = palette_for(color_theme, dark) {
        format!(
            "
@define-color window_bg_color {window_bg};
@define-color view_bg_color {view_bg};
@define-color headerbar_bg_color {header_bg};
@define-color sidebar_bg_color {header_bg};
@define-color card_bg_color {card_bg};
@define-color popover_bg_color {popover_bg};
@define-color dialog_bg_color {popover_bg};
@define-color accent_bg_color {accent_bg};
@define-color accent_color {accent_bg};
@define-color accent_fg_color {accent_fg};

box.message-bubble-out {{
    background-color: {bubble_out};
    color: {bubble_out_fg};
}}
box.message-bubble-in {{
    background-color: {bubble_in};
    color: {bubble_in_fg};
}}
box.message-input-frame {{
    background-color: {input_bg};
    border-color: {border};
}}
box.icon-rail {{
    background-color: {window_bg};
    border-right: 1px solid {border};
}}
",
            window_bg = p.window_bg,
            view_bg = p.view_bg,
            header_bg = p.header_bg,
            card_bg = p.card_bg,
            popover_bg = p.popover_bg,
            accent_bg = p.accent_bg,
            accent_fg = p.accent_fg,
            bubble_out = p.bubble_out,
            bubble_out_fg = p.bubble_out_fg,
            bubble_in = p.bubble_in,
            bubble_in_fg = p.bubble_in_fg,
            input_bg = p.input_bg,
            border = p.border,
        )
    } else {
        String::new()
    };

    THEME_PROVIDER.with(|slot| {
        let mut slot = slot.borrow_mut();
        let provider = slot.get_or_insert_with(|| {
            let p = gtk4::CssProvider::new();
            gtk4::style_context_add_provider_for_display(
                &display,
                &p,
                gtk4::STYLE_PROVIDER_PRIORITY_USER + 1,
            );
            p
        });
        provider.load_from_string(&css);
    });
}

/// Apply the selected theme via libadwaita's StyleManager.
pub fn apply_theme(theme: &str) {
    let sm = adw::StyleManager::default();
    match theme {
        "light" => sm.set_color_scheme(adw::ColorScheme::ForceLight),
        "dark" => sm.set_color_scheme(adw::ColorScheme::ForceDark),
        _ => sm.set_color_scheme(adw::ColorScheme::Default),
    }
}

/// Read the currently active scale from GDK_DPI_SCALE (set in main.rs before GTK init).
pub fn current_effective_zoom() -> f64 {
    std::env::var("GDK_DPI_SCALE")
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(1.0)
}

/// Format a zoom level for display: "Auto (150%)" or "125%"
fn zoom_label(level: f64) -> String {
    if level <= 0.0 {
        let effective = current_effective_zoom();
        format!("Auto ({:.0}%)", effective * 100.0)
    } else {
        format!("{:.0}%", level * 100.0)
    }
}

/// Pop a single non-blocking status dialog the moment Gaia pair is
/// requested, and progress its body in place as `gm_qr_state::gaia_status`
/// advances. When the runtime publishes an emoji to verify, swap the
/// dialog into a Confirm/Reject prompt and forward the user's answer via
/// `answer_gaia_confirmation`. Auto-closes ~3 seconds after Success or
/// Failed.
///
/// Polled at 4Hz; the timer self-cancels once the dialog is gone.
pub fn start_gaia_status_dialog(parent: gtk4::Window) {
    use std::cell::RefCell;
    use std::rc::Rc;

    use crate::gm_qr_state::GaiaStatus;

    // Build a persistent dialog with custom content. We deliberately
    // avoid adw::AlertDialog because it auto-closes on every response
    // click — that destroys the dialog the moment the user picks an
    // account, so the emoji-verification step never gets a chance to
    // render. With adw::Dialog + raw gtk4::Buttons, the dialog stays
    // open until WE close it.
    let dialog = adw::Dialog::new();
    dialog.set_title("Pair via Firefox");
    dialog.set_content_width(480);
    dialog.set_can_close(true);

    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&adw::WindowTitle::new("Pair via Firefox", "")));
    toolbar.add_top_bar(&header);

    let outer = gtk4::Box::new(gtk4::Orientation::Vertical, 18);
    outer.set_margin_top(24);
    outer.set_margin_bottom(24);
    outer.set_margin_start(24);
    outer.set_margin_end(24);
    outer.set_size_request(420, -1);

    let heading_label = gtk4::Label::new(Some("Setting up…"));
    heading_label.set_xalign(0.0);
    heading_label.add_css_class("title-2");
    heading_label.set_wrap(true);
    outer.append(&heading_label);

    let body_label = gtk4::Label::new(Some(&GaiaStatus::Starting.human()));
    body_label.set_xalign(0.0);
    body_label.set_wrap(true);
    body_label.set_use_markup(true);
    outer.append(&body_label);

    // Container that gets repopulated per phase: account-picker buttons,
    // emoji-confirm Confirm/Reject buttons, etc. Always cleared before
    // appending new buttons.
    let actions_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    outer.append(&actions_box);

    let cancel_btn = gtk4::Button::with_label("Cancel");
    cancel_btn.set_halign(gtk4::Align::End);
    cancel_btn.add_css_class("destructive-action");
    outer.append(&cancel_btn);

    toolbar.set_content(Some(&outer));
    dialog.set_child(Some(&toolbar));
    dialog.present(Some(&parent));

    let cancelled = Rc::new(RefCell::new(false));
    {
        let dialog_weak = dialog.downgrade();
        let cancelled_c = cancelled.clone();
        cancel_btn.connect_clicked(move |_| {
            log::info!("gaia dialog: user clicked Cancel");
            // Signal both possible waiters to abort cleanly.
            crate::gm_qr_state::answer_chosen_authuser(0); // best-effort no-op if not waiting
            crate::gm_qr_state::answer_gaia_confirmation(false);
            *cancelled_c.borrow_mut() = true;
            if let Some(dialog) = dialog_weak.upgrade() {
                dialog.close();
            }
        });
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Phase {
        Status,
        AccountPicker,
        EmojiConfirm,
        AwaitingPhone,
        Closing,
    }
    let phase = Rc::new(RefCell::new(Phase::Status));
    let phase_for_close = phase.clone();
    let last_status: Rc<RefCell<Option<GaiaStatus>>> = Rc::new(RefCell::new(None));
    let close_at: Rc<RefCell<Option<std::time::Instant>>> = Rc::new(RefCell::new(None));

    // Per-tick state-machine. 4Hz is fast enough that all transitions
    // feel instant but slow enough not to hammer the lock.
    let dialog_weak = dialog.downgrade();
    let parent_weak = parent.downgrade();
    let actions_box_w = actions_box.clone();
    let heading_w = heading_label.clone();
    let body_w = body_label.clone();
    gtk4::glib::timeout_add_local(std::time::Duration::from_millis(250), move || {
        let Some(dialog) = dialog_weak.upgrade() else {
            log::info!("gaia dialog: widget gone, stopping timer");
            return gtk4::glib::ControlFlow::Break;
        };
        if matches!(*phase.borrow(), Phase::Closing) {
            return gtk4::glib::ControlFlow::Break;
        }
        // Auto-close after a terminal status with a 3s grace.
        if let Some(t) = *close_at.borrow()
            && std::time::Instant::now() >= t
        {
            log::info!("gaia dialog: auto-close after terminal status");
            *phase.borrow_mut() = Phase::Closing;
            dialog.close();
            return gtk4::glib::ControlFlow::Break;
        }

        let status = crate::gm_qr_state::get_gaia_status();
        let emoji = crate::gm_qr_state::get_gaia_emoji();
        let accounts = crate::gm_qr_state::get_available_accounts();

        let want_phase = if emoji.is_some() && matches!(status, GaiaStatus::WaitingForEmoji) {
            Phase::EmojiConfirm
        } else if emoji.is_some() && matches!(status, GaiaStatus::AwaitingPhone) {
            Phase::AwaitingPhone
        } else if accounts.is_some() && matches!(status, GaiaStatus::PickingAccount) {
            Phase::AccountPicker
        } else {
            Phase::Status
        };

        // Phase transitions: rebuild the action area.
        if want_phase != *phase.borrow() {
            log::info!(
                "gaia dialog: phase {:?} → {:?} (status={:?}, accounts={}, emoji={})",
                *phase.borrow(),
                want_phase,
                status,
                accounts.as_ref().map(|v| v.len()).unwrap_or(0),
                emoji.is_some(),
            );
            clear_box(&actions_box_w);
            match want_phase {
                Phase::AccountPicker => {
                    let list = accounts.clone().unwrap();
                    heading_w.set_label("Pick a Google account");
                    body_w.set_label(
                            "Several accounts are signed in to Firefox. Choose the one that has Google Messages on your phone:",
                        );
                    for acct in &list {
                        let label = if acct.display_name.is_empty() {
                            acct.email.clone()
                        } else {
                            format!("{}  ({})", acct.email, acct.display_name)
                        };
                        let btn = gtk4::Button::with_label(&label);
                        btn.add_css_class("pill");
                        let n = acct.authuser;
                        btn.connect_clicked(move |_| {
                            log::info!("gaia dialog: user picked authuser={n}");
                            crate::gm_qr_state::answer_chosen_authuser(n);
                        });
                        actions_box_w.append(&btn);
                    }
                }
                Phase::EmojiConfirm => {
                    let e = emoji.clone().unwrap_or_default();
                    heading_w.set_label("Verify pairing emoji");
                    body_w.set_markup(&format!(
                            "Your phone should be showing this emoji:\n\n\
                             <span size=\"xx-large\">{e}</span>\n\n\
                             Tap \"Yes, this matches\" on the phone, then click <b>Confirm</b> here.\n\
                             If they don't match, click <b>Reject</b>.",
                        ));
                    let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
                    row.set_halign(gtk4::Align::End);
                    let reject = gtk4::Button::with_label("Reject");
                    reject.add_css_class("destructive-action");
                    reject.connect_clicked(|_| {
                        log::info!("gaia dialog: user rejected emoji");
                        crate::gm_qr_state::answer_gaia_confirmation(false);
                    });
                    row.append(&reject);
                    let confirm = gtk4::Button::with_label("Confirm");
                    confirm.add_css_class("suggested-action");
                    confirm.connect_clicked(|_| {
                        log::info!("gaia dialog: user confirmed emoji");
                        crate::gm_qr_state::answer_gaia_confirmation(true);
                    });
                    row.append(&confirm);
                    actions_box_w.append(&row);
                }
                Phase::AwaitingPhone => {
                    let e = emoji.clone().unwrap_or_default();
                    heading_w.set_label("Almost done — confirm on phone");
                    body_w.set_markup(&format!(
                        "<span size=\"xx-large\">{e}</span>\n\n\
                             Your phone is now showing this emoji. \
                             Tap <b>\"Yes, this matches\"</b> on the phone to finish pairing. \
                             This window will close automatically once your phone confirms.",
                    ));
                    // No action buttons here — the next move is on the phone.
                }
                Phase::Status => {
                    heading_w.set_label("Pair via Firefox");
                    body_w.set_label(&status.human());
                }
                Phase::Closing => {}
            }
            *phase.borrow_mut() = want_phase;
            *last_status.borrow_mut() = Some(status.clone());
        } else if want_phase == Phase::Status {
            // Same phase, just refresh body text on status change.
            let stale = last_status.borrow().as_ref() != Some(&status);
            if stale {
                log::info!("gaia dialog: status update → {:?}", status);
                body_w.set_label(&status.human());
                *last_status.borrow_mut() = Some(status.clone());
            }
        }

        // Schedule auto-close on terminal states.
        if matches!(status, GaiaStatus::Success | GaiaStatus::Failed(_))
            && close_at.borrow().is_none()
        {
            *close_at.borrow_mut() =
                Some(std::time::Instant::now() + std::time::Duration::from_secs(3));
        }

        // If parent window is dead, stop polling.
        if parent_weak.upgrade().is_none() {
            log::info!("gaia dialog: parent gone, stopping timer");
            return gtk4::glib::ControlFlow::Break;
        }

        gtk4::glib::ControlFlow::Continue
    });

    // When the dialog itself is closed (via Cancel, ESC, or our own
    // close()), stop polling. Avoid leaking the timer into the next
    // pairing attempt.
    {
        dialog.connect_closed(move |_| {
            log::info!("gaia dialog: closed");
            *phase_for_close.borrow_mut() = Phase::Closing;
        });
    }

    // Ensure cancelled flag wired up (suppresses warnings about unused
    // capture if never inspected — kept for future use).
    let _ = cancelled;
}

/// Read the Gaia account's email from the persisted auth file, if any.
/// Returns `None` if the file is missing, isn't valid JSON, or has no
/// `gaia_account_email` (e.g. a QR-paired session).
fn read_gaia_account_email() -> Option<String> {
    let path = std::path::PathBuf::from("gmessages-auth.json");
    let bytes = std::fs::read(&path).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    v.get("gaia_account_email")?.as_str().map(|s| s.to_string())
}

/// Remove all children of a gtk4::Box.
fn clear_box(b: &gtk4::Box) {
    while let Some(child) = b.first_child() {
        b.remove(&child);
    }
}

#[cfg(test)]
mod tests {
    use super::AppSettings;

    #[test]
    fn settings_without_sidebar_width_remain_compatible() {
        let settings: AppSettings = serde_json::from_str(r#"{"theme":"light"}"#).unwrap();
        assert_eq!(settings.theme, "light");
        assert_eq!(settings.sidebar_width, None);
    }
}
