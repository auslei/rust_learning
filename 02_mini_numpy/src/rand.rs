// Step 5. Random numbers          cargo test -p mini_numpy --test step5_rand
//
// LEARN
// - Rust's standard library has no random numbers, so write a small generator: SplitMix64.
// - A generator is one number of state. Each call changes it, so methods take `&mut self`.
// - The same seed always gives the same numbers. That makes tests repeatable.
// - Rust crashes on overflow in debug builds. When wrapping around is what you want, say so:
//   `.wrapping_add()` and `.wrapping_mul()`.
// - `^` is XOR and `>>` shifts bits right, as in Python.
// - Fine for learning and simulations. Never use it for passwords or keys.
//
// PYTHON
//     import numpy as np
//     rng = np.random.default_rng(42)
//     print(rng.random((2, 3)))
//
//     # SplitMix64. Python ints never overflow, so MASK keeps them to 64 bits.
//     MASK = 2**64 - 1
//     state = 0
//
//     def next_u64():
//         global state
//         state = (state + 0x9E3779B97F4A7C15) & MASK
//         z = state
//         z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
//         z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
//         return z ^ (z >> 31)
//
//     print(hex(next_u64()))      # 0xe220a8397b1dcdaf
//
// TODO
// 1. `pub struct Rng` holding a `u64` state, with:
//      pub fn new(seed: u64) -> Rng
//      pub fn next_u64(&mut self) -> u64
//      pub fn next_f64(&mut self) -> f64
//    `next_f64` is at least 0 and below 1. An f64 holds 53 exact bits, so keep the top 53
//    (`>> 11`) and divide by 2 to the power 53 (`(1u64 << 53) as f64`).
// 2. pub fn rand(shape: &[usize], rng: &mut Rng) -> NdArray
