use std::fs;

fn read_file(filename: &str) -> Result<String, std::io::Error> {
    // Read the file and return its contents or an error
    let contents = fs::read_to_string(filename)?;

    Ok(contents)
}

fn main() {
    let result = read_file("student.txt");

    match result {
        Ok(contents) => {
            println!("File contents:");
            println!("{}", contents);
        }

        Err(error) => {
            println!("Error reading file: {}", error);
        }
    }
}