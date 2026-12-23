use crate::icons::Icon;
use crate::util::*;
use leptos::{ev, prelude::*};

const nav_items: [(&str, &str); 4] = [
    ("Home", "home"),
    ("About", "about"),
    ("Portfolio", "portfolio"),
    ("Contact", "contact"),
];

#[component]
pub fn Navbar() -> impl IntoView {
    let (scrolled, set_scrolled) = signal(false);
    let (mobile, set_mobile) = signal(is_mobile());
    let (open, set_open) = signal(false);
    let (active, set_active) = signal("home");
    let (shown, set_shown) = signal(ss_get("navbarPlayed").is_some());

    if !shown.get_untracked() {
        after(3800, move || {
            let _ = set_shown.try_set(true);
            ss_set("navbarPlayed", "true");
        });
    }

    let on_scroll = move || {
        set_scrolled.set(scroll_y() > 20.0);
        for (_, id) in nav_items {
            let Some(el) = win().document().and_then(|d| d.get_element_by_id(id)) else { continue };
            let r = el.get_bounding_client_rect();
            if r.top() <= 140.0 && r.bottom() >= 140.0 {
                set_active.set(id);
                break;
            }
        }
    };
    on_scroll();
    window_event_listener(ev::scroll, move |_| on_scroll());
    window_event_listener(ev::resize, move |_| set_mobile.set(is_mobile()));

    let (leaving, set_leaving) = signal(false);
    let close = move || {
        if leaving.get_untracked() {
            return;
        }
        set_leaving.set(true);
        after(280, move || {
            let _ = set_open.try_set(false);
            let _ = set_leaving.try_set(false);
        });
    };
    let is_x = Memo::new(move |_| open.get() && !leaving.get());
    let go = move |id: &'static str| {
        scroll_to_id(id);
        close();
    };

    view! {
        <nav
            style=move || {
                format!(
                    "position:fixed;top:20px;left:{0}px;right:{0}px;z-index:50;opacity:{1};transform:translateY({2}px);transition:opacity .65s var(--ease),transform .65s var(--ease)",
                    if mobile.get() { 20 } else { 60 },
                    if shown.get() { 1 } else { 0 },
                    if shown.get() { 0 } else { -40 },
                )
            }
        >
            <div
                style=move || {
                    format!(
                        "display:flex;justify-content:space-between;align-items:center;padding:10px 24px;border-radius:999px;backdrop-filter:blur(12px) saturate(180%);-webkit-backdrop-filter:blur(12px) saturate(180%);background-color:{};box-shadow:inset 0 1px 0 rgba(255,255,255,0.08);border:1px solid var(--border);transition:background-color .3s ease",
                        if scrolled.get() { "rgba(13,13,13,0.85)" } else { "rgba(13,13,13,0.5)" },
                    )
                }
            >
                <span style="font-family:'DM Mono',monospace;font-size:15px;font-weight:600;color:#ffffff;letter-spacing:0.05em">
                    "jhner.dev"
                </span>

                <Show when=move || !mobile.get()>
                    <div style="display:flex;gap:40px">
                        {nav_items
                            .into_iter()
                            .map(|(label, id)| {
                                view! {
                                    <a
                                        href=format!("#{id}")
                                        on:click=move |e| {
                                            e.prevent_default();
                                            go(id);
                                        }
                                        style=move || {
                                            format!(
                                                "position:relative;font-family:'DM Mono',monospace;font-size:13px;letter-spacing:0.08em;text-decoration:none;padding-bottom:4px;cursor:pointer;color:{};transition:color .2s ease",
                                                if active.get() == id { "var(--text-primary)" } else { "var(--text-secondary)" },
                                            )
                                        }
                                    >
                                        {label}
                                        <span
                                            style=move || {
                                                format!(
                                                    "position:absolute;bottom:0;left:0;right:0;height:1px;background:white;transform:scaleX({});transform-origin:left;transition:transform .25s ease",
                                                    if active.get() == id { 1 } else { 0 },
                                                )
                                            }
                                        ></span>
                                    </a>
                                }
                            })
                            .collect_view()}
                    </div>
                </Show>

                <Show when=move || mobile.get()>
                    <button
                        on:click=move |_| {
                            if open.get_untracked() {
                                close()
                            } else {
                                set_open.set(true)
                            }
                        }
                        aria-label=move || if open.get() { "Close menu" } else { "Open menu" }
                        aria-expanded=move || open.get().to_string()
                        style="background:none;border:none;cursor:pointer;color:white;min-width:44px;min-height:44px;display:flex;align-items:center;justify-content:center"
                    >
                        <span style="position:relative;display:block;width:18px;height:18px">
                            <span
                                style=move || {
                                    format!(
                                        "position:absolute;inset:0;transition:opacity .22s ease,transform .22s ease;opacity:{};transform:rotate({}deg)",
                                        if is_x.get() { 0 } else { 1 },
                                        if is_x.get() { 90 } else { 0 },
                                    )
                                }
                            >
                                <Icon name="menu" size=18 />
                            </span>
                            <span
                                style=move || {
                                    format!(
                                        "position:absolute;inset:0;transition:opacity .22s ease,transform .22s ease;opacity:{};transform:rotate({}deg)",
                                        if is_x.get() { 1 } else { 0 },
                                        if is_x.get() { 0 } else { -90 },
                                    )
                                }
                            >
                                <Icon name="x" size=18 />
                            </span>
                        </span>
                    </button>
                </Show>
            </div>

            <Show when=move || mobile.get() && open.get()>
                <div
                    class="enter"
                    class:leave=move || leaving.get()
                    style="--y:-8px;--s:.97;--dur:.32s;--ly:-8px;--ls:.97;--ldur:.28s;margin-top:10px;border-radius:20px;background:rgba(13,13,13,0.9);border:1px solid var(--border);backdrop-filter:blur(12px);box-shadow:inset 0 1px 0 rgba(255,255,255,0.08);padding:10px 8px;display:flex;flex-direction:column"
                >
                    {nav_items
                        .into_iter()
                        .enumerate()
                        .map(|(i, (label, id))| {
                            view! {
                                <a
                                    class="enter"
                                    href=format!("#{id}")
                                    on:click=move |e| {
                                        e.prevent_default();
                                        go(id);
                                    }
                                    style=move || {
                                        format!(
                                            "--x:-10px;--dur:.28s;--d:{}s;font-family:'DM Mono',monospace;font-size:14px;color:{};text-decoration:none;padding:13px 20px;border-radius:12px",
                                            i as f32 * 0.04,
                                            if active.get() == id { "#ffffff" } else { "rgba(255,255,255,0.55)" },
                                        )
                                    }
                                >
                                    {label}
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            </Show>
        </nav>
    }
}
