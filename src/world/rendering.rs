use std::collections::HashSet;

use super::World;
use crate::pos::{HexDir, HexPos};
use crate::terrain_noise::TerrainNoises;
use crate::world::TileKind;
use macroquad::prelude::*;
use rayon::prelude::*;

impl World {
    const HIGHLIGHTED_BORDER_THICKNESS: f32 = 0.1;
    const SPLINE_STEPS: usize = 8;

    pub fn generate_image(&mut self) -> Image {
        let noises = TerrainNoises::new(self.seed, &self.params);
        self.fill_tiles(&noises);

        let (world_width, world_height) = self.world_size();
        let text_width = (world_width * self.params.px_per_w_unit as f32).ceil() as usize;
        let text_height = (world_height * self.params.px_per_w_unit as f32).ceil() as usize;
        let scale = self.params.px_per_w_unit as f32;
        let params = &self.params;
        let seed = self.seed;

        let mut img = Image::gen_image_color(
            text_width as u16,
            text_height as u16,
            TileKind::Ocean.colour(),
        );

        img.get_image_data_mut()
            .par_chunks_mut(text_width)
            .enumerate()
            .for_each_init(
                || TerrainNoises::new(seed, params),
                |noises, (py, row)| {
                    for (px, pixel) in row.iter_mut().enumerate() {
                        let colour = self.colour_at_world(
                            noises,
                            Vec2::new(px as f32 / scale, py as f32 / scale),
                        );
                        *pixel = colour.into();
                    }
                },
            );
        img
    }

    pub fn build_text(img: &Image) -> Texture2D {
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        tex
    }

    fn colour_at_world(&self, noises: &TerrainNoises, pos: Vec2) -> Color {
        let warped_w = pos
            + Vec2::new(
                (noises.warp_x.amp * noises.warp_x.get(pos)) as f32,
                (noises.warp_y.amp * noises.warp_y.get(pos)) as f32,
            );
        let warped_h = HexPos::from_world(warped_w);

        let root_kind = self.at(warped_h).map_or(TileKind::Ocean, |t| t.kind);
        self.detail_at_world(noises, root_kind, pos)
    }

    fn detail_at_world(&self, noises: &TerrainNoises, kind: TileKind, pos: Vec2) -> Color {
        let noise = noises.biome_detail.at(kind);
        let n = noise.get(pos);
        let base = kind.colour();
        let detail = kind.detail_colour();
        let over_th = noise.threshold(pos);
        match kind {
            TileKind::Ocean => {
                let elevation = self.elevation_from_world(noises, pos);
                let e_n = n * 0.2 + elevation * 0.8;
                let e_n_norm = e_n * 0.5 + 0.5;
                let bright_detail = mix(detail, Color::from_hex(0xA4CCBD), elevation * 0.25 + 0.25);
                mix(base, bright_detail, e_n_norm)
            }
            TileKind::Desert => {
                let wind = Vec2::new(0.0, 1.0);
                let gn = noise.grad(pos, 0.0001);
                let norm = ((n + 1.0) / 2.0) as f32;
                let grad_norm = gn / 2.0;
                let t =
                    pos.dot(wind) * noise.threshold as f32 + (1.0 - noise.threshold as f32) * norm;
                let grad_t =
                    wind * noise.threshold as f32 + (1.0 - noise.threshold as f32) * grad_norm;
                let warp = 0.3;
                let a = ((noises.biome_detail.at(TileKind::Jungle).get(pos) + 1.0) / 2.0) as f32;
                let ga = noises.biome_detail.at(TileKind::Jungle).grad(pos, 0.0001);
                let phase = t / noise.amp as f32 + warp * a;
                let x = phase.rem_euclid(1.0);
                let grad_x = grad_t / noise.amp as f32 + (0.5 * warp) * ga;

                let h_dune = if x < 0.5 { 2.0 * x } else { 2.0 * (1.0 - x) };
                let grad_dune = if x < 0.5 { 2.0 * grad_x } else { -2.0 * grad_x };

                let d = noises.biome_detail.at(TileKind::Forest).get(pos);
                let gd = noises.biome_detail.at(TileKind::Forest).grad(pos, 0.0001);
                let u = (d + 1.0) / 2.0;
                let (m, dm_du) = smoothstep_d(0.2, 0.70, u);
                let (m, dm_du) = (m as f32, dm_du as f32);
                let grad_m = gd * 0.5 * dm_du;

                // product rule: h = h_dune * m
                let h = h_dune * (m * 0.8 + 0.2);
                let grad_h = grad_dune * (m * 0.8 + 0.2) + 0.8 * grad_m * h_dune;
                let lit = grad_h.dot(Vec2::new(3.0, 2.0));
                let r = 3.0;
                // let lit_norm = smoothstep(-r, r, lit as f64) * 0.4;
                let lit_norm = if lit > 0.1 { 0.3 } else { 0.0 };
                let lit_colour = mix(base, TileKind::Mountain.detail_colour(), lit_norm);
                let g = noises.grain.get(pos);
                if noises.biome_detail.at(TileKind::Tundra).threshold > 0.0 {
                    Color::new(h, h, h, 1.0)
                } else {
                    grain(lit_colour, g * 0.02)
                }
            }
            TileKind::Forest => {
                if over_th {
                    detail
                } else {
                    base
                }
            }
            TileKind::Plains => {
                if over_th {
                    detail
                } else {
                    base
                }
            }
            TileKind::Mountain => {
                let sun = Vec2::new(1.0, 0.0);
                let grad = noises.ridge.grad(pos, 0.01);
                let lit = grad.dot(sun);
                let slope = grad.length() as f64;
                let lit_norm = linearstep(0.0, 0.6, lit as f64);
                let slope_norm = smoothstep(0.01, 0.05, slope);
                let snowy_rock = mix(WHITE, base, slope_norm);
                mix(snowy_rock, detail, lit_norm)
            }
            TileKind::Tundra => {
                let sun = Vec2::new(1.0, 0.0);
                let grad = noises.ridge.grad(pos, 0.01);
                let lit = grad.dot(sun);
                let slope = grad.length() as f64;
                let lit_norm = linearstep(0.0, 0.6, lit as f64);
                let slope_norm = smoothstep(0.1, 0.2, slope);
                let snowy_rock = mix(WHITE, base, slope_norm);
                mix(snowy_rock, detail, lit_norm)
            }
            TileKind::Jungle => {
                if over_th {
                    detail
                } else {
                    base
                }
            }
            TileKind::Savanna => {
                let g = noises.grain.get(pos);
                let shift = g;
                let shifted_pos = pos + 0.2 * Vec2::new(shift as f32, shift as f32);
                let moisture = (noise.get(shifted_pos) + 1.0) / 2.0;
                let bands = 4.0;
                let cutoff_moisture = (moisture - 0.2).max(0.0) / 0.8;
                let banded_moisture = (cutoff_moisture * bands).floor() / (bands - 1.0);
                grain(mix(base, detail, banded_moisture), g * 0.01)
            }
            TileKind::Taiga => {
                if over_th {
                    detail
                } else {
                    base
                }
            }
        }
    }

