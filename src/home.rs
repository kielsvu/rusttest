use crate::data::{PROJECTS, TECHS};
use crate::icons::Icon;
use crate::nav::Navbar;
use crate::portfolio::PortfolioShowcase;
use crate::util::*;
use crate::{fx, typing};
use leptos::{ev, prelude::*};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use wasm_bindgen::JsValue;

#[component]
pub fn Home() -> impl IntoView {
    let to_portfolio = hash() == "#portfolio";

    // A refresh on "/" replays the intro from the top.
    if !to_portfolio && is_reload() && pathname() == "/" {
        ss_del("introPlayed");
        ss_del("heroPlayed");
        if !hash().is_empty() {
            if let Ok(h) = win().history() {
                let _ = h.replace_state_with_url(&JsValue::NULL, "", Some("/"));
            }
        }
        win().scroll_to_with_x_and_y(0.0, 0.0);
    }

    let play_intro = !to_portfolio && !intro_played();
    let (welcome, set_welcome) = signal(play_intro);
    let (show_app, set_show_app) = signal(!play_intro);
    let (exiting, set_exiting) = signal(false);

    if play_intro {
        after(2800, move || {
            let _ = set_show_app.try_set(true);
            let _ = set_exiting.try_set(true);
            after(1200, move || {
                let _ = set_welcome.try_set(false);
                set_intro_played();
            });
        });
    }

    Effect::new(move |_| {
        fx::mount_black_hole();
        if to_portfolio {
            if let Some(el) = win().document().and_then(|d| d.get_element_by_id("portfolio")) {
                el.scroll_into_view();
            }
        }
    });
    on_cleanup(fx::unmount_black_hole);

    view! {
        <main style="position:relative;overflow:hidden">
            <div
                id="bh"
                style="position:fixed;top:0;left:0;width:100vw;height:100vh;overflow:hidden;background:transparent;pointer-events:none;z-index:0"
            ></div>

            <div style="position:relative;z-index:2">
                <Navbar />
                <Hero show_app=show_app />
                <About />
                <PortfolioShowcase />
                <Contact />
            </div>

            <Show when=move || welcome.get()>
                <div
                    style=move || {
                        format!(
                            "position:fixed;inset:0;z-index:9999;will-change:transform;backface-visibility:hidden;transform:translateY({});transition:transform 1.2s cubic-bezier(0.76,0,0.24,1)",
                            if exiting.get() { "-100%" } else { "0" },
                        )
                    }
                >
                    <Welcome />
                </div>
            </Show>
        </main>
    }
}

// ---------------------------------------------------------------- Welcome

