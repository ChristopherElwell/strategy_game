use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Tile {
    Ocean,
    Desert,
    Forest,
    Plains,
}

impl Tile {
    const ALL: [Tile; 4] = [Tile::Ocean, Tile::Desert, Tile::Forest, Tile::Plains];
    fn random() -> Tile {
        Self::ALL[rand::gen_range(0, Self::ALL.len())]
    }

    fn color(self) -> Color {
        match self {
            Tile::Ocean => BLUE,
            Tile::Desert => YELLOW,
            Tile::Plains => GREEN,
            Tile::Forest => GREEN,
        }
    }
}

struct World {
    tiles: Vec<Tile>,
    height: usize,
    width: usize,
}

impl World {
    fn generate(seed: u64, height: usize, width: usize) -> Self {
        let mut tiles = vec![Tile::Ocean; width * height];
        rand::srand(seed);
        for t in tiles.iter_mut() {
            *t = Tile::random();
        }
        World {
            tiles,
            height,
            width,
        }
    }
}

struct Camera {
    offset: Vec2,
    scale: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            offset: Vec2::ZERO,
            scale: 1.0,
        }
    }
}

impl Camera {
    fn update(&mut self) {
        if is_mouse_button_down(MouseButton::Left) {
            let delta = mouse_delta_position();
            self.offset -= delta * Vec2::new( screen_width(), screen_height()) / (2.0);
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

struct Game {
    world: World,
    cam: Camera,
}

impl Game {
    fn draw(&self) {
        let side_length = self.cam.scale;
        for h in 0..self.world.height {
            for w in 0..self.world.width {
                let x0 = w as f32 *side_length + self.cam.offset.x;
                let y0 = h as f32 *side_length + self.cam.offset.y;
                draw_rectangle(
                    x0,
                    y0,
                    side_length,
                    side_length,
                    self.world.tiles[h * self.world.width + w].color(),
                );
            }
        }
    }
}

#[macroquad::main("Main")]
async fn main() {
    let world = World::generate(5, 100, 100);
    let mut game = Game {
        world,
        cam: Camera::default(),
    };
    game_loop(&mut game).await;
}

async fn game_loop(game: &mut Game) {
    {
        loop {
            clear_background(BLACK);

            game.cam.update();
            game.draw();

            next_frame().await
        }
    }
}
