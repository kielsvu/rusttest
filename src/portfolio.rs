use crate::data::{Project, PROJECTS, TECHS};
use crate::icons::Icon;
use crate::tech_icons::tech_svg;
use crate::util::*;
use leptos::{ev, prelude::*};

const ITEMS_PER_PAGE: usize = 10;

#[component]
pub fn PortfolioShowcase() -> impl IntoView {
    let (active, set_active) = signal(0u8); // highlighted tab (changes at once)
    let (tab, set_tab) = signal(0u8); // shown content: 0 = projects, 1 = tech stack (changes after the exit)
    let (leaving, set_leaving) = signal(false);
    let (show_all, set_show_all) = signal(false);
    let (collapsing, set_collapsing) = signal(false);
    let (tech_page, set_tech_page) = signal(0usize); // target page (counter, buttons)
    let (shown_page, set_shown_page) = signal(0usize); // page on screen, swapped after the exit
    let (page_leaving, set_page_leaving) = signal(false);
    Effect::new(move |_| {
        let target = tech_page.get();
        if target != shown_page.get_untracked() && !page_leaving.get_untracked() {
            set_page_leaving.set(true);
            after(250, move || {
                if let Some(p) = tech_page.try_get_untracked() {
                    let _ = set_shown_page.try_set(p);
                }
                let _ = set_page_leaving.try_set(false);
            });
        }
    });
    let (desktop, set_desktop) = signal(width() >= 1024.0);

    window_event_listener(ev::resize, move |_| {
        let d = width() >= 1024.0;
        if d && !desktop.get_untracked() {
            set_tech_page.set(0);
        }
        set_desktop.set(d);
    });

    let pick = move |t: u8| {
        if t == active.get_untracked() || leaving.get_untracked() {
            return;
        }
        set_active.set(t);
        set_leaving.set(true);
        after(250, move || {
            let _ = set_tab.try_set(t);
            if t != 0 {
                let _ = set_show_all.try_set(false);
            }
            if t != 1 {
                let _ = set_tech_page.try_set(0);
                let _ = set_shown_page.try_set(0);
            }
            let _ = set_leaving.try_set(false);
        });
    };
    let toggle_all = move |_| {
        if show_all.get_untracked() {
            if collapsing.get_untracked() {
                return;
            }
            set_collapsing.set(true);
            after(250, move || {
                let _ = set_show_all.try_set(false);
                let _ = set_collapsing.try_set(false);
            });
        } else {
            set_show_all.set(true);
        }
    };

    let total_pages = TECHS.len().div_ceil(ITEMS_PER_PAGE);

    let tab_class = move |t: u8| {
        format!(
            "flex-1 rounded-full py-3 text-sm transition-all duration-300 {}",
            if active.get() == t { "bg-white/10 text-white" } else { "text-white/50" }
        )
    };
    let tab_style = move |t: u8| {
        if active.get() == t { "box-shadow: inset 0 1px 0 rgba(255,255,255,0.1)" } else { "" }
    };

    view! {
        <section id="portfolio" class="w-full max-w-[1450px] mx-auto px-8 md:px-12 lg:px-20 pt-24 pb-24 text-white">
            <div class="rv text-center mb-8" data-rv="repeat" style="--y:45px;--dur:.7s">
                <h1 class="text-3xl md:text-5xl font-bold mb-3">"Portfolio Showcase"</h1>
                <p class="text-white/55 max-w-xl mx-auto text-sm md:text-base">
                    "Explore my journey through projects and technical expertise."
                </p>
            </div>

            <div class="rv flex justify-center mb-10" data-rv="repeat" style="--y:30px;--dur:.7s;--d:.1s">
                <div class="w-full max-w-3xl rounded-full border border-white/10 bg-white/[0.08] backdrop-blur-sm p-2 flex gap-2">
                    <button on:click=move |_| pick(0) class=move || tab_class(0) style=move || tab_style(0)>
                        "Projects"
                    </button>
                    <button on:click=move |_| pick(1) class=move || tab_class(1) style=move || tab_style(1)>
                        "Tech Stack"
                    </button>
                </div>
            </div>

            <div class="rv" data-rv="repeat" style="--y:40px;--dur:.8s;--d:.15s">
            {move || {
                if tab.get() == 0 {
                    view! {
                        <div
                            class="enter space-y-8"
                            class:leave=move || leaving.get()
                            style="--y:25px;--dur:.5s;--ly:-20px"
                        >
                            <div class="grid md:grid-cols-2 xl:grid-cols-3 gap-6 px-1">
                                {PROJECTS
                                    .iter()
                                    .take(3)
                                    .enumerate()
                                    .map(|(i, p)| {
                                        view! {
                                            <div class="enter" style=format!("--y:40px;--dur:.42s;--d:{}s", i as f32 * 0.04)>
                                                <PortfolioCard p=p />
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                                {move || {
                                    show_all
                                        .get()
                                        .then(|| {
                                            PROJECTS
                                                .iter()
                                                .enumerate()
                                                .skip(3)
                                                .map(|(i, p)| {
                                                    view! {
                                                        <div
                                                            class="enter"
                                                            class:leave=move || collapsing.get()
                                                            style=format!("--y:40px;--dur:.42s;--d:{}s;--ly:-20px", i as f32 * 0.04)
                                                        >
                                                            <PortfolioCard p=p />
                                                        </div>
                                                    }
                                                })
                                                .collect_view()
                                        })
                                }}
                            </div>

                            <Show when=|| (PROJECTS.len() > 3)>
                                <div class="flex justify-center">
                                    <button
                                        on:click=toggle_all
                                        class="tap grow px-6 py-3 rounded-full border border-white/10 bg-white/[0.05] text-sm text-white/75 flex items-center gap-2"
                                        style="min-height:44px"
                                    >
                                        {move || {
                                            let (icon, text) = if show_all.get() {
                                                ("chevron-up", "See Less")
                                            } else {
                                                ("chevron-down", "See More")
                                            };
                                            view! {
                                                <span class="enter flex items-center gap-2" style="--y:8px;--dur:.2s">
                                                    <Icon name=icon size=16 />
                                                    {text}
                                                </span>
                                            }
                                        }}
                                    </button>
                                </div>
                            </Show>
                        </div>
                    }
                        .into_any()
                } else {
                    view! {
                        <div
                            class="enter flex flex-col items-center gap-8"
                            class:leave=move || leaving.get()
                            style="--y:25px;--dur:.5s;--ly:-20px"
                        >
                            {move || {
                                let page = shown_page.get();
                                let items: Vec<_> = if desktop.get() {
                                    TECHS.iter().collect()
                                } else {
                                    TECHS.iter().skip(page * ITEMS_PER_PAGE).take(ITEMS_PER_PAGE).collect()
                                };
                                view! {
                                    <div
                                        class="enter w-full"
                                        class:leave=move || page_leaving.get()
                                        style="--y:16px;--dur:.5s;--ly:-16px"
                                    >
                                        <div class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 gap-5 max-w-5xl w-full mx-auto">
                                            {items
                                                .into_iter()
                                                .enumerate()
                                                .map(|(i, (name, key))| view! { <TechCard name=*name icon=*key i=i /> })
                                                .collect_view()}
                                        </div>
                                    </div>
                                }
                            }}

                            <Show when=move || (!desktop.get() && total_pages > 1)>
                                <div class="flex items-center gap-4">
                                    <button
                                        on:click=move |_| set_tech_page.update(|p| *p = p.saturating_sub(1))
                                        disabled=move || tech_page.get() == 0
                                        class="tap w-10 h-10 rounded-full border border-white/10 bg-white/[0.05] flex items-center justify-center transition-opacity"
                                        style=move || format!("opacity:{}", if tech_page.get() == 0 { 0.3 } else { 1.0 })
                                        aria-label="Previous page"
                                    >
                                        <Icon name="chevron-left" size=16 />
                                    </button>

                                    <span class="text-xs font-mono text-white/40 tracking-widest">
                                        {move || tech_page.get() + 1} " / " {total_pages}
                                    </span>

                                    <button
                                        on:click=move |_| set_tech_page.update(|p| *p = (*p + 1).min(total_pages - 1))
                                        disabled=move || tech_page.get() == total_pages - 1
                                        class="tap w-10 h-10 rounded-full border border-white/10 bg-white/[0.05] flex items-center justify-center transition-opacity"
                                        style=move || {
                                            format!("opacity:{}", if tech_page.get() == total_pages - 1 { 0.3 } else { 1.0 })
                                        }
                                        aria-label="Next page"
                                    >
                                        <Icon name="chevron-right" size=16 />
                                    </button>
                                </div>
                            </Show>
                        </div>
                    }
                        .into_any()
                }
            }}
            </div>
        </section>
    }
}

#[component]
fn TechCard(name: &'static str, icon: &'static str, i: usize) -> impl IntoView {
    view! {
        <div
            class="enter w-full max-w-[125px] mx-auto"
            style=format!("--y:16px;--dur:.4s;--d:{}s", i as f32 * 0.035)
        >
            <div class="group lift5 tap rounded-[24px] border border-white/10 bg-white/[0.07] flex flex-col items-center justify-center gap-3 h-[110px] sm:h-[125px] w-full">
                <div class="relative flex items-center justify-center" style="--tech-icon-bg:#080808">
                    <div class="tech-glow absolute w-[56px] h-[56px] rounded-full bg-white/15 opacity-60"></div>
                    <span
                        class="tech-icon relative z-10 block w-[52px] h-[52px] text-white"
                        role="img"
                        aria-label=name
                        inner_html=tech_svg(icon)
                    ></span>
                </div>
                <p class="text-[11px] text-white/80 text-center leading-tight px-2 line-clamp-1">{name}</p>
            </div>
        </div>
    }
}

#[component]
fn PortfolioCard(p: &'static Project) -> impl IntoView {
    let techs: Vec<&str> = p.technologies.split(',').map(str::trim).filter(|t| !t.is_empty()).collect();

    view! {
        <div class="group lift tap relative rounded-[26px] border border-white/10 bg-white/[0.07] p-4 flex flex-col min-h-[270px]">
            <div class="w-full h-36 rounded-2xl overflow-hidden border border-white/10 bg-white/[0.03] mb-3">
                {if p.image_url.is_empty() {
                    view! { <div class="w-full h-full bg-white/[0.03]"></div> }.into_any()
                } else {
                    view! {
                        <div
                            on:contextmenu=|e| e.prevent_default()
                            on:dragstart=|e| e.prevent_default()
                            style="user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;touch-action:pan-x pan-y;width:100%;height:100%"
                        >
                            <img
                                src=p.image_url
                                alt=format!("{} preview", p.title)
                                loading="lazy"
                                decoding="async"
                                draggable="false"
                                on:contextmenu=|e| e.prevent_default()
                                on:dragstart=|e| e.prevent_default()
                                class="w-full h-full object-cover group-hover:scale-105 transition duration-500 select-none"
                            />
                        </div>
                    }
                        .into_any()
                }}
            </div>

            <h3 class="text-[17px] font-semibold mb-2 leading-tight">{p.title}</h3>

            <p class="text-[13px] text-white/60 leading-relaxed line-clamp-2 min-h-[38px]">{p.description}</p>

            {(!techs.is_empty())
                .then(|| {
                    view! {
                        <div class="flex flex-wrap gap-1.5 mt-3">
                            {techs
                                .iter()
                                .map(|t| {
                                    view! {
                                        <span class="text-[10px] px-2 py-0.5 rounded-full border border-white/15 bg-white/[0.06] text-white/60">
                                            {t.to_string()}
                                        </span>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                })}

            <div class="mt-auto pt-4 flex items-center justify-between">
                {match p.live_url {
                    Some(url) => {
                        view! {
                            <a
                                href=url
                                target="_blank"
                                rel="noopener noreferrer"
                                class="flex items-center gap-2 text-[13px] text-white/70 hover:text-white transition-all"
                            >
                                "Live Demo"
                                <Icon name="arrow-up-right" size=14 />
                            </a>
                        }
                            .into_any()
                    }
                    None => view! { <div class="text-[13px] text-white/35">"No Link"</div> }.into_any(),
                }}
            </div>
        </div>
    }
}
