use enigo::{Enigo, Mouse, Settings, Button};

pub struct MouseController {
    enigo: Enigo,
}

impl MouseController {
    pub fn new() -> Self {
        let enigo = Enigo::new(&Settings::default()).unwrap();
        Self { enigo }
    }
    
    // Move mouse to position
    pub fn move_to(&mut self, x: i32, y: i32) {
        let _ = self.enigo.move_mouse(x, y, enigo::Coordinate::Abs);
    }
    
    // Click at current position
    pub fn click(&mut self) {
        let _ = self.enigo.button(Button::Left, enigo::Direction::Click);
    }
    
    // Move and click at position
    pub fn click_at(&mut self, x: i32, y: i32) {
        self.move_to(x, y);
        std::thread::sleep(std::time::Duration::from_millis(10));
        self.click();
    }
    
    // Smooth move to position (bezier curve simulation)
    pub fn smooth_move(&mut self, from_x: i32, from_y: i32, to_x: i32, to_y: i32, steps: u32) {
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let x = from_x + ((to_x - from_x) as f32 * t) as i32;
            let y = from_y + ((to_y - from_y) as f32 * t) as i32;
            self.move_to(x, y);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}