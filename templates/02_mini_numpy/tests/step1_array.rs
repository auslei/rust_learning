use mini_numpy::array::NdArray;

#[test]
fn new_keeps_data_and_shape() {
    let a = NdArray::new(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3]).unwrap();
    assert_eq!(a.data(), &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(a.shape(), &[2, 3]);
    assert_eq!(a.ndim(), 2);
}

#[test]
fn new_rejects_a_shape_that_does_not_fit() {
    assert!(NdArray::new(vec![1.0, 2.0, 3.0], &[2, 2]).is_err());
}

#[test]
fn can_be_cloned_compared_and_printed() {
    let a = NdArray::new(vec![1.0, 2.0], &[2]).unwrap();
    assert_eq!(a.clone(), a);
    assert!(!format!("{a:?}").is_empty());
}