#[component]
fn Welcome() -> impl IntoView {
    let title = "font-size:clamp(18px,3vw,30px);font-weight:800;letter-spacing:-0.05em";
    view! {
        <div style="width:100%;height:100vh;background:#000;display:flex;align-items:center;justify-content:center;position:fixed;inset:0;z-index:9999;overflow:hidden;padding:20px">
            <div
                class="enter"
                style="--dur:2s;text-align:center;color:white;display:flex;flex-direction:column;align-items:center;gap:16px;width:100%;max-width:320px"
            >
                <div style="display:flex;gap:14px;align-items:center;justify-content:center">
                    {["code-2", "user", "globe"]
                        .into_iter()
                        .enumerate()
                        .map(|(i, name)| {
                            view! {
                                <div
                                    class="enter"
                                    style=format!("--s:.3;--r:-140deg;--y:60px;--dur:1.8s;--d:{}s", i as f32 * 0.35)
                                >
                                    <div style="width:42px;height:42px;border-radius:999px;border:1px solid rgba(255,255,255,0.1);display:flex;align-items:center;justify-content:center;background:rgba(255,255,255,0.06);animation:float 2.4s ease-in-out infinite">
                                        <Icon name=name size=18 class="text-white" />
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>

                <div style="display:flex;flex-direction:column;align-items:center;gap:2px">
                    <div style="display:flex;align-items:center;justify-content:center;gap:6px;flex-wrap:wrap">
                        <span class="enter" style=format!("--x:120px;--d:1.2s;--dur:1.6s;{title}")>"Welcome"</span>
                        <span class="enter" style=format!("--x:-120px;--d:1.5s;--dur:1.6s;{title}")>"to my"</span>
                    </div>
                    <h1
                        class="enter"
                        style=format!("--y:70px;--d:1.8s;--dur:1.6s;{title};line-height:1.15;margin:0;text-align:center;white-space:nowrap")
                    >
                        "Portfolio Website"
                    </h1>
                </div>

                <div
                    class="enter"
                    style="--y:-40px;--d:2.1s;--dur:1.6s;padding:6px 14px;border-radius:999px;border:1px solid rgba(255,255,255,0.12);background:rgba(255,255,255,0.06);font-size:12px;letter-spacing:0.12em;color:rgba(255,255,255,0.7)"
                >
                    "jhner.dev"
                </div>
            </div>
        </div>
    }
}

// ---------------------------------------------------------------- Hero

static TYPING: &[&str] = &["Junior Developer", "UI/UX Developer", "Database Developer"];
const SKILLS: [&str; 3] = ["Rust", "WebAssembly", "Tailwind CSS", "JavaScript", "Three.js"];
const MONO: &str = "font-family:'DM Mono',monospace";

#[component]
fn Hero(show_app: ReadSignal<bool>) -> impl IntoView {
    let played = ss_get("heroPlayed").as_deref() == Some("true");
    let (start, set_start) = signal(played);
    if !played {
        after(3600, move || {
            let _ = set_start.try_set(true);
        });
        after(3600 + 1500, || ss_set("heroPlayed", "true"));
    }

    let h1 = "font-size:clamp(32px,6vw,62px);font-weight:800;line-height:1.05;letter-spacing:-0.03em";
    let hint = format!("{MONO};font-size:13px;color:var(--text-muted)");

    view! {
        <section
            id="home"
            class="px-6 md:pl-[120px] md:pr-[60px]"
            style="min-height:100vh;display:flex;align-items:center;justify-content:flex-start;position:relative;overflow:hidden"
        >
            <div style="position:absolute;inset:0;z-index:40;pointer-events:none">
                <Show when=move || show_app.get()>
                    <Band />
                </Show>
            </div>

            <div class="md:max-w-[600px]" style="width:100%;position:relative;z-index:5">
                <div class="rv" class:vis=move || start.get() style="--y:30px;--dur:.9s;margin-bottom:20px">
                    <span style=format!("{MONO};font-size:12px;color:var(--text-muted);letter-spacing:0.2em;text-transform:uppercase")>
                        "AVAILABLE FOR OPPORTUNITIES"
                    </span>
                </div>

                <div>
                    <h1
                        class="rv"
                        class:vis=move || start.get()
                        style=format!("--y:50px;--s:.85;--dur:1s;{h1};color:var(--text-primary);margin-bottom:0")
                    >
                        "Full-Stack"
                    </h1>
                    <h1
                        class="rv"
                        class:vis=move || start.get()
                        style=format!("--x:-80px;--r:-4deg;--d:.2s;--dur:1s;{h1};color:var(--text-secondary);margin-bottom:24px")
                    >
                        "Developer"
                    </h1>
                </div>

                <div class="rv" class:vis=move || start.get() style="--x:40px;--d:.35s;--dur:.8s;margin-bottom:12px">
                    <span style=format!("{MONO};font-size:15px;color:var(--text-secondary);letter-spacing:0.1em")>
                        <TextType texts=TYPING />
                    </span>
                </div>

                <div
                    class="rv"
                    class:vis=move || start.get()
                    style="--y:50px;--s:.96;--d:.5s;--dur:1s;margin-bottom:28px;width:100%;max-width:460px"
                >
                    <p style="font-size:14px;color:var(--text-secondary);line-height:1.9;letter-spacing:0.01em;text-wrap:pretty">
                        "I build responsive websites with an eye for clean design and a smooth user experience. I'm still a student but I take every project seriously and always aim to make something I'm proud of."
                    </p>
                </div>

                <div style="display:flex;gap:8px;flex-wrap:wrap;margin-bottom:28px">
                    {SKILLS
                        .into_iter()
                        .enumerate()
                        .map(|(i, skill)| {
                            view! {
                                <span
                                    class="rv"
                                    class:vis=move || start.get()
                                    style=format!(
                                        "--y:25px;--s:.85;--dur:.5s;--d:{}s;{MONO};font-size:11px;color:var(--text-secondary);border:1px solid var(--border);border-radius:999px;padding:5px 12px;background-color:var(--bg-card)",
                                        0.7 + i as f32 * 0.12,
                                    )
                                >
                                    {skill}
                                </span>
                            }
                        })
                        .collect_view()}
                </div>

                <div
                    class="rv"
                    class:vis=move || start.get()
                    style="--y:25px;--d:1s;--dur:.8s;display:flex;flex-direction:column;gap:6px"
                >
                    <span style=hint.clone()>"↓ explore my work below"</span>
                    <span style=hint>"↗ Available for freelance work and new projects."</span>
                </div>
            </div>
        </section>
    }
}

/// Container for the three.js lanyard (mounted by fx.js; desktop only).
#[component]
fn Band() -> impl IntoView {
    Effect::new(move |_| fx::mount_band());
    on_cleanup(fx::unmount_band);
    view! {
        <div
            id="band"
            class="lanyard"
            style="position:absolute;inset:0;width:100%;height:100%;pointer-events:auto;overflow:visible"
        ></div>
    }
}

#[component]
fn TextType(texts: &'static [&'static str]) -> impl IntoView {
    let (value, set_value) = signal(String::new());
    let alive = Arc::new(AtomicBool::new(true));
    let flag = alive.clone();
    on_cleanup(move || flag.store(false, Ordering::Relaxed));
    tick(texts, 0, String::new(), false, set_value, alive);
    view! {
        <span>{value}</span>
        <span>"_"</span>
    }
}

fn tick(
    texts: &'static [&'static str],
    idx: usize,
    value: String,
    deleting: bool,
    set_value: WriteSignal<String>,
    alive: Arc<AtomicBool>,
) {
    after(typing::delay(texts, idx, &value, deleting), move || {
        if !alive.load(Ordering::Relaxed) {
            return;
        }
        let (idx, value, deleting) = typing::next(texts, idx, &value, deleting);
        let _ = set_value.try_set(value.clone());
        tick(texts, idx, value, deleting, set_value, alive);
    });
}

// ---------------------------------------------------------------- About

#[component]
fn About() -> impl IntoView {
    let (mobile, set_mobile) = signal(is_mobile());
    window_event_listener(ev::resize, move |_| set_mobile.set(is_mobile()));

    let stats = [
        ("code", PROJECTS.len(), "PROJECTS"),
        ("code", TECHS.len(), "TECH STACK"),
        ("globe", PROJECTS.len() + 8, "COMPLETED WORKS"),
    ];

    view! {
        <section
            id="about"
            style=move || {
                format!(
                    "min-height:100vh;display:flex;align-items:flex-start;padding:{}",
                    if mobile.get() { "60px 24px 30px" } else { "80px 60px 30px 120px" },
                )
            }
        >
            <div style="width:100%">
                <div
                    style=move || {
                        format!(
                            "display:flex;flex-direction:{};align-items:center;justify-content:space-between;gap:32px",
                            if mobile.get() { "column" } else { "row" },
                        )
                    }
                >
                    <div style="max-width:600px;width:100%">
                        <div class="rv" data-rv="repeat" data-m="-80px" style="--y:35px;--dur:1s;margin-bottom:16px">
                            <span style=format!("{MONO};font-size:12px;color:var(--text-muted);letter-spacing:0.2em")>"ABOUT ME"</span>
                        </div>

                        <div class="rv" data-rv="repeat" data-m="-80px" style="--y:35px;--dur:1s;--d:.16s">
                            <div
                                style=move || {
                                    format!(
                                        "font-size:{};font-weight:800;line-height:1.03;color:var(--text-primary)",
                                        if mobile.get() { "32px" } else { "clamp(32px,5vw,46px)" },
                                    )
                                }
                            >
                                <div>"Jhner Torres"</div>
                            </div>
                        </div>

                        <p
                            class="rv"
                            data-rv="repeat"
                            data-m="-80px"
                            style=move || {
                                format!(
                                    "--y:40px;--dur:1.1s;--d:.52s;margin-top:18px;font-size:14px;color:var(--text-secondary);line-height:1.75;max-width:{}",
                                    if mobile.get() { "100%" } else { "490px" },
                                )
                            }
                        >
                            "I got into programming through Roblox scripting. What started as experimenting with Lua and figuring out how exploits worked eventually turned into a genuine interest in software development. Since then I've moved into web development and started building projects of my own. I enjoy learning how things work and turning ideas into something real."
                        </p>

                        <div
                            class="rv"
                            data-rv="repeat"
                            data-m="-80px"
                            style="--s:.94;--dur:.9s;--d:.78s;margin-top:18px;padding:12px 25px;border-radius:10px;border:1px solid var(--border);background:var(--bg-card);font-size:12px;font-style:italic;display:inline-block;width:fit-content"
                        >
                            "“Driven by curiosity. Built through experience.”"
                        </div>

                        <div
                            class="rv"
                            data-rv="repeat"
                            data-m="-80px"
                            style="--y:35px;--dur:1s;--d:.64s;display:flex;gap:10px;margin-top:18px;flex-wrap:wrap"
                        >
                            <button
                                on:click=|_| scroll_to_id("portfolio")
                                class="btn-up"
                                style="display:flex;align-items:center;gap:6px;padding:10px 18px;border-radius:8px;border:1px solid white;background:transparent;color:white;font-size:13px;font-weight:600;cursor:pointer"
                            >
                                <Icon name="arrow-up-right" size=14 />
                                "View Projects"
                            </button>
                        </div>
                    </div>

                    <div
                        class="rv"
                        data-rv="repeat"
                        style=move || {
                            format!(
                                "--x:70px;--r:2deg;--dur:1.2s;width:{};display:flex;justify-content:{}",
                                if mobile.get() { "100%" } else { "48%" },
                                if mobile.get() { "center" } else { "flex-end" },
                            )
                        }
                    >
                        <div
                            style=move || {
                                let size = if mobile.get() { "min(264px,68vw)" } else { "264px" };
                                format!(
                                    "width:{size};height:{size};border-radius:50%;border:1px solid var(--border);transform:{};display:flex;align-items:center;justify-content:center;background:radial-gradient(circle at 35% 30%,rgba(255,255,255,0.12),rgba(255,255,255,0.02) 55%,transparent 70%);box-shadow:0 30px 90px rgba(255,255,255,0.05)",
                                    if mobile.get() { "none" } else { "translateX(-80px)" },
                                )
                            }
                        >
                            <div
                                on:contextmenu=|e| e.prevent_default()
                                on:dragstart=|e| e.prevent_default()
                                style="user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;touch-action:pan-x pan-y;width:100%;height:100%"
                            >
                                <img
                                    src="/assets/profile.png"
                                    alt="JT"
                                    width="264"
                                    height="264"
                                    draggable="false"
                                    on:contextmenu=|e| e.prevent_default()
                                    on:dragstart=|e| e.prevent_default()
                                    class="select-none"
                                    style="width:100%;height:100%;object-fit:cover;border-radius:50%"
                                />
                            </div>
                        </div>
                    </div>
                </div>

                <div
                    style=move || {
                        format!(
                            "display:grid;grid-template-columns:{};gap:18px;margin-top:36px",
                            if mobile.get() { "1fr" } else { "repeat(3,1fr)" },
                        )
                    }
                >
                    {stats
                        .into_iter()
                        .enumerate()
                        .map(|(i, (icon, value, title))| {
                            view! {
                                <div
                                    class="rv"
                                    data-rv="repeat"
                                    style=format!("--y:25px;--s:.92;--dur:.85s;--d:{}s", i as f32 * 0.16)
                                >
                                    <div
                                        class="grow"
                                        style="position:relative;padding:18px;border-radius:16px;border:1px solid var(--border);background:var(--bg-card);cursor:pointer"
                                    >
                                        <div style="width:34px;height:34px;border-radius:50%;border:1px solid var(--border);display:flex;align-items:center;justify-content:center;margin-bottom:10px">
                                            <Icon name=icon size=16 />
                                        </div>
                                        <div style="position:absolute;top:16px;right:16px;font-size:18px;font-weight:700">
                                            {value.to_string()}
                                        </div>
                                        <div style="font-size:11px;letter-spacing:0.08em">{title}</div>
                                        <div
                                            on:click=|_| scroll_to_id("portfolio")
                                            style="position:absolute;bottom:14px;right:14px;cursor:pointer"
                                        >
                                            <Icon name="arrow-up-right" size=15 />
                                        </div>
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

// ---------------------------------------------------------------- Contact

const INPUT: &str = "w-full rounded-2xl border border-white/15 bg-black/20 pl-12 pr-4 py-4 outline-none transition duration-200 focus:border-white focus:ring-1 focus:ring-white/40";

#[component]
fn Contact() -> impl IntoView {
    view! {
        <section
            id="contact"
            class="w-full max-w-[1500px] mx-auto px-5 sm:px-6 md:px-10 lg:px-20 pt-20 sm:pt-24 lg:pt-28 pb-24 sm:pb-28 lg:pb-36 text-white"
        >
            <div class="rv text-center mb-12 sm:mb-14 lg:mb-16" data-rv="repeat" data-amt="0.3" style="--y:50px;--dur:.8s">
                <h1
                    class="rv text-3xl sm:text-4xl md:text-5xl lg:text-6xl font-bold mb-3 sm:mb-4"
                    data-rv="repeat"
                    style="--y:50px;--dur:.8s"
                >
                    "Contact Me"
                </h1>
                <p
                    class="rv text-white/60 text-sm sm:text-base max-w-xl sm:max-w-2xl mx-auto leading-relaxed"
                    data-rv="repeat"
                    style="--y:35px;--dur:.8s;--d:.1s"
                >
                    "Have something in mind? Send a message and let's connect."
                </p>
            </div>

            <div class="max-w-[700px] mx-auto w-full">
                <ContactForm />
            </div>

            <div class="mt-20 text-center text-xs text-white/35">"© 2025 Jhner Torres — All rights reserved."</div>
        </section>
    }
}

#[component]
fn ContactForm() -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (subject, set_subject) = signal(String::new());
    let (message, set_message) = signal(String::new());
    let (sent, set_sent) = signal(false);

    let submit = move |e: ev::SubmitEvent| {
        e.prevent_default();
        let enc = |s: String| String::from(js_sys::encode_uri_component(&s));
        let body = format!("From: {} <{}>\n\n{}", name.get_untracked(), email.get_untracked(), message.get_untracked());
        let url = format!(
            "mailto:jhnergarcia@gmail.com?subject={}&body={}",
            enc(subject.get_untracked()),
            enc(body)
        );
        let _ = win().location().set_href(&url);
        set_sent.set(true);
        set_name.set(String::new());
        set_email.set(String::new());
        set_subject.set(String::new());
        set_message.set(String::new());
    };

    let field = |i: u32| format!("--y:18px;--dur:.5s;--d:{}s", 0.05 + i as f32 * 0.07);

    view! {
        <div
            class="rv rounded-[28px] border border-white/10 bg-white/[0.04] backdrop-blur-sm p-5 md:p-8 flex flex-col"
            data-rv="repeat"
            data-amt="0.15"
            style="--y:24px;--dur:.55s"
        >
            <form on:submit=submit novalidate=true>
                <div class="flex flex-col gap-4">
                    <div class="rv" data-rv="repeat" data-amt="0.1" style=field(0)>
                        <h2 class="text-2xl md:text-3xl font-bold mb-3">"Contact Me"</h2>
                        <p class="text-sm text-white/50 mb-3">
                            "I'm always open to discussing new projects, collaboration opportunities and ideas. Feel free to get in touch."
                        </p>
                    </div>

                    <div class="rv relative" data-rv="repeat" data-amt="0.1" style=field(1)>
                        <Icon name="user" size=16 class="absolute left-4 top-1/2 -translate-y-1/2 text-white/40" />
                        <input
                            prop:value=move || name.get()
                            on:input=move |e| set_name.set(event_target_value(&e))
                            placeholder="Your Name"
                            aria-label="Your Name"
                            required=true
                            class=INPUT
                        />
                    </div>

                    <div class="rv relative" data-rv="repeat" data-amt="0.1" style=field(2)>
                        <Icon name="mail" size=16 class="absolute left-4 top-1/2 -translate-y-1/2 text-white/40" />
                        <input
                            type="email"
                            prop:value=move || email.get()
                            on:input=move |e| set_email.set(event_target_value(&e))
                            placeholder="Your Email"
                            aria-label="Your Email"
                            required=true
                            class=INPUT
                        />
                    </div>

                    <div class="rv relative" data-rv="repeat" data-amt="0.1" style=field(3)>
                        <Icon name="file-text" size=16 class="absolute left-4 top-1/2 -translate-y-1/2 text-white/40" />
                        <input
                            prop:value=move || subject.get()
                            on:input=move |e| set_subject.set(event_target_value(&e))
                            placeholder="Subject"
                            aria-label="Subject"
                            required=true
                            class=INPUT
                        />
                    </div>

                    <div class="rv relative" data-rv="repeat" data-amt="0.1" style=field(4)>
                        <Icon name="message-square" size=16 class="absolute left-4 top-5 text-white/40" />
                        <textarea
                            rows="5"
                            prop:value=move || message.get()
                            on:input=move |e| set_message.set(event_target_value(&e))
                            placeholder="Your Message"
                            aria-label="Your Message"
                            required=true
                            class=format!("{INPUT} resize-none")
                        ></textarea>
                    </div>

                    <Show when=move || sent.get()>
                        <p
                            class="enter flex items-center gap-2 text-sm text-green-400/90 px-1"
                            style="--y:6px;--dur:.3s"
                        >
                            <Icon name="check-circle" size=15 />
                            " Email client opened send it from there."
                        </p>
                    </Show>

                    <div class="rv" data-rv="repeat" data-amt="0.1" style=field(5)>
                        <button
                            type="submit"
                            class="tap grow2 w-full rounded-2xl py-4 bg-white/10 border border-white/10 flex items-center justify-center gap-2"
                        >
                            <Icon name="send" size=16 />
                            " Send Message"
                        </button>
                    </div>
                </div>
            </form>

            <div class="border-t border-white/10 pt-5 mt-6">
                <p class="text-sm text-white/55 mb-4">"Connect With Me"</p>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <a
                        href="mailto:jhnergarcia@gmail.com"
                        class="rounded-2xl border border-white/10 bg-black/20 p-4 text-sm transition"
                        style="color:rgba(255,255,255,0.65)"
                    >
                        "Email "
                        <span class="text-white/35">"↗"</span>
                    </a>
                </div>
            </div>
        </div>
    }
}
