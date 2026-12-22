#[cfg(not(target_os = "macos"))]
compile_error!("win-keys requires macOS");

mod instance;
mod macos;

use std::{env, process::ExitCode};

const HELP: &str = "\
Usage: win-keys <command>

  run           Option+E opens a new Finder window, Option+L locks the screen (foreground)
                Option+S puts the Mac to sleep
                Option+I opens System Settings
                Option+A opens the Apple menu
                Left Option+N selects a monitor, then Left/Right switches Spaces
  run --probe   Test one tagged F20 down/up pair, then stay in pass-through mode
  monitors      List shortcut numbers, display IDs, positions and names
  doctor        Check this process only, without testing the background service
  --help        Show this help
  --version     Show the version

Only one run (including --probe) per user, shared with Homebrew services.";

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let result = if args.is_empty() || args == ["--help"] {
        println!("{HELP}");
        Ok(())
    } else if args == ["--version"] {
        println!("win-keys {}", env!("CARGO_PKG_VERSION"));
        Ok(())
    } else if args == ["monitors"] {
        macos::monitors::list()
    } else if args == ["doctor"] {
        check_access(true)
    } else if args == ["run"] || args == ["run", "--probe"] {
        run(args.len() == 2)
    } else {
        eprintln!("Invalid arguments.\n{HELP}");
        return ExitCode::from(2);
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
