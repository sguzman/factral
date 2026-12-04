//! Synthetic semiprime generalization: direct versus byte-child reuse.
use std::{io::Write,process::{Command,Stdio},time::Instant};
fn run(id:usize,bits:u32,n:u128,expected:&[u64],arm:bool,rep:usize){
    let bytes=n.to_be_bytes();let first=bytes.iter().position(|&x|x!=0).unwrap();let b=&bytes[first..];let mid=b.len()/2;
    let expr=|x:&[u8]|x.iter().fold("0".to_owned(),|s,v|format!("({s}*256+{v})"));
    let mut script=format!("n={};r=n;hits=List();",expr(b));
    if arm{for child in [&b[..mid],&b[mid..]]{script.push_str(&format!("c={};if(c>1,cf=factor(c);for(j=1,matsize(cf)[1],p=cf[j,1];e=0;while(r%p==0,r/=p;e++);if(e,listput(hits,[p,e]))));",expr(child)));}}
    script.push_str("f=factor(r);v=List();for(j=1,#hits,for(k=1,hits[j][2],listput(v,hits[j][1])));for(j=1,matsize(f)[1],for(k=1,f[j,2],listput(v,f[j,1])));v=vecsort(Vec(v));for(j=1,#v,if(!isprime(v[j]),error(\"bad prime\")));print(v);print(Vec(hits));print(\"VERIFIED\");\n");
    let start=Instant::now();let mut c=Command::new("timeout").args(["--kill-after=1s","5s","gp","-q","-f"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
    let o=c.wait_with_output().unwrap();let us=start.elapsed().as_micros();
    if matches!(o.status.code(),Some(124|137)){println!("C08P02 id={id} bits={bits} hierarchy={arm} rep={rep} us={us} status=timeout");return;}
    assert!(o.status.success()&&o.stderr.is_empty(),"{o:?}");let out=String::from_utf8(o.stdout).unwrap();
    let mut lines=out.lines();let factors:Vec<u64>=lines.next().unwrap().split(|c:char|!c.is_ascii_digit()).filter(|s|!s.is_empty()).map(|s|s.parse().unwrap()).collect();
    assert_eq!(factors,expected);assert_eq!(factors.iter().map(|&p|u128::from(p)).product::<u128>(),n);
    let hits=lines.next().unwrap();assert_eq!(lines.next(),Some("VERIFIED"));println!("C08P02 id={id} bits={bits} hierarchy={arm} rep={rep} us={us} status=verified hits={hits}");
}
fn main(){
    // Synthetic known-factor controls, including balanced wide pairs and repeated factors.
    let cases: &[&[u64]]=&[
        &[281474976610577,281474976710597],
        &[18446744063709551521,18446744073709551557],
        &[65521,65521,65521,65521],
        &[3,3,5,17,1000000007,1000000009],
        &[2,2,2,65519,65521],
    ];
    for (id,expected) in cases.iter().enumerate(){
        let n=expected.iter().map(|&p|u128::from(p)).product::<u128>();
        let bits=128-n.leading_zeros();
        for rep in 0..3 {for arm in [rep%2==1,rep%2==0]{run(id,bits,n,expected,arm,rep);}}
    }
}
