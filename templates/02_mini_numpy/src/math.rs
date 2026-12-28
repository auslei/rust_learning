// Step 4. Maths          cargo test -p mini_numpy --test step4_math
//
// LEARN
// - `a + b` works once you implement `std::ops::Add`.
// - Implement it for references, `impl Add for &NdArray`, so `&a + &b` doesn't use up a and b.
// - Inside the impl, `type Output = NdArray;` says what the operator gives back.
// - `+` can't return a Result here without being awkward to use, so panic when shapes differ.
//   Compare the shapes, not just the number of values.
// - `.iter().zip(..)` walks two slices together with no bounds checks, which helps the compiler
//   handle several numbers per instruction.
// - Three operators with the same loop: write one helper that takes a closure.
//
// PYTHON
//     import numpy as np
//     a = np.array([1.0, 2.0, 3.0])
//     b = np.array([4.0, 5.0, 6.0])
//     print(a + b, b - a, a * b)
//     print(a * 3.0)
//     print(a.sum(), a.mean())
//
// TODO
// 1. impl Add, Sub and Mul for &NdArray. Mul is value by value, as in numpy.
// 2. In `impl NdArray`, write:
//      pub fn scale(&self, factor: f64) -> NdArray
//      pub fn sum(&self) -> f64
//      pub fn mean(&self) -> f64
//    The mean of an empty array is NaN, as in numpy.
