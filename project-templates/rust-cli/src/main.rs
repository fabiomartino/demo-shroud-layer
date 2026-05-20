use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
#[command(name = "{{project-name}}", about = "A CLI application")]
struct Cli {
    #[arg(short, long)]
    verbose: bool,
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    if cli.verbose {
        tracing_subscriber::fmt()
            .with_env_filter("debug")
            .init();
    }

    tracing::info!("Starting {{project-name}}");

    println!("Hello from {{project-name}}!");

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {:#}", e);
        std::process::exit(1);
    }
}
