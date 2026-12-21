use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/js/fx.js")]
extern "C" {
    #[wasm_bindgen(js_name = initReveal)]
    pub fn init_reveal();
    #[wasm_bindgen(js_name = mountBlackHole)]
    pub fn mount_black_hole();
    #[wasm_bindgen(js_name = unmountBlackHole)]
    pub fn unmount_black_hole();
    #[wasm_bindgen(js_name = mountBand)]
    pub fn mount_band();
    #[wasm_bindgen(js_name = unmountBand)]
    pub fn unmount_band();
}
