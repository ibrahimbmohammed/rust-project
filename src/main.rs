
use std::io;
use rand::Rng;
use cmp::Ordering;
fn main() {
    let mut user_input =  String::new();
    let random_number = rand::thread_rng().gen_range(1..=100);
    // let random_number = rand::t
    io::stdin().read_line(&mut user_input).expect("Failed to read user input");

    

    println!("Hello, world!: {}", user_input.trim());

}
