// 04. Ownership          cargo run --bin s04_ownership
// The big new idea in Rust. Take your time here.
//
// LEARN
// - Every value has one owner. When the owner goes out of scope, the memory is freed.
// - `let b = a;` moves a String or Vec. After that, `a` can't be used.
// - Passing a value to a function moves it too.
// - Small fixed-size types (i32, f64, bool, char) are copied instead, so both stay usable.
// - `.clone()` makes a full copy when you really want two.
// - There is no garbage collector. These rules replace it.
//
// PYTHON (no equivalent: names share one object, and the garbage collector cleans up)
//     a = [1, 2, 3]
//     b = a
//     b.append(4)
//     print(a)            # [1, 2, 3, 4]: a changed too
//
//     c = a.copy()        # like .clone()
//     c.append(5)
//     print(a, c)
//
// TODO
// 1. Make a Vec with `vec![1, 2, 3]`, assign it to `b`, then print the first one. Read the error.
// 2. Fix it with `.clone()`. Push to the copy and show the original is unchanged.
// 3. Do the same with an i32. Why does it work without `.clone()`?
// 4. Write `fn consume(v: Vec<i32>) -> usize` returning the length. Try to use the Vec afterwards.
// 5. Write `fn give_back(v: Vec<i32>) -> Vec<i32>` that pushes a value and returns the Vec.

fn main() {}
