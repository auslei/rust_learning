// Mini numpy. Work through the files in this order:
//
// 1. array.rs     the array itself
// 2. create.rs    array, matrix, zeros, ones, eye
// 3. index.rs     get, set, [], reshape, transpose
// 4. math.rs      + - *, scale, sum, mean
// 5. rand.rs      random numbers
// 6. matmul.rs    matrix multiplication, simple then fast
//
// Each `pub mod` line below loads the file with that name.

pub mod array;
pub mod create;
pub mod index;
pub mod math;
pub mod matmul;
pub mod rand;
