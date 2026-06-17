use std::collections::HashMap;
use std::env;
use std::fs;
use std::process;

fn clean_word(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: wordcount <file> [--top N]");
        process::exit(1);
    }

    let file_path = &args[1];

    let mut top_n = 10;
    let mut i = 2;
    while i < args.len() {
        if args[i] == "--top" {
            if i + 1 < args.len() {
                top_n = args[i + 1].parse().unwrap_or(10);
            }
        }
        i += 1;
    }

    let contents = match fs::read_to_string(file_path) {
        Ok(text) => text,
        Err(_) => {
            eprintln!("Error: could not read file '{}'", file_path);
            process::exit(1);
        }
    };

    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in contents.split_whitespace() {
        let cleaned = clean_word(word);
        if !cleaned.is_empty() {
            *counts.entry(cleaned).or_insert(0) += 1;
        }
    }

    let mut freq_vec: Vec<(String, usize)> = counts.into_iter().collect();
    freq_vec.sort_by(|a, b| b.1.cmp(&a.1));

    for (word, count) in freq_vec.iter().take(top_n) {
        println!("{}: {}", word, count);
    }
}