#[derive(Debug)]

//An Enum (Enumeration) in Rust is a user-defined data type that allows a value to be one of several possible variants.
//when something can have multiple possible states, but only one state at a time, we can use an enum.
enum OrderStatus {
    Pending,
    Processing,
    Shipped,
    Delivered,
    Cancelled,
}

// Store order information.
struct Order {
    order_id: u32,
    product_name: String,
    status: OrderStatus,
}

impl Order {
    fn display(&self) {
        println!("Order ID: {}", self.order_id);
        println!("Product Name: {}", self.product_name);

        //A match checks which variant a value contains and executes the corresponding code.
        match &self.status {
            OrderStatus::Pending => {
                println!("Order is pending");
            }
            OrderStatus::Processing => {
                println!("Order is processing ");
            }
            OrderStatus::Shipped => {
                println!("Order is shipped");
            }
            OrderStatus::Delivered => {
                println!("Order is delivered");
            }
            OrderStatus::Cancelled => {
                println!("Order is cancelled");
            }
        }
    }

    fn status_message(&self){
        match &self.status {
            OrderStatus::Pending => {
                println!("Order is pending");
            }
            OrderStatus::Processing => {
                println!("Order is processing ");
            }
            OrderStatus::Shipped => {
                println!("Order is shipped");
            }
            OrderStatus::Delivered => {
                println!("Order is delivered");
            }
            OrderStatus::Cancelled => {
                println!("Order is cancelled");
            }
        }
    }

    fn update_status(&mut self, new_status: OrderStatus){
        self.status = new_status;
    }
}
fn main() {
    let order = Order {
        order_id: 1,
        product_name: "Laptop".into(),
        status: OrderStatus::Shipped,
    };
    order.display();
    order.status_message();
    order.update_status(OrderStatus::Delivered);
    order.display();
    order.status_message();
}

