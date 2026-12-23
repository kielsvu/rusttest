use leptos::prelude::*;
use wasm_bindgen::JsCast;
use std::time::Duration;

pub fn win() -> web_sys::Window {
    web_sys::window().expect("no window")
}

fn store() -> Option<web_sys::Storage> {
    win().session_storage().ok().flatten()
}
pub fn ss_get(key: &str) -> Option<String> {
    store()?.get_item(key).ok().flatten()
}
pub fn ss_set(key: &str, val: &str) {
    if let Some(s) = store() {
        let _ = s.set_item(key, val);
    }
}
pub fn ss_del(key: &str) {
    if let Some(s) = store() {
        let _ = s.remove_item(key);
    }
}

pub fn intro_played() -> bool {
    ss_get("introPlayed").as_deref() == Some("true")
}
pub fn set_intro_played() {
    ss_set("introPlayed", "true")
}

pub fn pathname() -> String {
    win().location().pathname().unwrap_or_default()
}
pub fn hash() -> String {
    win().location().hash().unwrap_or_default()
}
pub fn scroll_y() -> f64 {
    win().scroll_y().unwrap_or(0.0)
}
pub fn width() -> f64 {
    win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1024.0)
}
pub fn is_mobile() -> bool {
    width() < 768.0
}

pub fn is_reload() -> bool {
    let Some(perf) = win().performance() else { return false };
    let entry = perf.get_entries_by_type("navigation").get(0);
    js_sys::Reflect::get(&entry, &"type".into())
        .ok()
        .and_then(|v| v.as_string())
        .as_deref()
        == Some("reload")
}

pub fn refresh_redirect() {
    if is_reload() && pathname() == "/" && !hash().is_empty() {
        for k in ["introPlayed", "heroPlayed", "navbarPlayed"] {
            ss_del(k);
        }
        let _ = win().location().replace("/");
    }
}

pub fn after(ms: u64, f: impl FnOnce() + 'static) {
    set_timeout(f, Duration::from_millis(ms));
}

pub fn scroll_to_id(id: &str) {
    let Some(el) = win().document().and_then(|d| d.get_element_by_id(id)) else { return };
    let start = scroll_y();
    let dist = el.get_bounding_client_rect().top() + start - 3.0 - start;
    if dist.abs() < 2.0 {
        return;
    }
    step(start, dist, js_sys::Date::now());
}

fn step(start: f64, dist: f64, t0: f64) {
    let p = ((js_sys::Date::now() - t0) / 520.0).min(1.0);
    let e = if p < 0.5 { 2.0 * p * p } else { -1.0 + (4.0 - 2.0 * p) * p };
    win().scroll_to_with_x_and_y(0.0, start + dist * e);
    if p < 1.0 {
        request_animation_frame(move || step(start, dist, t0));
    }
}

fn by_id(id: &str) -> Option<web_sys::HtmlElement> {
    win().document()?.get_element_by_id(id)?.dyn_into().ok()
}

pub fn grid_collapsed() -> Option<f64> {
    let third = by_id("project_2")?;
    Some((third.offset_top() + third.offset_height() + 8) as f64)
}

pub fn grid_full() -> Option<f64> {
    Some(by_id("project_grid")?.scroll_height() as f64)
}
