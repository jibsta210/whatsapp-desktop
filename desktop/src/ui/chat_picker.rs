//! Universal chat/contact picker dialog.
//! Used by: forward messages, share contact, and any future feature needing a chat selection.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{
    Align, Box, Button, Label, ListBox, ListBoxRow, Orientation, ScrolledWindow, SearchEntry,
};
use libadwaita as adw;

use crate::bridge::ChatSummary;

const INITIAL_ROWS: usize = 60;
const PAGE_ROWS: usize = 50;
const MAX_SEARCH_ROWS: usize = 50;

/// Result returned when user picks chats.
pub enum PickerResult {
    /// User selected one or more chats
    Selected(Vec<String>), // chat_id list
    /// User cancelled
    Cancelled,
}

#[derive(Clone)]
struct PickerEntry {
    id: String,
    name: String,
    name_lower: String,
    id_lower: String,
    avatar_path: PathBuf,
}

/// Resolve the best display name for each chat when the caller didn't supply
/// already-resolved summaries. Uses the in-memory global contact directory
/// without touching disk redundantly.
fn resolve_chat_names(chats: Vec<ChatSummary>) -> Vec<ChatSummary> {
    let dir = crate::contacts::global();
    chats
        .into_iter()
        .map(|mut c| {
            if let Some(name) = dir.lookup(&c.id) {
                c.name = name;
            }
            c
        })
        .collect()
}

/// Open a modal chat picker dialog.
pub fn show_chat_picker(
    title: &str,
    multi_select: bool,
    parent: Option<&gtk4::Window>,
    callback: impl Fn(Vec<String>) + 'static,
) {
    let chats = resolve_chat_names(crate::ui::runtime::load_chats());
    if chats.is_empty() {
        return;
    }
    show_chat_picker_with_chats(title, multi_select, parent, &chats, &[], callback);
}

/// Open a modal chat picker with pre-selected chat IDs (shown as checked).
pub fn show_chat_picker_preselected(
    title: &str,
    parent: Option<&gtk4::Window>,
    pre_selected: &[String],
    callback: impl Fn(Vec<String>) + 'static,
) {
    let chats = resolve_chat_names(crate::ui::runtime::load_chats());
    if chats.is_empty() {
        return;
    }
    show_chat_picker_with_chats(title, true, parent, &chats, pre_selected, callback);
}

