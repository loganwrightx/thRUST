#![feature(test)]

extern crate test;
extern crate th_rust;

use test::Bencher;
use th_rust::interpolation::LinearInterpolation;

// Shared test data for portability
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

/// Benchmarks the construction of the interpolator (slope+intercept pre-computation)
#[bench]
fn bench_linear_interpolation_new(b: &mut Bencher) {
    let data = sample_data();

    b.iter(|| {
        // black_box the inputs so the compiler can't constant-fold or elide the work
        let interp = LinearInterpolation::new(
            test::black_box(&data),
            test::black_box(1.0),
        );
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