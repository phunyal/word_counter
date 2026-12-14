use std::{env, fs};
use std::error::Error;

fn read_file_content(file: &str) -> Result<String, Box<dyn Error>> {
    let message = fs::read_to_string(file)?;
    Ok(message)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut file_content = String::new();
    
    // Read file names.
    if args.len() > 1 {
        for arg in args.iter().skip(1) {
            println!("{arg}");
            let content = read_file_content(arg).unwrap();
            file_content.push_str(&content.to_string());
        }
    } else {
        println!("No arguements passed.");
    }

    println!("{file_content:?}");

}
