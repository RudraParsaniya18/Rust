use std::io;

// Addition
fn add(a: f64, b: f64) -> f64 {
    a + b
}

// Subtraction
fn subtract(a: f64, b: f64) -> f64 {
    a - b
}

// Multiplication
fn multiply(a: f64, b: f64) -> f64 {
    a * b
}

// Division
fn divide(a: f64, b: f64) -> f64 {
    a / b
}

// Remainder
fn remainder(a: f64, b: f64) -> f64 {
    a % b
}

fn main() {
    let mut input1 = String::new();
    let mut input2 = String::new();
    let mut operator = String::new();

    // Take first number
    println!("Enter first number:");
    io::stdin().read_line(&mut input1).expect("Input error");

    // Take second number
    println!("Enter second number:");
    io::stdin().read_line(&mut input2).expect("Input error");

    // Take operator
    println!("Enter operator (+, -, *, /, %):");
    io::stdin().read_line(&mut operator).expect("Input error");

    // Convert input into numbers
    let a: f64 = input1.trim().parse().expect("Invalid first number");
    let b: f64 = input2.trim().parse().expect("Invalid second number");

    // Remove whitespace from operator
    let operator = operator.trim();

    // Perform calculation
    let result = match operator {
        "+" => add(a, b),
        "-" => subtract(a, b),
        "*" => multiply(a, b),

        "/" => {
            if b == 0.0 {
                println!("Error: Cannot divide by zero");
                return;
            }
            divide(a, b)
        }

        "%" => {
            if b == 0.0 {
                println!("Error: Cannot calculate remainder with zero");
                return;
            }
            remainder(a, b)
        }

        _ => {
            println!("Invalid operator");
            return;
        }
    };

    println!("Result: {}", result);
}