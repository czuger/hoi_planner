use std::io::IsTerminal;
use std::path::Path;
use std::process::ExitCode;

use crate::cli::Command;
use crate::cli::healthcheck::healthcheck;
use crate::cli::serve::serve;
use crate::config::AppConfig;
use crate::data_files::DataFiles;
use crate::error::AppError;
use crate::service::{
    parse_construction, parse_designers, parse_doctrines, parse_events, parse_focuses,
    parse_politics, parse_technologies,
};

/// Runs what the command line asks, and turns a failure into a message and an exit code.
pub async fn run(args: impl IntoIterator<Item = String>) -> ExitCode {
    tracing_subscriber::fmt()
        .with_ansi(colors_wanted())
        .with_max_level(tracing::Level::INFO)
        .init();
    match dispatch(args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Colors only on a terminal, so the service's journal stays plain.
fn colors_wanted() -> bool {
    std::io::stdout().is_terminal()
}

async fn dispatch(args: impl IntoIterator<Item = String>) -> Result<(), AppError> {
    let command = Command::parse(args)?;
    let config = AppConfig::from_env();
    // The saved pages and their JSON are a laptop job, read from the checkout.
    let files = DataFiles::under(Path::new("."));
    match command {
        Command::Serve => serve(&config).await,
        Command::Healthcheck => healthcheck(&config).await,
        Command::ParseFocuses => {
            let count = parse_focuses(&files)?;
            println!("{count} focus -> {}", files.focuses_json.display());
            Ok(())
        }
        Command::ParseTechnologies => run_parse_technologies(&files),
        Command::ParsePolitics => run_parse_politics(&files),
        Command::ParseDoctrines => {
            let count = parse_doctrines(&files)?;
            println!("{count} doctrines -> {}", files.doctrines_json.display());
            Ok(())
        }
        Command::ParseEvents => {
            let counts = parse_events(&files)?;
            println!(
                "{} événements et {} décisions -> {}",
                counts.events,
                counts.decisions,
                files.events_json.display()
            );
            Ok(())
        }
        Command::ParseConstruction => {
            let counts = parse_construction(&files)?;
            println!(
                "{} bâtiments -> {}",
                counts.buildings,
                files.buildings_json.display()
            );
            println!(
                "{} États allemands -> {}",
                counts.states,
                files.states_json.display()
            );
            Ok(())
        }
        Command::ParseDesigners => {
            let counts = parse_designers(&files)?;
            println!(
                "{} châssis et {} modules de char -> {}",
                counts.chassis,
                counts.modules,
                files.tank_designer_json.display()
            );
            println!(
                "{} cellules et {} modules d'avion -> {}",
                counts.airframes,
                counts.air_modules,
                files.aircraft_designer_json.display()
            );
            println!(
                "{} coques et {} modules de navire -> {}",
                counts.hulls,
                counts.ship_modules,
                files.ship_designer_json.display()
            );
            if !counts.unknown.is_empty() {
                println!("Prérequis sans technologie : {}", counts.unknown.join(", "));
            }
            Ok(())
        }
    }
}

fn run_parse_technologies(files: &DataFiles) -> Result<(), AppError> {
    let counts = parse_technologies(files)?;
    println!(
        "{} technologies -> {}",
        counts.technologies,
        files.technologies_json.display()
    );
    println!(
        "{} équipements -> {}",
        counts.equipment,
        files.equipment_json.display()
    );
    for (year, count) in &counts.starting {
        println!("{count} technologies de base en {year}");
    }
    if !counts.unknown_starting.is_empty() {
        println!(
            "{} nom(s) de la recherche de départ sans technologie : {}",
            counts.unknown_starting.len(),
            counts.unknown_starting.join(", ")
        );
    }
    Ok(())
}

fn run_parse_politics(files: &DataFiles) -> Result<(), AppError> {
    let counts = parse_politics(files)?;
    println!(
        "{} dirigeants -> {}",
        counts.leaders,
        files.leaders_json.display()
    );
    println!(
        "{} membres de l'état-major -> {}",
        counts.staff,
        files.staff_json.display()
    );
    Ok(())
}
