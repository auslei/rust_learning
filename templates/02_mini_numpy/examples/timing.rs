// Timing          cargo run --release -p mini_numpy --example timing
//
// LEARN
// - `std::time::Instant::now()` starts a clock and `.elapsed()` reads it. Print it with `{:?}`.
// - `std::hint::black_box(result)` stops the compiler from skipping work whose result you never use.
//
// PYTHON
//     import time
//     import numpy as np
//     rng = np.random.default_rng(1)
//     a, b = rng.random((500, 500)), rng.random((500, 500))
//     start = time.perf_counter()
//     a @ b
//     print(f"{time.perf_counter() - start:.4f}s")
//
// TODO
// 1. Make two 500 x 500 random matrices.
// 2. Time `matmul_naive` and `matmul`. How many times faster is the second?
// 3. Run it again without `--release`.
// 4. Run the Python version. numpy uses a tuned library, so expect it to win. By how much?

fn main() {}
