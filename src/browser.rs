use alloc::string::String;

pub struct Aluminum {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub url_bar: String,
    pub content: String,
    pub is_focused: bool,
}

impl Aluminum {
    pub fn new(x: usize, y: usize) -> Self {
        Self {
            x,
            y,
            width: 400,
            height: 300,
            url_bar: String::from("https://example.com"),
            content: String::from("Welcome to Aluminum."),
            is_focused: false,
        }
    }

    // Accept your kernel's raw framebuffer slice and screen width
    pub fn draw(&self, framebuffer: &mut [u32], screen_width: usize) {
        // Helper closure to draw rectangles directly to the pixel array
        let mut draw_rect = |rx: usize, ry: usize, rw: usize, rh: usize, color: u32| {
            for cy in ry..(ry + rh) {
                for cx in rx..(rx + rw) {
                    if cx < screen_width && cy < (framebuffer.len() / screen_width) {
                        framebuffer[cy * screen_width + cx] = color;
                    }
                }
            }
        };

        // 1. Draw Window Background (Light Grey: 0xFF_C8_C8_C8 in ARGB)
        draw_rect(self.x, self.y, self.width, self.height, 0xFF_C8_C8_C8);

        // 2. Draw Title Bar (Blue: 0xFF_32_32_C8)
        draw_rect(self.x, self.y, self.width, 20, 0xFF_32_32_C8);

        // 3. Draw URL Bar Background (White: 0xFF_FF_FF_FF)
        draw_rect(self.x + 5, self.y + 25, self.width - 10, 20, 0xFF_FF_FF_FF);

        // 4. Draw Content Viewport (White)
        draw_rect(self.x + 5, self.y + 50, self.width - 10, self.height - 55, 0xFF_FF_FF_FF);
        
        // Note: To draw the actual text (self.url_bar and self.content), 
        // you must use your OS's existing font rendering system here!
    }

    pub fn on_key(&mut self, code: u32) {
        if self.is_focused {
            if code == 8 && !self.url_bar.is_empty() { 
                self.url_bar.pop();
            } else if code == 13 { 
                self.content = String::from("Fetching data...");
                // Network fetch will go here later
            } else if code >= 32 && code <= 126 { 
                self.url_bar.push(code as u8 as char);
            }
        }
    }
}