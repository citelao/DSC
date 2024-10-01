use clap::{Parser, Subcommand};

#[derive(Subcommand)]
enum Commands {

    #[command(about = "Modify or ensure a registry key")]
    Registry,

    File,
    Dism,
}

#[derive(Parser)]
struct Args {
    #[clap(subcommand)]
    command: Commands,

    #[clap(short, long)]
    verbose: bool,
}

fn main() {
    let args = Args::parse();

    println!("Hello, world! Verbose: {}", args.verbose);

    match &args.command {
        Commands::Registry => {
            println!("Registry command");
        }
        Commands::File => {
            todo!("File command");
        }
        Commands::Dism => {
            todo!("Dism command");
        }
    }
}
