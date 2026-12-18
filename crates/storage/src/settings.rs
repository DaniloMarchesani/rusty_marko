//! The user's settings file: `settings.toml` in the system's folder for app settings.
//!
//! | System  | Folder                                              |
//! |---------|-----------------------------------------------------|
//! | macOS   | `~/Library/Application Support/Rusty Marko`         |
//! | Windows | `%APPDATA%\Rusty Marko`                             |
//! | Linux   | `$XDG_CONFIG_HOME/rusty-marko` or `~/.config/rusty-marko` |
//!
//! The file is plain TOML and may be edited by hand; unknown keys are ignored and missing
//! ones take their default.

use std::{
    ffi::OsString,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use rusty_marko_core::{
    Error, Result,
    models::{FileFormat, Settings},
};

use crate::files;

const FILE_NAME: &str = "settings.toml";

const HEADER: &str =
    "# Rusty Marko settings. Changed from the app's Settings window; can be edited by hand.\n\n";

/// Where the settings file lives on this system, or `None` if the home folder is unknown.
pub fn default_path() -> Option<PathBuf> {
    config_dir(
        std::env::consts::OS,
        |name| std::env::var_os(name),
        std::env::home_dir(),
    )
    .map(|dir| dir.join(FILE_NAME))
}

/// The folder for this app's settings on `os`, given the environment and the home folder.
fn config_dir(
    os: &str,
    var: impl Fn(&str) -> Option<OsString>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    let absolute = |name| {
        var(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    match os {
        "macos" => home.map(|home| home.join("Library/Application Support/Rusty Marko")),
        "windows" => absolute("APPDATA").map(|dir| dir.join("Rusty Marko")),
        _ => absolute("XDG_CONFIG_HOME")
            .or_else(|| home.map(|home| home.join(".config")))
            .map(|dir| dir.join("rusty-marko")),
    }
}

/// Reads the settings. A file that does not exist yet gives the defaults; values out of
/// range are brought back into it.
pub fn load(path: &Path) -> Result<Settings> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Settings::default()),
        Err(source) => {
            return Err(Error::Open {
                path: path.to_owned(),
                source,
            });
        }
    };
    toml::from_str::<Settings>(&text)
        .map(Settings::clamped)
        .map_err(|error| Error::InvalidSettings {
            path: path.to_owned(),
            reason: error.message().to_owned(),
        })
}

/// Writes the settings, creating their folder if needed. Like documents, the file is
/// replaced in one step, so a failure never leaves it half written.
pub fn save(path: &Path, settings: &Settings) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|source| Error::Save {
            path: path.to_owned(),
            source,
        })?;
    }
    let body = toml::to_string(settings).expect("settings always serialize to TOML");
    files::write(path, &format!("{HEADER}{body}"), FileFormat::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rusty-marko-settings-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn missing_file_gives_the_defaults() {
        let path = test_dir("missing").join(FILE_NAME);
        assert_eq!(load(&path).ok(), Some(Settings::default()));
    }

    #[test]
    fn saved_settings_load_back_and_the_folder_is_created() {
        let dir = test_dir("round-trip");
        let path = dir.join("nested").join(FILE_NAME);
        let settings = Settings {
            font_size: 18.0,
            cursor_width: 3.5,
            cursor_style: rusty_marko_core::models::CursorStyle::Underline,
        };
        assert!(save(&path, &settings).is_ok());
        assert_eq!(load(&path).ok(), Some(settings));
        let text = fs::read_to_string(&path).unwrap_or_default();
        assert!(text.starts_with("# Rusty Marko settings"));
        assert!(text.contains("font-size = 18.0"), "{text}");
        assert!(text.contains("cursor-style = \"underline\""), "{text}");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn hand_written_files_are_forgiven() {
        let dir = test_dir("hand-written");
        fs::create_dir_all(&dir).ok();
        let path = dir.join(FILE_NAME);
        fs::write(&path, "font-size = 99\nunknown = true\n").ok();
        let loaded = load(&path).ok();
        assert_eq!(loaded.map(|s| s.font_size), Some(28.0), "clamped");
        assert_eq!(loaded.map(|s| s.cursor_width), Some(2.0), "default");

        fs::write(&path, "font-size = \"big\"\n").ok();
        assert!(matches!(load(&path), Err(Error::InvalidSettings { .. })));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn each_system_has_its_settings_folder() {
        let home = Some(PathBuf::from("/home/ada"));
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                pairs
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| OsString::from(value))
            }
        };
        assert_eq!(
            config_dir("macos", env(&[]), home.clone()),
            Some(PathBuf::from(
                "/home/ada/Library/Application Support/Rusty Marko"
            ))
        );
        assert_eq!(
            config_dir("linux", env(&[]), home.clone()),
            Some(PathBuf::from("/home/ada/.config/rusty-marko"))
        );
        assert_eq!(
            config_dir("linux", env(&[("XDG_CONFIG_HOME", "/xdg")]), home.clone()),
            Some(PathBuf::from("/xdg/rusty-marko"))
        );
        // A relative XDG folder is invalid by the spec and ignored.
        assert_eq!(
            config_dir("linux", env(&[("XDG_CONFIG_HOME", "xdg")]), home.clone()),
            Some(PathBuf::from("/home/ada/.config/rusty-marko"))
        );
        assert_eq!(config_dir("windows", env(&[]), home), None);
        assert_eq!(config_dir("linux", env(&[]), None), None);
    }
}
