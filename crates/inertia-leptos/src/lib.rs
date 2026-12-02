use leptos::mount::{UnmountHandle, mount_to};
use leptos::prelude::*;
use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;
use web_sys::{FormData, HtmlElement, HtmlFormElement, MouseEvent};

#[wasm_bindgen]
extern "C" {
    #[derive(Clone)]
    pub type Navigation;

    #[wasm_bindgen(method)]
    pub fn visit(this: &Navigation, event: MouseEvent, url: &str);

    #[wasm_bindgen(method)]
    pub fn get(this: &Navigation, url: &str, replace: bool);

    #[wasm_bindgen(method, js_name = submit)]
    fn send(this: &Navigation, method: &str, url: &str, data: &FormData, finished: JsValue);
}

#[derive(Clone, Copy)]
pub enum Method {
    Post,
    Put,
    Patch,
    Delete,
}

impl Navigation {
    pub fn submit(&self, method: Method, url: &str, data: &FormData, on_finish: impl FnOnce(bool) + 'static) {
        let method = match method {
            Method::Post => "post",
            Method::Put => "put",
            Method::Patch => "patch",
            Method::Delete => "delete",
        };
        self.send(method, url, data, Closure::once_into_js(on_finish));
    }

    pub fn put(&self, url: &str, form: HtmlFormElement, on_finish: impl FnOnce() + 'static) {
        let data = FormData::new_with_form(&form).expect("valid HTML form");
        self.submit(Method::Put, url, &data, move |_| on_finish());
    }
}

/// A page supplied by Inertia, ready to render with an application's typed Leptos view.
pub struct Page {
    root: HtmlElement,
    props: JsValue,
    navigation: Navigation,
}

impl Page {
    pub fn new(root: HtmlElement, props: JsValue, navigation: Navigation) -> Self {
        Self {
            root,
            props,
            navigation,
        }
    }

    pub fn render<T, V>(
        self,
        view: impl FnOnce(ReadSignal<T>, Navigation) -> V + 'static,
    ) -> Result<MountedPage, JsError>
    where
        T: DeserializeOwned + Send + Sync + 'static,
        V: IntoView + 'static,
    {
        let props = ArcRwSignal::new(serde_wasm_bindgen::from_value(self.props)?);
        let read = props.read_only();
        let mounted = mount_to(self.root, move || view(read.into(), self.navigation).into_any());
        Ok(MountedPage {
            _view: mounted,
            refresh: Box::new(move |value| {
                props.set(serde_wasm_bindgen::from_value(value)?);
                Ok(())
            }),
        })
    }
}

#[wasm_bindgen]
pub struct MountedPage {
    _view: UnmountHandle<<AnyView as Render>::State>,
    refresh: Box<dyn Fn(JsValue) -> Result<(), JsError>>,
}

#[wasm_bindgen]
impl MountedPage {
    pub fn update(&self, props: JsValue) -> Result<(), JsError> {
        (self.refresh)(props)
    }
}
