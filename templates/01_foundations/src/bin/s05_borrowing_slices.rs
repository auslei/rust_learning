// 05. Borrowing and slices          cargo run --bin s05_borrowing_slices
//
// LEARN
// - `&x` borrows a value: look at it without taking ownership.
// - `&mut x` borrows it so you can change it. `x` itself must be `mut`.
// - The rule: many `&` at once, or one `&mut`. Never both at the same time.
// - `*r` reaches the value behind a reference.
// - A slice borrows part of something: `&v[1..3]`. Its type is `&[i32]`, or `&str` for text.
// - Take `&[i32]` and `&str` as parameters: they also accept `&Vec<i32>` and `&String`.
// - A reference can't outlive its value. When the compiler can't tell which input a returned
//   reference comes from, you name the link with a lifetime:
//   `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`
//
// PYTHON
//     def total(values):
//         return sum(values)
//
//     def add_one(values):
//         for i in range(len(values)):
//             values[i] += 1
//
//     def longest(a, b):
//         return a if len(a) >= len(b) else b
//
//     nums = [1, 2, 3, 4]
//     add_one(nums)
//     print(total(nums), nums[1:3])   # a Python slice copies; a Rust slice does not
//     print(longest("rust", "python"))
//
// TODO
// 1. Write `total(values: &[i32]) -> i32`. Call it twice on the same Vec.
// 2. Write `add_one(values: &mut [i32])` (hint: `for v in values.iter_mut()`).
// 3. Hold a `&v[0]`, call `v.push(5)`, then print the reference. Read the error. What bug does it stop?
// 4. Write `first_word(text: &str) -> &str` that returns everything before the first space.
// 5. Write `longest` without lifetimes, read the error, then add them.

fn main() {}
