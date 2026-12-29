use std::io

fn main(){
    let mut input = String::new();
    println!("enter the string");
    io::stdin().read_line(&mut input).expect("failed")
    let text = input.trim().to_lowercase();

    let char_count = text.chars().count();
    let mut vowels = 0;
    let mut consonant = 0;

    for ch in text.chars(){
        if ch.is_ascii_alphabetic() {
            if "aeiou".contains(ch) {
                vowels += 1;
            } else {
                consonants += 1;
            }
    }

    let reversed: String = text.chars().rev().collect();
    
    let is_pallindrome = text == reversed;

    let word_count = text.split_whitespace().count();


    println!("\n----- String Analysis -----");
    println!("Original String: {}", text);
    println!("Total Characters: {}", char_count);
    println!("Vowels: {}", vowels);
    println!("Consonants: {}", consonants);
    println!("Reversed String: {}", reversed);
    println!("Palindrome: {}", is_palindrome);
    println!("Total Words: {}", word_count);
}