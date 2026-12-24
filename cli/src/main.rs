use checks::doctor::run_doctor;
use checks::sample::sample_check;
use clap::{Parser, Subcommand};
use std::process::ExitCode;
mod output;

use output::{print_human, print_human_results, print_json, print_json_results};

#[derive(Parser)]
#[command(name = "vwc", version, about = "Vets Who Code prework CLI")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Print results in JSON format
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Check whether your machine is ready for prework
    Doctor,
}

fn main() -> Result<ExitCode, serde_json::Error> {
    let cli = Cli::parse();

    let exit_code = match cli.command {
        Some(Commands::Doctor) => {
            let results = run_doctor();

            if cli.json {
                print_json_results(&results)?;
            } else {
                print_human_results(&results);
            }

            if results.iter().all(|result| result.passed) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        None => {
            let result = sample_check();

            if cli.json {
                print_json(&result)?;
            } else {
                print_human(&result);
            }

            ExitCode::SUCCESS
        }
    };

    Ok(exit_code)
}
