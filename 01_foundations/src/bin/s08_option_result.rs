// 08. Option, Result and errors          cargo run --bin s08_option_result
//
// LEARN
// - Rust has no None or null for ordinary types. A value that may be missing is an `Option<T>`:
//   `Some(value)` or `None`.
// - Rust has no exceptions. Something that may fail returns `Result<T, E>`: `Ok(value)` or `Err(error)`.
// - You must deal with both cases before you can use the value.
// - `?` means: give me the value, or return the error to my caller now.
// - `.unwrap()` crashes on None or Err. Fine for experiments, avoid it in real code.
// - Softer choices: `.unwrap_or(0)`, `.map(..)`, `.ok_or("message")`.
// - `panic!` is for bugs, not for expected failures.
//
// PYTHON
//     def find_index(values, target):
//         for i, v in enumerate(values):
//             if v == target:
//                 return i
//         return None
//
//     def parse_and_double(text):
//         return int(text) * 2        # raises ValueError
//
//     print(find_index([5, 6, 7], 6), find_index([5, 6, 7], 9))
//     try:
//         print(parse_and_double("21"))
//         print(parse_and_double("abc"))
//     except ValueError as e:
//         print("failed:", e)
//
// TODO
// 1. Write `find_index(values: &[i32], target: i32) -> Option<usize>`.
// 2. Write `parse_and_double(text: &str) -> Result<i32, std::num::ParseIntError>` using `?`.
// 3. Handle "21" and "abc" with `match`, then again with `.unwrap_or(0)`.
// 4. Write `divide(a: f64, b: f64) -> Result<f64, String>` that refuses to divide by zero.

fn main() {}
