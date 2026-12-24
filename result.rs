//main difference of result from option is that option dosen't carry an error reason whereas result carry an error reason 
/* enum Result<T, E> {
    Ok(T),
    Err(E),
} 
*/
fn check_age(age: i32) -> Result<i32, String> {

    if age >= 18 {
        Ok(age)
    } else {
        Err(String::from("Not eligible"))
    }
}

fn main() {

    let result = check_age(20);

    match result {
        Ok(age) => println!("Eligible! Age: {}", age),
        Err(error) => println!("Error: {}", error),
    }
}

/*
1. Ok(value) – Returns successful data.
2. Err(error) – Returns an error.
3. match – Handles both success and failure.
*/