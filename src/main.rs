#![allow(non_upper_case_globals)]

mod data;
mod detail;
mod fx;
mod home;
mod icons;
mod nav;
mod not_found;
mod portfolio;
mod tech_icons;
mod typing;
mod util;

use leptos::mount::mount_to_body;
use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

#[component]
fn App() -> impl IntoView {
    util::refresh_redirect();
    view! {
        <Router>
            <Routes fallback=not_found::NotFound>
                <Route path=path!("/") view=home::Home />
                <Route path=path!("/portfolio/:id") view=detail::Detail />
            </Routes>
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    fx::init_reveal();
    mount_to_body(App);
}
