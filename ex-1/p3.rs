fn main() {
    let numbers = [10, 25, 30, 45, 50, 60, 75, 80, 90, 100];

    let mut largest = numbers[0];
    let mut smallest = numbers[0];

    let mut sum = 0;
    let mut even_count = 0;
    let mut odd_count = 0;

    // Find largest, smallest, sum, even and odd count
    for num in numbers {
        // Find largest number
        if num > largest {
            largest = num;
        }

        // Find smallest number
        if num < smallest {
            smallest = num;
        }

        // Calculate sum
        sum += num;

        // Count even and odd numbers
        if num % 2 == 0 {
            even_count += 1;
        } else {
            odd_count += 1;
        }
    }

    // Calculate average
    let average = sum as f64 / numbers.len() as f64;

    // Reverse the array
    let mut reversed = numbers;
    reversed.reverse();

    // Display results
    println!("Original Array: {:?}", numbers);
    println!("Largest Number: {}", largest);
    println!("Smallest Number: {}", smallest);
    println!("Sum: {}", sum);
    println!("Average: {:.2}", average);
    println!("Even Count: {}", even_count);
    println!("Odd Count: {}", odd_count);
    println!("Reversed Array: {:?}", reversed);
}