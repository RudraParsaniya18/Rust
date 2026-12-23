//A Struct (Structure) is used to group multiple related values having different into one custom data type.
//Define a struct named User
struct User {
    name: String,
    age: u32,
    email: String,
}

//tuple struct
struct color(u8, u8, u8);

fn main() {
    let user1 = User {
        name: String::from("Rudra"),
        age: 22,
        email: String::from("rudra@example.com"),
    };
    //User is a struct type
    //User1 is an intance of that type
    //struct instance are immutable by default, but we can make them mutable by using the mut keyword.

    println!("{}", user1.name);
    println!("{}", user1.age);
    println!("{}", user1.email);
    //accessing struct fields using dot notation

    //mutablre struct instance
    //In Rust, you cannot make only one field mutable. Mutability applies to the entire instance.
    let mut user2 = User {
        name: String::from("John"),
        age: 30,
        email: String::from("john@mail.com"),
    };
    user2.age = 31; // Modifying the age field of user2
    println!("Updated age: {}", user2.age);


    //if user have some fields similar 
    let user3 = User{
        name: String::from("roy"),
        ..user1 //copy the rest of the fields values of user1
    };
    println!("Name: {}", user3.ame);
    println!("Age: {}", user3.ge);
    println!("City: {}", user3.ity);

    //tuple struct 
    //struct with unnamed field 
    let red = Color(255, 0, 0);

    println!("{}", red.0);
    println!("{}", red.1);
    println!("{}", red.2);
}