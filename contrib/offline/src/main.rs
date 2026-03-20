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

// Execution modes:
//
// 1. Local - reg add "HKEY_CURRENT_USER\Software\Policies\Microsoft\Windows\WindowsUpdate\AU" /v NoAutoUpdate /t REG_DWORD /d 1 /f
// 2. Remote - ssh -t user@host "reg add \"HKEY_CURRENT_USER\Software\Policies\Microsoft\Windows\WindowsUpdate\AU\" /v NoAutoUpdate /t REG_DWORD /d 1 /f"
// 3. Offline - On mounted reg: reg add "$mountedHKCUPath\Software\Policies\Microsoft\Windows\WindowsUpdate\AU" /v NoAutoUpdate /t REG_DWORD /d 1 /f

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
