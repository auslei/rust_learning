// Step 2. Making arrays          cargo test -p mini_numpy --test step2_create
//
// LEARN
// - `use crate::array::NdArray;` brings in your struct from step 1.
// - `vec![0.0; n]` makes n copies of a value in one go.
// - `slice.to_vec()` copies a borrowed slice into a Vec you own.
// - `Vec::with_capacity(n)` reserves the memory up front, so pushing never has to move the data.
// - In a flat matrix, row i column j sits at `i * cols + j`.
//
// PYTHON
//     import numpy as np
//     print(np.array([1.0, 2.0, 3.0]))
//     print(np.array([[1.0, 2.0], [3.0, 4.0]]))
//     print(np.zeros((2, 2)))
//     print(np.ones(3))
//     print(np.eye(3))
//
// TODO
// 1. pub fn array(values: &[f64]) -> NdArray
// 2. pub fn matrix(rows: &[Vec<f64>]) -> Result<NdArray, String>
//    Fails when the rows have different lengths.
// 3. pub fn zeros(shape: &[usize]) -> NdArray
// 4. pub fn ones(shape: &[usize]) -> NdArray
// 5. pub fn eye(n: usize) -> NdArray
//    A square matrix with 1 on the diagonal and 0 elsewhere.
