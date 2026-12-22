use std::process::{Command, Output};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_win-keys"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn usage_describes_the_opt_in_probe() {
    for args in [&[][..], &["--help"]] {
        let out = cli(args);
        assert!(out.status.success());
        let message = String::from_utf8(out.stdout).unwrap();
        for word in [
            "run",
            "Option+E",
            "new Finder window",
            "Option+L",
            "Option+S",
            "Option+I",
            "Option+A",
            "lock",
            "--probe",
            "F20",
            "monitors",
            "doctor",
            "--version",
            "Only one run (including --probe) per user",
        ] {
            assert!(message.contains(word), "{word}");
        }
        let probe = message
            .lines()
            .find(|line| line.contains("--probe"))
            .unwrap();
        assert!(probe.contains("pass-through"));
    }
}

#[test]
fn version_matches_the_package() {
    let out = cli(&["--version"]);
    assert!(out.status.success());
    assert_eq!(
        out.stdout,
        concat!("win-keys ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
    );
}

#[test]
fn rejects_extra_arguments_without_starting_the_service() {
    for args in [
        &["run", "--other"][..],
        &["doctor", "--probe"],
        &["monitors", "--probe"],
        &["--probe"],
    ] {
        let out = cli(args);
        assert_eq!(out.status.code(), Some(2));
        assert!(!out.stderr.is_empty());
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn doctor_only_reports_this_process() {
    let out = cli(&["doctor"]);
    let message = String::from_utf8(out.stdout).unwrap();
    for field in [
        "scope=current-process",
        "executable=",
        "accessibility=",
        "post=",
        "service=untested",
    ] {
        assert!(message.contains(field), "{field}: {message}");
    }
    let allowed = message.contains("accessibility=true post=true");
    assert_eq!(out.status.code(), Some(if allowed { 0 } else { 1 }));
    if !allowed {
        assert!(
            String::from_utf8(out.stderr)
                .unwrap()
                .contains("Accessibility")
        );
    }
}
