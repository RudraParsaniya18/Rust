fn main() {

    let numbers = vec![10, 20, 10, 30, 20, 40, 50, 30];

    // Vector to store unique numbers
    let mut unique_numbers = Vec::new();

    // Check every number
    for num in &numbers {

        // Check if number already exists
        if !unique_numbers.contains(num) {

            // Add number if it is not present
            unique_numbers.push(*num);
        }
    }

    // Display results
    println!("Original Vector: {:?}", numbers);

    println!("Vector without duplicates: {:?}", unique_numbers);
}   