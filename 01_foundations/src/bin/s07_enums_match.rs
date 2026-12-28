// 07. Enums and match          cargo run --bin s07_enums_match
//
// LEARN
// - An enum is one of several variants, and each variant can carry its own data:
//   `enum Shape { Circle(f64), Rect { w: f64, h: f64 }, Empty }`
// - `match` must cover every variant. `_` means "anything else".
// - `match` unpacks the data: `Shape::Circle(r) => ...`
// - Arms can have conditions (`Circle(r) if *r > 10.0`), ranges (`1..=5`) and options (`1 | 2`).
// - `if let Shape::Circle(r) = &s { ... }` handles just one case.
//
// PYTHON
//     from dataclasses import dataclass
//     import math
//
//     @dataclass
//     class Circle:
//         r: float
//
//     @dataclass
//     class Rect:
//         w: float
//         h: float
//
//     def area(shape):
//         match shape:
//             case Circle(r=r):
//                 return math.pi * r * r
//             case Rect(w=w, h=h):
//                 return w * h
//             case None:
//                 return 0.0
//
//     for s in [Circle(1.0), Rect(2.0, 3.0), None]:
//         print(area(s))
//
// TODO
// 1. Write the Shape enum and `area(shape: &Shape) -> f64`.
// 2. Add a Triangle variant and compile before updating `area`. What does Rust tell you?
// 3. Write `grade(score: u32) -> char` with ranges: 90 and up is 'A', 75 to 89 is 'B', the rest 'C'.
// 4. Use `if let` to print the radius only when the shape is a Circle.

fn main() {}
