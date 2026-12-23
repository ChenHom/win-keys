#[cfg(not(target_os = "macos"))]
compile_error!("win-keys requires macOS");

mod instance;
mod macos;

use std::{env, process::ExitCode};

mod cli;
mod focus;
use clap::{CommandFactory, Parser};
use cli::{Cli, Command};

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(topic) = cli.skill {
        print!("{}", topic.guide());
        return ExitCode::SUCCESS;
    }
    let result = match cli.command {
        Some(Command::FocusMode { mode }) => focus::command(mode),
        Some(Command::Monitors) => macos::monitors::list(),
        Some(Command::Doctor) => check_access(true),
        Some(Command::Run { probe }) => run(probe),
        None => Cli::command().print_help().map_err(|_| "cannot print help"),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("win-keys: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn run(probe: bool) -> Result<(), &'static str> {
    let _instance = instance::acquire()?;
    check_access(false)?;
    macos::run(probe)
}

fn check_access(doctor: bool) -> Result<(), &'static str> {
    let path = env::current_exe()
        .and_then(std::fs::canonicalize)
        .map_err(|_| "cannot resolve executable path")?;
    let (trusted, post) = macos::access();
    let status = format!(
        "pid={} executable={} accessibility={trusted} post={post}",
        std::process::id(),
        path.display()
    );
    if doctor {
        println!("scope=current-process {status} service=untested");
    } else {
        eprintln!("run {status}");
    }
    if !trusted || !post {
        return Err(
            "access unavailable in this process. For a Homebrew service, grant the installed win-keys executable access in System Settings > Privacy & Security > Accessibility (Device Control and Data Access), then stop and run the service again. Do not grant Terminal access for this test.",
        );
    }
    Ok(())
}
