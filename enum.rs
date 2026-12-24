#[derive(Debug)]


//An Enum (Enumeration) in Rust is a user-defined data type that allows a value to be one of several possible variants.
//when something can have multiple possible states, but only one state at a time, we can use an enum.
enum OrderStatus {
    Pending,
    Shipped,
    Delivered,
}

enum Message {
    Quit,                       // No data, no data type
    Move { x: i32, y: i32 },   // Named fields, with data types
    Write(String),             // Only data type
    ChangeColor(i32, i32, i32), // Multiple values
}



fn main() {
    let status = OrderStatus::Shipped;


    //A match checks which variant a value contains and executes the corresponding code.
    match status {
        OrderStatus::Pending => {
            println!("Order is pending");
        }
        OrderStatus::Shipped => {
            println!("Order is shipped");
        }
        OrderStatus::Delivered => {
            println!("Order is delivered");
        }
    }
}