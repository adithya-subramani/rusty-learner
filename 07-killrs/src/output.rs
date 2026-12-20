use colored::Colorize;

use crate::config::OutputConfig;

#[derive(Clone, Copy)]
pub enum MessageLevel {
    Info,
    Success,
    Warning,
    Error,
    Neutral,
}

pub fn message(
    preferences: &OutputConfig,
    level: MessageLevel,
    funny: &str,
    professional: &str,
) {
    let text = if preferences.humor { funny } else { professional };

    let format = |text: &str| {
        if !preferences.color {
            return text.to_string();
        }

        match level {
            MessageLevel::Info => text.cyan().to_string(),
            MessageLevel::Success => text.green().to_string(),
            MessageLevel::Warning => text.yellow().to_string(),
            MessageLevel::Error => text.red().to_string(),
            MessageLevel::Neutral => text.to_string(),
        }
    };

    if matches!(level, MessageLevel::Error) {
        eprintln!("{}", format(text));
    } else {
        println!("{}", format(text));
    }
}

pub fn err_message(preferences: &OutputConfig, funny: &str, professional: &str) {
    message(preferences, MessageLevel::Error, funny, professional);
}

pub fn print_prompt(preferences: &OutputConfig, prompt: &str) {
    if preferences.color {
        print!("{}", prompt.yellow());
    } else {
        print!("{}", prompt);
    }
}