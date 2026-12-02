use rand::{rngs::StdRng, Rng, SeedableRng};
use rand::RngExt;

pub struct Dataset {
    pub name: &'static str,
    pub nums1: Vec<i32>,
    pub nums2: Vec<i32>,
}

pub fn create_datasets() -> Vec<Dataset> {
    vec![
        Dataset {
            name: "empty",
            nums1: vec![],
            nums2: vec![],
        },
        Dataset {
            name: "small",
            nums1: vec![1, 2, 2, 4],
            nums2: vec![2, 4, 4, 6],
        },
        Dataset {
            name: "no_intersection",
            nums1: (0..1000).collect(),
            nums2: (1000..2000).collect(),
        },
        Dataset {
            name: "full_intersection",
            nums1: (0..1000).collect(),
            nums2: (0..1000).collect(),
        },
        Dataset {
            name: "duplicates",
            nums1: vec![1; 1000],
            nums2: vec![1; 1000],
        },
        generate_random_dataset(10_000, "random_medium"),
        generate_random_dataset(100_000, "random_large"),
    ]
}

pub fn generate_random_dataset(
    size: usize,
    name: &'static str,
) -> Dataset {
    let mut rng = StdRng::seed_from_u64(42);

    Dataset {
        name,
        nums1: (0..size)
            .map(|_| rng.random_range(0..100_000))
            .collect(),
        nums2: (0..size)
            .map(|_| rng.random_range(0..100_000))
            .collect(),
    }
}

