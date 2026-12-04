use factral::residue;

fn context_residue(bytes: &[u8], start: usize, end: usize, p: u64) -> u64 {
    let mut r = residue(&bytes[..start], p).unwrap();
    for _ in start..end {
        r = ((u128::from(r) * 256) % u128::from(p)) as u64;
    }
    for &b in &bytes[end..] {
        r = ((u128::from(r) * 256 + u128::from(b)) % u128::from(p)) as u64;
    }
    r
}

#[test]
fn tiny_xml_context_reproduction() {
    let b = include_bytes!("../fixtures/tiny.xml");
    let (mut hits, mut misses) = (0, 0);
    for s in 0..b.len() {
        for e in s + 1..=b.len() {
            if s == 0 && e == b.len() {
                continue;
            }
            for p in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 97] {
                if residue(&b[s..e], p) != Some(0) {
                    continue;
                }
                let predicted = context_residue(b, s, e, p);
                assert_eq!(Some(predicted), residue(b, p));
                if predicted == 0 {
                    hits += 1;
                } else {
                    misses += 1;
                }
            }
        }
    }
    assert!(hits > 0 && misses > 0);
    println!("C01 context checks={} hits={hits} misses={misses}", hits + misses);
}

#[test]
fn independent_native_oracle() {
    for n in 1..=65535u128 {
        let b = (n as u16).to_be_bytes();
        for p in [2u64, 3, 5, 7, 11, 97] {
            for (s, e) in [(0, 1), (1, 2)] {
                if residue(&b[s..e], p) == Some(0) {
                    assert_eq!(u128::from(context_residue(&b, s, e, p)), n % u128::from(p));
                }
            }
        }
    }
}
