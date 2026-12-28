// 01. Variables and types          cargo run --bin s01_variables_types
//
// LEARN
// - `let` makes a variable you can't change. `let mut` makes one you can.
// - Types are fixed at compile time. Rust often works them out; you can write them: `let x: i32 = 5;`
// - Common types: i32, u64, usize (sizes and indexes), f64, bool, char, &str.
// - Rust never converts numbers for you. Use `as`: `x as f64`.
// - Shadowing: a second `let x` makes a new variable, even with a new type.
// - Tuples can mix types: `(1, "a")`, read with `.0` and `.1`. Arrays have one type and a fixed length.
// - Print with `println!("{x}")`. Use `{x:?}` for debug output and `{x:.2}` for 2 decimals.
//
// PYTHON
//     age = 30
//     age = age + 1
//     height = 1.756
//     text = "42"
//     number = int(text)
//     point = (3, "north")
//     scores = [90, 85, 77]
//     print(f"{age} {height:.2f} {number} {point[1]} {scores[0]}")
//     print(7 / 2, 7 // 2)
//
// TODO
// 1. Write the Python above in Rust.
// 2. Remove a `mut` you need and read the compiler error.
// 3. Print 7 / 2 with integers, then with floats. How does this differ from Python?
// 4. Shadow a &str holding "42" with its number (hint: `.parse::<i32>().unwrap()`).

fn main() {}
