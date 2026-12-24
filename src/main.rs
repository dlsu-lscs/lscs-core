use std::fs::File;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use chrono::NaiveDate;
use clap::{Args, Parser, Subcommand};
use lscs_core::{MIGRATIONS, members, officers, years};
use sqlx::PgPool;

/// LSCS Core: who the members and officers are, and which position each officer holds.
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
    /// Show what an officer list would change. Anyone not in it loses their position
    ImportOfficers(ImportArgs),
    /// Show how many members a list would add. It never removes anyone
    ImportMembers(ImportArgs),
}

#[derive(Args)]
struct ImportArgs {
    file: PathBuf,
    /// The officer year. Defaults to the one that covers today
    #[arg(long)]
    year: Option<String>,
    /// Save the changes
    #[arg(long)]
    confirm: bool,
}

impl ImportArgs {
    fn open(&self) -> Result<File> {
        File::open(&self.file).with_context(|| format!("Couldn't open {}", self.file.display()))
    }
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
        Command::ImportOfficers(args) => {
            let year = args.year.as_deref();
            let outcome =
                officers::import(&pool, args.open()?, year, years::today(), args.confirm).await?;
            return Ok(report_officers(outcome));
        }
        Command::ImportMembers(args) => {
            let year = args.year.as_deref();
            let outcome =
                members::import(&pool, args.open()?, year, years::today(), args.confirm).await?;
            return Ok(report_members(outcome));
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn report_officers(outcome: officers::Outcome) -> ExitCode {
    match outcome {
        officers::Outcome::Rejected(problems) => rejected(&problems),
        officers::Outcome::Ready {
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
            match changes.len() {
                0 => println!("{} already matches this file.", year.name),
                n => println!("{n} changes to {}. {}", year.name, status(saved)),
            }
            ExitCode::SUCCESS
        }
    }
}

fn report_members(outcome: members::Outcome) -> ExitCode {
    match outcome {
        members::Outcome::Rejected(problems) => rejected(&problems),
        members::Outcome::Ready {
            year,
            added,
            already_members,
            saved,
        } => {
            println!(
                "{added} new members for {}, and {already_members} already in it. {}",
                year.name,
                status(saved)
            );
            ExitCode::SUCCESS
        }
    }
}

fn status(saved: bool) -> &'static str {
    if saved {
        "Saved."
    } else {
        "Nothing is saved yet. Run it again with --confirm to save."
    }
}

fn rejected(problems: &[String]) -> ExitCode {
    eprintln!("Nothing was saved. Fix these in the file first:");
    for problem in problems {
        eprintln!("  {problem}");
    }
    ExitCode::FAILURE
}
