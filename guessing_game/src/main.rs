use std::{cmp::Ordering, io};

use rand::prelude::*;

fn main() {
    println!("Guess a number!");

    /* Use rand::rng().random_range to get i32 random value  */
    /* A range is defined with low..high (exclusive) and low..=high (inclusive)  */
    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is: {secret_number}");

    loop {

        println!("Please input your guess.");
        
        /* Use mut to make variable mutable */
        
        let mut guess = String::new();
        
        io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line"); /* read_line returns a Result,
        which might be an Err, to make program to crash, use expect */
        
        // You can use std::io::*;
        
        // References are immutable by default, use mut keyword to make them mutable
        
        let guess: u32 = guess.trim().parse().expect("Please type a number!");

        println!("You guessed {guess}");
        
        /* match is like switch case, (although it does not contain two of them lol)*/ 
        match secret_number.cmp(&guess) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
    
}
