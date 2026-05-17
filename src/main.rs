use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{bail, Result};
use clap::Parser;
use copyfiles_now::{copy_files, CopyOptions};

#[derive(Debug, Parser)]
#[command(
    name = "copyfiles-now",
    version,
    disable_version_flag = true,
    about = "Native API-compatible replacement for copyfiles"
)]
struct Cli {
    #[arg(
        short = 'u',
        long,
        value_name = "N",
        help = "Strip N leading path components from destination paths"
    )]
    up: Option<usize>,

    #[arg(
        short = 'f',
        long,
        help = "Copy basenames directly into the destination"
    )]
    flat: bool,

    #[arg(
        short = 'e',
        long = "exclude",
        value_name = "PATTERN",
        help = "Exclude sources matching PATTERN; may be repeated"
    )]
    excludes: Vec<String>,

    #[arg(
        short = 'a',
        long = "all",
        help = "Include files and directories beginning with a dot"
    )]
    all: bool,

    #[arg(
        short = 's',
        long,
        help = "Do not overwrite existing destination files"
    )]
    soft: bool,

    #[arg(
        short = 'E',
        long = "error",
        help = "Return an error if no files are copied"
    )]
    error_if_no_match: bool,

    #[arg(
        short = 'F',
        long,
        help = "Follow symbolic links while expanding globs"
    )]
    follow: bool,

    #[arg(short = 'V', long, help = "Print copied files to stderr")]
    verbose: bool,

    #[arg(short = 'v', long, help = "Print version information")]
    version: bool,

    #[arg(long, hide = true)]
    internal_smoke_test: bool,

    #[arg(
        value_name = "PATH",
        num_args = 0..,
        help = "Source glob pattern(s), followed by the destination directory"
    )]
    paths: Vec<String>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("copyfiles-now: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    if cli.version {
        println!("copyfiles-now {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if cli.internal_smoke_test {
        println!("copyfiles-now smoke ok");
        return Ok(());
    }

    let options = cli.into_options()?;
    copy_files(&options)?;

    Ok(())
}

impl Cli {
    fn into_options(mut self) -> Result<CopyOptions> {
        if self.paths.len() < 2 {
            bail!("expected one or more source glob patterns and one destination directory");
        }

        let destination = self
            .paths
            .pop()
            .map(PathBuf::from)
            .ok_or_else(|| anyhow::anyhow!("missing destination directory"))?;

        let up = self.up.unwrap_or_else(default_up_for_invocation);

        Ok(CopyOptions {
            sources: self.paths,
            destination,
            up,
            flat: self.flat,
            excludes: self.excludes,
            all: self.all,
            soft: self.soft,
            error_if_no_match: self.error_if_no_match,
            follow: self.follow,
            verbose: self.verbose,
        })
    }
}

fn default_up_for_invocation() -> usize {
    std::env::var("COPYFILES_NOW_BIN_ALIAS")
        .ok()
        .and_then(|alias| {
            let stem = std::path::Path::new(&alias)
                .file_stem()
                .and_then(|value| value.to_str())?;
            (stem == "copyup").then_some(1)
        })
        .unwrap_or(0)
}
