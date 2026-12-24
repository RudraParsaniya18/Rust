//Pattern matching means checking a value against different patterns and executing code when a matching pattern is found.
//we already gone through match with enum 

fn main() {
    let number = 12;

    match number {
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("Three"),
        4 | 5 => println!("Number is 4 or 5"),  //combine multiple values using |
        6..=12 => println!("somewhere between this"), //match a range of values.
        _ => println!("Other number"), // _ is a wildcard pattern that matches anything. 
    }

    //if let
    //Sometimes you only want to check one particular variant. 

    let age: Option<i32> = Some(22);

    if let Some(value) = age {
        println!("Age: {}", value);
    }

    //while let
    //Use while let when you want to execute a block repeatedly as long as a pattern matches.
    let mut numbers = vec![10, 20, 30];

    while let Some(value) = numbers.pop() {
        println!("{}", value);
    }

    println!("Loop finished");
}