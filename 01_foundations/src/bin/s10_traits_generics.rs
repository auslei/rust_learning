// 10. Traits and generics          cargo run --bin s10_traits_generics
//
// LEARN
// - A trait lists methods a type promises to have: `trait Describe { fn describe(&self) -> String; }`
// - Give it to a type with `impl Describe for Dog { ... }`. Traits can include default methods.
// - Generics work for many types: `fn largest<T: PartialOrd>(items: &[T]) -> Option<&T>`
// - `T: PartialOrd` is a bound: T must support `<` and `>`. Long bounds can go in `where`.
// - Generics cost nothing at run time: the compiler writes a version for each type.
// - `Vec<Box<dyn Describe>>` holds a mix of types, and picks the method at run time.
// - Built-in traits power the language: `Display` for `{}`, `Add` for `+`, `Iterator` for `for`.
//
// PYTHON
//     from typing import Protocol
//
//     class Describe(Protocol):
//         def describe(self) -> str: ...
//
//     class Dog:
//         def describe(self):
//             return "a dog"
//
//     class Car:
//         def describe(self):
//             return "a car"
//
//     def largest(items):
//         return max(items, default=None)
//
//     for thing in [Dog(), Car()]:
//         print(thing.describe())
//     print(largest([3, 9, 2]), largest(["a", "c", "b"]), largest([]))
//
// TODO
// 1. Write the Describe trait and give it to Dog and Car.
// 2. Write `largest` without the bound, read the error, then add it.
// 3. Loop over a `Vec<Box<dyn Describe>>` holding both types.
// 4. Make a Point struct work with `println!("{p}")` (implement `std::fmt::Display`).
// 5. Make `p1 + p2` work (implement `std::ops::Add`). You'll need this in lesson 2.

fn main() {}
