use wasm_bindgen::prelude::*;
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace=starterKit,js_name=waitForDialogExit)]
    pub async fn wait_for_dialog_exit(dialog: &web_sys::HtmlDialogElement);
    #[wasm_bindgen(js_namespace=starterKit,js_name=passkeysSupported)]
    pub fn supported() -> bool;
    #[wasm_bindgen(catch,js_namespace=starterKit,js_name=usePasskey)]
    pub async fn use_passkey(name: Option<String>, confirm: bool) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch,js_namespace=starterKit,js_name=recoveryCodes)]
    pub async fn recovery_codes() -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace=starterKit,js_name=appearance)]
    pub fn appearance() -> String;
    #[wasm_bindgen(js_namespace=starterKit,js_name=setAppearance)]
    pub fn set_appearance(value: &str);
}
pub fn message(e: JsValue) -> String {
    e.as_string()
        .unwrap_or_else(|| "The request could not be completed. Try again.".into())
}
