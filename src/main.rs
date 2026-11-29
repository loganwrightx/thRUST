#![allow(dead_code)]
#![allow(unused)]

fn elem_gen(i: usize, j: usize) -> f64 {
    if i == j {
        1.0
    } else {
        0.0
    }
}

fn gauss_elim<const N: usize, const TWO_N: usize>(mat: &[[f64; N]; N]) -> [[f64; N]; N] {
    let extended_mat = std::array::from_fn::<_, N, _>(|row_idx| {
        std::array::from_fn::<f64, TWO_N, _>(|col_idx| {
            if row_idx == col_idx {
                1.0
            } else {
                if col_idx < N {
                    if row_idx == col_idx {
                        1.0
                    } else {
                        0.0
                    }
                } else {
                    mat[row_idx][col_idx - N]
                }
            }
        })
    });

    for row in extended_mat {
        println!("{:?}", row);
    }

    // Do Gaussian elimination

    //let copy = &extended_mat[..];

    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            0.0
        })
    })
}

fn interp2d(grid: &[[f64; 4]; 4]) -> [[[f64; 3]; 3]; 3] {
    let mut slopes_and_intercepts: [[[f64; 3]; 3]; 3] = [[[0.0; 3]; 3]; 3];

    /*
     * Z = AX + BY + C
     * First, upper left triangle
     * f(i, j) => Z_ij = A x(i) + B y(j) + C
     * f(i + 1, j) => Z_i+1j = A x(i + 1) + B y(j) + C
     * f(i, j + 1) => Z_ij+1 = A x(i) + B y(j + 1) + C
     * 
     * Then, bottom right triangle
     * f(i + 1, j + 1) => Z_i+1j+1 = A x(i + 1) + B y(j + 1) + C
     * f(i + 1, j) => Z_i+1j = A x(i + 1) + B y(j) + C
     * f(i, j + 1) => Z_ij+1 = A x(i) + B y(j + 1) + C
     */
    // Iterate over size(2) windows of the grid to sample 2 neighboring rows at a time
    grid.windows(2).enumerate().for_each(|(i, rows)| {
        // Then, iterate over size(2) windows of the row-pair to sample 2 neighboring elements at a time
        rows[0].windows(2).zip(rows[1].windows(2)).enumerate().for_each(|(j, (upper, lower))| {
            // Unpack the elements for system of equations solver
            let (zij, zipj, zijp, zipjp) = (upper[0], upper[1], lower[0], lower[1]);

            // Build the [M] matrices
            let m_upper: [[f64; 3]; 3] = [
                [i as f64, j as f64, 1.0],
                [(i + 1) as f64, j as f64, 1.0],
                [i as f64, (j + 1) as f64, 1.0]
            ];
            let m_lower: [[f64; 3]; 3] = [
                [(i + 1) as f64, (j + 1) as f64, 1.0],
                [(i + 1) as f64, j as f64, 1.0],
                [i as f64, (j + 1) as f64, 1.0]
            ];

            // Solve Z = [M] X for both
        });
    });

    slopes_and_intercepts
}

fn main() {
    println!("Welcome to thRUST!");

    let demo_grid = [
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0f64]
    ];

    const N: usize = 4;
    const TWO_N: usize = 8;

    //let res = interp2d(&demo_grid, 0, 1);

    let res = gauss_elim::<N, TWO_N>(&demo_grid);
}
