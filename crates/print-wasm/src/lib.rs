use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn services_json(category: &str, query: &str) -> String {
    print_core::services_json(category, query)
}

#[wasm_bindgen]
pub fn queue_summary_json(ids_csv: &str) -> String {
    print_core::queue_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    print_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    print_core::viewport_tier(width).to_string()
}

#[wasm_bindgen]
pub fn listing_meta_json() -> String {
    print_core::listing_meta_json()
}

#[wasm_bindgen]
pub fn maps_url() -> String {
    print_core::MAPS_URL.to_string()
}
