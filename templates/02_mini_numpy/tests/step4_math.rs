use mini_numpy::create::{array, matrix, zeros};

#[test]
fn elementwise_operators() {
    let a = array(&[1.0, 2.0, 3.0]);
    let b = array(&[4.0, 5.0, 6.0]);
    assert_eq!((&a + &b).data(), &[5.0, 7.0, 9.0]);
    assert_eq!((&b - &a).data(), &[3.0, 3.0, 3.0]);
    assert_eq!((&a * &b).data(), &[4.0, 10.0, 18.0]);
}

#[test]
fn operators_keep_the_shape() {
    let m = matrix(&[vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
    assert_eq!((&m + &m).shape(), &[2, 2]);
}

#[test]
#[should_panic]
fn operators_panic_when_shapes_differ() {
    // Same number of values, different shape.
    let _ = &zeros(&[2, 3]) + &zeros(&[3, 2]);
}

#[test]
fn scale_multiplies_every_value() {
    assert_eq!(array(&[1.0, -2.0]).scale(3.0).data(), &[3.0, -6.0]);
}

#[test]
fn sum_and_mean() {
    let m = matrix(&[vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
    assert_eq!(m.sum(), 10.0);
    assert_eq!(m.mean(), 2.5);
    assert!(array(&[]).mean().is_nan());
}
