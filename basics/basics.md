# Why rust? Isn't node enough?
1. Ensures Type Safety
2. Systems language = intended to be used but not restricted to do lower level things/
3. Generally Faster - spits out an optimised binary and does a lot of static analysis at compile time
4. Concurrency
5. Memory safe - concept of owners, borrowing and lifetimes

Rust doesn't hide complexity from developers it offers them right tools to manage all the complexities

----
Signed and Unsigned Integer
```rust
fn main() {
    let x: i8 = 5
}
```

You cannot explicitly mutate variable unless mentioned.
Compier doesn't give error in runtime.

## Rust Datatype

Strings can change its length at runtime.

## Conditionals, loops... 

# Memory Management in Rust
1. Garbage collector - java
2. Manual - pointers - C

Rust has its own ownership model for memory management making it extremely safe to memory errors

Not having a garbage collector is one of the key reasons rust is so fast. It achieves this using the
1. Mutability
2. Heap and stack
3. Ownership mode
4. Borrowing and references
5. Lifetimes

# 1. Mutability
Immutable variables represent variables whose value cant be changed once assigned 

By default, all variables in Rust are immutable because
1. Immutable data is inherently thread-safe because if no thread can alter the data, then no synchronization is needed when data is accessed concurrently.
2. Knowing that certain data will not change allows the compiler to optimize code better.

# 2. Stack Vs Heap
Rust has clear rules about stack and heap data management:
- **Stack:** Fast allocation and deallocation. Rust uses the stack for most primitive data types and for data where the size is known at compile time.
- **Heap:** Used for data that can grow at runtime, such as vectors or strings.

# 3. Ownership
A set of rules that govern how a Rust program manages memory. All programs have to manage the way they use a computer's memory while running. 
Some languages have garbage collection that regularly looks for no-longer-used memory as the program runs; in other languages, the programmer must explicitly allocate and free the memory. Rust uses a a third approach: memory is managed through a system of ownership with a set of rules that the compiler checks. If any of the rules are violated, the programs and no complete, the program won't compile.
None of the features of ownership will slow down your program while it's running. 
Realistically, it was made for things which are stored in heap.

### Example 1: Passing stack Variables inside functions
```rust
fn main() {
    let x = 1; // created on stack, owner is main fn
    let y = 1; // created on stack, owner is main fn
    println!("{}", sum(x, y));
    println!("Hello World!");
}

fn sum(a: i32, b: i32) -> i32 {
    let c = a+b;  // owner of c, a, b is the function sum
    return c;
}
```

This might sound trivial since if the function is popped of the stack, all variables go away with it, but check the next example.

### Example 2: Scoping variables in the same fn
```rust
fn main() {
    let x = 1; // created on stack
    {
        let y = 3; // created on stack
    }
    println!("{}", y) // throws error
}
```

## Heap Variables
They always want to have a `single` owner, and if their owner goes out of scope, the get deallocated. 
Any time the owner of a `heap variable` goes out of scope, the value is de-allocated from the heap.

```rust
let s1 = String::from("hello");
let s2 = s1;
```
So, for other languages, s2 makes a copy of s1 and stores. But not here, it points to the same object in the heap as s1.
So s2 and s1 points towards the same object. This is one of the main causes of dangling pointers. because what if s2 deletes itself and the object. s1 remains by itself dangling.
Thus, Rust deals with this by, deleting the variable only. For above when you s2 = s1. The s1 variable deletes itself.

### Example: Passings strings to functions as args
```rust
fn main() {
    let my_string = String::from("hello");
    takes_ownership(my_string);  // .clone() will remove the error because it will make a copy
    println!("{}", my_string); // This line would cause a compile error because ownership has been moved
}

fn takes_ownership(some_string: String) {
    println!("{}", some_string); // some_string now owns the data
}

```
But what if you want to pass the same string over to the function? You don't want to clone it, and you want to return back ownership to the original function?

You can either do the following -
```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = takes_ownership(s1);
    println("{}", s2)
}
fn take_and_give(some_string: String) -> String {
    println!("{}", some_string);
    return some_string; // You give back the ownership.
}
#

// Or you can you make s1 mutable
let mut s1 = String::from("hwllo"); 
```

