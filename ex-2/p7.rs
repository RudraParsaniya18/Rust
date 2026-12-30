fn display_name(name: &String) {
    println!("Name: {}", name);
}

fn update_name(surname: &mut String) {
    surname.push_str(" Patel");
}

fn main() {

    //immutable borrowing 
    let name = String::from("Rudra");

    let ref1 = &name;
    let ref2 = &name;

    display_name(&name);

    println!("{}", ref1);
    println!("{}", ref2);


    //mutable borrowing
    let mut surname = String::from("Rudra");

    update_name(&mut surname);

    println!("{}", surname);
}