// Step 3. Reading, changing and reshaping          cargo test -p mini_numpy --test step3_index
//
// LEARN
// - You can add more `impl NdArray { ... }` blocks in other files of the same crate.
// - Check each index against its own dimension. In a 2x3 matrix, [0, 3] is wrong,
//   but `0 * 3 + 3` still lands on a real value in the flat data.
// - `a[(i, j)]` works once you implement `std::ops::Index<(usize, usize)>`.
//   It can't return an Option, so it panics when out of range, like Vec does.
// - Reshape only changes the shape. Transpose has to move the values.
//   (numpy avoids the move by storing step sizes, called strides. We keep it simple.)
//
// PYTHON
//     import numpy as np
//     m = np.array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
//     print(m[0, 2])
//     m[1, 0] = 9.0
//     print(m.reshape(3, 2))
//     print(m.T)
//     try:
//         m[0, 3]
//     except IndexError as e:
//         print(e)
//
// TODO
// 1. In `impl NdArray`, write:
//      pub fn get(&self, index: &[usize]) -> Option<f64>
//      pub fn set(&mut self, index: &[usize], value: f64) -> Result<(), String>
//    Both work for 1D and 2D. A wrong number of indexes counts as out of range.
//    Hint: a private helper that turns an index into a flat position saves repeating yourself.
// 2. impl Index<(usize, usize)> for NdArray
// 3. pub fn reshape(&self, shape: &[usize]) -> Result<NdArray, String>
// 4. pub fn transpose(&self) -> NdArray
//    A 1D array comes back unchanged, as in numpy.
