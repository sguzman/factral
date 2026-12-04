//! Bounded scaling screen. Compare equal trial prefilter with and without frozen inventory.
use std::{io::Write,process::{Command,Stdio}};
fn expr(b:&[u8])->String{b.iter().fold("0".to_owned(),|s,x|format!("({s}*256+{x})"))}
fn main(){
    let mut s=String::from("inv=List();");
    for i in 0..32{
        let b=format!("<x>{i:04}</x>");
        for child in [b.as_bytes(),&b.as_bytes()[..3],&b.as_bytes()[3..7],&b.as_bytes()[7..],&b.as_bytes()[..5],&b.as_bytes()[5..]]{
            s.push_str(&format!("n={};f=factor(n);for(j=1,matsize(f)[1],if(f[j,1]>2000,listput(inv,f[j,1])));",expr(child)));
        }
    }
    s.push_str("inv=Set(Vec(inv));inventory_product=1;for(j=1,#inv,inventory_product*=inv[j]);print(\"C07 inventory=\",#inv);");
    let mut seed=0xbb67ae8584caa73bu64;
    for width in [64,128]{
        for i in 0..8{
            let body:String=(0..width-7).map(|j|char::from(b'a'+((i+j*11)%26)as u8)).collect();
            let b=format!("<x>{body}</x>");
            let mut random=vec![0u8;width];for x in &mut random{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;*x=seed as u8;}
            random[0]=(random[0]&31)|32;random[width-1]&=254;
            for (kind,bytes) in [("xml",b.as_bytes()),("random",random.as_slice())]{
                s.push_str(&format!("n={};t=getwalltime();for(k=1,200,r=n;forprime(p=2,2000,while(r%p==0,r/=p)));direct_ms=getwalltime()-t;t=getwalltime();for(k=1,200,z=n;forprime(p=2,2000,while(z%p==0,z/=p));while((g=gcd(z,inventory_product))>1,z/=g));inventory_ms=getwalltime()-t;if(r%z,error(\"bad residual\"));v=z;for(j=1,#inv,p=inv[j];while((r/v)%p==0,v*=p));if(v!=r,error(\"reconstruction mismatch\"));print(\"C07 width={width} id={i} kind={kind} direct200_ms=\",direct_ms,\" inventory200_ms=\",inventory_ms,\" base_bits=\",#binary(r),\" residual_bits=\",#binary(z),\" direct_complete=\",r==1,\" inventory_complete=\",z==1);",expr(bytes)));
            }
        }
    }
    s.push_str("print(\"VERIFIED\");\n");
    let mut c=Command::new("timeout").args(["--kill-after=1s","120s","gp","-q","-f"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(s.as_bytes()).unwrap();
    let o=c.wait_with_output().unwrap();
    assert!(o.status.success()&&o.stderr.is_empty(),"{o:?}");
    let out=String::from_utf8(o.stdout).unwrap();
    assert_eq!(out.lines().last(),Some("VERIFIED"));print!("{out}");
}
