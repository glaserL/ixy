pub mod commands;
pub mod format;
mod parse;
pub mod views;

pub mod err {
    use clap::{
        error::{ContextKind, ContextValue, ErrorKind},
        CommandFactory,
    };

    use crate::{actions::IxyError, core::ActivityError, export::ExportError, io::StorageError};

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
        };
        clap_err
    }

    pub fn display_error(err: IxyError) -> clap::error::Error {
        println!("{:}", err);
        match err {
            IxyError::StorageError(err) => handle_storage_error(err),
            IxyError::ActivityError(err) => handle_acitivity_error(err),
            IxyError::ExportError(err) => handle_export_error(err),
        }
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
    use std::assert_matches;

    use clap::{CommandFactory, Parser};

    use super::commands::Cli;

    #[test]
    fn verify_the_cli() {
        let cli = Cli::command();
        cli.debug_assert();
    }

    #[test]
    fn did_start_for_and_until_are_exclusive() {
        let sth = Cli::try_parse_from(vec![
            "did", "activity", "--from", "15:00", "--for", "3h", "--until", "16:00",
        ]);
        // FIXME: This should actually check for InvalidArgument?
        assert_matches!(sth, Err(ClapError));
    }
}
