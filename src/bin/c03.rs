//! Matched direct and hierarchical PARI pilot. All child work charged.
use std::{io::Write, process::{Command, Stdio}, time::Instant};

fn bytes_expr(b: &[u8]) -> String {
    b.iter().fold("0".to_owned(), |s, x| format!("({s}*256+{x})"))
}
fn run(id: &str, b: &[u8], hierarchical: bool, rep: usize) {
    let n = bytes_expr(b);
    let mid = b.len()/2;
    let mut s = format!("n={n};r=n;found=List();");
    // Factor two children completely, then extract only exact parent divisors.
    if hierarchical {
        for child in [&b[..mid], &b[mid..]] {
            s.push_str(&format!("c={};if(c>1,cf=factor(c);for(j=1,matsize(cf)[1],q=cf[j,1];e=0;while(r%q==0,r=r/q;e++);if(e>0,listput(found,[q,e]))));",bytes_expr(child)));
        }
    }
    s.push_str("f=factor(r);v=1;for(j=1,#found,q=found[j][1];if(!isprime(q),error(\"child factor not prime\"));v*=q^found[j][2]);for(j=1,matsize(f)[1],if(!isprime(f[j,1]),error(\"residual factor not prime\"));v*=f[j,1]^f[j,2]);if(v!=n,error(\"product mismatch\"));print(n);print(Vec(found));print(r);print(f);print(\"VERIFIED\");\n");
    let start=Instant::now();
    let mut child=Command::new("timeout").args(["--kill-after=1s","5s","gp","-q","-f"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(s.as_bytes()).unwrap();
    let out=child.wait_with_output().unwrap();
    let us=start.elapsed().as_micros();
    let arm=if hierarchical {"hierarchical"} else {"direct"};
    if matches!(out.status.code(),Some(124|137)) {
        println!("C03 id={id} bytes={} rep={rep} arm={arm} us={us} status=timeout",b.len());
        return;
    }
    assert!(out.status.success()&&out.stderr.is_empty(),"{out:?}");
    let result=String::from_utf8(out.stdout).unwrap();
    assert_eq!(result.lines().last(),Some("VERIFIED"));
    println!("C03 id={id} bytes={} rep={rep} arm={arm} us={us} status=verified result={:?}",b.len(),result);
}
fn main() {
    let cases: [(&str,&[u8]);4]=[
        ("xml8",b"<r>1</r>"),
        ("xml26",include_bytes!("../../fixtures/tiny.xml")),
        ("html30",include_bytes!("../../fixtures/tiny.html")),
        ("control8",&[60,191,217,22,31,72,197,62]),
    ];
    for (id,b) in cases {
        for rep in 0..3 {
            for arm in [rep%2==1,rep%2==0] { run(id,b,arm,rep); }
        }
    }
}
