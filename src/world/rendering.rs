use std::collections::HashSet;

use super::World;
use crate::pos::{HexDir, HexPos};
use crate::world::TileKind;
use macroquad::prelude::*;
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};
use rayon::prelude::*;

impl World {
    const HIGHLIGHTED_BORDER_THICKNESS: f32 = 0.1;
    const SPLINE_STEPS: usize = 16;

    pub fn build_text(&mut self) {
        self.warp_x_map = Fbm::<Perlin>::new(self.seed.wrapping_add(Self::WARP_X_SEED_OFFSET))
            .set_octaves(self.params.warp_octs)
            .set_frequency(self.params.warp_freq)
            .set_lacunarity(2.0)
            .set_persistence(0.5);
        self.warp_y_map = Fbm::<Perlin>::new(self.seed.wrapping_add(Self::WARP_Y_SEED_OFFSET))
            .set_octaves(self.params.warp_octs)
            .set_frequency(self.params.warp_freq)
            .set_lacunarity(2.0)
            .set_persistence(0.5);
        for kind in TileKind::ALL {
            *self.detail_maps.at_mut(kind) =
                Fbm::<Perlin>::new(self.seed.wrapping_add(Self::DETAIL_SEED_OFFSET))
                    .set_octaves(*self.params.detail_octs.at(kind))
                    .set_frequency(*self.params.detail_freqs.at(kind))
                    .set_lacunarity(2.0)
                    .set_persistence(0.5);
        }

        let (world_width, world_height) = self.world_size();
        let text_width = (world_width * self.params.px_per_w_unit as f32).ceil() as usize;
        let text_height = (world_height * self.params.px_per_w_unit as f32).ceil() as usize;

        let mut img = Image::gen_image_color(
            text_width as u16,
            text_height as u16,
            TileKind::Ocean.colour(),
        );
        img.get_image_data_mut()
            .par_iter_mut()
            .enumerate()
            .for_each(|(idx, pixel)| {
                let px = idx % text_width;
                let py = idx / text_width;
                let colour = self.colour_at_world(
                    px as f64 / self.params.px_per_w_unit as f64,
                    py as f64 / self.params.px_per_w_unit as f64,
                );
                *pixel = colour.into();
            });
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        self.texture = Some(tex);
    }

    fn colour_at_world(&self, x: f64, y: f64) -> Color {
        let warped_w = Vec2::new(
            (x + self.params.warp_amp * self.warp_x_map.get([x, y])) as f32,
            (y + self.params.warp_amp * self.warp_y_map.get([x, y])) as f32,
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

        let detail = (self.params.detail_amps.at(root_kind)
            * self.detail_maps.at(root_kind).get([x, y])) as f32;
        let r = (sum[0] / total + detail).clamp(0.0, 1.0);
        let g = (sum[1] / total + detail).clamp(0.0, 1.0);
        let b = (sum[2] / total + detail).clamp(0.0, 1.0);
        Color::new(r, g, b, 1.0)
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
        let d = (a - b);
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
