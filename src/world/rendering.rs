use std::collections::HashSet;

use super::World;
use crate::pos::{HexDir, HexPos};
use crate::terrain_noise::NoiseSeedOffset::Moisture;
use crate::terrain_noise::TerrainNoises;
use crate::world::TileKind;
use macroquad::prelude::*;
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};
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

        let mut sum = [0.0f32; 3];
        let mut total = 0.0f32;

        let neighbourhood = std::iter::once(warped_h).chain(warped_h.neighbours());
        for neighbour in neighbourhood {
            let kind = self.at(neighbour).map_or(TileKind::Ocean, |t| t.kind);
            let d = (neighbour.to_world() - warped_w).length();
            let w = (1.0 - d / self.params.blend_radius)
                .max(0.0)
                .powi(self.params.blend_falloff as i32);
            let c = kind.colour();
            sum[0] += c.r * w;
            sum[1] += c.g * w;
            sum[2] += c.b * w;
            total += w;
        }

        let root_kind = self.at(warped_h).map_or(TileKind::Ocean, |t| t.kind);
        self.detail_at_world(noises, root_kind, warped_w)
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
                let r = base.r.lerp(detail.r, n as f32);
                let g = base.g.lerp(detail.g, n as f32);
                let b = base.b.lerp(detail.b, n as f32);
                Color::new(r, g, b, 1.0)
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
                let e = 0.01;
                let e_x = Vec2::new(e, 0.0);
                let e_y = Vec2::new(0.0, e);
                let dx = noise.get(pos + e_x) - noise.get(pos - e_x);
                let dy = noise.get(pos + e_y) - noise.get(pos - e_y);
                let sun = Vec2::new(-0.7, -0.7);
                let lit = Vec2::new(dx as f32, dy as f32).dot(sun);
                let slope = (dx * dx + dy * dy).sqrt() / (2.0 * e as f64);

                let n = (n - smoothstep(1.5, 3.0, slope));
                mix(base, detail, n)
            }
            TileKind::Tundra => {
                if over_th {
                    detail
                } else {
                    base
                }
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
                let shifted_n = noise.get(shifted_pos);
                let moisture = (noise.get(shifted_pos) + 1.0) / 2.0;
                let bands = 4.0;
                let cutoff_moisture = (moisture - 0.2).max(0.0) / 0.8;
                let banded_moisture = (cutoff_moisture * bands).floor() / (bands - 1.0);
                grain(mix(base, detail, banded_moisture), g * 0.01)

                // if shifted_n > noise.threshold {
                //     grain(detail, g * 0.01)
                // } else {
                //     grain(base, g * 0.01)
                // }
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

    pub fn draw_spline(pts: &[Vec2], colour: Color) {
        if pts.len() < 2 {
            return;
        }
        let mut p = Vec::with_capacity(pts.len() + 2);
        p.push(pts[0]);
        p.extend_from_slice(pts);
        p.push(*pts.last().unwrap());

        let mut out = Vec::new();
        for w in p.windows(4) {
            for i in 0..Self::SPLINE_STEPS {
                out.push(Self::catmull_rom(
                    w[0],
                    w[1],
                    w[2],
                    w[3],
                    i as f32 / Self::SPLINE_STEPS as f32,
                ));
            }
        }
        out.push(*pts.last().unwrap());

        for pt in out.windows(2) {
            draw_line(
                pt[0].x,
                pt[0].y,
                pt[1].x,
                pt[1].y,
                Self::HIGHLIGHTED_BORDER_THICKNESS,
                colour,
            );
            draw_circle(
                pt[0].x,
                pt[0].y,
                Self::HIGHLIGHTED_BORDER_THICKNESS / 2.0,
                colour,
            );
        }
    }

    pub fn connecting_point(a: HexPos, b: HexPos) -> Vec2 {
        let a = a.to_world();
        let b = b.to_world();
        (a + b) / 2.0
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

fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn grain(c: Color, t: f64) -> Color {
    Color::new(c.r + t as f32, c.g + t as f32, c.b + t as f32, 1.0)
}
