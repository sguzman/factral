//! Held-out inventory opportunity pilot, synthetic markup only.
use std::{io::Write,process::{Command,Stdio}};
fn expr(b:&[u8])->String{b.iter().fold("0".to_owned(),|s,x|format!("({s}*256+{x})"))}
fn main(){
    let mut s=String::from("inv=List();t=getwalltime();");
    for i in 0..16{
        let b=format!("<x>{i:04}</x>");
        s.push_str(&format!("n={};f=factor(n);for(j=1,matsize(f)[1],if(f[j,1]>97,listput(inv,f[j,1])));",expr(b.as_bytes())));
    }
    s.push_str("inv=Set(Vec(inv));build=getwalltime()-t;print(\"C05 inventory_size=\",#inv,\" build_ms=\",build);inventory_product=1;for(j=1,#inv,inventory_product*=inv[j]);");
    for i in 16..32{
        let b=format!("<x>{i:04}</x>");
        s.push_str(&format!("n={};r=n;forprime(p=2,97,while(r%p==0,r/=p));t=getwalltime();a=r;hits=List();for(j=1,#inv,p=inv[j];e=0;while(a%p==0,a/=p;e++);if(e,listput(hits,[p,e])));flat=getwalltime()-t;t=getwalltime();z=r;while((g=gcd(z,inventory_product))>1,z/=g);batch=getwalltime()-t;if(a!=z,error(\"GCD disagreement\"));v=a;for(j=1,#hits,if(!isprime(hits[j][1]),error(\"not prime\"));v*=hits[j][1]^hits[j][2]);if(v!=r,error(\"product mismatch\"));print(\"C05 id={i} root_bits=\",#binary(r),\" residual_bits=\",#binary(a),\" flat_ms=\",flat,\" batch_ms=\",batch,\" hits=\",Vec(hits));",expr(b.as_bytes())));
    }
    s.push_str("print(\"VERIFIED\");\n");
    let mut c=Command::new("timeout").args(["--kill-after=1s","60s","gp","-q","-f"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(s.as_bytes()).unwrap();
    let o=c.wait_with_output().unwrap();
    assert!(o.status.success()&&o.stderr.is_empty(),"{o:?}");
    let out=String::from_utf8(o.stdout).unwrap();
    assert_eq!(out.lines().last(),Some("VERIFIED"));
    print!("{out}");
}
