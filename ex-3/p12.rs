
struct Employee {
    id: u32,
    name: String,
    salary: f64,
    department: String,
}

impl Employee {
    // Display employee details.
    fn display(&self) {
        println!("\n----- Employee Details -----");
        println!("ID: {}", self.id);
        println!("Name: {}", self.name);
        println!("Salary: {}", self.salary);
        println!("Department: {}", self.department);
    }

    // Increase employee salary.
    // &mut self allows us to modify the employee.
    fn increase_salary(&mut self, amount: f64) {
        self.salary += amount;
    }

    // Change employee department.
    fn change_department(&mut self, new_department: String) {
        self.department = new_department;
    }

    // Check whether salary is above a given amount.
    fn is_salary_above(&self, amount: f64) -> bool {
        self.salary > amount
    }
}

fn main() {
    // Create employee objects.
    let mut employee1 = Employee {
        id: 101,
        name: String::from("Rudra"),
        salary: 30000.0,
        department: String::from("Backend"),
    };

    let employee2 = Employee {
        id: 102,
        name: String::from("Amit"),
        salary: 25000.0,
        department: String::from("Frontend"),
    };

    // Display employee details.
    employee1.display();
    employee2.display();

    // Increase salary.
    employee1.increase_salary(5000.0);

    // Change department.
    employee1.change_department(String::from("Rust Backend"));

    // Check salary.
    if employee1.is_salary_above(30000.0) {
        println!("\nRudra's salary is above 30000.");
    } else {
        println!("\nRudra's salary is not above 30000.");
    }

    // Display updated employee details.
    employee1.display();
}
