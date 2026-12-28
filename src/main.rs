mod actions;
mod cli;
mod io;
use clap::{Command, CommandFactory, Parser};
use clap_complete::{generate, Generator};
use cli::{commands::Cli, err::display_error};
use std::process::ExitCode;
mod core;

fn print_completions<G: Generator>(gen: G, cmd: &mut Command) {
    generate(gen, cmd, cmd.get_name().to_string(), &mut std::io::stdout());
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    if let Some(shell) = cli.shell {
        let mut cmd = Cli::command();
        print_completions(shell, &mut cmd);
    }

    if let Some(command) = cli.command {
        if let Err(err) = actions::run(&command) {
            display_error(err);
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
