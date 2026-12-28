use mini_numpy::array::NdArray;
use mini_numpy::create::{array, eye, matrix, zeros};
use mini_numpy::matmul::{matmul, matmul_naive};
use mini_numpy::rand::{Rng, rand};

type MatMul = fn(&NdArray, &NdArray) -> Result<NdArray, String>;
const BOTH: [MatMul; 2] = [matmul_naive, matmul];

#[test]
fn multiplies_by_hand_checked_values() {
    let a = matrix(&[vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]).unwrap();
    let b = matrix(&[vec![7.0, 8.0], vec![9.0, 10.0], vec![11.0, 12.0]]).unwrap();
    for f in BOTH {
        let c = f(&a, &b).unwrap();
        assert_eq!(c.shape(), &[2, 2]);
        assert_eq!(c.data(), &[58.0, 64.0, 139.0, 154.0]);
    }
}

#[test]
fn identity_changes_nothing() {
    let a = rand(&[4, 4], &mut Rng::new(7));
    for f in BOTH {
        assert_eq!(f(&a, &eye(4)).unwrap(), a);
    }
}

#[test]
fn rejects_shapes_that_do_not_fit() {
    for f in BOTH {
        assert!(f(&zeros(&[2, 3]), &zeros(&[2, 3])).is_err());
        assert!(f(&array(&[1.0, 2.0]), &zeros(&[2, 2])).is_err());
    }
}

#[test]
fn fast_version_agrees_with_the_simple_one() {
    let mut rng = Rng::new(3);
    let a = rand(&[17, 31], &mut rng);
    let b = rand(&[31, 23], &mut rng);
    let (slow, fast) = (matmul_naive(&a, &b).unwrap(), matmul(&a, &b).unwrap());
    assert_eq!(slow.shape(), fast.shape());
    for (x, y) in slow.data().iter().zip(fast.data()) {
        assert!((x - y).abs() < 1e-9);
    }
}
