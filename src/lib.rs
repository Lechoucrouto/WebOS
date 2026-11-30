#![no_std]

extern crate alloc;

pub mod allocator;
pub mod exec;
pub mod font;
pub mod fs;
pub mod gui;
pub mod hal;
pub mod kernel;

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::fmt::Write;
use hal::Hardware;
use kernel::Kernel;
use wasm_bindgen::prelude::*;
use web_sys::window;

#[global_allocator]
static ALLOCATOR: allocator::LinkedListAllocator = allocator::LinkedListAllocator::new();

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

struct WebHardware;

impl Hardware for WebHardware {
    fn now_ms(&self) -> f64 {
        window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .unwrap_or(0.0)
    }

    fn serial_log(&self, msg: &str) {
        web_sys::console::log_1(&JsValue::from_str(msg));
    }

    fn storage_save(&self, data: &[u8]) {
        let mut s = String::with_capacity(data.len() * 2);
        for &b in data {
            write!(&mut s, "{:02x}", b).unwrap();
        }
        if let Some(Ok(Some(storage))) = window().map(|w| w.local_storage()) {
            let _ = storage.set_item("webos_fs_v1", &s);
        }
    }

    fn storage_load(&self) -> Option<Vec<u8>> {
        let s = window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item("webos_fs_v1").ok().flatten())?;

        if s.len() % 2 != 0 {
            return None;
        }
        let mut vec = Vec::with_capacity(s.len() / 2);
        for i in (0..s.len()).step_by(2) {
            let byte = u8::from_str_radix(&s[i..i + 2], 16).ok()?;
            vec.push(byte);
        }
        Some(vec)
    }

    fn factory_reset(&self) {
        if let Some(win) = window() {
            if let Ok(Some(storage)) = win.local_storage() {
                let _ = storage.remove_item("webos_fs_v1");
            }
            let loc = win.location();
            if loc.reload_with_forceget(true).is_err() {
                let _ = loc.reload();
            }
        }
    }
}

#[wasm_bindgen]
pub struct WebOsHandle {
    kernel: Rc<RefCell<Kernel>>,
}

#[wasm_bindgen]
impl WebOsHandle {
    pub fn on_key(&self, code: u32) {
        let hw = WebHardware;
        self.kernel.borrow_mut().on_key(code, &hw);
    }

    pub fn on_mouse_move(&self, x: i32, y: i32) {
        self.kernel.borrow_mut().on_mouse_move(x, y);
    }

    pub fn on_mouse_down(&self, x: i32, y: i32, button: u32) {
        let hw = WebHardware;
        self.kernel.borrow_mut().on_mouse_down(x, y, button, &hw);
    }

    pub fn on_mouse_up(&self, x: i32, y: i32, button: u32) {
        self.kernel.borrow_mut().on_mouse_up(x, y, button);
    }

    pub fn on_wheel(&self, dx: i32, dy: i32) {
        self.kernel.borrow_mut().on_wheel(dx, dy);
    }

    pub fn tick(&self) {
        let hw = WebHardware;
        self.kernel.borrow_mut().tick(&hw);
    }

    pub fn framebuffer_ptr(&self) -> *const u32 {
        self.kernel.borrow().framebuffer().as_ptr()
    }

    pub fn framebuffer_len(&self) -> usize {
        self.kernel.borrow().framebuffer().len()
    }

    pub fn width(&self) -> usize {
        gui::FB_WIDTH
    }

    pub fn height(&self) -> usize {
        gui::FB_HEIGHT
    }

    pub fn resolution(&self) -> u8 {
        self.kernel.borrow().resolution
    }
}

#[wasm_bindgen]
pub fn boot_webos() -> WebOsHandle {
    let hw = WebHardware;
    let kernel = Rc::new(RefCell::new(Kernel::boot(&hw)));
    WebOsHandle { kernel }
}