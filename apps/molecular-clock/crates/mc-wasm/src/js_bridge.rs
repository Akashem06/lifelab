use js_sys::{Atomics, Function, Int32Array};
use wasm_bindgen::JsValue;
use worker_bridge::{CancelToken, Progress, ProgressSink};

#[derive(Debug)]
pub struct JsCancel(Int32Array);

impl JsCancel {
    pub fn new(flag: Int32Array) -> Self {
        Self(flag)
    }
}

impl CancelToken for JsCancel {
    fn is_cancelled(&self) -> bool {
        Atomics::load(&self.0, 0).is_ok_and(|v| v != 0)
    }
}

#[derive(Debug)]
pub struct JsProgress(Function);

impl JsProgress {
    pub fn new(callback: Function) -> Self {
        Self(callback)
    }
}

impl ProgressSink for JsProgress {
    fn report(&self, progress: Progress) {
        if let Ok(value) = serde_wasm_bindgen::to_value(&progress) {
            let _ = self.0.call1(&JsValue::NULL, &value);
        }
    }
}
