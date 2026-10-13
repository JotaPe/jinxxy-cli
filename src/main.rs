use clap::Parser;
use jinxxy_cli::{
    api::Api,
    auth,
    cli::{Cli, Command},
};
use std::{
    io::{self, Write},
    process::ExitCode,
};

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let response = match cli.command {
        Command::Auth { command } => auth::execute(command)?,
        command => {
            let request = command.request()?;
            let api_key = auth::load_key()?;
            Api::new(&api_key)?.execute(request)?
        }
    };
    let mut stdout = io::stdout().lock();
    if cli.pretty_print {
        serde_json::to_writer_pretty(&mut stdout, &response)?;
    } else {
        serde_json::to_writer(&mut stdout, &response)?;
    }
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
