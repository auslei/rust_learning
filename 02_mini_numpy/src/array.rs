// Step 1. The array struct          cargo test -p mini_numpy --test step1_array
//
// LEARN
// - numpy is fast because all values sit side by side in one block of memory.
//   So use one flat `Vec<f64>` plus a shape, not a Vec of Vecs.
// - Rows are stored one after another. A 2x3 matrix [[1,2,3],[4,5,6]] is stored as 1,2,3,4,5,6.
// - A constructor that can fail returns a Result.
// - Hand out borrowed slices (`&[f64]`), not copies.
// - `pub(crate)` on a field lets the other step files use it, but not outside users.
//
// PYTHON
//     import numpy as np
//     a = np.array([1, 2, 3, 4, 5, 6], dtype=float).reshape(2, 3)
//     print(a.shape, a.ndim, a.ravel())
//     try:
//         np.array([1.0, 2.0, 3.0]).reshape(2, 2)
//     except ValueError as e:
//         print(e)
//
// TODO
// 1. `pub struct NdArray` with fields `data: Vec<f64>` and `shape: Vec<usize>`.
//    Derive Debug, Clone and PartialEq.
// 2. In `impl NdArray`, write:
//      pub fn new(data: Vec<f64>, shape: &[usize]) -> Result<NdArray, String>
//      pub fn data(&self) -> &[f64]
//      pub fn shape(&self) -> &[usize]
//      pub fn ndim(&self) -> usize
//    `new` fails when the shape doesn't match the number of values
//    (hint: `shape.iter().product::<usize>()`).
