use anyhow::{Context, Result, bail, ensure};
use keyring::{Entry, Error};
use serde_json::{Value, json};
use std::io::{self, BufRead};
use ureq::http::header::HeaderValue;

use crate::cli::AuthCommand;

pub fn entry() -> Result<Entry> {
    Entry::new("jinxxy-cli", "api-key").context("Could not open the credential store.")
}

pub fn environment_key() -> Result<Option<String>> {
    match std::env::var("JINXXY_API_KEY") {
        Ok(key) => Ok(Some(key)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(error).context("JINXXY_API_KEY contains invalid text."),
    }
}

pub fn validate_key(key: &str) -> Result<()> {
    ensure!(!key.trim().is_empty(), "The API key is empty.");
    HeaderValue::from_str(key).context("The API key contains invalid characters.")?;
    Ok(())
}

pub fn saved_key(entry: &Entry) -> Result<Option<String>> {
    match entry.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(Error::NoEntry) => Ok(None),
        Err(error) => Err(error).context("Could not read the saved API key."),
    }
}

pub fn resolve_key(environment: Option<String>, entry: &Entry) -> Result<String> {
    let key = match environment {
        Some(key) => key,
        None => saved_key(entry)?
            .context("No API key is saved. Run `jinxxy auth login` or set JINXXY_API_KEY.")?,
    };
    validate_key(&key)?;
    Ok(key)
}

pub fn load_key() -> Result<String> {
    // An environment override also works when the credential store is unavailable.
    if let Some(key) = environment_key()? {
        validate_key(&key)?;
        return Ok(key);
    }
    resolve_key(None, &entry()?)
}

pub fn save_key(entry: &Entry, key: &str) -> Result<()> {
    validate_key(key)?;
    entry
        .set_password(key)
        .context("Could not save the API key.")
}

pub fn logout(entry: &Entry) -> Result<bool> {
    match entry.delete_credential() {
        Ok(()) => Ok(true),
        Err(Error::NoEntry) => Ok(false),
        Err(error) => Err(error).context("Could not remove the saved API key."),
    }
}

pub fn status(environment: Option<String>, entry: &Entry) -> Result<Value> {
    if environment.is_some() {
        return Ok(json!({ "source": "environment" }));
    }
    Ok(json!({ "source": if saved_key(entry)?.is_some() { "saved" } else { "none" } }))
}

pub fn execute(command: AuthCommand) -> Result<Value> {
    match command {
        AuthCommand::Login { stdin } => {
            let key = if stdin {
                let mut key = String::new();
                io::stdin()
                    .lock()
                    .read_line(&mut key)
                    .context("Could not read the API key from standard input.")?;
                key
            } else {
                rpassword::prompt_password("Jinxxy API key (input is hidden): ")
                    .context("Could not read the API key.")?
            };
            let key = key.trim();
            if key.is_empty() {
                bail!("The API key is empty. Run `jinxxy auth login` again.");
            }
            save_key(&entry()?, key)?;
            Ok(json!({ "saved": true }))
        }
        AuthCommand::Status => {
            let environment = environment_key()?;
            if environment.is_some() {
                return Ok(json!({ "source": "environment" }));
            }
            status(None, &entry()?)
        }
        AuthCommand::Logout => Ok(json!({ "removed": logout(&entry()?)? })),
    }
}
