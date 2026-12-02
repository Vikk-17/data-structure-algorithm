use criterion::{criterion_group, criterion_main, Criterion};
use arrays::intersection::Intersection;

fn bench_intersecton(c: &mut Criterion) {
    c.bench_function("bench_intersecton", |f| {
        f.iter(|| {
            std::hint::black_box(Intersection::intersection_brute_force(
                    &vec![1, 2, 2, 4],
                    &vec![2, 4, 4, 6],
            ));
        });
    });
}

criterion_group!(benches, bench_intersecton);
criterion_main!(benches);
