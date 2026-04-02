mod phase1;
mod phase2;
mod phase3;
mod phase4;

use ark_bn254::{Bn254, Fr};
use ark_poly::univariate::DensePolynomial;
use ark_poly::{DenseUVPolynomial, Polynomial};
use ark_poly_commit::kzg10::{KZG10, Powers};
use ark_std::test_rng;

use std::borrow::Cow;

fn main() {
    println!("--- Phase 1 + Phase 2 + Phase 3 Test ---");

    // 🔹 Step 1: Create a simple polynomial: P(x) = 3 + 2x + x^2
    let coeffs = vec![
        Fr::from(3u64),
        Fr::from(2u64),
        Fr::from(1u64),
    ];
    let poly = DensePolynomial::from_coefficients_vec(coeffs);

    println!("Polynomial created.");

    // 🔹 Step 2: Setup KZG
    let mut rng = test_rng();
    let degree = 2;

    let params = KZG10::<Bn254, DensePolynomial<Fr>>::setup(degree, false, &mut rng)
        .expect("setup failed");

    println!("KZG setup done.");

    // 🔹 Step 3: Build Powers (critical conversion)
    let gamma_vec: Vec<_> = params
        .powers_of_gamma_g
        .iter()
        .map(|(_, v)| *v)
        .collect();

    let powers = Powers {
        powers_of_g: Cow::Owned(params.powers_of_g[..=degree].to_vec()),
        powers_of_gamma_g: Cow::Owned(gamma_vec),
    };

    println!("Powers constructed.");

    // 🔹 Step 4: Phase 2 → Commit
    let (commitment, rand) = phase2::phase2_commit(&powers, &poly);

    println!("Commitment generated!");
    println!("Commitment: {:?}", commitment);

    // 🔹 Step 5: Choose evaluation point
    let x = Fr::from(5u64);

    // Evaluate polynomial
    let value = poly.evaluate(&x);

    println!("Evaluation point x: {:?}", x);
    println!("Expected value P(x): {:?}", value);

    // 🔹 Step 6: Phase 3 → Open proof
    let computed_value = phase3::phase3_evaluate(&poly, x);

    println!("Computed value from Phase 3: {:?}", computed_value);

    assert_eq!(value, computed_value);

    println!("✅ Phase 3 verification passed (values match)");


    use phase4::phase4_verify;

// Example batch points
    let points = vec![
        Fr::from(2u64),
        Fr::from(5u64),
        Fr::from(7u64),
    ];

    // Compute expected values
    let values: Vec<_> = points.iter().map(|x| poly.evaluate(x)).collect();

    // Verify
    let ok = phase4_verify(&poly, &points, &values);

    println!("Verification result: {}", ok);    
    println!("--- All phases executed successfully ---");
}