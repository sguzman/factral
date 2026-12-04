//! Bounded conventional PARI factorization baseline. No child information.
use std::{io::Write, process::{Command, Stdio}, time::Instant};

fn factor(bytes: &[u8], id: &str) {
    assert!(!bytes.is_empty() && bytes.len() <= 256);
    let mut script = String::from("n=0;");
    for b in bytes { script.push_str(&format!("n=256*n+{b};")); }
    script.push_str("if(n<1,error(\"invalid input\"));f=factor(n);v=1;for(i=1,matsize(f)[1],if(!isprime(f[i,1]),error(\"unproven factor\"));v*=f[i,1]^f[i,2]);if(v!=n,error(\"product mismatch\"));print(n);print(f);print(\"VERIFIED\");\n");
    let start = Instant::now();
    let mut child = Command::new("timeout").args(["--kill-after=1s","5s","gp","-q","-f"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let elapsed = start.elapsed().as_micros();
    if matches!(out.status.code(), Some(124 | 137)) {
        println!("id={id} bytes={} elapsed_us={elapsed} status=timeout complete=false", bytes.len());
        return;
    }
    assert!(out.status.success() && out.stderr.is_empty(), "{:?}", out);
    let result = String::from_utf8(out.stdout).unwrap();
    assert_eq!(result.lines().last(), Some("VERIFIED"));
    println!("id={id} bytes={} elapsed_us={elapsed} status=verified complete=true result={:?}", bytes.len(), result);
}
fn main() {
    factor(&[1], "one");
    factor(&3090u16.to_be_bytes(), "known3090");
    factor(&(65521u64*65519).to_be_bytes(), "semiprime32");
    factor(&(1000000007u64*1000000009).to_be_bytes(), "semiprime60");
    factor(b"<r>1</r>", "xml8");
    factor(include_bytes!("../../fixtures/tiny.xml"), "xml_nested");
    factor(include_bytes!("../../fixtures/tiny.html"), "html_nested");
}
