// Step 6. Matrix multiplication          cargo test -p mini_numpy --test step6_matmul
//
// LEARN
// - (n x k) times (k x m) gives (n x m). The inner sizes must match.
// - Simple version: for each i, for each j, add up a[i,p] * b[p,j]. Moving down a column of b
//   jumps through memory, and the processor spends its time waiting for data.
// - Fast version: same maths, but loop i, then p, then j. The inner loop now runs along a row of b
//   and a row of the result, which are side by side in memory.
// - Slices make the inner loop tight: take the row of b and the row of the result, zip them,
//   then `*out += a_ip * b_pj`.
// - `.chunks_exact(cols)` and `.chunks_exact_mut(cols)` split flat data into rows.
//   They panic if cols is 0.
// - Only trust timings from `--release`. Debug builds are many times slower.
//
// PYTHON
//     import numpy as np
//     a = np.array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
//     b = np.array([[7.0, 8.0], [9.0, 10.0], [11.0, 12.0]])
//     print(a @ b)                # [[58, 64], [139, 154]]
//
//     # The simple version by hand
//     n, k, m = 2, 3, 2
//     c = np.zeros((n, m))
//     for i in range(n):
//         for j in range(m):
//             for p in range(k):
//                 c[i, j] += a[i, p] * b[p, j]
//     print(c)
//
// TODO
// 1. pub fn matmul_naive(a: &NdArray, b: &NdArray) -> Result<NdArray, String>
// 2. pub fn matmul(a: &NdArray, b: &NdArray) -> Result<NdArray, String>
//    Both fail unless a and b are 2D and the inner sizes match.
// 3. Compare their speed in examples/timing.rs.
