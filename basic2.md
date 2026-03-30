# Collections

The data these collections point to is stored on the heap.

# 1. Vectors

Vector allow yuo to store more than one value in a single data structure that puts all the values next to each other in the memory.

You can also explicity give vector type using generics `<i32>`

```rust
fn main() {
    let mut vec = Vec::new();
    vec.push(1);
    vec.push(3);
    vec.push(43);
    println!("{:?}", vec)
}
```

---

# 2. Hashmaps

Storing a key value pair in rust.

```rust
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
```

---

# 3. Iterators

The iterator pattern allows you to perform some task on a sequence of items in turn. An iterator is responsible for the logic of iterating over each item and determining when the sequence has finished. When you use iterators, you don't have to reimplement that logic yourself.

In Rust, iterators are **lazy**, meaning they have no effect until you call methods that consume the iterator to use it up. For example, the code in LIsting creates an iterator over the items in the vector `v1` by calling the `iter` method defined on `Vec<T>`. This code by itself doesn't do anything useful.

```rust
let v1 = vec![1, 2, 4];

let v1_iter = v1.iter();
```

The `iter()` method in Rust provides a way to iterate over the elements of a collection by borrowing them.
You can't mutate the variables since we have an immutable reference to the internal elements.

```rust
fn main() {
    let nums = vec![1, 2, 4];
    let iter = nums.iter()

    for value in iter {
        println!("{}", value);
    }
}
```

If you want to call these iters mutably, just call `.iter_mut()`

```rust
fn main() {
    let nums = vec![1, 2, 5, 21];
    let mut iter = nums.iter();

    while let Some(val) == iter.next() {
        println!("{}", val);
    }
}
// Iter.next returns an Option object. Where if the object exists then it will continue, if doesn't then it stops.
```

The IntoIterator `.into_iter()` trait is used to convert a collection into an iterator that takes owvership of the collections.

Useful when

1. You no longer need the original collection
2. When you need to squeeze performance benefits by transferring ownership (avoiding references)

### Which Iterator to choose

#### Iter

If you want immutabe references to the inner variables and don't want to transfer ownership

#### IterMut

If you want mutable references to the inner variables and don't want to transfer ownership

#### IterInto

If you want to move the variable into the iterator and don't want to use it afterwards

## Consuming adapters

Methods that call next are call consuming adaptors, because calling them uses us the iterator.

## Iterator Adaptor

Iterator adaptors are methods defined on the iterator trait that don't consume the iterator. Instead, they produce different iterators by changing some aspect of the original iterator.

```rust
fn main() {
    let v1: Vec<i32> = vec![1, 2, 4];
    let iter = v1.iter();
    let iter2 = iter.map(|x| x+1);
    for x in iter2 {
        println!("{}", x);
    }
}
```

```rust
fn main() {
    let v1 = vec![325, 53, 56];
    let v1_iter = v1.iter();

    let v1_iter2 = v1_iter.filter(|x| *x % 2 == 0);

    for i in v1_iter2 {
        println!("{}", i);
    }

    println!("{:?}", v1);
}
```

Write the logic to first filter all odd values then double each value and create a new vector.

```rust
fn filter_and_map(v: Vec<i32>) -> Vec<i32> {
    let new_iter = v.iter().filter(|x| *x % 2 == 1).map(|x| x + 1);
    let new_vec: Vec<i32> = new_iter.collect();
    return new_vec;
}

fn main() {
    let v2: Vec<i32> = vec![1, 2, 3,];
    let ans = filter_and_map(v2);
    println!("{:?}", ans);
}
```

### Iterators in Hashmaps

```rust
use std::collections::HashMap;

fn main() {
    // Create a HashMap and populate it with some key-value pairs
    let mut scores = hashMap::new();
    scores.insert("Alice", 50);
    scores.insert("Alice", 50);
    scores.insert("Alice", 50);

    // Example 1: Iterating over references to key-value pairs
    println!("Iterating over key-value pairs");
    for(key, value) in scores.iter() {
        println!("{}: P{}", key, value);
    }

    // Example 2: Iterating over mutable references to key-value pairs
    println("\nIterating over mutable key-value pairs:");
    for(k, v) in scores.iter_mut() {
        *value += 10;
        println!("{}: {}", k, v);
    }
}
```

---

# Strings vs slices

The String type, which is provided by Rust's standard library rather than coded into the core language, is a growable, mutable, owned, UTF-8 encoded string type. When Rustaceans refer to "strings" in Rust, they might be referring to either the String or the string slice `&str` types, not just one of those types.

_Slices_ let you reference a contiguous sequence of elements in a `collection` rather than the whole collection. A slice is a kind of reference, so it does not have the ownership.

```rust
fn main() {
    let mut word = String::from("Hello World");
    let word12 = find_first_word(&word);
    println!("{}", word12);
}

fn find_first_wrod(word: &String) -> &str {
    let index = 0;
    for (_, i) in word.chars().enumerate() {
        if i == ' ' {
            break
        }
        index = index + 1;
    }
    return &word[0..index]
}
```

## Slices

3 types of commonly used strings (there are actually more)

```rust
fn main() {
    let name = String::from("hellow world"); // String type
    let string_slice = &name; // Has a 'view' into the original string/ is a reference
    let string_literal = "hello"; // literal is also an &str but it points directly to an addrerss in the binary
}
```

# Generics

```rust
fn main() {
    let bigger = largest(1, 2);
    let bigger_char = largest('a', 'b');
    println!("{}", bigger);
    println!("{}", bigger_char);
}

fn largest<T: std::cmp::PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}
```

