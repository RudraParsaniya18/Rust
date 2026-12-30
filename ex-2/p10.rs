fn main() {

    let a = vec![10, 20, 30, 40, 50];
    let b = vec![30, 40, 50, 60, 70];

    // Vector to store common elements
    let mut common = Vec::new();

    // Iterate through first vector
    for num in &a {

        // Check if element exists in second vector
        if b.contains(num) {

            // Add common element
            common.push(*num);
        }
    }

    // Display results
    println!("First Vector: {:?}", a);
    println!("Second Vector: {:?}", b);
    println!("Common Elements: {:?}", common);
}