use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

fn run_copyfiles_now(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_copyfiles-now"))
        .current_dir(root)
        .args(args)
        .output()
        .expect("binary should run")
}

fn write_file(root: &Path, relative_path: &str, contents: &str) {
    let path = root.join(relative_path);
    let parent = path.parent().expect("test file should have parent");
    fs::create_dir_all(parent).expect("test directory should be created");
    fs::write(path, contents).expect("test file should be written");
}

fn read_file(root: &Path, relative_path: &str) -> String {
    fs::read_to_string(root.join(relative_path)).expect("copied file should be readable")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn copies_matching_files_and_preserves_relative_paths() {
    let temp = TempDir::new().expect("tempdir should be created");
    write_file(temp.path(), "src/styles/app.css", "body {}\n");
    write_file(temp.path(), "src/scripts/app.js", "console.log('skip');\n");

    let output = run_copyfiles_now(temp.path(), &["src/**/*.css", "dist"]);

    assert!(output.status.success(), "stderr: {}", stderr(&output));
    assert_eq!(
        read_file(temp.path(), "dist/src/styles/app.css"),
        "body {}\n"
    );
    assert!(!temp.path().join("dist/src/scripts/app.js").exists());
}

#[test]
fn up_strips_leading_destination_components() {
    let temp = TempDir::new().expect("tempdir should be created");
    write_file(temp.path(), "src/styles/app.css", "body {}\n");

    let output = run_copyfiles_now(temp.path(), &["--up", "1", "src/**/*.css", "dist"]);

    assert!(output.status.success(), "stderr: {}", stderr(&output));
    assert_eq!(read_file(temp.path(), "dist/styles/app.css"), "body {}\n");
    assert!(!temp.path().join("dist/src/styles/app.css").exists());
}

#[test]
fn flat_copies_basenames_into_destination() {
    let temp = TempDir::new().expect("tempdir should be created");
    write_file(temp.path(), "src/styles/app.css", "body {}\n");
    write_file(temp.path(), "src/scripts/app.js", "console.log('copy');\n");

    let output = run_copyfiles_now(
        temp.path(),
        &["--flat", "src/**/*.css", "src/**/*.js", "dist"],
    );

    assert!(output.status.success(), "stderr: {}", stderr(&output));
    assert_eq!(read_file(temp.path(), "dist/app.css"), "body {}\n");
    assert_eq!(
        read_file(temp.path(), "dist/app.js"),
        "console.log('copy');\n"
    );
}

#[test]
fn flat_mode_rejects_colliding_basenames() {
    let temp = TempDir::new().expect("tempdir should be created");
    write_file(temp.path(), "src/a/app.css", "a\n");
    write_file(temp.path(), "src/b/app.css", "b\n");

    let output = run_copyfiles_now(temp.path(), &["--flat", "src/**/*.css", "dist"]);

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("flat mode destination collision"),
        "stderr: {}",
        stderr(&output)
    );
    assert!(!temp.path().join("dist/app.css").exists());
}

#[test]
fn exclude_filters_matching_sources() {
    let temp = TempDir::new().expect("tempdir should be created");
    write_file(temp.path(), "src/app.css", "copy\n");
    write_file(temp.path(), "src/app.tmp.css", "skip\n");

    let output = run_copyfiles_now(
        temp.path(),
        &["--exclude", "src/**/*.tmp.css", "src/**/*.css", "dist"],
    );

    assert!(output.status.success(), "stderr: {}", stderr(&output));
    assert_eq!(read_file(temp.path(), "dist/src/app.css"), "copy\n");
    assert!(!temp.path().join("dist/src/app.tmp.css").exists());
}

#[test]
fn no_matches_succeeds_by_default() {
    let temp = TempDir::new().expect("tempdir should be created");

    let output = run_copyfiles_now(temp.path(), &["src/**/*.css", "dist"]);

    assert!(output.status.success(), "stderr: {}", stderr(&output));
    assert!(!temp.path().join("dist").exists());
}

#[test]
fn error_flag_fails_when_no_files_are_copied() {
    let temp = TempDir::new().expect("tempdir should be created");

    let output = run_copyfiles_now(temp.path(), &["--error", "src/**/*.css", "dist"]);

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("no files matched"),
        "stderr: {}",
        stderr(&output)
    );
}

#[test]
fn invalid_glob_returns_failure() {
    let temp = TempDir::new().expect("tempdir should be created");

    let output = run_copyfiles_now(temp.path(), &["src/[", "dist"]);

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("invalid source pattern"),
        "stderr: {}",
        stderr(&output)
    );
}
