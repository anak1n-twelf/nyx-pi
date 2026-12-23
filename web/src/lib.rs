//! Nyx-Pi web manager, built with Rune. See `docs/WEB-APP.md` for the API contract.

#![forbid(unsafe_code)]

pub mod api;
pub mod app;
#[cfg(not(target_arch = "wasm32"))]
pub mod fixtures;
pub mod pages;
#[cfg(not(target_arch = "wasm32"))]
pub mod scenes;
pub mod terminal;
pub mod theme;
pub mod ui;

use rune::{App, AppSpec};

use crate::app::State;

/// Set by the native binary for `--fixture`. Never present in the wasm build.
#[cfg(not(target_arch = "wasm32"))]
pub static FIXTURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn spec() -> AppSpec<State> {
    #[cfg(not(target_arch = "wasm32"))]
    let scenes = scenes::SCENES;
    #[cfg(target_arch = "wasm32")]
    let scenes: &'static [(&'static str, fn(&mut State))] = &[];
    AppSpec {
        title: "Nyx-Pi".into(),
        size: (1280.0, 800.0),
        min_size: Some((360.0, 560.0)),
        init: State::new,
        view: app::view,
        scenes,
        fonts: &[],
        families: (theme::FONT_FAMILY, theme::FONT_FAMILY),
        setup: None,
        poll: Some(app::poll),
        on_key: None,
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    #[cfg(target_arch = "wasm32")]
    {
        let app = App::new(spec())
            .font_url("fonts/OpenMono-Regular.ttf")
            .font_url("fonts/OpenMono-Bold.ttf")
            .font_url("fonts/OpenMono-Italic.ttf")
            .font_url("fonts/OpenMono-Icons.ttf");
        let handle = app.handle();
        let init_handle = handle.clone();
        app.init(move || {
                let mut s = State::new();
                s.handle = Some(init_handle.clone());
                let waker = init_handle.clone();
                s.term.set_waker(std::sync::Arc::new(move || waker.wake()));
                s
            })
            .on_ready(move |_| handle.update(|s, tx| app::check_session(s, tx)))
            .on_visibility(app::on_visibility)
            .on_ime(|s: &mut State, ime: &rune::Ime, _tx| s.page == app::Page::Terminal && s.term.ime(ime))
            .run();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let app = App::new(spec())
            .font_url("fonts/OpenMono-Regular.ttf")
            .font_url("fonts/OpenMono-Bold.ttf")
            .font_url("fonts/OpenMono-Italic.ttf")
            .font_url("fonts/OpenMono-Icons.ttf");
        app.on_visibility(app::on_visibility).run();
    }
}
