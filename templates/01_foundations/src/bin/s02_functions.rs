// 02. Functions          cargo run --bin s02_functions
//
// LEARN
// - `fn add(a: i32, b: i32) -> i32 { ... }`. Parameter and return types are required.
// - The last line without a `;` is the return value. Adding `;` turns it into a statement.
// - `return` is for leaving early.
// - A function with no `->` returns `()`, called unit. It is close to Python's None.
// - No default or keyword arguments.
// - A `{ }` block is also a value: `let y = { let x = 3; x + 1 };`
//
// PYTHON
//     def add(a, b):
//         return a + b
//
//     def min_max(a, b):
//         if a < b:
//             return a, b
//         return b, a
//
//     low, high = min_max(9, 4)
//     print(add(2, 3), low, high)
//
// TODO
// 1. Write both functions above `main` and call them from it.
// 2. Put a `;` after the last line of `add` and read the compiler error.
// 3. Write `celsius_to_fahrenheit(c: f64) -> f64` as a single line body.

fn main() {}
