pub mod commands;
pub mod format;
mod parse;
pub mod views;

pub mod err {
    use clap::{
        error::{ContextKind, ContextValue, ErrorKind},
        CommandFactory,
    };

    use crate::{
        actions::IxyError, core::ActivityError, export::ExportError, io::StorageError,
        tui::TuiError,
    };

    use super::commands::Cli;

    fn handle_acitivity_error(err: ActivityError) -> clap::error::Error {
        let cmd = Cli::command();
        let mut clap_err = clap::Error::new(ErrorKind::ValueValidation).with_cmd(&cmd);
        match err {
            ActivityError::EndtimeBeforeStarttime { .. } => {
                clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
            }
            ActivityError::CouldNotCreate(_) => {
                clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
            }
            ActivityError::AnotherActivityIsActive { .. } => {
                clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
            }
            ActivityError::UnknownParameters => {
                clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
            }
            ActivityError::NoCurrentlyRunningActivity => {
                clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
            }
            ActivityError::StarttimeInFuture { .. } => {
                clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
            }
            ActivityError::IndexOutOfRange { .. } => {
                clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
            }
            ActivityError::NoEndTimeToAmend { .. } => {
                clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
            }
        };
        clap_err
    }

    pub fn display_error(err: IxyError) -> clap::error::Error {
        println!("{:}", err);
        match err {
            IxyError::StorageError(err) => handle_storage_error(err),
            IxyError::ActivityError(err) => handle_acitivity_error(err),
            IxyError::ExportError(err) => handle_export_error(err),
            IxyError::TuiError(err) => handle_tui_error(err),
        }
    }

    fn handle_tui_error(err: TuiError) -> clap::error::Error {
        let cmd = Cli::command();
        let mut clap_err = clap::Error::new(ErrorKind::Io).with_cmd(&cmd);
        clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
        clap_err
    }

    fn handle_export_error(err: ExportError) -> clap::error::Error {
        let cmd = Cli::command();
        let mut clap_err = clap::Error::new(ErrorKind::ValueValidation).with_cmd(&cmd);
        clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
        clap_err
    }

    fn handle_storage_error(err: StorageError) -> clap::error::Error {
        let cmd = Cli::command();
        let mut clap_err = clap::Error::new(ErrorKind::ValueValidation).with_cmd(&cmd);
        match err {
            StorageError::IOError(err) => {
                clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
            }

            StorageError::ParseError(err) => {
                clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
            }
        };
        clap_err
    }
}
#[cfg(test)]
mod tests {
    use assert_cmd::Command;
    use clap::CommandFactory;
    use predicates::prelude::predicate;
    use tempfile::NamedTempFile;
    pub const BINARY_NAME: &str = "I";

    use super::commands::Cli;

    #[test]
    fn verify_the_cli() {
        let cli = Cli::command();
        cli.debug_assert();
    }

    #[test]
    fn generate_and_command_are_exclusive() {
        let file = NamedTempFile::new().unwrap();
        let mut cmd = Command::cargo_bin(BINARY_NAME).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("--generate")
            .arg("zsh")
            .arg("log")
            .assert()
            .failure()
            .stderr(predicate::str::contains("cannot be used with"));
    }
    #[test]
    fn did_start_for_and_until_are_exclusive() {
        let file = NamedTempFile::new().unwrap();
        let mut did = Command::cargo_bin(BINARY_NAME).unwrap();
        did.env("IXY_LOG", file.path())
            .arg("did")
            .arg("activity")
            .arg("--from")
            .arg("15:00")
            .arg("--for")
            .arg("3h")
            .arg("--until")
            .arg("16:00")
            .assert()
            .failure()
            .stderr(predicate::str::contains("cannot be used with"));
    }
}
