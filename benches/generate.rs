use criterion::{Criterion, criterion_group, criterion_main};
use rust_game::world::{GenParams, World};

fn bench_generate(c: &mut Criterion) {
    let params = GenParams {
        height: 100,
        width: 100,
        ..Default::default()
    };
    let mut seed = 0u32;

    c.bench_function("generate_image", |b| {
        b.iter(|| {
            seed = (seed + 1) % 100;
            let mut world = World::new(Some(42), Some(params));
            world.generate_image()
        })
    });
}

criterion_group!(benches, bench_generate);
criterion_main!(benches);
