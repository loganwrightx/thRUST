#![feature(test)]

extern crate test;
extern crate th_rust;

use test::Bencher;
use th_rust::interpolation::BilinearInterpolation;
use th_rust::interpolation::LinearInterpolation;

// Shared test data for reusability
fn sample_data() -> [[f32; 2]; 25] {
    [
        [-1.0, 10.0],
        [0.0, 8.0],
        [1.0, 8.5],
        [2.0, 6.0],
        [3.0, 0.0],
        [4.0, 0.0],
        [5.0, 0.0],
        [6.0, 0.0],
        [7.0, 0.0],
        [8.0, 0.0],
        [9.0, 0.0],
        [10.0, 0.0],
        [11.0, 0.0],
        [12.0, 0.0],
        [13.0, 0.0],
        [14.0, 0.0],
        [15.0, 0.0],
        [16.0, 0.5],
        [17.0, 0.0],
        [18.0, 0.0],
        [19.0, 0.5],
        [20.0, 0.2],
        [21.0, 0.2],
        [22.0, 0.2],
        [23.0, 0.2],
    ]
}

// Shared grid for reusability
fn sample_grid() -> [[[f32; 3]; 5]; 10] {
    [
        [
            [-1.0, -1.0, 0.0],
            [-1.0, 0.0, 0.0],
            [-1.0, 1.0, 1.0],
            [-1.0, 2.0, 1.5],
            [-1.0, 3.0, 1.25],
        ],
        [
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 1.0],
            [0.0, 2.0, 1.5],
            [0.0, 3.0, 1.25],
        ],
        [
            [1.0, -1.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            [1.0, 2.0, 1.5],
            [1.0, 3.0, 1.25],
        ],
        [
            [2.0, -1.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 1.0, 1.0],
            [2.0, 2.0, 1.5],
            [2.0, 3.0, 1.25],
        ],
        [
            [3.0, -1.0, 0.0],
            [3.0, 0.0, 0.0],
            [3.0, 1.0, 1.0],
            [3.0, 2.0, 1.5],
            [3.0, 3.0, 1.25],
        ],
        [
            [4.0, -1.0, 0.0],
            [4.0, 0.0, 0.0],
            [4.0, 1.0, 1.0],
            [4.0, 2.0, 1.5],
            [4.0, 3.0, 1.25],
        ],
        [
            [5.0, -1.0, 0.0],
            [5.0, 0.0, 0.0],
            [5.0, 1.0, 1.0],
            [5.0, 2.0, 1.5],
            [5.0, 3.0, 1.25],
        ],
        [
            [6.0, -1.0, 0.0],
            [6.0, 0.0, 0.0],
            [6.0, 1.0, 1.0],
            [6.0, 2.0, 1.5],
            [6.0, 3.0, 1.25],
        ],
        [
            [7.0, -1.0, 0.0],
            [7.0, 0.0, 0.0],
            [7.0, 1.0, 1.0],
            [7.0, 2.0, 1.5],
            [7.0, 3.0, 1.25],
        ],
        [
            [8.0, -1.0, 0.0],
            [8.0, 0.0, 0.0],
            [8.0, 1.0, 1.0],
            [8.0, 2.0, 1.5],
            [8.0, 3.0, 1.25],
        ],
    ]
}

/// Benchmarks the construction of the interpolator (slope+intercept pre-computation)
#[bench]
fn bench_linear_interpolation_new(b: &mut Bencher) {
    let data = sample_data();

    b.iter(|| {
        // black_box the inputs so the compiler can't constant-fold or elide the work
        let interp = LinearInterpolation::new(test::black_box(&data), test::black_box(1.0));
        // black_box the result so the whole construction isn't optimized away
        test::black_box(interp)
    });
}

/// Benchmarks a single sample after the interpolator is already built
#[bench]
fn bench_linear_interpolation_sample(b: &mut Bencher) {
    let data = sample_data();
    let lo = LinearInterpolation::new(&data, 1.0);

    b.iter(|| {
        // black_box the query point
        lo.sample_point(test::black_box(0.0))
    });
}

/// Sample several points per iteration for a more realistic workload
#[bench]
fn bench_linear_interpolation_sample_many(b: &mut Bencher) {
    let data = sample_data();
    let lo = LinearInterpolation::new(&data, 1.0);
    let points = [0.0, 5.5, 10.0, 15.2, 19.8, 3.1, 7.2, -92.3, 0.1, 37.1];

    b.iter(|| {
        for &x in points.iter() {
            test::black_box(lo.sample_point(test::black_box(x)));
        }
    });
}

/// Benchmarks the construction of the bilinear interpolator (plane coefficient pre-computation)
#[bench]
fn bench_bilinear_interpolation_new(b: &mut Bencher) {
    let grid = sample_grid();

    b.iter(|| {
        // black_box the inputs so the compiler can't constant-fold or elide the work
        let interp = BilinearInterpolation::new(
            test::black_box(&grid),
            test::black_box(1.0),
            test::black_box(1.0),
        );
        // black_box the result so the whole construction isn't optimized away
        test::black_box(interp)
    });
}

/// Benchmarks a single sample after the interpolator is already built
#[bench]
fn bench_bilinear_interpolation_sample(b: &mut Bencher) {
    let grid = sample_grid();
    let bi = BilinearInterpolation::new(&grid, 1.0, 1.0);

    b.iter(|| {
        // black_box the query point
        bi.sample_point(test::black_box(0.0), test::black_box(0.0))
    });
}

/// Sample several points per iteration for a more realistic workload
#[bench]
fn bench_bilinear_interpolation_sample_many(b: &mut Bencher) {
    let grid = sample_grid();
    let bi = BilinearInterpolation::new(&grid, 1.0, 1.0);
    let points = [
        (0.0, -10.0),
        (2.5, 1.5),
        (5.0, 2.0),
        (7.2, 0.5),
        (3.1, 12.8),
        (-2.0, 31.0),
        (10.0, -1.0),
        (4.0, 94.0),
        (1.0, -0.5),
        (6.5, 19.2),
    ];

    b.iter(|| {
        for &(x, y) in points.iter() {
            test::black_box(bi.sample_point(test::black_box(x), test::black_box(y)));
        }
    });
}
