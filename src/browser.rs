use alloc::string::String;
use crate::gui::{Graphics, Color};

pub struct Aluminum {
    pub x: i32,
    pub y: i32,
    pub width: usize,
    pub height: usize,
    pub url_bar: String,
    pub content: String,
    pub is_focused: bool,
}

impl Aluminum {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            width: 400,
            height: 300,
            url_bar: String::from("https://example.com"),
            content: String::from("Welcome to Aluminum.\nWaiting for network..."),
            is_focused: false,
        }
    }

    pub fn draw(&self, gfx: &mut Graphics) {
        // 1. Draw Window Background (Light Grey)
        gfx.fill_rect(self.x, self.y, self.width, self.height, Color::new(200, 200, 200));

        // 2. Draw Window Title Bar
        gfx.fill_rect(self.x, self.y, self.width, 20, Color::new(50, 50, 200));
        gfx.draw_string(self.x + 5, self.y + 5, "Aluminum Browser", Color::new(255, 255, 255));

        // 3. Draw URL Bar
        let url_bar_y = self.y + 25;
        gfx.fill_rect(self.x + 5, url_bar_y, self.width - 10, 20, Color::new(255, 255, 255));
        gfx.draw_string(self.x + 10, url_bar_y + 5, &self.url_bar, Color::new(0, 0, 0));

        // 4. Draw Content Viewport
        let viewport_y = url_bar_y + 25;
        gfx.fill_rect(self.x + 5, viewport_y, self.width - 10, self.height - 55, Color::new(255, 255, 255));
        
        // Basic text rendering for content
        gfx.draw_string(self.x + 10, viewport_y + 10, &self.content, Color::new(0, 0, 0));
    }

    pub fn on_key(&mut self, code: u32) {
        // Basic URL typing
        if self.is_focused {
            if code == 8 && !self.url_bar.is_empty() { // Backspace
                self.url_bar.pop();
            } else if code == 13 { // Enter
                self.content = String::from("Fetching data...");
                // TODO: Call hardware.fetch_url(&self.url_bar)
            } else if code >= 32 && code <= 126 { // Printable ASCII
                self.url_bar.push(code as u8 as char);
            }
        }
    }
}