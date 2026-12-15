//! Minimal command-line interface for the Cartoon Animator 5 Pipeline helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Cartoon Animator 5 Pipeline v1.6.23 - Windows helper\n\
     \n\
     USAGE:\n\
         cartoon-animator-5-pipeline-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Cartoon Animator 5 Pipeline\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Cartoon Animator 5 Pipeline and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
