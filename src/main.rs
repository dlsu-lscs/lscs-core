use std::fs::File;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use chrono::NaiveDate;
use clap::{Parser, Subcommand};
use lscs_core::import::{self, Outcome};
use lscs_core::{MIGRATIONS, years};
use sqlx::PgPool;

/// LSCS Core: who the officers are and which position each one holds.
#[derive(Parser)]
struct Cli {
    #[arg(long, env, hide_env_values = true)]
    database_url: String,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Bring the database structure up to date
    Migrate,
    /// Add an officer year, with dates like 2026-08-24
    AddYear {
        name: String,
        starts_on: NaiveDate,
        ends_on: NaiveDate,
    },
    /// Show what an officer list would change. Saves it only with --confirm
    Import {
        file: PathBuf,
        /// The officer year. Defaults to the one that covers today
        #[arg(long)]
        year: Option<String>,
        #[arg(long)]
        confirm: bool,
    },
}

#[tokio::main]
async fn main() -> Result<ExitCode> {
    dotenvy::dotenv().ok();
    let cli = Cli::parse();
    let pool = PgPool::connect(&cli.database_url)
        .await
        .context("Couldn't connect to the database")?;

    match cli.command {
        Command::Migrate => {
            MIGRATIONS.run(&pool).await?;
            println!("The database is up to date.");
        }
        Command::AddYear {
            name,
            starts_on,
            ends_on,
        } => {
            years::add(&pool, &name, starts_on, ends_on).await?;
            println!("Added {name}.");
        }
        Command::Import {
            file,
            year,
            confirm,
        } => {
            let file =
                File::open(&file).with_context(|| format!("Couldn't open {}", file.display()))?;
            let outcome =
                import::run(&pool, file, year.as_deref(), years::today(), confirm).await?;
            return Ok(report(outcome));
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn report(outcome: Outcome) -> ExitCode {
    match outcome {
        Outcome::Rejected(problems) => {
            eprintln!("Nothing was saved. Fix these in the file first:");
            for problem in problems {
                eprintln!("  {problem}");
            }
            ExitCode::FAILURE
        }
        Outcome::Ready {
            year,
            changes,
            warnings,
            saved,
        } => {
            for change in &changes {
                println!("{change}");
            }
            for warning in warnings {
                println!("Check: {warning}");
            }
            match (changes.len(), saved) {
                (0, _) => println!("{} already matches this file.", year.name),
                (n, true) => println!("Saved {n} changes to {}.", year.name),
                (n, false) => println!(
                    "{n} changes to {}. Nothing is saved yet. Run it again with --confirm to save.",
                    year.name
                ),
            }
            ExitCode::SUCCESS
        }
    }
}
