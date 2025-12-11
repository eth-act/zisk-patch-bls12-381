
extern "C" {
    // Field operations
    pub fn add_fp_bls12_381_c(a: *mut u64, b: *const u64);
    pub fn sub_fp_bls12_381_c(a: *mut u64, b: *const u64);
    pub fn neg_fp_bls12_381_c(a: *mut u64);
    pub fn mul_fp_bls12_381_c(a: *mut u64, b: *const u64);
    pub fn square_fp_bls12_381_c(a: *mut u64);
    pub fn sqrt_fp_bls12_381_c(a: *mut u64) -> bool;
    pub fn inv_fp_bls12_381_c(a: *mut u64);

    // Extension field operations
    pub fn add_fp2_bls12_381_c(a: *mut u64, b: *const u64);
    pub fn neg_fp2_bls12_381_c(a: *mut u64);
    pub fn sub_fp2_bls12_381_c(a: *mut u64, b: *const u64);
    pub fn mul_fp2_bls12_381_c(a: *mut u64, b: *const u64);
    pub fn square_fp2_bls12_381_c(a: *mut u64);
    pub fn inv_fp2_bls12_381_c(a: *mut u64);

    // Scalar operations
    pub fn add_fr_bls12_381_c(a: *mut u64, b: *const u64);
    pub fn dbl_fr_bls12_381_c(a: *mut u64);
    pub fn sub_fr_bls12_381_c(a: *mut u64, b: *const u64);
    pub fn neg_fr_bls12_381_c(a: *mut u64);
    pub fn mul_fr_bls12_381_c(a: *mut u64, b: *const u64);
    pub fn square_fr_bls12_381_c(a: *mut u64);

    // Curve operations
    pub fn add_bls12_381_c(p1: *mut u64, p2: *const u64);
    pub fn dbl_bls12_381_c(p: *mut u64);
}