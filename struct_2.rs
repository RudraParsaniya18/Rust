struct User {
    name: String,
}

impl User {
    fn display(&self) {
        println!("User: {}", self.name);
    }
}

fn main() {
    let user1 = User {
        name: String::from("Rudra"),
    };

    user1.display();

    // user1 is still available
    println!("{}", user1.name);
}