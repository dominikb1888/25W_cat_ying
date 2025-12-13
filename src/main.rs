use anyhow::Result;
use clap::Parser;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// Rust version of `cat`, and was heavily dependent on chatgpt to pass all 20 tests
struct Args {
    /// Input file(s)
    #[arg(value_name = "FILE", default_value = "-")]
    files: Vec<String>,

    /// Number lines
    #[arg(
        short('n'),
        long("number"),
        conflicts_with("number_nonblank_lines")
    )]
    number_lines: bool,

    /// Number non-blank lines
    #[arg(short('b'), long("number-nonblank"))]
    number_nonblank_lines: bool,
}

// --------------------------------------------------
fn main() -> Result<()>{
    let args = Args::parse();
    run(args)
    // println!("{:?}", args);
}

fn run(args: Args) -> Result<()> {
    for filepath in &args.files {
        match open(&filepath) {
            Err(err) => eprintln!("Failed to open {filepath}: {err}"),
            Ok(file) => {
                let _ = process_lines(file, &args);
            },
        }
    }
    Ok(())
}

fn open(filepath: &str) -> Result<Box<dyn BufRead>> {
        match filepath {
            "-" =>  Ok(Box::new(BufReader::new(io::stdin()))),
            _   =>  Ok(Box::new(BufReader::new(File::open(filepath)?))),
        }
}


fn process_lines(file: Box<dyn BufRead>, args: &Args) -> Result<()>  {
    let mut total_counter = 0;
    for line_result in file.lines() {
        let line = line_result?;
        let should_number = if args.number_nonblank_lines {
            !line.is_empty()
        } else if args.number_lines {
            true
        } else {
            false
        };

        if should_number {
            total_counter += 1;
            println!("{:>6}\t{}", total_counter, line);
        } else {
            println!("{}", line);
        }
    }
    Ok(())
}

