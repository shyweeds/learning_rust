use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    println!("Guess the number!");
    println!("Please input your guess.");
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("The secret_number is {secret_number}");

    loop {
        let mut guess = String::new(); //mutable
        println!("Please input your number");
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("To small"),
            Ordering::Greater => println!("To bigger"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
        println!("You guessed: {guess}");
    }
}
