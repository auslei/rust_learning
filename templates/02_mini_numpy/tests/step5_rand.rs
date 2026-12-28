use mini_numpy::rand::{Rng, rand};

#[test]
fn matches_the_published_splitmix64_numbers() {
    let mut rng = Rng::new(0);
    assert_eq!(rng.next_u64(), 0xE220A8397B1DCDAF);
    assert_eq!(rng.next_u64(), 0x6E789E6AA1B965F4);
    assert_eq!(rng.next_u64(), 0x06C45D188009454F);
}

#[test]
fn next_f64_is_at_least_0_and_below_1() {
    let mut rng = Rng::new(1);
    let values: Vec<f64> = (0..10_000).map(|_| rng.next_f64()).collect();
    assert!(values.iter().all(|v| (0.0..1.0).contains(v)));
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    assert!((mean - 0.5).abs() < 0.02, "mean was {mean}");
}

#[test]
fn rand_fills_a_shape() {
    let a = rand(&[3, 4], &mut Rng::new(42));
    assert_eq!(a.shape(), &[3, 4]);
    assert_eq!(a.data().len(), 12);
}

#[test]
fn same_seed_same_numbers() {
    let a = rand(&[5], &mut Rng::new(42));
    assert_eq!(a, rand(&[5], &mut Rng::new(42)));
    assert_ne!(a, rand(&[5], &mut Rng::new(43)));
}
