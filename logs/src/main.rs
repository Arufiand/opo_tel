use std::fs;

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
    let log_text = fs::read_to_string("data/logs.txt").expect("Something went wrong reading the file");
    let results = extract_errors(log_text.as_str());
    fs::write("data/results.txt", results.join("\n")).expect("Unable to write file");
}