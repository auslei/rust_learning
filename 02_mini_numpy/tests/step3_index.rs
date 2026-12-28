use mini_numpy::create::{array, matrix};

#[test]
fn get_reads_values() {
    let m = matrix(&[vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]).unwrap();
    assert_eq!(m.get(&[0, 2]), Some(3.0));
    assert_eq!(m.get(&[1, 0]), Some(4.0));
    assert_eq!(array(&[7.0, 8.0]).get(&[1]), Some(8.0));
}

#[test]
fn get_returns_none_when_out_of_range() {
    let m = matrix(&[vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]).unwrap();
    assert_eq!(m.get(&[2, 0]), None);
    // Row 0 has no column 3, even though the flat data has a value at position 3.
    assert_eq!(m.get(&[0, 3]), None);
    assert_eq!(m.get(&[0]), None);
}

#[test]
fn set_changes_one_value() {
    let mut m = matrix(&[vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
    assert!(m.set(&[1, 0], 9.0).is_ok());
    assert_eq!(m.data(), &[1.0, 2.0, 9.0, 4.0]);
    assert!(m.set(&[0, 2], 9.0).is_err());
    assert_eq!(m.data(), &[1.0, 2.0, 9.0, 4.0]);
}

#[test]
fn square_brackets_read_a_matrix() {
    let m = matrix(&[vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
    assert_eq!(m[(1, 0)], 3.0);
}

#[test]
#[should_panic]
fn square_brackets_panic_when_out_of_range() {
    let m = matrix(&[vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
    let _ = m[(0, 2)];
}

#[test]
fn reshape_keeps_the_data() {
    let a = array(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    let m = a.reshape(&[2, 3]).unwrap();
    assert_eq!(m.shape(), &[2, 3]);
    assert_eq!(m.data(), a.data());
    assert!(a.reshape(&[4, 2]).is_err());
}

#[test]
fn transpose_swaps_rows_and_columns() {
    let m = matrix(&[vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]).unwrap();
    let t = m.transpose();
    assert_eq!(t.shape(), &[3, 2]);
    assert_eq!(t.data(), &[1.0, 4.0, 2.0, 5.0, 3.0, 6.0]);
    assert_eq!(t.transpose(), m);
}

#[test]
fn transpose_leaves_1d_alone() {
    let a = array(&[1.0, 2.0]);
    assert_eq!(a.transpose(), a);
}
