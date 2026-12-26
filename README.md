# jhner.dev — Rust (Leptos) port

Leptos 0.8 (CSR, WASM) + Trunk + Tailwind 3. Deploys to Vercel as a static site.

## Local
```
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve --open
```

## Vercel
Push the repo and import it. `vercel.json` already sets the build (`bash build.sh`), output (`dist`),
SPA rewrite, security headers. `middleware.ts` keeps the bot/honeypot/rate-limit rules.
Commit `Cargo.lock` after your first local build so Vercel builds are reproducible.

## Layout
- `src/` Rust UI (routing, state, all sections, data)
- `js/fx.js` black-hole canvas, scroll-reveal observer, lanyard loader
- `js/lanyard.js` the Three.js lanyard (three loaded from jsDelivr via the import map in `index.html`)
- `input.css` Tailwind + the small CSS that replaces framer-motion


test
