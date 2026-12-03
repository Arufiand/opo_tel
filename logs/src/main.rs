use std::fs;
use std::io::Error;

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

fn main() {
    let mut error_logs = vec![];
    
    match fs::read_to_string("logs.txt") {
        Ok(contents) => { 
            error_logs = extract_errors(contents.as_str());
            match fs::write("error.txt",error_logs.join("\n")) {
                Ok(..) => println!("Log file written to error.txt"),
                Err(Error) => println!("Error writing to error.txt, {}", error_logs.join("\n")),
            } 
        }
        Err(error) => {
            println!("{:?}", error);
        }
    }

   
}