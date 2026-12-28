// 06. Structs and methods          cargo run --bin s06_structs
//
// LEARN
// - `struct Rect { width: f64, height: f64 }` holds the data. Methods go in `impl Rect { ... }`.
// - Methods take `&self` to read, `&mut self` to change, `self` to use the value up.
// - A function without self, such as `Rect::new(..)`, is Rust's usual constructor. `new` is only a habit.
// - `Self` means "this type".
// - `#[derive(Debug, Clone, PartialEq)]` adds printing with `{:?}`, `.clone()` and `==`.
// - Fields are private outside their module unless marked `pub`.
// - No class inheritance. Shared behaviour comes from traits (lesson 10).
//
// PYTHON
//     from dataclasses import dataclass
//
//     @dataclass
//     class Rect:
//         width: float
//         height: float
//
//         @classmethod
//         def square(cls, size):
//             return cls(size, size)
//
//         def area(self):
//             return self.width * self.height
//
//         def scale(self, factor):
//             self.width *= factor
//             self.height *= factor
//
//     r = Rect.square(2.0)
//     r.scale(3.0)
//     print(r, r.area(), r == Rect(6.0, 6.0))
//
// TODO
// 1. Write Rect with `new`, `square`, `area` and `scale`.
// 2. Print it with `{:?}` and `{:#?}`, before and after adding the derive.
// 3. Call `scale` on a Rect that isn't `mut` and read the error.
// 4. Add `into_sides(self) -> (f64, f64)`. Why can't you use the Rect afterwards?

fn main() {}
