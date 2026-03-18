use std::{fs::File, time::Instant};
use anyhow::{Context, Result};
use clap::Parser;
use flate2::{Compression, write::GzEncoder};

#[derive(Parser)]
struct Cli {
    input_path: std::path::PathBuf,
    output_path: std::path::PathBuf
}

fn main() -> Result<()>{
    let args = Cli::parse();
    let mut input_file = File::open(&args.input_path)
        .with_context(|| format!("could not open file: '{}'", args.input_path.display()))?;
    let output_name = File::create(&args.output_path)
        .with_context(|| format!("could not create file: '{}'", args.output_path.display()))?;

    let mut encoder = GzEncoder::new(output_name, Compression::default());
    let start_time = Instant::now();
    
    std::io::copy(&mut input_file, &mut encoder).unwrap();
    let output_file = encoder.finish()
        .with_context(|| format!("could not encode file: '{}'", &args.input_path.display()))?;

    println!(
        "Source length: {},\nOutput length: {},\nTime: {:?}",
        input_file.metadata().expect("could not read metadata").len(),
        output_file.metadata().expect("could not read metadata").len(),
        start_time.elapsed().as_secs()
    );
    Ok(())
}
