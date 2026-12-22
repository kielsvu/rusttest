use crate::nav::Navbar;
use leptos::prelude::*;
use leptos_router::components::A;

const big_text: &str = "font-family:'Syne',sans-serif;font-size:clamp(88px,18vw,160px);font-weight:800;letter-spacing:-0.05em";

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <main style="position:relative;min-height:100vh;overflow:hidden">
            <Navbar />

            <div
                aria-hidden="true"
                style="position:fixed;inset:0;background:radial-gradient(ellipse 60% 50% at 50% 50%,rgba(178,132,255,0.07) 0%,transparent 70%);pointer-events:none;z-index:0"
            ></div>

            <section style="min-height:100vh;display:flex;flex-direction:column;align-items:center;justify-content:center;padding:0 24px;text-align:center;position:relative;z-index:1">
                <div class="enter" style="--y:40px;--s:.92;--dur:.65s;--d:.1s;line-height:1;margin-bottom:10px;user-select:none">
                    <span style=format!("{big_text};color:var(--text-primary)")>"4"</span>
                    <span style=format!("{big_text};color:rgba(178,132,255,0.8)")>"0"</span>
                    <span style=format!("{big_text};color:var(--text-primary)")>"4"</span>
                </div>

                <div style="width:100px;height:1px;background:rgba(255,255,255,0.1);transform-origin:center;margin-bottom:28px;animation:scalex .65s var(--ease) .24s both"></div>

                <div class="enter" style="--y:12px;--dur:.65s;--d:.38s;margin-bottom:16px">
                    <span style="font-family:'DM Mono',monospace;font-size:11px;color:var(--text-muted);letter-spacing:0.22em;text-transform:uppercase">
                        "Page not found"
                    </span>
                </div>

                <h1
                    class="enter"
                    style="--y:20px;--dur:.65s;--d:.51s;font-family:'Syne',sans-serif;font-size:clamp(24px,4vw,40px);font-weight:800;line-height:1.1;letter-spacing:-0.03em;color:var(--text-primary);margin-bottom:14px"
                >
                    "You wandered off the map."
                </h1>

                <p
                    class="enter"
                    style="--y:16px;--dur:.65s;--d:.64s;font-family:'DM Mono',monospace;font-size:13px;color:var(--text-secondary);line-height:1.8;max-width:340px;margin-bottom:36px;letter-spacing:0.01em"
                >
                    "This page was moved, removed or never existed. Head back to find what you need."
                </p>

                <div class="enter" style="--y:12px;--dur:.65s;--d:.77s">
                    <div class="tap">
                        <A
                            href="/"
                            attr:style="display:inline-flex;align-items:center;gap:8px;font-family:'DM Mono',monospace;font-size:13px;font-weight:500;color:var(--text-primary);border:1px solid var(--border);border-radius:999px;padding:11px 24px;background-color:var(--bg-card);box-shadow:inset 0 1px 0 rgba(255,255,255,0.06);text-decoration:none;letter-spacing:0.02em"
                        >
                            "Return to Jhner.dev"
                        </A>
                    </div>
                </div>
            </section>
        </main>
    }
}
