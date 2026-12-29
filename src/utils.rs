use macroquad::prelude::Color;

pub fn mix(a: Color, b: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t as f32,
        a.g + (b.g - a.g) * t as f32,
        a.b + (b.b - a.b) * t as f32,
        1.0,
    )
}

pub fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn smoothstep_d(a: f64, b: f64, x: f64) -> (f64, f64) {
    let t = linearstep(a, b, x);
    (smoothstep(a, b, x), 6.0 * t * (1.0 - t) / (b - a))
}

pub fn linearstep(a: f64, b: f64, x: f64) -> f64 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

pub fn grain(c: Color, t: f64) -> Color {
    Color::new(c.r + t as f32, c.g + t as f32, c.b + t as f32, 1.0)
}
