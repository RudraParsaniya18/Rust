//Option<T> is a built-in enum in Rust used when a value may or may not exist.

// Option<String> because a user may or may not have a phone number
struct User {
    name: String,
    phone: Option<String>,
}

// Function that may or may not return a value
fn find_age(id: u32) -> Option<u32> {
    if id == 101 {
        Some(22)
    } else {
        None
    }
}

fn main() {
    // 1. Some and None
    let age: Option<i32> = Some(22);
    let salary: Option<i32> = None;

    println!("{:?}", age);
    println!("{:?}", salary);

    // 2. Extracting a value using match
    match age {
        Some(value) => println!("Age: {}", value),
        None => println!("Age not available"),
    }

    // 3. Checking whether a value exists
    println!("Age exists: {}", age.is_some());
    println!("Salary missing: {}", salary.is_none());

    // 4. Providing a default value
    let final_salary = salary.unwrap_or(0);
    println!("Salary: {}", final_salary);

    // 5. if let - when only Some is important
    let number = Some(100);

    if let Some(value) = number {
        println!("Number: {}", value);
    }

    // 6. Option returned from a function
    match find_age(101) {
        Some(value) => println!("Age found: {}", value),
        None => println!("User not found"),
    }

    // 7. Option inside a struct
    let user = User {
        name: String::from("Rahul"),
        phone: None,
    };

    println!("Name: {}", user.name);

    // as_deref() borrows the string as &str without moving it
    match user.phone.as_deref() {
        Some(phone) => println!("Phone: {}", phone),
        None => println!("Phone not provided"),
    }

    // 8. map() - modify the value if it exists
    let price = Some(100);
    let updated_price = price.map(|value| value + 50);

    println!("Updated price: {:?}", updated_price);
}