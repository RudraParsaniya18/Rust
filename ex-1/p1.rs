use std::io;

fn main(){
    let mut marks = [0.0;5];

    for i in 0..5{
        let mut input = String::new();
        println!("enter the marks of subject {} ",i+1);
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        marks[i] = input.trim().parse().expect("Enter valid marks");

    }
    let total = calculate_total(&marks);
    let percentage = calculate_percentage(total);
    let grade = calculate_grade(percentage);
    
    println!("total marks: {}", total);
    println!("percentage: {}", percentage);
    println!("grade: {}", grade);

    if percentage >= 40.0 {
        println!("Pass");
    }
    else{
        println!("Fail");
    }

}

fn calculate_total(marks: &[f64; 5]) -> f64{
    let mut total = 0.0;
    for mark in marks{
        total += mark;
    }
    total
}

fn calculate_percentage(total:f64) -> f64{
    total/5.0
}

fn calculate_grade(percentage: f64) -> &'static str {
    if percentage >= 90.0 {
        "A"
    } else if percentage >= 75.0 {
        "B"
    } else if percentage >= 60.0 {
        "C"
    } else if percentage >= 40.0 {
        "D"
    } else {
        "F"
    }
}