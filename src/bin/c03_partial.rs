//! Matched bounded partial search: equal candidate-test budgets, all child work charged.
use factral::big::trial;
use std::{collections::BTreeSet,io::Write,process::{Command,Stdio},time::Instant};
const BUDGET:usize=600;
fn primes()->Vec<u64>{
    (2..=10000).filter(|p| (2..).take_while(|d| *d<=p / *d).all(|d|p%d!=0)).collect()
}
fn expr(b:&[u8])->String { b.iter().fold("0".to_owned(),|s,x|format!("({s}*256+{x})")) }
fn gp(script:&str)->String{
    let mut c=Command::new("timeout").args(["--kill-after=1s","5s","gp","-q","-f"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
    let o=c.wait_with_output().unwrap();
    assert!(o.status.success()&&o.stderr.is_empty(),"{o:?}");
    String::from_utf8(o.stdout).unwrap()
}
fn verify(b:&[u8], factors:&[(u64,u32)], residual:&str, bits:usize){
    let mut s=format!("n={};r={residual};v=r;",expr(b));
    for &(p,e) in factors { s.push_str(&format!("if(!isprime({p})||r%{p}==0,error(\"bad factor\"));v*={p}^{e};")); }
    s.push_str(&format!("if(v!=n||#binary(r)!={bits},error(\"bad reconstruction\"));print(\"OK\");\n"));
    assert_eq!(gp(&s).trim(),"OK");
}
fn main(){
    let ps=primes();let mut seed=0x9e3779b97f4a7c15u64;
    for width in [8,16,32,64] {
        for kind in ["xml","html"] {
            for sample in 0..8 {
                let (open,close)=if kind=="xml"{("<r>","</r>")}else{("<b>","</b>")};
                let text:String=(0..width-open.len()-close.len()).map(|j|char::from(b'a'+((sample+j*7)%26)as u8)).collect();
                let b=format!("{open}{text}{close}").into_bytes();
                let mut random=vec![0; width];
                for x in &mut random{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;*x=seed as u8;}
                random[0]=(random[0]&63)|64;
                // Match actual bit width and parity, not exact first/last bytes.
                random[0]=(random[0]&31)|(b[0]&224)|32;
                random[width-1]=(random[width-1]&254)|(b[width-1]&1);
                for (label,input) in [(kind,b.as_slice()),("random",random.as_slice())]{
                    for rep in 0..3{
                        for hierarchical in [rep%2==1,rep%2==0]{
                            let start=Instant::now();
                            let mut candidates=BTreeSet::new();
                            let mut charged=0;
                            if hierarchical{
                                for child in [&input[..width/2],&input[width/2..]]{
                                    let bound=ps[99];
                                    let x=trial(child,bound);
                                    charged+=100;
                                    if let Ok(x)=x{for (p,_) in x.factors{candidates.insert(p);}}
                                }
                            }
                            let child_ns=start.elapsed().as_nanos();
                            let mut order:Vec<u64>=candidates.iter().copied().collect();
                            for &p in &ps { if !candidates.contains(&p){order.push(p);} }
                            order.truncate(BUDGET-charged);
                            let root_start=Instant::now();
                            let result=factral::big::trial_candidates(input,&order).unwrap();
                            let root_ns=root_start.elapsed().as_nanos();
                            let ns=start.elapsed().as_nanos();
                            verify(input,&result.factors,&result.residual,result.residual_bits);
                            println!("P02 width={width} kind={label} source={kind} sample={sample} rep={rep} hierarchical={hierarchical} ns={ns} child_ns={child_ns} root_ns={root_ns} budget={BUDGET} candidates={} residual_bits={} complete={} factors={:?} residual={} verified=true",candidates.len(),result.residual_bits,result.complete,result.factors,result.residual);
                        }
                    }
                }
            }
        }
    }
}
