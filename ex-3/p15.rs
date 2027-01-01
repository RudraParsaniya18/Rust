struct User {
    name: String,
    id: u32,
    email: String,
}

fn search_user(users: &[User], id: u32) -> Option<&User> {
    users.iter().find(|user| user.id == id)
}

fn print_search(users: &[User], id: u32) {
    match search_user(users, id) {
        Some(user) => {
            println!("User Found!");
            println!("ID: {}", user.id);
            println!("Name: {}", user.name);
            println!("Email: {}", user.email);
        }
        None => println!("User with ID {} does not exist.", id),
    }
} 

fn main(){
    let users = vec![
        User {
            name: String::from("rudra"),
            id: 1,
            email: String::from("rudra@mail.com"),
        },
        User {
            name: String::from("parth"),
            id: 2,
            email: String::from("parth@mail.com"),
        }
    ];

    
    print_search(&users, 2); // exists
    println!();
    print_search(&users, 10); // does not exist        
        


}