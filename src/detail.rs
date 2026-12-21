use crate::data::{EMPTY, PROJECTS};
use crate::icons::Icon;
use crate::util::*;
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};

fn split(s: &str) -> Vec<String> {
    s.split(',').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect()
}

const CARD: &str = "bg-gradient-to-br from-[#111] to-[#171717] border border-white/10 rounded-2xl p-3 flex items-center gap-3";
const LINK_ON: &str = "flex items-center gap-2 px-4 py-2.5 rounded-xl bg-gradient-to-br from-[#111] to-[#181818] border border-white/10 hover:bg-white/5 hover:border-white/20 transition-all duration-300 text-sm";
const LINK_OFF: &str = "flex items-center gap-2 px-4 py-2.5 rounded-xl bg-[#101010] border border-white/10 text-white/40 text-sm";
const ROUND: &str = "rounded-full bg-black/60 flex items-center justify-center hover:bg-black/80 transition-all duration-300";

#[component]
pub fn Detail() -> impl IntoView {
    let params = use_params_map();
    let navigate = use_navigate();
    let project = move || {
        let id = params.read().get("id").unwrap_or_default();
        PROJECTS.iter().find(|p| p.id == id).copied().unwrap_or(EMPTY)
    };
    let tech = move || split(project().technologies);
    let features = move || split(project().key_features);
    let gallery = move || {
        let p = project();
        if p.image_url.is_empty() { vec![] } else { vec![p.image_url] }
    };

    let (current, set_current) = signal(0usize);
    let (preview, set_preview) = signal(false);
    let next = move || {
        if current.get() + 1 < gallery().len() {
            set_current.update(|c| *c += 1);
        }
    };
    let prev = move || set_current.update(|c| *c = c.saturating_sub(1));
    let back = move |_| {
        ss_set("skipIntroOnce", "true");
        navigate("/#portfolio", Default::default());
    };

    let img = move || gallery().get(current.get()).copied().unwrap_or("");

    view! {
        <Show when=move || (preview.get())>
            <div class="enter fixed inset-0 z-[999] bg-black/95 flex items-center justify-center" style="--x:40px;--dur:.55s">
                <button
                    on:click=move |_| set_preview.set(false)
                    class="absolute top-6 right-6 w-11 h-11 rounded-full bg-white/10 hover:bg-white/20 transition-all duration-300 flex items-center justify-center"
                >
                    <Icon name="x" size=18 />
                </button>

                <Show when=move || (current.get() > 0)>
                    <button
                        on:click=move |_| prev()
                        class="absolute left-6 top-1/2 -translate-y-1/2 w-12 h-12 rounded-full bg-white/10 hover:bg-white/20 transition-all duration-300 flex items-center justify-center"
                    >
                        <Icon name="chevron-left" size=20 />
                    </button>
                </Show>

                {move || {
                    view! {
                        <img
                            class="enter max-w-[85vw] max-h-[80vh] rounded-3xl object-contain select-none"
                            style="--x:80px;--dur:.6s;user-select:none;-webkit-user-select:none;pointer-events:none"
                            src=img()
                            draggable="false"
                            on:contextmenu=|e| e.prevent_default()
                            on:dragstart=|e| e.prevent_default()
                        />
                    }
                }}

                <Show when=move || (current.get() + 1 < gallery().len())>
                    <button
                        on:click=move |_| next()
                        class="absolute right-6 top-1/2 -translate-y-1/2 w-12 h-12 rounded-full bg-white/10 hover:bg-white/20 transition-all duration-300 flex items-center justify-center"
                    >
                        <Icon name="chevron-right" size=20 />
                    </button>
                </Show>
            </div>
        </Show>

        <div class="enter min-h-screen text-white px-6 md:px-10 lg:px-16 py-8 relative overflow-hidden" style="--dur:.6s">
            <div class="absolute inset-0 -z-10 bg-[radial-gradient(circle_at_top_left,#1a1a1a_0%,#0a0a0a_35%,#050505_100%)]"></div>
            <div class="absolute top-[-200px] left-[-120px] w-[500px] h-[500px] rounded-full bg-white/[0.03] blur-[140px] -z-10"></div>
            <div class="absolute bottom-[-250px] right-[-150px] w-[550px] h-[550px] rounded-full bg-white/[0.04] blur-[160px] -z-10"></div>

            <div class="grid lg:grid-cols-[1fr_0.85fr] gap-10 items-start">
                <div class="enter max-w-[520px]" style="--x:-80px;--dur:.95s">
                    <div class="enter mb-8" style="--x:-70px;--dur:1s">
                        <button
                            on:click=back
                            class="inline-flex items-center gap-2 text-[13px] text-white/50 hover:text-white transition-all duration-300 mb-6"
                        >
                            <Icon name="arrow-left" size=14 />
                            "Back"
                        </button>

                        <h1
                            class="enter text-[28px] md:text-[38px] font-bold leading-tight tracking-tight mb-3"
                            style="--x:-40px;--d:.08s;--dur:.9s"
                        >
                            {move || project().title}
                        </h1>

                        <div
                            class="h-[2px] rounded-full bg-gradient-to-r from-white/40 to-white/5 mb-5"
                            style="animation:grow-w .9s var(--ease) .15s both"
                        ></div>
                    </div>

                    <p class="enter text-[12px] leading-6 text-white/60 text-justify mb-7" style="--x:40px;--d:.15s;--dur:.8s">
                        {move || project().description}
                    </p>

                    <div class="enter grid grid-cols-2 gap-3 mb-7 max-w-[420px]" style="--x:-60px;--d:.2s;--dur:.85s">
                        <div class=format!("lift3 {CARD}")>
                            <div class="w-10 h-10 rounded-xl bg-white/5 flex items-center justify-center">
                                <Icon name="code-2" size=16 />
                            </div>
                            <div>
                                <p class="text-base font-semibold">{move || tech().len()}</p>
                                <p class="text-[10px] text-white/40">"Technologies Used"</p>
                            </div>
                        </div>
                        <div class=format!("lift3 {CARD}")>
                            <div class="w-10 h-10 rounded-xl bg-white/5 flex items-center justify-center">
                                <Icon name="layers" size=16 />
                            </div>
                            <div>
                                <p class="text-base font-semibold">{move || features().len()}</p>
                                <p class="text-[10px] text-white/40">"Key Features"</p>
                            </div>
                        </div>
                    </div>

                    <div class="enter flex flex-wrap gap-3 mb-7" style="--x:55px;--d:.28s;--dur:.8s">
                        {move || match project().live_url {
                            Some(url) => {
                                view! {
                                    <a href=url target="_blank" rel="noopener noreferrer" class=LINK_ON>
                                        <Icon name="external-link" size=14 />
                                        "Live Demo"
                                    </a>
                                }
                                    .into_any()
                            }
                            None => {
                                view! {
                                    <div class=LINK_OFF>
                                        <Icon name="external-link" size=14 />
                                        "No Link"
                                    </div>
                                }
                                    .into_any()
                            }
                        }}
                        {move || match project().github_url {
                            Some(url) => {
                                view! {
                                    <a href=url target="_blank" rel="noopener noreferrer" class=LINK_ON>
                                        <Icon name="git-branch" size=14 />
                                        "Github"
                                    </a>
                                }
                                    .into_any()
                            }
                            None => {
                                view! {
                                    <div class=LINK_OFF>
                                        <Icon name="git-branch" size=14 />
                                        "No Link"
                                    </div>
                                }
                                    .into_any()
                            }
                        }}
                    </div>

                    <div class="enter" style="--d:.08s;--dur:.8s">
                        <div class="flex items-center gap-2 mb-3">
                            <Icon name="code-2" size=14 class="text-white/70" />
                            <p class="text-[13px] font-semibold">"Technologies Used"</p>
                        </div>
                        <div class="flex flex-wrap gap-2">
                            {move || {
                                tech()
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, t)| {
                                        view! {
                                            <div
                                                class="enter flex items-center gap-2 px-3 py-2 rounded-xl bg-gradient-to-br from-[#101010] to-[#181818] border border-white/10 text-[11px] text-white/75"
                                                style=format!("--d:{}s;--dur:.5s", 0.12 + i as f32 * 0.04)
                                            >
                                                <Icon name="box" size=11 class="text-white/40" />
                                                {t}
                                            </div>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </div>
                    </div>
                </div>

                <div class="enter w-full pt-10 md:pt-14" style="--x:80px;--dur:1s">
                    <Show when=move || (!gallery().is_empty())>
                        <div class="enter mb-5" style="--x:55px;--d:.12s;--dur:.85s">
                            <div class="relative rounded-[26px] overflow-hidden border border-white/10 bg-gradient-to-br from-[#111] to-[#171717] max-w-[560px] mx-auto">
                                {move || {
                                    view! {
                                        <img
                                            class="enter w-full h-[220px] md:h-[250px] object-cover cursor-pointer select-none"
                                            style="--x:60px;--dur:.6s;user-select:none;-webkit-user-select:none"
                                            src=img()
                                            on:click=move |_| set_preview.set(true)
                                            draggable="false"
                                            on:contextmenu=|e| e.prevent_default()
                                            on:dragstart=|e| e.prevent_default()
                                        />
                                    }
                                }}
                                <Show when=move || (current.get() > 0)>
                                    <button
                                        on:click=move |_| prev()
                                        class=format!("absolute left-3 top-1/2 -translate-y-1/2 w-9 h-9 {ROUND}")
                                    >
                                        <Icon name="chevron-left" size=16 />
                                    </button>
                                </Show>
                                <Show when=move || (current.get() + 1 < gallery().len())>
                                    <button
                                        on:click=move |_| next()
                                        class=format!("absolute right-3 top-1/2 -translate-y-1/2 w-9 h-9 {ROUND}")
                                    >
                                        <Icon name="chevron-right" size=16 />
                                    </button>
                                </Show>
                            </div>

                            <Show when=move || (gallery().len() > 1)>
                                <div class="flex justify-center gap-2 mt-3">
                                    {move || {
                                        (0..gallery().len())
                                            .map(|i| {
                                                view! {
                                                    <button
                                                        class=move || {
                                                            format!(
                                                                "enter rounded-full transition-all duration-300 {}",
                                                                if current.get() == i { "w-6 h-1.5 bg-white" } else { "w-1.5 h-1.5 bg-white/30" },
                                                            )
                                                        }
                                                        style=format!(
                                                            "--x:{}px;--d:{}s;--dur:.45s",
                                                            if i % 2 == 0 { -10 } else { 10 },
                                                            i as f32 * 0.04,
                                                        )
                                                        on:click=move |_| set_current.set(i)
                                                        aria-label=format!("Image {}", i + 1)
                                                    ></button>
                                                }
                                            })
                                            .collect_view()
                                    }}
                                </div>
                            </Show>
                        </div>
                    </Show>

                    <div
                        class="enter lift2 bg-gradient-to-br from-[#101010] to-[#171717] border border-white/10 rounded-3xl p-5"
                        style="--x:-55px;--d:.22s;--dur:.9s"
                    >
                        <div class="flex items-center gap-2 mb-4">
                            <Icon name="sparkles" size=14 class="text-white/70" />
                            <p class="text-sm font-semibold">"Key Features"</p>
                        </div>
                        <ul class="space-y-2.5 text-[12px] text-white/65 leading-6">
                            {move || {
                                features()
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, f)| {
                                        view! {
                                            <li
                                                class="enter flex gap-3"
                                                style=format!(
                                                    "--x:{}px;--d:{}s;--dur:.55s",
                                                    if i % 2 == 0 { 30 } else { -30 },
                                                    i as f32 * 0.05,
                                                )
                                            >
                                                <span class="text-white/35">"•"</span>
                                                <span>{f}</span>
                                            </li>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </ul>
                    </div>
                </div>
            </div>
        </div>
    }
}                                      class="enter flex items-center gap-2 px-3 py-2 rounded-xl bg-gradient-to-br from-[#101010] to-[#181818] border border-white/10 text-[11px] text-white/75"
                                                style=format!("--d:{}s;--dur:.5s", 0.12 + i as f32 * 0.04)
                                            >
                                                <Icon name="box" size=11 class="text-white/40" />
                                                {t}
                                            </div>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </div>
                    </div>
                </div>

                <div class="enter w-full pt-10 md:pt-14" style="--x:80px;--dur:1s">
                    <Show when=move || !gallery().is_empty()>
                        <div class="enter mb-5" style="--x:55px;--d:.12s;--dur:.85s">
                            <div class="relative rounded-[26px] overflow-hidden border border-white/10 bg-gradient-to-br from-[#111] to-[#171717] max-w-[560px] mx-auto">
                                {move || {
                                    view! {
                                        <img
                                            class="enter w-full h-[220px] md:h-[250px] object-cover cursor-pointer select-none"
                                            style="--x:60px;--dur:.6s;user-select:none;-webkit-user-select:none"
                                            src=img()
                                            on:click=move |_| set_preview.set(true)
                                            draggable="false"
                                            on:contextmenu=|e| e.prevent_default()
                                            on:dragstart=|e| e.prevent_default()
                                        />
                                    }
                                }}
                                <Show when=move || current.get() > 0>
                                    <button
                                        on:click=move |_| prev()
                                        class=format!("absolute left-3 top-1/2 -translate-y-1/2 w-9 h-9 {ROUND}")
                                    >
                                        <Icon name="chevron-left" size=16 />
                                    </button>
                                </Show>
                                <Show when=move || current.get() + 1 < gallery().len()>
                                    <button
                                        on:click=move |_| next()
                                        class=format!("absolute right-3 top-1/2 -translate-y-1/2 w-9 h-9 {ROUND}")
                                    >
                                        <Icon name="chevron-right" size=16 />
                                    </button>
                                </Show>
                            </div>

                            <Show when=move || gallery().len() > 1>
                                <div class="flex justify-center gap-2 mt-3">
                                    {move || {
                                        (0..gallery().len())
                                            .map(|i| {
                                                view! {
                                                    <button
                                                        class=move || {
                                                            format!(
                                                                "enter rounded-full transition-all duration-300 {}",
                                                                if current.get() == i { "w-6 h-1.5 bg-white" } else { "w-1.5 h-1.5 bg-white/30" },
                                                            )
                                                        }
                                                        style=format!(
                                                            "--x:{}px;--d:{}s;--dur:.45s",
                                                            if i % 2 == 0 { -10 } else { 10 },
                                                            i as f32 * 0.04,
                                                        )
                                                        on:click=move |_| set_current.set(i)
                                                        aria-label=format!("Image {}", i + 1)
                                                    ></button>
                                                }
                                            })
                                            .collect_view()
                                    }}
                                </div>
                            </Show>
                        </div>
                    </Show>

                    <div
                        class="enter lift2 bg-gradient-to-br from-[#101010] to-[#171717] border border-white/10 rounded-3xl p-5"
                        style="--x:-55px;--d:.22s;--dur:.9s"
                    >
                        <div class="flex items-center gap-2 mb-4">
                            <Icon name="sparkles" size=14 class="text-white/70" />
                            <p class="text-sm font-semibold">"Key Features"</p>
                        </div>
                        <ul class="space-y-2.5 text-[12px] text-white/65 leading-6">
                            {move || {
                                features()
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, f)| {
                                        view! {
                                            <li
                                                class="enter flex gap-3"
                                                style=format!(
                                                    "--x:{}px;--d:{}s;--dur:.55s",
                                                    if i % 2 == 0 { 30 } else { -30 },
                                                    i as f32 * 0.05,
                                                )
                                            >
                                                <span class="text-white/35">"•"</span>
                                                <span>{f}</span>
                                            </li>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </ul>
                    </div>
                </div>
            </div>
        </div>
    }
}
