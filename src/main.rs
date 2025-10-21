use rand::Rng;
use std::cmp::Ordering; //cmp is used for anythign that can be compared
use std::io;

fn main() {
    println!("Hello World!");

    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100); //start..=end and is inclusive on the lower and upper bounds

    //println!("The secret number is: {secret_number}");

    loop {
        println!("Please input your guess.");

        //variables are immutable by default, as in they can't be changed
        let mut guess = String::new();

        //std::io::Stdin if not importing std::io
        io::stdin()
            //read_line gets the input and (&mut guess) appends/stores it in guess
            //read_line returns Result(enum) value: Ok or Err
            .read_line(&mut guess) //& is a reference:immutable by default
            .expect("Failed to read line"); //reads Result

        //Shadowing, convert one type to another, lets us reuse the guess variable name rather than forcing us to create two unique variables, such as guess_str and guess
        //u32=unsigned, 32-bit integer
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        println!("You guessed: {guess}.");

        match guess.cmp(&secret_number) {
            //Ordering(enum)
            Ordering::Less => println!("too small"),
            Ordering::Greater => println!("too big"),
            Ordering::Equal => {
                println!("You got it!");
                break;
            }
        }
    }
}
