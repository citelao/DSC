use clap::Parser;

#[derive(Parser)]
struct Args {
    #[clap(short, long)]
    verbose: bool,
}

fn main() {
    let args = Args::parse();

    println!("Hello, world! Verbose: {}", args.verbose);
}
