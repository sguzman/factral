use factral::big::trial;
use std::{io::Write, process::{Command, Stdio}};

fn verify(bytes: &[u8], limit: u64) {
    let x = trial(bytes, limit).unwrap();
    // Independent PARI reconstruction from input bytes, not GMP's decimal import.
    let mut gp = String::from("n=0;");
    for b in bytes { gp.push_str(&format!("n=256*n+{b};")); }
    gp.push_str(&format!("if(n!={},error(\"import mismatch\"));r={};p=r;", x.original, x.residual));
    for (p,e) in &x.factors {
        gp.push_str(&format!("if(!isprime({p}),error(\"not prime\"));p*={p}^{e};"));
        gp.push_str(&format!("if(r%{p}==0,error(\"incomplete valuation\"));"));
    }
    gp.push_str("if(p!=n,error(\"product mismatch\"));");
    gp.push_str(&format!("if((r==1)!={},error(\"status mismatch\"));print(\"VERIFIED\");\n", u8::from(x.complete)));
    let mut child = Command::new("gp").args(["-q","-f"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(gp.as_bytes()).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success() && result.stderr.is_empty(), "{:?}", result);
    assert_eq!(String::from_utf8_lossy(&result.stdout).trim(), "VERIFIED");
    println!("bytes={} n={} factors={:?} residual={} residual_bits={} complete={} verified=true",
        bytes.len(), x.original, x.factors, x.residual, x.residual_bits, x.complete);
}
fn main() {
    verify(&[0,1], 97);
    verify(&3090u16.to_be_bytes(), 1000);
    verify(&[255;32], 97);
    verify(include_bytes!("../../fixtures/tiny.xml"), 1000);
    verify(include_bytes!("../../fixtures/tiny.html"), 1000);
}
