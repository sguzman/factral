//! Compare split policies using complete child factorization on tiny synthetic inputs.
use factral::big::verify_product;
use std::{io::Write,process::{Command,Stdio},time::Instant};
fn expr(b:&[u8])->String{b.iter().fold("0".to_owned(),|s,x|format!("({s}*256+{x})"))}
fn run(id:&str,b:&[u8],policy:&str,cuts:&[usize],rep:usize){
    let mut s=format!("n={};r=n;hits=List();t0=getwalltime();",expr(b));
    let mut prev=0;
    for &end in cuts{
        assert!(end>prev&&end<=b.len());
        s.push_str(&format!("c={};if(c>1,cf=factor(c);for(j=1,matsize(cf)[1],q=cf[j,1];e=0;while(r%q==0,r/=q;e++);if(e>0,listput(hits,[q,e]))));",expr(&b[prev..end])));
        prev=end;
    }
    if !cuts.is_empty(){assert_eq!(prev,b.len());}
    s.push_str("ct=getwalltime()-t0;f=factor(r);rt=getwalltime()-t0-ct;v=1;for(j=1,#hits,q=hits[j][1];if(!isprime(q),error(\"bad prime\"));v*=q^hits[j][2]);for(j=1,matsize(f)[1],if(!isprime(f[j,1]),error(\"bad prime\"));v*=f[j,1]^f[j,2]);if(v!=n,error(\"bad product\"));print(ct);print(rt);print(Vec(hits));print(r);print(f);print(Str(v));print(\"VERIFIED\");\n");
    let start=Instant::now();
    let mut c=Command::new("timeout").args(["--kill-after=1s","5s","gp","-q","-f"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(s.as_bytes()).unwrap();
    let out=c.wait_with_output().unwrap();
    let us=start.elapsed().as_micros();
    if matches!(out.status.code(),Some(124|137)){println!("C04P02 id={id} policy={policy} rep={rep} bytes={} us={us} status=timeout",b.len());return;}
    assert!(out.status.success()&&out.stderr.is_empty(),"{out:?}");
    let result=String::from_utf8(out.stdout).unwrap();
    assert_eq!(result.lines().last(),Some("VERIFIED"));
    // Verify the actual reported factor list independently in GMP.
    let mut lines=result.lines();
    let _=lines.next();let _=lines.next();
    let inherited=lines.next().unwrap();let _=lines.next();let remaining=lines.next().unwrap();
    let terms:Vec<(String,u32)>=[inherited,remaining].iter().flat_map(|s|s.split(|c:char| !c.is_ascii_digit()).filter(|s|!s.is_empty()).map(str::to_owned)).collect::<Vec<_>>().chunks_exact(2).map(|p|(p[0].clone(),p[1].parse().unwrap())).collect();
    assert!(verify_product(b,&terms));
    println!("C04 id={id} policy={policy} rep={rep} bytes={} us={us} status=verified result={result:?}",b.len());
}
fn main(){
    for (id,parts) in [("xml_a",["<r>","<x>12</x>","<x>18</x>","</r>"]),("html_a",["<p>","<b>12</b>","<i>18</i>","</p>"]),("xml_b",["<a>","<b>abc</b>","<b>abc</b>","</a>"]),("html_b",["<p>","<b>abc</b>","<b>abc</b>","</p>"])]{
        let b=parts.concat().into_bytes();
        let mut structural=Vec::new();let mut at=0;
        for p in parts{at+=p.len();structural.push(at);}
        let n=b.len();
        let balanced=vec![n/4,n/2,3*n/4,n];
        let mut state=0x123456789abcdefu64 ^ n as u64;
        let mut cuts=std::collections::BTreeSet::new();
        while cuts.len()<3 {state^=state<<13;state^=state>>7;state^=state<<17;cuts.insert(1+(state as usize%(n-1)));}
        let random:Vec<_>=cuts.into_iter().chain([n]).collect();
        let policies=[("direct",vec![]),("structure",structural),("balanced",balanced),("seeded_random",random)];
        for rep in 0..3{for offset in 0..4{let (policy,cuts)=&policies[(offset+rep)%4];run(id,&b,policy,cuts,rep);}}
    }
}
