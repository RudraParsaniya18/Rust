use std::collections::HashMap;
use std::io;

fn main() {
    let mut input = String::new();

    println!("Enter a sentence:");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    // Convert sentence to lowercase
    let sentence = input.trim().to_lowercase();

    // Create an empty HashMap
    let mut word_count: HashMap<&str, i32> = HashMap::new();

    // Split sentence into words
    for word in sentence.split_whitespace() {

        // Get the word's count or insert 0 if it doesn't exist
        let count = word_count.entry(word).or_insert(0);

        // Increase the count
        *count += 1;
    }

    // Display word frequencies
    println!("\n----- Word Frequency -----");

    for (word, count) in &word_count {
        println!("{}: {}", word, count);
    }
}