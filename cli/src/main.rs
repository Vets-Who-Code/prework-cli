use clap::Parser;

#[derive(Parser)]
#[command(name = "vwc", version, about = "Vets Who Code prework CLI")]
struct Cli {}

fn main() {
    Cli::parse();
}
