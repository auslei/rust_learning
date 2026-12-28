// 11. Closures and iterators          cargo run --bin s11_closures_iterators
//
// LEARN
// - A closure is a small inline function: `|x| x + 1`. It can use variables around it.
// - `move |x| ...` makes the closure take ownership of what it uses.
// - Iterators are lazy: nothing runs until something like `.collect()` or `.sum()` asks for values.
// - `.iter()` borrows items, `.iter_mut()` lets you change them, `.into_iter()` takes them.
// - Everyday steps: `.map()`, `.filter()`, `.enumerate()`, `.zip()`, `.fold()`.
// - `.collect()` needs a target type: `let v: Vec<i32> = ...collect();`
// - Chains usually run as fast as a hand-written loop.
//
// PYTHON
//     nums = [1, 2, 3, 4, 5, 6]
//     even_squares = [n * n for n in nums if n % 2 == 0]
//     print(even_squares, sum(even_squares))
//
//     prices = [2.0, 3.5]
//     amounts = [3.0, 2.0]
//     print(sum(p * a for p, a in zip(prices, amounts)))
//
//     bonus = 10
//     add_bonus = lambda n: n + bonus
//     print([add_bonus(n) for n in nums])
//
//     for i, n in enumerate(nums):
//         print(i, n)
//
// TODO
// 1. Write `even_squares` as a `for` loop, then as an iterator chain.
// 2. Compute the total cost with `.zip()`, `.map()` and `.sum::<f64>()`.
// 3. Write the `add_bonus` closure and use it in `.map()`.
// 4. Write `apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32` and pass it a closure.
// 5. Double every item in place with `.iter_mut()`.

fn main() {}
