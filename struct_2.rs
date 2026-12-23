
struct User {
    name: String,
    age: u32,   
    last_name: String,
}

//impl stands for implementation,It is used to define methods and associated functions for a Struct.
impl User {

    // Associated function: creates a new user
    fn new(name: String, age: u32, last_name: String) -> User {
        User { name, age, last_name }
    }

    //Use &self when you only want to read Struct fields.
    fn display(&self) {
        println!("User: {}", self.name);
    }

    //Use &mut self when you want to modify Struct fields.
    fn update_age(&mut self, new_age: u32){
        self.age = new_age;
    }

    //Use self when a method should take ownership of the entire Struct instance.
    fn show_and_consume(self) {
        println!("User: {}", self.last_name);
    }
}

fn main() {

    // Create user using associated function
    let mut user1 = User::new(String::from("Rudra"), 22, String::from("Patel"));

    user1.display();
    user1.update_age(24);
    user1.show_and_consume();


    // user1 is still available
    println!("{}", user1.name);
    println!("{}", user1.age);
    // println!("{}", user1.name); // Error: ownership moved

}