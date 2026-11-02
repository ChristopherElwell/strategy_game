use macroquad::math::{Affine2, Vec2};
use macroquad::prelude::*;

struct GpuCamera {
    m: Mat4,
}

impl Camera for GpuCamera {
    fn matrix(&self) -> Mat4 {
        self.m
    }
    fn depth_enabled(&self) -> bool {
        false
    }
    fn render_pass(&self) -> Option<RenderPass> {
        None
    }
    fn viewport(&self) -> Option<(i32, i32, i32, i32)> {
        None
    }
}

fn affine2_to_mat4(a: Affine2) -> Mat4 {
    Mat4::from_cols(
        a.matrix2.x_axis.extend(0.0).extend(0.0),
        a.matrix2.y_axis.extend(0.0).extend(0.0),
        Vec4::Z,
        a.translation.extend(0.0).extend(1.0),
    )
}

pub struct HexCamera {
    offset: Vec2,
    scale: f32,
    rotation: f32,
    to_screen: Affine2,
    to_world: Affine2,
}

impl Default for HexCamera {
    fn default() -> Self {
        HexCamera {
            offset: Vec2::ZERO,
            scale: 10.0,
            rotation: 0.0,
            to_screen: Affine2::IDENTITY,
            to_world: Affine2::IDENTITY,
        }
    }
}

impl HexCamera {
    pub fn update(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let center = vec2(w, h) / 2.0;

        if is_mouse_button_down(MouseButton::Left) {
            let delta = mouse_delta_position();
            self.offset -= Affine2::from_angle(-self.rotation).transform_vector2(delta * center);
        }

        let (_, wheel_y) = mouse_wheel();
        if wheel_y != 0.0 {
            let mouse = Vec2::from(mouse_position());
            let center_to_mouse = center + Affine2::from_angle(-self.rotation).transform_vector2(mouse - center);
            let ratio = if wheel_y > 0.0 { 1.2 } else { 0.8 };
            self.scale *= ratio;

            self.offset = center_to_mouse - (center_to_mouse - self.offset) * ratio;
        }

        if is_key_down(KeyCode::Left) {
            self.rotation += 0.05;
        }
        if is_key_down(KeyCode::Right) {
            self.rotation -= 0.05;
        }

        self.to_screen = Affine2::from_translation(center)
            * Affine2::from_angle(self.rotation)
            * Affine2::from_translation(self.offset - center)
            * Affine2::from_scale(Vec2::splat(self.scale));
        self.to_world = self.to_screen.inverse();
    }

    /// Switch macroquad to this camera. Call right before drawing the world.
    pub fn apply(&self) {
        let (w, h) = (screen_width(), screen_height());
        let to_ndc = Mat4::from_translation(vec3(-1.0, 1.0, 0.0))
            * Mat4::from_scale(vec3(2.0 / w, -2.0 / h, 1.0));

        set_camera(&GpuCamera {
            m: to_ndc * affine2_to_mat4(self.to_screen),
        });
    }

    pub fn cursor_pos(&self) -> Vec2{
        self.to_world.transform_point2(Vec2::from(mouse_position()))
    }

    pub fn to_world(self) -> Affine2 {
        self.to_world
    }

    pub fn to_screen(self) -> Affine2 {
        self.to_screen
    }
}