    fn catmull_rom(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
        let t2 = t * t;
        let t3 = t2 * t;
        0.5 * (2.0 * p1
            + (p2 - p0) * t
            + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
            + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3)
    }

    pub fn draw_closed_spline(pts: &[Vec2], colour: Color) {
        let n = pts.len();
        if n < 3 {
            return;
        }

        let mut out = Vec::with_capacity(n * Self::SPLINE_STEPS + 1);
        for i in 0..n {
            let p0 = pts[(i + n - 1) % n];
            let p1 = pts[i];
            let p2 = pts[(i + 1) % n];
            let p3 = pts[(i + 2) % n];
            for s in 0..Self::SPLINE_STEPS {
                out.push(Self::catmull_rom(
                    p0,
                    p1,
                    p2,
                    p3,
                    s as f32 / Self::SPLINE_STEPS as f32,
                ));
            }
        }
        out.push(out[0]); // close the polyline

        for seg in out.windows(2) {
            draw_line(
                seg[0].x,
                seg[0].y,
                seg[1].x,
                seg[1].y,
                Self::HIGHLIGHTED_BORDER_THICKNESS,
                colour,
            );
            draw_circle(
                seg[0].x,
                seg[0].y,
                Self::HIGHLIGHTED_BORDER_THICKNESS / 2.0,
                colour,
            );
        }
    }

    pub fn connecting_vertices(a: HexPos, b: HexPos) -> (Vec2, Vec2) {
        let a = a.to_world();
        let b = b.to_world();
        let c = (a + b) / 2.0;
        let d = a - b;
        let p = Vec2::new(-d.y, d.x).normalize();
        (c + p / 2.0, c - p / 2.0)
    }

    pub fn get_border(&self, group_id: usize) -> Vec<Vec<Vec2>> {
        let inside = |p: HexPos| self.at(p).is_some_and(|t| t.group == Some(group_id));
        let mut visited: HashSet<(HexPos, HexDir)> = HashSet::new();
        let mut loops = Vec::new();

        for &start_pos in self.groups[group_id].positions.iter() {
            for start_dir in HexDir::ALL {
                if inside(start_pos + start_dir) || visited.contains(&(start_pos, start_dir)) {
                    continue;
                }

                let mut pts = Vec::new();
                let (mut pos, mut dir) = (start_pos, start_dir);
                loop {
                    visited.insert((pos, dir));
                    let (p1, _) = Self::connecting_vertices(pos, pos + dir);
                    pts.push(p1);

                    let nd = dir.step_ccw();
                    let n = pos + nd;
                    if inside(n) {
                        pos = n;
                        dir = dir.step_cw();
                    } else {
                        dir = nd;
                    }

                    if (pos, dir) == (start_pos, start_dir) {
                        break;
                    }
                }
                loops.push(pts);
            }
        }
        loops
    }
}

fn mix(a: Color, b: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t as f32,
        a.g + (b.g - a.g) * t as f32,
        a.b + (b.b - a.b) * t as f32,
        1.0,
    )
}

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn smoothstep_d(a: f64, b: f64, x: f64) -> (f64, f64) {
    let t = linearstep(a, b, x);
    (smoothstep(a, b, x), 6.0 * t * (1.0 - t) / (b - a))
}

fn linearstep(a: f64, b: f64, x: f64) -> f64 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

fn grain(c: Color, t: f64) -> Color {
    Color::new(c.r + t as f32, c.g + t as f32, c.b + t as f32, 1.0)
}
