#![feature(test)]
#![feature(random)]

extern crate test;
extern crate th_rust;

use std::random::random;
use test::Bencher;
use th_rust::interpolation::BilinearInterpolation;
use th_rust::interpolation::LinearInterpolation;

/// Uniform-ish f32 in [0, 1) from a random u32.
fn rand_unit() -> f32 {
    let bits: u32 = random(..);
    (bits as f32) * (1.0 / (u32::MAX as f32))
}

// Shared test data for reusability (x strictly increasing, y randomized)
fn sample_data() -> [[f32; 2]; 25] {
    let mut data = [[0.0; 2]; 25];
    for (i, pair) in data.iter_mut().enumerate() {
        pair[0] = (i as f32) - 1.0;
        pair[1] = rand_unit() * 12.0;
    }
    data
}

// Shared grid for reusability (x/y lattice fixed, z randomized)
fn sample_grid() -> [[[f32; 3]; 5]; 10] {
    let mut grid = [[[0.0; 3]; 5]; 10];
    for (r, row) in grid.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            cell[0] = (r as f32) - 1.0;
            cell[1] = (c as f32) - 1.0;
            cell[2] = rand_unit() * 2.0;
        }
    }
    grid
}

// Runtime query points for the linear “many” bench
fn linear_query_points() -> [f32; 10] {
    let mut pts = [0.0; 10];
    for p in &mut pts {
        *p = rand_unit() * 30.0 - 5.0;
    }
    pts
}

// Runtime query points for the bilinear “many” bench
fn bilinear_query_points() -> [(f32, f32); 10] {
    let mut pts = [(0.0, 0.0); 10];
    for p in &mut pts {
        p.0 = rand_unit() * 12.0 - 2.0;
        p.1 = rand_unit() * 6.0 - 1.0;
    }
    pts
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

    b.iter(|| {
        let points = linear_query_points();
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

    b.iter(|| {
        let points = bilinear_query_points();
        for &(x, y) in points.iter() {
            test::black_box(bi.sample_point(test::black_box(x), test::black_box(y)));
        }
    });
}