# 4. Borrowing
You can transfer ownership of variables to fns. By passing a reference to the string to the function `take_ownership`, the ownership of the string remains with the original variable, in the `main` function. This allows you to use `my_string` again after the function call.
```rust
fn main() {
    let my_string = String::from("Hello, Rust!");  // Pass a reference to my_string
    takes_ownership(&my_string);  // This is valid because ownership was not transferred
    println!("{}", my_string);
}
fn take_ownership(some_string: String) -> String {
    println!("{}", some_string);  // some_string is borrowed and not moved
}
```
## Mutable references 
What if you want a function to `update` the value of a variable?
```rust
fn main() {
    let mut s1 = String::from("Hello");
    update_word(&mut s1);
    println!("{}", s1);
}

fn update_word(word: &mut String) {
    word.push_str("World");
}
```
Try having more than one mutable reference at the same time -
```rust
fn main() {
    let mut s1 = String::from("hello");
    let s2 = &mut s1;
    update_word(&mut s1);
    println!("{}", s1);
    println!("{}", s2);
}

fn update_word(word: &mut String) {
    word.push_str("World");
}
// This will give error as it cannot borrow s1 as mutable more than once at a time

```

#### Rules of Borrowing
- There can be many `immutable references` at the same time. 
- There can be only one `mutable reference` at a time
- If there is a `mutable reference`, you can't have another immutablle reference either

# Structs
Structs in rust let you structure data together. 
```rust 
struct User {
    active: bool,
    username: String
}

let user1 = User {
    active: true,
    username: String::from("ninja")
};
print!("{}", user1.username);
```

You can also `implement structs`, which means you can attach functions to instances of structs.

# Enums
Enums in rust are similar to enums in Typescript. They allow you to define a type by enumerating its possible variants.

```rust
enum Direction {
    North, 
    East, 
    South,
    West,b 
}

let my_direction = Direction::North;
```

# Pattern Matching

```rust
// Define an enum called Shape
enum Shape {
    Circle(f64),  // Variant with associated data (radius)
    Square(f64),  // Variant with associated data (side length)
    Rectangle(f64, f64),  // Variant with associated data (width, height)
}

// Function to calculate area based on the shape
fn calculate_area(shape: Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Square(side_length) => side_length * side_length,
        Shape::Rectangle(width, height) => width * height,
    }
}

fn main() {
    // Create instances of different shapes
    let circle = Shape::Circle(5.0);
    let square = Shape::Square(4.0);
    let rectangle = Shape::Rectangle(3.0, 6.0);

    // Calculate and print the areas
    println!("Area of circle: {}", calculate_area(circle));
    println!("Area of square: {}", calculate_area(square));
    println!("Area of rectangle: {}", calculate_area(rectangle));
}
```

# Error Handling
The way rust does error handling is slightly different
## Result Enum
```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

```rust
use std::fs;

fn main() {
    let greeting_file_result = fs::read_to_string("hello.txt");

    match greeting_file_result {
        Ok(file_content) => {
            println!("File read successfully: {:?}", file_content);
        },
        Err(error) => {
            println!("Failed to read file: {:?}", error);
        }
    }
}
```

### Unwraps
Incase you are ok with runtime error, crashing the process while it runs if an error happens. The one can `unwrap` a `result`.
```rust
use std::fs;

fn main() {
    let greeting_final_result = fs::read_to_string("hello.txxt");
    print!("{}", greeting_final_result.unwrap());
}

```

# Option Enum
Introduced to handle the concept of nullability in a safe and expressive way.
```rust
pub enum Option<T> {
    None, 
    Some(T),
}

// If you ever have a functino that shoul return an `Option`instead
```rust
fn find_first_a(s: String) -> Option(i32) {
    for(index, chaacaters(in s.chars.enumerate())) {
        if character == 'a' {
            return Some(index as i32);
        }
    }
    return None;
}

fn main() {
    let my_string = String::from("raman");
    match find_first_a(my_string) {
        Some(index) => println!("The letter 'a' is found at index: {}", index);
        None => println("The letter 'a' is not found in the string");
    }
}

```






















