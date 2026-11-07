use std::io;

fn main() {
    println!("Guess a number!");

    println!("Please input your guess.");

    let apples = 5; // Immutable variable
    let mut bananas = 10; // Mutable

    /* Use mut to make variable mutable */

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line"); /* read_line returns a Result,
    which might be an Err, to make program to crash, use expect */

    // You can use std::io::*;

    // References are immutable by default, use mut keyword to make them mutable

    println!("You guessed {guess}");
}
