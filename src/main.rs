mod actions;
mod cli;
mod io;
use actions::IxyError;
use clap::{Command, CommandFactory, Parser};
use clap_complete::{generate, Generator};
use cli::{commands::Cli, err::display_error};
mod core;

fn print_completions<G: Generator>(gen: G, cmd: &mut Command) {
    generate(gen, cmd, cmd.get_name().to_string(), &mut std::io::stdout());
}

fn main() -> Result<(), IxyError> {
    let cli = Cli::parse();

    if let Some(shell) = cli.shell {
        let mut cmd = Cli::command();
        print_completions(shell, &mut cmd);
    }

    let command = &cli.command;

    let result = match command {
        Some(command) => actions::run(command),
        None => {
            Cli::command().print_help().expect("Could not print help");
            return Ok(());
        }
    };

    let _ = match result {
        Ok(_) => Ok(()),
        Err(err) => Err(display_error(err)),
    };
    Ok(())
}
