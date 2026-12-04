//! Owned GMP integers. The C ABI is restricted to 64-bit Linux.
use std::ffi::{c_char, c_int, c_ulong, c_void, CStr};
use std::mem::MaybeUninit;

#[repr(C)]
struct Raw {
    alloc: c_int,
    size: c_int,
    limbs: *mut c_ulong,
}
#[link(name = "gmp")]
extern "C" {
    fn __gmpz_init(x: *mut Raw);
    fn __gmpz_set_str(x: *mut Raw, s: *const c_char, base: c_int) -> c_int;
    fn __gmpz_mul(x: *mut Raw, a: *const Raw, b: *const Raw);
    fn __gmpz_clear(x: *mut Raw);
    fn __gmpz_import(x: *mut Raw, count: usize, order: c_int, size: usize, endian: c_int, nails: usize, data: *const c_void);
    fn __gmpz_set_ui(x: *mut Raw, n: c_ulong);
    fn __gmpz_cmp_ui(x: *const Raw, n: c_ulong) -> c_int;
    fn __gmpz_divisible_ui_p(x: *const Raw, n: c_ulong) -> c_int;
    fn __gmpz_divexact_ui(x: *mut Raw, a: *const Raw, n: c_ulong);
    fn __gmpz_sizeinbase(x: *const Raw, base: c_int) -> usize;
    fn __gmpz_get_str(s: *mut c_char, base: c_int, x: *const Raw) -> *mut c_char;
}
struct Z(Raw);
impl Z {
    fn new() -> Self {
        let mut x = MaybeUninit::uninit();
        // GMP initializes the complete object and owns its allocation.
        unsafe { __gmpz_init(x.as_mut_ptr()); Self(x.assume_init()) }
    }
    fn bytes(bytes: &[u8]) -> Self {
        let mut x = Self::new();
        unsafe {
            if bytes.is_empty() { __gmpz_set_ui(&mut x.0, 0); }
            else { __gmpz_import(&mut x.0, bytes.len(), 1, 1, 1, 0, bytes.as_ptr().cast()); }
        }
        x
    }
    fn is(&self, n: u64) -> bool {
        unsafe { __gmpz_cmp_ui(&self.0, n as c_ulong) == 0 }
    }
    fn divides(&self, p: u64) -> bool {
        unsafe { __gmpz_divisible_ui_p(&self.0, p as c_ulong) != 0 }
    }
    fn remove(&mut self, p: u64) {
        let ptr = &mut self.0 as *mut Raw;
        // GMP explicitly permits output aliasing the input.
        unsafe { __gmpz_divexact_ui(ptr, ptr, p as c_ulong) }
    }
    fn decimal(&self) -> String {
        let mut buf = vec![0u8; unsafe { __gmpz_sizeinbase(&self.0, 10) } + 2];
        unsafe {
            __gmpz_get_str(buf.as_mut_ptr().cast(), 10, &self.0);
            CStr::from_ptr(buf.as_ptr().cast()).to_str().unwrap().to_owned()
        }
    }
}
impl Drop for Z {
    fn drop(&mut self) { unsafe { __gmpz_clear(&mut self.0) } }
}

#[derive(Debug, PartialEq, Eq)]
pub struct PartialFactorization {
    pub original: String,
    pub factors: Vec<(u64, u32)>,
    pub residual: String,
    pub residual_bits: usize,
    pub complete: bool,
}

/// Exact bounded trial division, with multiplicities and explicit residual.
/// Only complete when the residual is one. No primality inference about residuals.
pub fn trial(bytes: &[u8], limit: u64) -> Result<PartialFactorization, &'static str> {
    if !(2..=10000).contains(&limit) || bytes.len() > 256 {
        return Err("bound exceeded");
    }
    let mut n = Z::bytes(bytes);
    if n.is(0) { return Err("zero has no finite factorization"); }
    let original = n.decimal();
    let mut factors = Vec::new();
    for p in 2..=limit {
        if n.is(1) { break; }
        if (2..).take_while(|d| *d <= p / *d).any(|d| p % d == 0) { continue; }
        let mut e = 0;
        while n.divides(p) {
            n.remove(p);
            e += 1;
        }
        if e > 0 { factors.push((p, e)); }
    }
    Ok(PartialFactorization {
        original,
        factors,
        residual: n.decimal(),
        residual_bits: unsafe { __gmpz_sizeinbase(&n.0, 2) },
        complete: n.is(1),
    })
}

/// Test an explicit ordered list of distinct proven-small-prime candidates.
pub fn trial_candidates(bytes: &[u8], candidates: &[u64]) -> Result<PartialFactorization, &'static str> {
    if bytes.len()>256 || candidates.len()>10000 { return Err("bound exceeded"); }
    let mut n=Z::bytes(bytes);
    if n.is(0){return Err("zero has no finite factorization");}
    let original=n.decimal();
    let mut factors=Vec::new();
    let mut seen=std::collections::BTreeSet::new();
    for &p in candidates {
        if !(2..=10000).contains(&p) || (2..).take_while(|d| *d<=p / *d).any(|d|p%d==0) || !seen.insert(p){return Err("invalid candidate");}
        if n.is(1){break;}
        let mut e=0;
        while n.divides(p){n.remove(p);e+=1;}
        if e>0{factors.push((p,e));}
    }
    factors.sort_unstable();
    Ok(PartialFactorization{original,factors,residual:n.decimal(),residual_bits:unsafe{__gmpz_sizeinbase(&n.0,2)},complete:n.is(1)})
}

/// Independent exact product verification of decimal factors reported by PARI.
pub fn verify_product(bytes: &[u8], terms: &[(String,u32)]) -> bool {
    if bytes.len()>256 || bytes.iter().all(|&b|b==0) {return false;}
    let mut product=Z::bytes(&[1]);
    for (p,e) in terms {
        if *e==0 || *e>2048 || p.len()>617 || !p.bytes().all(|b|b.is_ascii_digit()) {return false;}
        let mut q=Z::new();
        let Ok(s)=std::ffi::CString::new(p.as_str()) else {return false;};
        if unsafe{__gmpz_set_str(&mut q.0,s.as_ptr(),10)}!=0 || q.is(0)||q.is(1){return false;}
        for _ in 0..*e {
            let ptr=&mut product.0 as *mut Raw;
            unsafe{__gmpz_mul(ptr,ptr,&q.0);}
            if unsafe{__gmpz_sizeinbase(&product.0,2)}>2048{return false;}
        }
    }
    product.decimal()==Z::bytes(bytes).decimal()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_multiplicities() {
        let x = trial(&3090u16.to_be_bytes(), 1000).unwrap();
        assert_eq!(x.factors, vec![(2,1),(3,1),(5,1),(103,1)]);
        assert!(x.complete);
        assert_eq!(x.residual, "1");
    }
    #[test]
    fn wide_and_partial() {
        let x = trial(&[255; 32], 97).unwrap();
        assert!(!x.complete);
        assert!(x.factors.contains(&(3,1)));
        assert!(x.residual_bits > 64);
    }
    #[test]
    fn edges() {
        assert!(trial(&[], 97).is_err());
        assert!(trial(&[0], 97).is_err());
        assert!(trial(&[0,1], 97).unwrap().complete);
        assert!(trial(&[1;257], 97).is_err());
    }
}
