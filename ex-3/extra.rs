use std::io;

fn validate_marks(input: string) -> Result<f64, String> {
    let marks: f64 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => return Err("Invalid input. Please enter a valid number.".to_string()),
    };

    if marks < 0.0 || marks > 100.0 {
        return Err("Marks should be between 0 and 100.".to_string());
    }

    Ok(marks)
    
}
fn main(){
    let mut input = String::new();
    println!("enter student marks");
    io::stdin().read_line(&mut input).expect("failed to read input");

    let result = validate_marks(input);
}