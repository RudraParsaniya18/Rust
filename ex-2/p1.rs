// Function 1: Takes ownership of a String
fn take_ownership(name: String) {
    println!("Inside take_ownership(): {}", name);
}

// Function 2: Returns ownership of a String
fn return_ownership(name: String) -> String {
    println!("Inside return_ownership(): {}", name);

    name
}

// Function 3: Ownership through multiple function 
fn process_name(name: String) -> String {
    println!("Processing name: {}", name);

    name
}

fn make_uppercase(name: String) -> String {
    name.to_uppercase()
}

fn main() {

    // 1. MOVE
    println!("----- MOVE -----");

    let name1 = String::from("Rudra");

    let name2 = name1;

    println!("Name2: {}", name2);

    // name1 cannot be used here because ownership moved to name2.


    // 2. CLONE
    println!("\n----- CLONE -----");

    let original = String::from("Rust");

    let copied = original.clone();

    println!("Original: {}", original);
    println!("Copied: {}", copied);


    // 3. OWNERSHIP TRANSFER TO FUNCTION
    println!("\n----- OWNERSHIP TRANSFER -----");

    let username = String::from("Developer");

    take_ownership(username);

    // username cannot be used here because function took ownership.


    // 4. RETURN OWNERSHIP
    println!("\n----- RETURN OWNERSHIP -----");

    let city = String::from("Ahmedabad");

    let city = return_ownership(city);

    println!("Returned city: {}", city);


    // 5. OWNERSHIP THROUGH MULTIPLE FUNCTIONS
    println!("\n----- MULTIPLE FUNCTIONS -----");

    let language = String::from("Rust");

    let language = process_name(language);

    let language = make_uppercase(language);


    println!("Final language: {}", language);
}