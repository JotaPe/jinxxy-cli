use anyhow::Result;
use clap::ValueEnum;
use giallo::{HighlightOptions, Registry, RenderOptions, TerminalRenderer, ThemeVariant};
use serde_json::Value;
use std::io::{self, IsTerminal, Write};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Output {
    Json,
    Json5,
    Cbor,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Color {
    Auto,
    Always,
    Never,
}

impl Color {
    fn enabled(self) -> bool {
        match self {
            Self::Auto => {
                io::stdout().is_terminal()
                    && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
            }
            Self::Always => true,
            Self::Never => false,
        }
    }
}

impl Output {
    pub fn write(
        self,
        mut writer: impl Write,
        value: &Value,
        pretty: bool,
        color: Color,
    ) -> Result<()> {
        match self {
            Self::Json => {
                if pretty {
                    write_text(
                        &mut writer,
                        serde_json::to_string_pretty(value)?,
                        "json",
                        color,
                    )?;
                } else {
                    serde_json::to_writer(&mut writer, value)?;
                    writeln!(writer)?;
                }
            }
            Self::Json5 => {
                let mut text = json5::to_string(value)?;
                if !pretty {
                    text = json_five::tokenize_str(&text)
                        .map_err(|error| anyhow::anyhow!("{error}"))?
                        .tok_spans
                        .into_iter()
                        .map(|(start, _, end)| &text[start..end])
                        .collect();
                }
                let color = if pretty { color } else { Color::Never };
                write_text(&mut writer, text, "json5", color)?;
            }
            Self::Cbor => ciborium::into_writer(value, &mut writer)?,
        }
        writer.flush()?;
        Ok(())
    }
}

fn write_text(
    writer: &mut impl Write,
    mut text: String,
    language: &str,
    color: Color,
) -> Result<()> {
    text.push('\n');
    if color.enabled() {
        let mut registry = Registry::builtin()?;
        registry.link_grammars();
        let options = HighlightOptions::new(language, ThemeVariant::Single("github-dark"));
        let highlighted = registry.highlight(&text, &options)?;
        text = TerminalRenderer::default().render(&highlighted, &RenderOptions::default());
        text.push('\n');
    }
    writer.write_all(text.as_bytes())?;
    Ok(())
}
