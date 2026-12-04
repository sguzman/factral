//! Bounded ablation: full product GCD versus grouped products and flat lookup.
use std::{io::Write,process::{Command,Stdio}};
fn expr(b:&[u8])->String{b.iter().fold("0".to_owned(),|s,x|format!("({s}*256+{x})"))}
fn main(){
    let mut s=String::from("inv=List();");
    for i in 0..32{
        let b=format!("<x>{i:04}</x>");
        for child in [b.as_bytes(),&b.as_bytes()[..3],&b.as_bytes()[3..7],&b.as_bytes()[7..],&b.as_bytes()[..5],&b.as_bytes()[5..]]{
            s.push_str(&format!("n={};f=factor(n);for(j=1,matsize(f)[1],if(f[j,1]>97,listput(inv,f[j,1])));",expr(child)));
        }
    }
    s.push_str("inv=Set(Vec(inv));t=getwalltime();inventory_product=1;for(j=1,#inv,inventory_product*=inv[j]);fullbuild=getwalltime()-t;t=getwalltime();groups=vector(ceil(#inv/16),j,1);for(j=1,#inv,k=ceil(j/16);groups[k]*=inv[j]);groupbuild=getwalltime()-t;print(\"C06 inventory=\",#inv,\" groups=\",#groups,\" fullbuild_ms=\",fullbuild,\" groupbuild_ms=\",groupbuild);");
    for i in 64..96{
        let b=format!("<x>{i:04}</x>");
        s.push_str(&format!("n={};r=n;forprime(p=2,97,while(r%p==0,r/=p));t=getwalltime();for(k=1,1000,a=r;while((g=gcd(a,inventory_product))>1,a/=g));fullms=getwalltime()-t;t=getwalltime();for(k=1,1000,z=r;for(j=1,#groups,while((g=gcd(z,groups[j]))>1,z/=g)));groupms=getwalltime()-t;t=getwalltime();for(k=1,1000,w=r;for(j=1,#inv,p=inv[j];while(w%p==0,w/=p)));flatms=getwalltime()-t;if(a!=z||a!=w,error(\"residual mismatch\"));print(\"C06 id={i} full_ms=\",fullms,\" grouped_ms=\",groupms,\" flat_ms=\",flatms,\" base_bits=\",#binary(r),\" residual_bits=\",#binary(a));",expr(b.as_bytes())));
    }
    s.push_str("print(\"VERIFIED\");\n");
    let mut c=Command::new("timeout").args(["--kill-after=1s","120s","gp","-q","-f"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(s.as_bytes()).unwrap();
    let o=c.wait_with_output().unwrap();
    assert!(o.status.success()&&o.stderr.is_empty(),"{o:?}");
    let out=String::from_utf8(o.stdout).unwrap();
    assert_eq!(out.lines().last(),Some("VERIFIED"));
    print!("{out}");
}
