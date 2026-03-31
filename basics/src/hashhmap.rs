use std::collections::HashMap;

fn main() {
    let mut users = HashMap::new();

    users.insert(String::from("meow"), 2);
    users.insert(String::from("rahul"), 46);

    let first_usre_age = users.get("bow bow"); // Option<>

    match first_usre_age {
        Some(age) => println!("age is {}", age),
        None => println!("User not found")
    }
}