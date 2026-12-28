// 12. Modules and tests          cargo run --bin s12_modules_tests
//                                cargo test --bin s12_modules_tests
//
// LEARN
// - `mod geometry { ... }` groups code. In its own file, geometry.rs, you write `mod geometry;`.
// - Everything is private unless marked `pub`.
// - Reach in with `geometry::area(..)`, or bring it closer with `use geometry::area;`.
// - `super::` means the parent module. `crate::` means the top of this project.
// - Tests sit beside the code in `#[cfg(test)] mod tests { use super::*; ... }`.
// - Each test is a function marked `#[test]`. Check with `assert_eq!`, `assert!` and `#[should_panic]`.
// - Words: a crate is one library or program, a package is a folder with a Cargo.toml.
//
// PYTHON
//     # geometry.py would hold this, and you would write: from geometry import area
//     def area(w, h):
//         if w < 0 or h < 0:
//             raise ValueError("sides must be positive")
//         return w * h
//
//     # test_geometry.py, run with pytest
//     def test_area():
//         assert area(2, 3) == 6
//
//     test_area()
//
// TODO
// 1. Write a `geometry` module in this file with a public `area`. Call it from `main`.
// 2. Remove the `pub` and read the error.
// 3. Add a tests module: one normal case, one `#[should_panic]` case for a negative side.
// 4. Break `area` on purpose and see what a failing test looks like.

fn main() {}
