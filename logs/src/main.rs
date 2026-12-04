use std::fs;
use std::io::{Error, ErrorKind};

fn extract_errors(text: &str) -> Vec<String>{
    let split_text = text.split("\n");
    let mut results = vec![];
    
    for line in split_text {
        if line.starts_with("ERROR") {
            results.push(line.to_string());
        }
    }
    
    results
}

fn read_config_file() -> Result<String, Error> {
    fs::read_to_string("data/logs.txt")
}

fn get_config() -> Result<String, Error> {
    let config = read_config_file()?;
    Ok(config)
}

fn main() -> Result<(), Error> {

    let log_text = get_config()?;
    let results = extract_errors(log_text.as_str());
    fs::write("data/results.txt", results.join("\n"))?;

    Ok(())
}