use clap::Parser;
use jinxxy_cli::{api::Api, cli::Cli};
use std::{
    io::{self, Write},
    process::ExitCode,
};

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let request = cli.command.request()?;
    let api_key = std::env::var("JINXXY_API_KEY")
        .map_err(|_| anyhow::anyhow!("Set JINXXY_API_KEY to your Jinxxy Creator API key."))?;
    let response = Api::new(&api_key)?.execute(request)?;
    let mut stdout = io::stdout().lock();
    serde_json::to_writer_pretty(&mut stdout, &response)?;
    writeln!(stdout)?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}
