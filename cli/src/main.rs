use checks::sample::sample_check;
use clap::Parser;
mod output;

use output::{print_human, print_json};

#[derive(Parser)]
#[command(name = "vwc", version, about = "Vets Who Code prework CLI")]
struct Cli {
    /// Print results in JSON format
    #[arg(long)]
    json: bool,
}

fn main() -> Result<(), serde_json::Error> {
    let cli = Cli::parse();
    let result = sample_check();

    if cli.json {
        print_json(&result)?;
    } else {
        print_human(&result);
    }

    Ok(())
}
