use assert_cmd::{assert::Assert, cargo::CargoError, Command};
use std::env::VarError;
use std::io::Write;
use tempfile::NamedTempFile;
use thiserror::Error;

pub const BINARY_NAME: &str = "I";
pub struct TestRunner {
    file: NamedTempFile,
}
#[derive(Error, Debug)]
pub enum TestError {
    #[error(transparent)]
    CargoError(#[from] CargoError),
    #[error(transparent)]
    VarError(#[from] VarError),
}

pub fn create_command() -> Result<Command, TestError> {
    let name = BINARY_NAME;
    let command = Command::cargo_bin(&name)?;
    return Ok(command);
}

fn extend_opt<'a, 'b>(
    command: &'a mut Command,
    name: &'b str,
    value: Option<&'b str>,
) -> &'a mut Command {
    match value {
        Some(value) => command.arg(name).arg(value),
        None => command,
    }
}
impl TestRunner {
    pub fn new() -> Self {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        Self { file }
    }
    pub fn start(&self, name: &str, since: Option<&str>) -> Result<Assert, CargoError> {
        let mut command = create_command().unwrap();
        let base = command.env("IXY_LOG", self.file.path()).arg("do").arg(name);
        match since {
            Some(since) => Ok(base.arg("--since").arg(since).assert()),
            None => Ok(base.assert()),
        }
    }
    pub fn log(&self, when: Option<&str>) -> Result<Assert, CargoError> {
        let mut command = create_command().unwrap();
        let base = command.env("IXY_LOG", self.file.path()).arg("log");
        match when {
            Some(when) => Ok(base.arg(when).assert()),
            None => Ok(base.assert()),
        }
    }
    pub fn summarize(&self, when: Option<&str>) -> Result<Assert, CargoError> {
        let mut command = create_command().unwrap();
        let base = command.env("IXY_LOG", self.file.path()).arg("summarize");
        match when {
            Some(when) => Ok(base.arg(when).assert()),
            None => Ok(base.assert()),
        }
    }

    pub fn status(&self) -> Result<Assert, CargoError> {
        let mut command = create_command().unwrap();
        let base = command.env("IXY_LOG", self.file.path()).arg("status");
        Ok(base.assert())
    }
    pub fn abort(&self) -> Result<Assert, CargoError> {
        let mut command = create_command().unwrap();
        let base = command.env("IXY_LOG", self.file.path()).arg("abort");
        Ok(base.assert())
    }
    pub fn end(&self, at: Option<&str>, ago: Option<&str>) -> Result<Assert, CargoError> {
        let mut command = create_command().unwrap();
        let base = command.env("IXY_LOG", self.file.path()).arg("end");
        let base = extend_opt(base, "--at", at);
        Ok(extend_opt(base, "--ago", ago).assert())
    }

    pub fn export(&self, format: &str, args: &[&str]) -> Result<Assert, CargoError> {
        let mut command = create_command().unwrap();
        let base = command
            .env("IXY_LOG", self.file.path())
            .arg("export")
            .arg(format);
        Ok(base.args(args).assert())
    }

    pub fn did(
        &self,
        name: &str,
        from: Option<&str>,
        until: Option<&str>,
        duration: Option<&str>,
    ) -> Result<Assert, CargoError> {
        let mut command = create_command().unwrap();
        let base = command
            .env("IXY_LOG", self.file.path())
            .arg("did")
            .arg(name);
        let base = extend_opt(base, "--from", from);
        let base = extend_opt(base, "--until", until);
        Ok(extend_opt(base, "--for", duration).assert())
    }
}
