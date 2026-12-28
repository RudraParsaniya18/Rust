
use std::fmt::Debug;

// GENERICS:
// Generics allow us to write reusable code that works
// with different data types without duplicating code.

// 1. GENERIC FUNCTION
// <T> declares a generic type parameter.
// T can represent different data types.
// T: Debug means T must support debug printing using {:?}.

fn display<T: Debug>(value: T) {
    println!("Value: {:?}", value);
}


// 2. FUNCTION WITH TWO GENERIC TYPES
// <T, U> declares two generic type parameters.
// T and U can represent different data types.
// Here, name and age do not need to have the same type.

fn show_details<T: Debug, U: Debug>(name: T, age: U) {
    println!("Name: {:?}, Age: {:?}", name, age);
}


// 3. GENERIC STRUCT
// A generic struct can store different data types.
// Both x and y must have the SAME type T.

struct Point<T> {
    x: T,
    y: T,
}


// GENERIC STRUCT WITH DIFFERENT DATA TYPES
// T and U allow x and y to have DIFFERENT types.

struct Dot<T, U> {
    x: T,
    y: U,
}


// 4. GENERIC ENUM
// A generic enum can store different data types.
// Value(T) stores a value of type T.
// Empty represents the absence of a value.

enum Data<T> {
    Value(T),
    Empty,
}


// 5. GENERIC METHODS
// impl<T> implements methods for Point with any type T.
// &self borrows the current struct instance.

impl<T: Debug> Point<T> {
    fn display(&self) {
        println!("X: {:?}, Y: {:?}", self.x, self.y);
    }
}


fn main() {

    // GENERIC FUNCTION
    // Rust automatically identifies the data type.
    display(100);       // T = i32
    display("Rust");    // T = &str


    // FUNCTION WITH TWO GENERIC TYPES
    show_details("Rudra", 22); // T = &str, U = i32


    // GENERIC STRUCT
    let p1 = Point { x: 10, y: 20 };       // T = i32
    let p2 = Point { x: 10.5, y: 20.5 };   // T = f64

    println!("Point 1: {}, {}", p1.x, p1.y);
    println!("Point 2: {}, {}", p2.x, p2.y);

    // Calling generic method
    p1.display();
    p2.display();


    // GENERIC STRUCT WITH DIFFERENT TYPES
    let a1 = Dot { x: 10.5, y: 4 }; // T = f64, U = i32

    println!("Dot: {}, {}", a1.x, a1.y);


    // GENERIC ENUM
    let d1: Data<i32> = Data::Value(500);
    let d2: Data<i32> = Data::Empty;

    match d1 {
        Data::Value(value) => println!("Data: {}", value),
        Data::Empty => println!("No data"),
    }

    match d2 {
        Data::Value(value) => println!("Data: {}", value),
        Data::Empty => println!("No data"),
    }
}
