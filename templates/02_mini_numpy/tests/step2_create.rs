use mini_numpy::create::{array, eye, matrix, ones, zeros};

#[test]
fn array_is_1d() {
    let a = array(&[1.0, 2.0, 3.0]);
    assert_eq!(a.shape(), &[3]);
    assert_eq!(a.data(), &[1.0, 2.0, 3.0]);
}

#[test]
fn matrix_is_stored_row_by_row() {
    let m = matrix(&[vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]).unwrap();
    assert_eq!(m.shape(), &[2, 3]);
    assert_eq!(m.data(), &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
}

#[test]
fn matrix_rejects_rows_of_different_lengths() {
    // The second case has 4 values in 2 rows, so a total count check is not enough.
    assert!(matrix(&[vec![1.0, 2.0], vec![3.0]]).is_err());
    assert!(matrix(&[vec![1.0], vec![2.0, 3.0, 4.0]]).is_err());
}

#[test]
fn zeros_and_ones() {
    assert_eq!(zeros(&[2, 2]).data(), &[0.0; 4]);
    assert_eq!(zeros(&[2, 2]).shape(), &[2, 2]);
    assert_eq!(ones(&[3]).data(), &[1.0; 3]);
    assert_eq!(ones(&[3]).shape(), &[3]);
}

#[test]
fn eye_has_ones_on_the_diagonal() {
    let i = eye(3);
    assert_eq!(i.shape(), &[3, 3]);
    assert_eq!(i.data(), &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
}