---

# Traits

A Trait defines the functionality a particular type has and can share with other types. we can use traits to define shared behavior in an abstract way. We can use _trait bounds_ to specify that a generic type can be any type that has certain behavior.

Similar to abstract classes in Java.

```rust
pub trait Summary {
    fn summarize(&self) -> String {
        println!("summarizing");
    }
}

struct User {
    name: String,
    age: u32
}

impl Summary for User {
    // overriding summarize function
    fn summarize(&self) -> String {
        return format!("User {} is {} years old", self.name, self.age)
    }
}

fn main() {
    let user = User {
        name: String::from("meow"),
        age: 23,
    }
    notify(user);
}

fn notify(u: impl Summary) {
    println!("{}", u.summarize)
}
```

#### Trait bound syntax

The `impl` Trait syntax works for straightforward cases but is actually syntax sugar for a longer form known as _trait bound_.

```rust
pub fn notify<T: Summary>(item: T) {
    println!("Braeking news! {}", item.summarize());
}

impl Summary for Fix {}

// Multiple Trait Bound
pub fn notify<T: Summary + Fix>(item: T) {
    println!("Braeking news! {}", item.summarize());
}
```

---

# Lifetimes

Generic lifetime annotation

Describe a relationship b/w the lifetimes of input args, and output args.
It says that the `return type` will be valid as long as _both the arguments are valid_
Or more technically, the shorter lifetimes is what the return type will have

```rust
fn longest<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() > second.len() {
        return first;
    } else {
        return second;
    }
}

fn main() {
    let longest_str;
    let str1 = String::from("small");
    // This code wont compile as the str2 has a short lifetime inside the scope
    {
        let str2 = String::from("longer");
        longest_str = longest(&str1, &str2);
    }
    println!("The longeset string is {}", longest_str);
}

```

## Using Lifetime with Struct

```rust
struct User<'a> {
    name: &'a str,
}

fn main() {
    let name = String::from("meow");
    let user = User { name: &name };

    println!("{}", user.name);

}
```

## Trait Bounds

```rust
use std::fmt::Display;

fn longest_with_an_announcement<'a, T> (
    x: &'a str,
    y: &'a strm
    ann: T,
) -> &'a str
where
    T: Display,
{
    println("Announcement: {ann}");
}

// Some structs display a Debug Trait "{;?}" where as some Display Trait.

```

---

# Multithreading

In most current operating systems, an executed program's code is run in a process, and the os will manage multiple processes at once. Within a program, you can also have independent parts that run simultaneously. The features that run these independent parts are called _threads_. For example, a web server could have multiple threads so that it could respond to more than one request at the same time.

```rust
use std::thread;
use std::time::Duration;

fn main() {
    thread::spawn(|| {
        for i in 1..10 {
            println!("number {i} from spawned thread!");
            thread::sleep(Duration::from_millis(1));
        }
    })

    for i in 1..100 {
        println!("number {i} from main thread");
        thread::sleep(Duration::from_millis(1));
    }
}
```

Awaiting the thread to finish. Before running the iteration on the main thread

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let sum = 0;
    let handle = thread::spawn(|| {
        for i in 1..19 {
            println!("hi {i} from spawned thread");
            thread::sleep(Duration::from_millis(1));
        }
    })

    handle.join().unwrap();
    
    for i in 1..5 {
        println!("Hi number {i} from the main thread");
        thread::sleep(Duration::from_millis(1));
    }
}
```
## Using move Closures with threads
We'll often use the `move` keywod with closures passed to `thread::spawn` because the closure will then take ownership of the values it uses from the environment, thus transferring ownership of those values from one thread to another.


```rust 
use std::thread;

fn main() {
    let v = vec![1, 2, 4];

    // The code won't compile, becauses we are 'moving' v to the spawned thredad. It can not be used in the main thread naymore
    // So we move v to the spawned thread and by using the keyword move we make it compile
    let handle = thread::spawn(move || {
        println!("Here's a vector: {v:?}");
    })

    handle.join().unwrap();
}
```

---
# Message parsing
One increasingly popular approach to ensuring safe concurerncy is *messagee passing*, where threads or actors communicate by sending each other messages containing data. 

To accomplish message-sending concurrency, Rust's standard library provides an implementation of *channels*. A channel is a general programming concept by which data is sent from one thread to another.

A channel has two halves: A transmitter and a receiver. The transmitter half is the upstream location where you put rubber ducks into the river, and the receiver half is where the rubber duck ends up downstream. 
One part of your code calls methods on the transmitter with the data you want to send, and another part checks the receiving end for arriving messages.
A channel is said to be closed if either the transmitter or receiver half is dropped.

**Multiple producer Single Consumer**

```rust 
use std::sync::mpsc;
use std::thread;

fn main() {
    let {tx, rx} = mpsc::channel();

    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap();
    })

    let received = rx.recv().unwrap();
    println!("Got: {received}");
}
```
Write the code that finds the sum from 1 - 10^8. Use threads to make sure you use all cores of your machine. 

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    for i in 0..10 {
        let producer = tx.clone();
        thread::spawn(move || {
            let mut ans: u64 = 0;
            for j in 0..1000000000 {
                ans = ans + (i * 1000000 + j)
            }
            producer.send(ans).unwrap();
        })
    }

    drop(tx);

    let mut ans: u64 = 0;
    for val in rx {
        ans = ans + val;
        println!("found value");
    }
    println!("Ans is {}", ans);
}


# Rust macros
# Rust Async/await and tokio
# Rust Futures