/// Open picker with pre-loaded chat list.
/// `pre_selected` — chat IDs that should start checked (multi-select only).
pub fn show_chat_picker_with_chats(
    title: &str,
    multi_select: bool,
    parent: Option<&gtk4::Window>,
    chats: &[ChatSummary],
    pre_selected: &[String],
    callback: impl Fn(Vec<String>) + 'static,
) {
    let win = gtk4::Window::builder()
        .title(title)
        .default_width(500)
        .default_height(800)
        .modal(true)
        .build();
    win.add_css_class("modal-fade");
    if let Some(p) = parent {
        win.set_transient_for(Some(p));
    }

    let vbox = Box::new(Orientation::Vertical, 0);

    let search = SearchEntry::new();
    search.set_placeholder_text(Some("Search chats…"));
    search.set_hexpand(true);
    search.set_size_request(-1, 42);
    search.add_css_class("search-rounded");
    search.set_margin_start(12);
    search.set_margin_end(12);
    search.set_margin_top(14);
    search.set_margin_bottom(10);

    let list = ListBox::new();
    list.add_css_class("navigation-sidebar");
    if multi_select {
        list.set_selection_mode(gtk4::SelectionMode::None);
    } else {
        list.set_selection_mode(gtk4::SelectionMode::Single);
    }

    let selected: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(pre_selected.to_vec()));
    let selected_set: Rc<RefCell<HashSet<String>>> =
        Rc::new(RefCell::new(pre_selected.iter().cloned().collect()));

    // Bottom bar for multi-select
    let bottom_bar = Box::new(Orientation::Horizontal, 8);
    bottom_bar.set_margin_start(12);
    bottom_bar.set_margin_end(12);
    bottom_bar.set_margin_top(8);
    bottom_bar.set_margin_bottom(12);

    let count_label = Label::new(Some("Select chats"));
    count_label.set_hexpand(true);
    count_label.set_halign(Align::Start);
    count_label.add_css_class("dim-label");
    let send_btn = Button::with_label("OK");
    send_btn.add_css_class("suggested-action");
    if multi_select {
        let n = pre_selected.len();
        if n > 0 {
            count_label.set_text(&format!("{n} selected"));
            send_btn.set_sensitive(true);
        } else {
            send_btn.set_sensitive(false);
        }
    }
    bottom_bar.append(&count_label);
    bottom_bar.append(&send_btn);

    // Pre-index all chats once in memory (<1ms for ~3,700 chats). Only a tiny
    // window of rows is ever materialized as GTK widgets, so opening and
    // typing in the search box stay instant regardless of chat count.
    let pre_set: HashSet<&str> = pre_selected.iter().map(|s| s.as_str()).collect();
    let mut entries: Vec<PickerEntry> = chats
        .iter()
        .filter(|c| !c.id.contains("@broadcast"))
        .map(|c| {
            let safe = c.id.replace(['/', '\\', '@', ':'], "_");
            PickerEntry {
                id_lower: c.id.to_lowercase(),
                name_lower: c.name.to_lowercase(),
                id: c.id.clone(),
                name: c.name.clone(),
                avatar_path: PathBuf::from("wa_avatars").join(format!("{safe}.jpg")),
            }
        })
        .collect();
    // Float pre-selected chats to the top so the user sees them immediately.
    if !pre_set.is_empty() {
        entries.sort_by_key(|e| !pre_set.contains(e.id.as_str()));
    }
    let entries = Rc::new(entries);

    let make_row: Rc<dyn Fn(&PickerEntry)> = {
        let list = list.clone();
        let selected = selected.clone();
        let selected_set = selected_set.clone();
        let count_label = count_label.clone();
        let send_btn = send_btn.clone();
        Rc::new(move |entry: &PickerEntry| {
            let row = ListBoxRow::new();
            row.set_size_request(-1, 64);
            let hbox = Box::new(Orientation::Horizontal, 12);
            hbox.set_margin_start(12);
            hbox.set_margin_end(12);
            hbox.set_margin_top(8);
            hbox.set_margin_bottom(8);

            if multi_select {
                let check = gtk4::CheckButton::new();
                if selected_set.borrow().contains(&entry.id) {
                    check.set_active(true);
                }
                let chat_id = entry.id.clone();
                let sel = selected.clone();
                let sel_set = selected_set.clone();
                let lbl_ref = count_label.clone();
                let btn_ref = send_btn.clone();
                check.connect_toggled(move |cb| {
                    let mut s = sel.borrow_mut();
                    let mut ss = sel_set.borrow_mut();
                    if cb.is_active() {
                        if ss.insert(chat_id.clone()) {
                            s.push(chat_id.clone());
                        }
                    } else if ss.remove(&chat_id) {
                        s.retain(|id| id != &chat_id);
                    }
                    let n = s.len();
                    let text = if n == 0 {
                        "Select chats".to_string()
                    } else {
                        format!("{n} selected")
                    };
                    lbl_ref.set_text(&text);
                    btn_ref.set_sensitive(n > 0);
                });
                hbox.append(&check);
            }

            let av = adw::Avatar::new(44, Some(&entry.name), true);
            if let Some(tex) =
                crate::ui::texture_cache::texture_thumbnail(&entry.avatar_path, 96)
            {
                av.set_custom_image(Some(&tex));
            }

            let name_lbl = Label::new(Some(&entry.name));
            name_lbl.set_hexpand(true);
            name_lbl.set_halign(Align::Start);
            name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);

            hbox.append(&av);
            hbox.append(&name_lbl);
            row.set_child(Some(&hbox));
            row.set_widget_name(&entry.id);
            list.append(&row);
        })
    };

    // Track how many rows of the unfiltered list are currently materialized.
    let rendered_count = Rc::new(Cell::new(0usize));
    let active_query = Rc::new(RefCell::new(String::new()));

    // Render initial visible slice synchronously (<5ms for 60 rows).
    let initial = entries.len().min(INITIAL_ROWS);
    for entry in &entries[..initial] {
        make_row(entry);
    }
    rendered_count.set(initial);

    let scroll = ScrolledWindow::new();
    scroll.set_child(Some(&list));
    scroll.set_vexpand(true);
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);

    // Load more rows on demand when scrolling near the bottom (unfiltered mode).
    {
        let entries_c = entries.clone();
        let make_row_c = make_row.clone();
        let rendered_c = rendered_count.clone();
        let query_c = active_query.clone();
        scroll.vadjustment().connect_value_changed(move |adj| {
            if !query_c.borrow().is_empty() {
                return;
            }
            let remaining_px = adj.upper() - adj.page_size() - adj.value();
            if remaining_px > 300.0 {
                return;
            }
            let cur = rendered_c.get();
            if cur >= entries_c.len() {
                return;
            }
            let end = (cur + PAGE_ROWS).min(entries_c.len());
            for entry in &entries_c[cur..end] {
                make_row_c(entry);
            }
            rendered_c.set(end);
        });
    }

    // Fast in-memory search (debounced 40ms): filters the pre-lowercased Vec
    // and materializes at most MAX_SEARCH_ROWS widgets.
    {
        let entries_c = entries.clone();
        let make_row_c = make_row.clone();
        let list_weak = list.downgrade();
        let rendered_c = rendered_count.clone();
        let query_c = active_query.clone();
        let scroll_c = scroll.clone();
        let debounce_gen = Rc::new(Cell::new(0u64));
        search.connect_search_changed(move |entry| {
            let q = entry.text().trim().to_lowercase();
            let seq = debounce_gen.get().wrapping_add(1);
            debounce_gen.set(seq);
            let gen_ref = debounce_gen.clone();
            let entries_c = entries_c.clone();
            let make_row_c = make_row_c.clone();
            let list_weak = list_weak.clone();
            let rendered_c = rendered_c.clone();
            let query_c = query_c.clone();
            let scroll_c = scroll_c.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(40), move || {
                if gen_ref.get() != seq {
                    return;
                }
                let Some(list) = list_weak.upgrade() else {
                    return;
                };
                *query_c.borrow_mut() = q.clone();
                while let Some(child) = list.first_child() {
                    list.remove(&child);
                }
                scroll_c.vadjustment().set_value(0.0);
                if q.is_empty() {
                    let initial = entries_c.len().min(INITIAL_ROWS);
                    for item in &entries_c[..initial] {
                        make_row_c(item);
                    }
                    rendered_c.set(initial);
                } else {
                    let q_digits: String = q.chars().filter(|c| c.is_ascii_digit()).collect();
                    let mut count = 0usize;
                    for item in entries_c.iter() {
                        let matched = item.name_lower.contains(&q)
                            || (!q_digits.is_empty() && item.id_lower.contains(&q_digits));
                        if matched {
                            make_row_c(item);
                            count += 1;
                            if count >= MAX_SEARCH_ROWS {
                                break;
                            }
                        }
                    }
                    rendered_c.set(count);
                }
            });
        });
    }

    // Row click for single-select: select and close
    if !multi_select {
        let cb = Rc::new(callback);
        let win_weak = win.downgrade();
        list.connect_row_activated(move |_, row| {
            let id = row.widget_name().to_string();
            cb(vec![id]);
            if let Some(win) = win_weak.upgrade() {
                win.close();
            }
        });
    } else {
        // Row click toggles checkbox
        list.connect_row_activated(move |_, row| {
            if let Some(hbox) = row.child()
                && let Some(first) = hbox.first_child()
                && let Ok(cb) = first.downcast::<gtk4::CheckButton>()
            {
                cb.set_active(!cb.is_active());
            }
        });

        // OK button for multi-select
        let cb = Rc::new(callback);
        let sel_ref = selected.clone();
        let win_weak = win.downgrade();
        send_btn.connect_clicked(move |_| {
            let ids = sel_ref.borrow().clone();
            cb(ids);
            if let Some(win) = win_weak.upgrade() {
                win.close();
            }
        });
    }

    vbox.append(&search);
    vbox.append(&scroll);
    if multi_select {
        vbox.append(&gtk4::Separator::new(Orientation::Horizontal));
        vbox.append(&bottom_bar);
    }
    win.set_child(Some(&vbox));
    win.present();
    search.grab_focus();
}
