// 09. Vec, String and HashMap          cargo run --bin s09_collections
//
// LEARN
// - `Vec<T>` is Python's list with one type: `vec![1, 2]`, `.push()`, `.pop()`, `.len()`.
// - `v[9]` crashes when out of range. `v.get(9)` gives an Option.
// - `String` owns its text and can grow. `&str` is a borrowed view of text.
// - `"hi".to_string()` makes a String. `format!("{a}-{b}")` builds one.
// - You can't write `text[0]`: letters can take several bytes. Use `.chars()`.
// - `HashMap<K, V>` is Python's dict. It needs `use std::collections::HashMap;`.
// - The counting pattern: `*counts.entry(word).or_insert(0) += 1;`
// - A HashMap has no order. A Python dict keeps the order you added things.
//
// PYTHON
//     nums = [1, 2, 3]
//     nums.append(4)
//     last = nums.pop()
//     print(nums, last, len(nums))
//
//     counts = {}
//     for word in "the cat and the dog".split():
//         counts[word] = counts.get(word, 0) + 1
//     print(counts["the"], counts.get("fish"))
//
//     print("hello"[::-1], "你好"[0], len("你好"))
//
// TODO
// 1. Do the list part with a Vec. Compare `v[9]` and `v.get(9)`.
// 2. Count the words with a HashMap (hint: `.split_whitespace()`).
// 3. Print the counts sorted by word.
// 4. Reverse "hello". Then compare `"你好".len()` with `"你好".chars().count()`.

fn main() {}
