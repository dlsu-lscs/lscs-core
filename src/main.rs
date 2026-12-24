use std::fs::File;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{Context, Result};
use chrono::NaiveDate;
use clap::{Args, Parser, Subcommand};
use lscs_core::app::{self, App, Config, GOOGLE};
use lscs_core::{MIGRATIONS, members, officers, years};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use url::Url;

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
    /// Print the description of the API that's saved in openapi.json
    Openapi,
    /// Run the web server
    Serve(ServeArgs),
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

#[derive(Args)]
struct ServeArgs {
    #[arg(long, env, default_value_t = 8080)]
    port: u16,
    /// Where this server is reached, such as http://localhost:8080
    #[arg(long, env)]
    api_url: Url,
    /// Where the web app is reached, such as http://localhost:3000
    #[arg(long, env)]
    web_url: Url,
    #[arg(long, env)]
    google_client_id: String,
    #[arg(long, env, hide_env_values = true)]
    google_client_secret: String,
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
    if let Command::Openapi = cli.command {
        print!("{}", app::openapi()?);
        return Ok(ExitCode::SUCCESS);
    }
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
        Command::Openapi => unreachable!("handled above, without a database"),
        Command::Serve(args) => serve(pool, args).await?,
    }
    Ok(ExitCode::SUCCESS)
}

async fn serve(pool: PgPool, args: ServeArgs) -> Result<()> {
    tracing_subscriber::fmt().init();
    let app = App {
        pool: pool.clone(),
        config: Arc::new(Config {
            google_client_id: args.google_client_id,
            google_client_secret: args.google_client_secret,
            google_issuer: GOOGLE.to_owned(),
            api_url: args.api_url,
            web_url: args.web_url,
        }),
    };
    let listener = TcpListener::bind(("0.0.0.0", args.port)).await?;
    tracing::info!("Listening on port {}", args.port);
    axum::serve(listener, app::router(app))
        .with_graceful_shutdown(stopped())
        .await?;
    pool.close().await;
    Ok(())
}

/// Waits for Ctrl+C, or for Docker to stop the server.
async fn stopped() {
    let mut terminate = signal(SignalKind::terminate()).expect("signals are available");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = terminate.recv() => {}
    }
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
