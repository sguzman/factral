//! Synthetic held-out inventory comparison, with repeated lookup timing.
use std::{io::Write,process::{Command,Stdio}};
fn expr(b:&[u8])->String{b.iter().fold("0".to_owned(),|s,x|format!("({s}*256+{x})"))}
fn main(){
    let mut s=String::from("roots=List();parts=List();t=getwalltime();");
    for i in 0..32{
        let b=format!("<x>{i:04}</x>");
        s.push_str(&format!("n={};f=factor(n);for(j=1,matsize(f)[1],if(f[j,1]>97,listput(roots,f[j,1])));",expr(b.as_bytes())));
    }
    s.push_str("roots=Set(Vec(roots));rootbuild=getwalltime()-t;t=getwalltime();");
    for i in 0..32{
        let b=format!("<x>{i:04}</x>");
        for child in [ &b.as_bytes()[..3],&b.as_bytes()[3..7],&b.as_bytes()[7..],&b.as_bytes()[..5],&b.as_bytes()[5..]]{
            s.push_str(&format!("n={};f=factor(n);for(j=1,matsize(f)[1],if(f[j,1]>97,listput(parts,f[j,1])));",expr(child)));
        }
    }
    s.push_str("parts=Set(Vec(parts));childbuild=getwalltime()-t;both=setunion(roots,parts);print(\"P03 roots=\",#roots,\" parts=\",#parts,\" union=\",#both,\" rootbuild_ms=\",rootbuild,\" childbuild_ms=\",childbuild);t=getwalltime();inventory_product=1;for(j=1,#both,inventory_product*=both[j]);print(\"P03 product_ms=\",getwalltime()-t);");
    let mut seed=0xa54ff53a5f1d36f1u64;
    for i in 32..64 {
        let b=format!("<x>{i:04}</x>");
        let mut random=vec![0u8;b.len()];
        for x in &mut random {seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;*x=seed as u8;}
        random[0]=(random[0]&31)|32;let last=random.len()-1;random[last]&=254;
        for (kind,bytes) in [("xml",b.as_bytes()),("random",random.as_slice())]{
            s.push_str(&format!("n={};r=n;forprime(p=2,97,while(r%p==0,r/=p));t=getwalltime();for(k=1,30,fd=factor(r));direct_ms=getwalltime()-t;t=getwalltime();for(k=1,30,z=r;while((g=gcd(z,inventory_product))>1,z/=g);fi=factor(z));inventory_ms=getwalltime()-t;t=getwalltime();for(k=1,30,w=r;forprime(p=101,2000,while(w%p==0,w/=p));fs=factor(w));trial_ms=getwalltime()-t;v=1;for(j=1,matsize(fd)[1],if(!isprime(fd[j,1]),error(\"not prime\"));v*=fd[j,1]^fd[j,2]);if(v!=r,error(\"direct mismatch\"));v=r/z;for(j=1,matsize(fi)[1],if(!isprime(fi[j,1]),error(\"not prime\"));v*=fi[j,1]^fi[j,2]);if(v!=r,error(\"inventory mismatch\"));v=r/w;for(j=1,matsize(fs)[1],if(!isprime(fs[j,1]),error(\"not prime\"));v*=fs[j,1]^fs[j,2]);if(v!=r,error(\"trial mismatch\"));print(\"P03 id={i} kind={kind} direct30_ms=\",direct_ms,\" inventory30_ms=\",inventory_ms,\" trial30_ms=\",trial_ms,\" inventory_bits=\",#binary(z),\" trial_bits=\",#binary(w));",expr(bytes)));
        }
    }
    s.push_str("print(\"VERIFIED\");\n");
    let mut c=Command::new("timeout").args(["--kill-after=1s","300s","gp","-q","-f"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(s.as_bytes()).unwrap();
    let o=c.wait_with_output().unwrap();
    assert!(o.status.success()&&o.stderr.is_empty(),"{o:?}");
    let out=String::from_utf8(o.stdout).unwrap();
    assert_eq!(out.lines().last(),Some("VERIFIED"));
    print!("{out}");
}
