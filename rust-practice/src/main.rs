fn main() {
    println!("Hello, world!");

    //VARIABLES
    let name = "rudra";
    let email = "rudra@mail.com";
    let age = 25;
    println!("Name: {}", name);
    println!("Email: {}", email);
    println!("Age: {}", age);

    //A variable declared with let is immutable by default.
    //Rust automatically identifies the data type in many situations. This is called type inference.

    //CONSTANTS
    const PI: f64 = 3.14156; 
    println!("PI: {}", PI);
    //Rust requires you to specify the data type when declaring a constant.

    //An immutable variable is a variable whose value cannot be changed after it has been assigned.
    //A mutable variable is a variable whose value can be changed after declaration.
    //Rust uses the mut keyword to make a variable mutable.

    //MUTABLE VARIABLES
    let mut age = 24;
    println!("Age: {}", age);
    age =26;
    println!("Age: {}", age);
    //A mutable variable can change its value, but it cannot change its declared data type.

    //Rust makes variables immutable by default to prevent accidental modifications, improve code safety and make programs easier to understand. We can use the mut keyword when modification is required.

    //SHADOWING
    let age = 25;
    println!("Age: {}", age);
    let age = 26; // This shadows the previous `age` variable
    println!("Age: {}", age);
    //shadowing means creating a new variable with the same name as an existing variable. we use let keyword to declare a new variable with the same name as an existing variable. The new variable shadows the previous variable, meaning that it takes precedence over the previous variable in the current scope. 
    //yes shadowing can change the data type of the variable.

    //INTEGER TYPES
    //Signed integers can store both positive and negative numbers.
    let signed_int: i32 = -10;
    println!("Signed integer: {}", signed_int);
    //Unsigned integers can only store positive numbers.
    let unsigned_int: u32 = 10;
    println!("Unsigned integer: {}", unsigned_int);

    //TYPE CONVERSION (Casting)
    let x: i32 = 5;
    let y: f64 = x as f64; // Convert i32 to f64
    println!("Converted value: {}", y);

    //ARRAYS
    let marks = [90, 80, 70, 60, 50]; //default immutable array, for mutable array use mut keyword before the array name.
    println!("Marks: {:?}", marks);
    println!("{}", marks[2]);
    println!("Total elements: {}", marks.len());
    //{:?} is used to print the complete array in debug format.
    let numbers = [10; 3]; // This creates an array of size 3, with all elements initialized to 10.
    println!("Numbers: {:?}", numbers);
    //Arrays in Rust have a fixed size, which means that once an array is created, its size cannot be changed.

    //TUPLES
    let person = ("rudra", 25, 4.56); 
    //tuples are immutable by default, for mutable tuple use mut keyword before the tuple name.
    println!("Person: {:?}", person);
    println!("Person: {}", person.1);

    //destructuring a tuple
    let (name, age, height) = person;
    println!("Name: {}, Age: {}, Height: {}", name, age, height);

    //SLICE
    let marks = [90, 80, 70, 60, 50];
    let slice = &marks[1..4]; // This creates a slice of the array
    println!("Slice: {:?}", slice);
    let name = "rudra";
    let slice = &name[0..3]; // This creates a slice of the string
    println!("Slice: {}", slice);
    //[start..end] includes the starting index but excludes the ending index.
}
