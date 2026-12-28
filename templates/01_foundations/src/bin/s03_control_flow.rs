// 03. Control flow          cargo run --bin s03_control_flow
//
// LEARN
// - `if` needs a bool. There is no "truthy": `if count` fails, `if count > 0` works.
// - `if` gives back a value: `let size = if n > 10 { "big" } else { "small" };`
// - `for i in 0..5` stops at 4. `0..=5` includes 5.
// - `while` works as in Python. `loop` runs until `break`.
// - `break value` hands a value out of a `loop`.
// - Labels leave an outer loop: `'outer: for ...` then `break 'outer;`
//
// PYTHON
//     for i in range(1, 16):
//         if i % 15 == 0:
//             print("FizzBuzz")
//         elif i % 3 == 0:
//             print("Fizz")
//         elif i % 5 == 0:
//             print("Buzz")
//         else:
//             print(i)
//
//     n = 1
//     while True:
//         n *= 2
//         if n > 100:
//             break
//     print(n)
//
//     size = "big" if n > 10 else "small"
//     print(size)
//
// TODO
// 1. Write FizzBuzz.
// 2. Find the first power of 2 above 100 using `let n = loop { ... break ...; };`
// 3. Use nested loops and a label to stop at the first pair (a, b) where a * b == 42.

fn main() {}
