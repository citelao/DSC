use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
struct Cli {
    #[clap(subcommand)]
    command: Commands,

    #[clap(short, long)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {

    #[command(about = "Modify or ensure a registry key")]
    Registry(RegistryArgs),

    File,
    Dism,
}

#[derive(Args)]
struct RegistryArgs
{
    #[clap(short, long)]
    key: String,

    #[clap(short, long)]
    value: String
}


fn main() {
    let args = Cli::parse();

    println!("Hello, world! Verbose: {}", args.verbose);

    match &args.command {
        Commands::Registry(regArgs) => {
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
