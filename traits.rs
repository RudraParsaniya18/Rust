//A trait defines shared behavior that different types can implement.
//A struct defines what data an object stores. A trait defines what behavior a type supports.

trait Animal {
    fn sound(&self);

    // Default implementation
    fn eat(&self) {
        println!("Animal is eating");
    }
}

struct Dog;
struct Cat;

// Implement Animal for Dog
impl Animal for Dog {
    fn sound(&self) {
        println!("Dog barks");
    }
}

// Implement Animal for Cat
impl Animal for Cat {
    fn sound(&self) {
        println!("Cat meows");
    }
    // Override the default method
    fn eat(&self) {
        println!("Cat is eating");
    }
}

fn main() {
    let dog = Dog;
    let cat = Cat;

    dog.sound();
    dog.eat();
    cat.sound();
    cat.eat();
}