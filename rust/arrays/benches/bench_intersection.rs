mod common;
use common::datasets::create_datasets;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use arrays::intersection::Intersection;

fn bench_intersection(c: &mut Criterion) {
    let datasets = create_datasets();

    let mut group = c.benchmark_group("intersection");

    for dataset in &datasets {
        // Brute force is expensive for large datasets.
        if dataset.nums1.len() <= 1000
            && dataset.nums2.len() <= 1000
        {
            group.bench_with_input(
                BenchmarkId::new("brute_force", dataset.name),
                dataset,
                |b, data| {
                    b.iter(|| {
                        std::hint::black_box(
                            Intersection::intersection_brute_force(
                                &data.nums1,
                                &data.nums2,
                            )
                        );
                    });
                },
            );
        }

        group.bench_with_input(
            BenchmarkId::new("better", dataset.name),
            dataset,
            |b, data| {
                b.iter(|| {
                    std::hint::black_box(
                        Intersection::intersection_better(
                            &data.nums1,
                            &data.nums2,
                        )
                    );
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_intersection);
criterion_main!(benches);
