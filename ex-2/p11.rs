fn display_student(students: &[String]){
    println!("\n Student List ");
    for(index, student) in students.iter().enumerate(){
        println!("{}. {}", index+1, student);
    }
    //- iter() visits each student.
    //- enumerate() provides both the index and the student.
}

fn add_student(students: &mut Vec<String>, name: String){
    students.push(name);
}

fn remove_student(student: &mut Vec<String>, &str){
    //find the position of the student
    if let Some(index) = students.iter().position(|student| student == name) {
        students.remove(index);
        println!("removed successfully: {}", name);
    }
    else{
        println!("user not exist");
    }
}


fn search_student(students: &[String], name: &str) -> bool {
    // Check whether the student exists.
    students.iter().any(|student| student == name)
}


fn main(){
    let mut students = vec![
        String::from("Rudra"),
        String::from("Peter"),
        String::from("Chris")
    ];
    display_student(&students);

    add_student(&mut students, String::from("Priya"));

    remove_student(&mut students, "Priya");

    if search_student(&students, "Amit") {
        println!("\nAmit is found.");
    } else {
        println!("\nAmit is not found.");
    }

}