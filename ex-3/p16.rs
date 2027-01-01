

fn calculate(a: f64, b: f64, operator: char) -> Result<f64, String> {
    match operator {
        '+' => Ok(a + b),
        '-' => Ok(a - b),
        '*' => Ok(a * b),
        '/' => {
            if b == 0.0     {
                Err("Error: Division by zero is not allowed.".into())
            } else {
                Ok(a / b)
            }
        }
        _ => Err("Error: Invalid operator. Please use +, -, *, or /.".into()),
    }
}

fn main() {
    println!("Enter calculation (example: 20 / 5):");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    // "20 / 5" becomes ["20", "/", "5"]
    let parts: Vec<&str> = input.split_whitespace().collect();

    if parts.len() != 3 {
        println!("Error: Use the format: number operator number");
        return;
    }

    let a: f64 = parts[0].parse().expect("Invalid first number");
    let operator: char = parts[1].parse().expect("Invalid operator");
    let b: f64 = parts[2].parse().expect("Invalid second number");

    match calculate(a, b, operator) {
        Ok(value) => println!("Result: {}", value),
        Err(message) => println!("Error: {}", message),
    }
}