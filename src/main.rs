use std::{env, fs, io::Read, process::ExitCode};

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 3 || args[1] != "survey" {
        return Err("usage: factral survey FILE".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(&args[2])
        .map_err(|e| e.to_string())?
        .take(257)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > 256 {
        return Err("initial research cap: 256 bytes".into());
    }
    let factors = factral::survey(&bytes)
        .ok_or("zero has no finite prime factorization")?;
    println!(
        "bytes={} exact_small_prime_divisors={:?} complete=false",
        bytes.len(),
        factors
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
