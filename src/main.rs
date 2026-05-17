use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    name = "copyfiles-now",
    version,
    about = "Ultra-fast native replacement for copyfiles"
)]
struct Cli {
    #[arg(long, hide = true)]
    internal_smoke_test: bool,

    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    args: Vec<String>,
}

fn main() {
    let cli = Cli::parse();

    if cli.internal_smoke_test {
        println!("copyfiles-now smoke ok");
        return;
    }

    println!("copyfiles-now: native scaffold ready.");
    println!("Target replacement: copyfiles.");
    println!("See docs/implementation-roadmap.md for the MVP plan.");

    if !cli.args.is_empty() {
        eprintln!(
            "warning: compatibility execution is not implemented yet; received {} argument(s).",
            cli.args.len()
        );
    }
}
