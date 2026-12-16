use std::collections::HashMap;
use std::{env, fs};
use std::error::Error;

fn read_file_content(file: &str) -> Result<String, Box<dyn Error>> {
    let content = fs::read_to_string(file)?;
    Ok(content)
}

fn count_words(file_content: &str) -> HashMap<String, i32>{
    let mut word_map = HashMap::new();

    for word in file_content.split_whitespace() {
        let word = word_map.entry(word
                                                .trim()
                                                .to_lowercase())
                                                .or_insert(0);
        *word += 1;
    }

    word_map
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut file_content = String::new();
    
    // Read file names.
    if args.len() > 1 {
        for file in args.iter().skip(1) {
            let mut content = read_file_content(file).unwrap(); // todo: Implement better error handling.
            content.push_str(" ");
            file_content.push_str(&content);
        }
    } else {
        println!("No files passed.");
    }

    println!("{file_content:?}");
    let map = count_words(&file_content);

    println!("{:?}", map);
}
