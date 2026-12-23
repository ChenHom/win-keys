//! Persistent preference; missing or malformed files preserve original focus.
use crate::cli::FocusMode;
use std::{fs, path::PathBuf};

fn path() -> Result<PathBuf, &'static str> {
    let home = std::env::var_os("HOME").ok_or("HOME is unavailable")?;
    Ok(PathBuf::from(home).join("Library/Application Support/win-keys/space-focus"))
}

fn parse(contents: &str) -> FocusMode {
    if contents.trim() == "follow" {
        FocusMode::Follow
    } else {
        FocusMode::Preserve
    }
}

pub fn read() -> FocusMode {
    path()
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|text| parse(&text))
        .unwrap_or(FocusMode::Preserve)
}

pub fn command(mode: Option<FocusMode>) -> Result<(), &'static str> {
    if let Some(mode) = mode {
        let file = path()?;
        fs::create_dir_all(file.parent().unwrap())
            .map_err(|_| "cannot create preference directory")?;
        let temp = file.with_extension(format!("{}.tmp", std::process::id()));
        use std::io::Write;
        let mut writer = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|_| "cannot create temporary preference")?;
        let result = writer
            .write_all(mode.name().as_bytes())
            .and_then(|_| writer.sync_all())
            .and_then(|_| fs::rename(&temp, &file));
        if result.is_err() {
            let _ = fs::remove_file(&temp);
            return Err("cannot save preference");
        }
        println!("{} (restart service to apply)", mode.name());
    } else {
        println!("{}", read().name());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_defaults_to_preserve() {
        assert_eq!(parse(""), FocusMode::Preserve);
        assert_eq!(parse("bad"), FocusMode::Preserve);
        assert_eq!(parse("preserve"), FocusMode::Preserve);
        assert_eq!(parse("follow\n"), FocusMode::Follow);
    }
}
