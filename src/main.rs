use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    let answer = rand::rng().random_range(1..=100);
    println!("Guess the number!");
    loop {println!("Please input your guess");

    let mut guess = String::new();

    io::stdin().read_line(&mut guess).expect("failed to readline");

    let guess: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => continue,
    };

    println!("You guessed: {guess}");

    match guess.cmp(&answer){
        Ordering::Less => println!("Less"),
        Ordering::Equal => {println!("You got it!"); break;},
        Ordering::Greater => println!("Too big!"),
    }}
}
