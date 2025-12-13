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

fn open(filepath: &str) -> Result<Box<dyn BufRead>> {
        match filepath {
            "-" =>  Ok(Box::new(BufReader::new(io::stdin()))),
            _   =>  Ok(Box::new(BufReader::new(File::open(filepath)?)),
        }
}

fn run(args: Args) -> Result<()> {
    for filepath in args.files {
        let reader = open(&filepath);
        for line_result in reader.lines() {
            let processed_line = process_line(line_result?);
            println!("{}", processed_line);
        }
    }

    Ok(())
}

fn process_line(line: /*TODO???*/ ) -> /* TODO: */  {

        // TODO: Remove one of these counters!
        let mut nonblank_counter = 0;
        // counter for n
        let mut total_counter = 0;

            total_counter += 1;

            // b flag
            if args.number_nonblank_lines {
                // line is empty then prints the empty line with new line
                if line.is_empty() {
                    println!("{}", line);
                } else {
                    // non empty line then accumulate nonblank counter for b
                    nonblank_counter += 1;
                    print!("{:>6}\t", nonblank_counter);
                    println!("{}", line);
                }
                // n flag
            } else if args.number_lines {
                print!("{:>6}\t", total_counter);
                println!("{}", line);
                // no flag
            } else {
                println!("{}", line);
            }
}

