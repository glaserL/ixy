use std::fs::File;
use std::io::Write;
use thiserror::Error;

use crate::core::Activity;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error(transparent)]
    IOError(#[from] std::io::Error),
    #[error(transparent)]
    ParseError(#[from] serde_json::Error),
}

pub fn write_content(content: Vec<Activity>) -> Result<(), StorageError> {
    let j = serde_json::to_vec(&content)?;
    let mut file = File::create(configpath())?;

    file.write_all(&j)?;
    Ok(())
}
fn read_content_inner(path: &str) -> Result<Vec<Activity>, StorageError> {
    let check = std::fs::exists(path)?;
    if !check {
        println!("Initialized empty file at {:}", path);
        std::fs::write(path, "[]")?;
    }
    let result = std::fs::read_to_string(path)?;
    let result: Vec<Activity> = serde_json::from_str(&result)?;
    return Ok(result);
}
pub fn read_content() -> Result<Vec<Activity>, StorageError> {
    let result = read_content_inner(&configpath());

    return result;
}
fn configpath() -> String {
    let ixy_path = std::env::var("IXY_LOG");
    match ixy_path {
        Ok(ixy_path) => return ixy_path,
        Err(_) => {
            let home: String = std::env::var("HOME").unwrap();
            let config_path: String = format!("{}/.time_sheet.json", home);
            return config_path;
        }
    }
}
#[cfg(test)]
mod tests {

    const SINGLE_ACTIVITY_LIST: &str = "[{\"name\":\"break\",\"start\":[2024,289,16,28,13,42928000,2,0,0],\"end\":[2024,289,16,28,16,805869000,2,0,0]}]";

    use tempfile::NamedTempFile;

    use crate::core::Activity;

    use super::*;

    #[test]
    fn file_with_data_is_parsed() {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(SINGLE_ACTIVITY_LIST.as_bytes()).unwrap();
        let data = read_content_inner(file.path().to_str().unwrap());
        assert!(data.is_ok(), "Data should be readable");
        assert_eq!(data.unwrap().len(), 1);
    }
    #[test]
    fn activity_can_be_parsed() {
        let raw = "{\"name\":\"break\",\"start\":[2024,289,16,28,13,42928000,2,0,0],\"end\":[2024,289,16,28,16,805869000,2,0,0]}";
        let activity: Result<Activity, serde_json::Error> = serde_json::from_str(&raw);

        assert!(activity.is_ok(), "Data should be readable");
        assert_eq!(activity.unwrap().name, "break");
    }

    #[test]
    fn empty_file_fails() -> std::result::Result<(), String> {
        let file = NamedTempFile::new().unwrap();
        let data = read_content_inner(file.path().to_str().unwrap());
        assert!(data.is_err(), "Empty file should fail");
        let error = data.err().unwrap();
        match error {
            StorageError::IOError(_) => {
                return Err(String::from("There should be no IO Error here."))
            }
            StorageError::ParseError(_) => return Ok(()),
        }
    }
    #[test]
    fn non_existant_file_results_in_empty_vector() {
        let file = NamedTempFile::new().unwrap();
        let path = file.path().to_owned();

        file.close().unwrap();
        let data = read_content_inner(path.to_str().unwrap());
        let empty_vec = Vec::new();
        assert!(data.is_ok(), "Data should be readable");
        assert_eq!(data.unwrap(), empty_vec);
    }
    #[test]
    fn file_with_bad_data_fail() -> std::result::Result<(), String> {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("This is pretty bad json to be honest".as_bytes())
            .unwrap();

        let data = read_content_inner(file.path().to_str().unwrap());

        assert!(data.is_err(), "Bad data should fail");
        let error = data.err().unwrap();
        match error {
            StorageError::IOError(_) => {
                return Err(String::from("There should be no IO Error here."))
            }
            StorageError::ParseError(_) => return Ok(()),
        }
    }
}
