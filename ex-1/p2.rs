use std::io;

fn main(){
    let mut value = String::new();
    println!("enter the value:");
    io::stdin()
        .read_line(&mut value)
        .expect("failed to read value");

    let value: u32 = value.trim().parse().expect("Please enter a valid number");

    //positive, negative or zero
    if value > 0{
        println!("value is positive");
    }
    else if value < 0{
        println!("value is negative");
    }
    else{
        println!("value is zero");
    }


    //odd or even
    if value%2 == 0{
        println!("value is even");
    }
    else{
        println!("value is odd");
    }

    //multiplication
    for i in 1..=10{
        println!("{} x {} = {}",value , i, value * i);
    }

    // 4. Calculate sum from 1 to value
    if value >= 1 {
        let mut sum = 0;

        for i in 1..=value {
            sum += i;
        }

        println!("\nSum from 1 to {} = {}", value, sum);
    } else {
        println!("\nSum calculation skipped (value must be positive)");
    }

    // 5. Prime or not 
    if number <= 1 {
        println!("Not a prime number");
    } else {
        let mut is_prime = true;

        for i in 2..number {
            if number % i == 0 {
                is_prime = false;
                break;
            }
        }

        if is_prime {
            println!("Prime number");
        } else {
            println!("Not a prime number");
        }
    }


}
