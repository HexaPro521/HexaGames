//! The web version: scores and games are kept by the browser.

use crate::{motion, rng::Rng, ui::Games};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/web/bridge.js")]
extern "C" {
    pub fn less_motion() -> bool;
    pub fn tilt_want(on: bool);
    pub fn tilt_lean() -> f64;
    pub fn tilt_can() -> bool;
    fn get_setting(key: &str) -> Option<String>;
    fn set_setting(key: &str, value: &str);
    pub fn play_tones(all: &[f64]);
}
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = hexagamesReady)]
    fn ready();
    #[wasm_bindgen(js_name = hexagamesFailed)]
    fn failed(why: &str);
}

pub fn start() {
    motion::detect();
    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("app"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("the page has a canvas");
        let make = |cc: &eframe::CreationContext| {
            let write = Box::new(|t: &str| set_setting("hexagames", t));
            Ok(Box::new(Games::new(&cc.egui_ctx, get_setting("hexagames").as_deref(), Some(write), Rng::from_time())) as Box<dyn eframe::App>)
        };
        match eframe::WebRunner::new().start(canvas, eframe::WebOptions::default(), Box::new(make)).await {
            Ok(()) => ready(),
            Err(e) => {
                web_sys::console::error_1(&e);
                failed("HexaGames cannot draw here. It needs WebGL; turn on hardware acceleration in the browser's settings.");
            }
        }
    });
}
