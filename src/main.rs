use rand::Rng;
use std::io;

fn main() {
    println!("Hello World!");

    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100); //start..=end and is inclusive on the lower and upper bounds

    println!("The secret number is: {secret_number}");

    println!("Please input your guess.");

    //variables are immutable by default, as in they can't be changed
    let mut guess = String::new();

    //std::io::Stdin if not importing std::io
    io::stdin()
        //read_line gets the input and (&mut guess) appends/stores it in guess
        //read_line returns Result value: Ok or Err
        .read_line(&mut guess) //& is a reference:immutable by default
        .expect("Failed to read line"); //reads Result

    println!("You guessed: {guess}")
}
