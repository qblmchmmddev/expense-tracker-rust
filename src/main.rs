use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Add {
        #[arg(long)]
        description: String,

        #[arg(long)]
        amount: u16,
    },
}

fn main() {
    let cli = Cli::parse();
    println!("{:?}", cli);
}
