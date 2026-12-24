use std::vec;
use std::collections::HashMap;


fn main() {

    //OWNERSHIP 



    // 1. OWNERSHIP
    let name = String::from("Rudra");    // name owns the String
    println!("Owner: {}", name);

    // 2. MOVE
    let name2 = name;
    // Ownership moves from name to name2
    // println!("{}", name); // Error: name is no longer valid
    println!("Moved value: {}", name2);

    // 3. COPY
    let age = 22;
    let age2 = age;

    // Integers implement Copy, so both variables remain valid
    println!("Age: {}", age);
    println!("Copied age: {}", age2);

    // 4. IMMUTABLE BORROWING
    let city = String::from("Ahmedabad");
    // Pass a reference without transferring ownership
    display_city(&city);
    //& means we are borrowing the value rather than taking ownership of it.
    // Original variable is still usable
    println!("Original city: {}", city);

    // 5. MUTABLE BORROWING
    let mut company = String::from("Company");
    // Pass a mutable reference to modify the original value
    update_company(&mut company);
    println!("Updated company: {}", company);

    // 6. MULTIPLE IMMUTABLE REFERENCES
    let language = String::from("Rust");
    let ref1 = &language;
    let ref2 = &language;

    // Multiple immutable references are allowed
    println!("References: {} and {}", ref1, ref2);

    // 7. ONE MUTABLE REFERENCE
    let mut number = 10;
    let ref3 = &mut number;
    *ref3 = 20; // Dereference and update the original value
    println!("Updated number: {}", number);

    // 8. BORROWING IN FUNCTIONS
    let message = String::from("Hello Rust");
    print_message(&message);

    // Ownership remains with message
    println!("Message again: {}", message);




    //SLICE

    //A slice is a reference to a part of a collection rather than the entire collection.
    let number = [1, 2, 3, 4, 5];
    let slice_arr = &number[1..4]; // Slice from index 1 to 3 (exclusive)
    println!("Slice: {:?}", slice_arr);

    let string = String::from("hello world");
    let slice_str = &string[0..5]; // Slice from index 0 to 4 (exclusive)
    println!("String slice: {}", slice_str);



    //VECTOR

    //A Vector is a collection that stores multiple values of the same data type.
    //similar to arrays but with dynamic size.
    let vec = vec![1, 2, 3, 4, 5];
    println!("Vector: {:?}", vec);
    let mut vec2 = vec![10, 20, 30];
    vec2.push(40); // Adding an element to the vector
    vec2[1] = 25; // Modifying an element in the vector
    vec2.pop(); // Removing the last element from the vector
    println!("Elements : {:?}", vec2.get(1)); // Accessing an element by index
    println!("Vector length: {}", vec2.len()); // Getting the length of the vector
    println!("conatains 30: {}", vec2.contains(&30)); // Checking if the vector contains a specific valuex``



    //STRING and &str

    //String is a growable, heap-allocated data structure that represents a sequence of UTF-8 encoded characters.
    let mut my_string = String::from("Hello");
    my_string.push_str(" World"); // Appending to the string
    my_string.push('!'); // Adding a single character
    print!("length: {}", my_string.len()); // Getting the length of the string
    print!("is empty: {}", my_string.is_empty()); // Checking if the string is empty
    print!("contains 'World': {}", my_string.contains("World")); // Checking if the string contains a substring
    let updated_string = my_string.replace("World", "Rust"); // Replacing a substring
    print!("updated string: {}", updated_string);
    print!("trimmed string: {}", updated_string.trim()); // Trimming whitespace from the string

    //&str is a string slice, which is a reference to a portion of a string. It is immutable and does not own the data it points to.
    let my_str= "Hello Rust"; // &str literal
    print!("&str literal: {}", my_str);
    //main difference between String and &str is that String is owned and mutable, while &str is borrowed and immutable.

    
    //HASHMAP
    let mut users = HashMap::new();

    users.insert(101, "Rudra");
    users.insert(102, "Rahul");
    users.insert(103, "Aman");

    //iterating value using for loop
    for (id, name) in &users {
        println!("ID: {}, Name: {}", id, name);
    }
    //access a value using key   
    let user = users.get(&101);
    println!("{:?}", user);
    // Updating existing value
    users.insert(101, "Rahul");
    //remove an value
    users.remove(&101);
}


// Function accepts an immutable reference
fn display_city(city: &String) {
    println!("City: {}", city);
}


// Function accepts a mutable reference
fn update_company(company: &mut String) {
    company.push_str(" Rust Team");
}


// Function borrows a String without taking ownership
fn print_message(msg: &String) {
    println!("Message: {}", msg);
}
