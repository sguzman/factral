//! Exact modular arithmetic on arbitrary-length byte integers.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
pub mod big;
pub fn residue(bytes: &[u8], modulus: u64) -> Option<u64> {
    if modulus == 0 {
        return None;
    }
    Some(bytes.iter().fold(0, |r, &b| {
        ((u128::from(r) * 256 + u128::from(b)) % u128::from(modulus)) as u64
    }))
}

pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Return exact small-prime divisors; not a complete factorization.
pub fn survey(bytes: &[u8]) -> Option<Vec<u64>> {
    if bytes.iter().all(|&b| b == 0) {
        return None;
    }
    Some(
        [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31]
            .into_iter()
            .filter(|&p| residue(bytes, p) == Some(0))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_agreement() {
        for n in 0..=4096u64 {
            for m in [1, 2, 3, 7, 97, u64::MAX] {
                assert_eq!(residue(&n.to_be_bytes(), m), Some(n % m));
            }
        }
        assert_eq!(residue(&[1], 0), None);
    }

    #[test]
    fn common_child_divisor() {
        let n = [12, 18];
        assert_eq!(u16::from_be_bytes(n), 3090);
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(residue(&n, 6), Some(0));
        assert_eq!(survey(&n), Some(vec![2, 3, 5]));
        assert_eq!(residue(&[12, 19], 3), Some(1));
    }

    #[test]
    fn edge_and_large_inputs() {
        assert_eq!(survey(&[]), None);
        assert_eq!(survey(&[0, 0]), None);
        assert_eq!(survey(&[0, 1]), Some(vec![]));
        assert_eq!(residue(&[255; 256], 255), Some(0));
        assert_eq!(residue(&[255; 256], u64::MAX), Some(0));
    }
}
