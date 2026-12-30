use std::{
    fs,
    path::{Path, PathBuf},
    str::FromStr,
};

use crate::tuikk_core::{
    config::resolve_config_path,
    key_map::{Command, KeyMap, KeyScope, KeySeq},
};

/// Temporary directory removed when the test ends.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("tuikk-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, rel: &str) {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn resolve(cwd: &Path, home: &Path) -> PathBuf {
    resolve_config_path(cwd, home, &home.join("user-config/tuikk"), "config.toml")
}

#[test]
fn builtin_keymap_has_working_navigation_keys() {
    let keymap = KeyMap::builtin();
    for (key, command) in [
        ("<q>", Command::Quit),
        ("<tab>", Command::NextPage),
        ("<enter>", Command::Select),
        ("<esc>", Command::Back),
    ] {
        let seq = KeySeq::from_str(key).unwrap();
        assert_eq!(
            keymap.resolve(KeyScope::Containers, &seq.0),
            Some(&command),
            "{key}"
        );
    }
}

#[test]
fn workspace_config_file_overrides_user_config() {
    let home = TempDir::new("workspace-override");
    home.write("project/.config/config.toml");
    let cwd = home.0.join("project");

    assert_eq!(resolve(&cwd, &home.0), cwd.join(".config/config.toml"));
}

#[test]
fn unrelated_dot_config_dir_is_not_used() {
    let home = TempDir::new("unrelated-dir");
    home.write("project/.config/other-tool.toml");

    assert_eq!(
        resolve(&home.0.join("project"), &home.0),
        home.0.join("user-config/tuikk/config.toml")
    );
}

#[test]
fn home_dot_config_is_never_a_workspace_override() {
    let home = TempDir::new("home-dir");
    home.write(".config/config.toml");

    assert_eq!(
        resolve(&home.0, &home.0),
        home.0.join("user-config/tuikk/config.toml")
    );
}
