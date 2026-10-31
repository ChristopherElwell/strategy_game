use macroquad::prelude::*;

pub struct Camera {
   pub offset: Vec2,
    pub scale: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            offset: Vec2::ZERO,
            scale: 10.0,
        }
    }
}

impl Camera {
    pub fn update(&mut self) {
        if is_mouse_button_down(MouseButton::Left) {
            let delta = mouse_delta_position();
            self.offset -= delta * Vec2::new(screen_width(), screen_height()) / (2.0);
        }
        let (_, wheel_y) = mouse_wheel();
        if wheel_y != 0.0 {
            let mouse: Vec2 = mouse_position().into();
            let old_scale = self.scale;
            self.scale *= if wheel_y > 0.0 { 1.1 } else { 0.9 };
            let ratio = self.scale / old_scale;

            self.offset = mouse - (mouse - self.offset) * ratio;
        }
    }
}
