use std::cmp::Ordering;
use std::io;
use rand::Rng;

const MIN: u32 = 1;
const MAX: u32 = 100;

fn main() {
    println!("Welcome to the Guessing Game!");
    
    loop {
        play_game();
        
        println!("Play again? (y/n): ");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        if !input.trim().eq_ignore_ascii_case("y") {
            println!("Thanks for playing! Goodbye 👋");
            break;
        }
    }
}

fn play_game() {
    let secret_number = rand::thread_rng().gen_range(MIN..=MAX);
    let mut attempts = 0;

    println!("I'm thinking of a number between {MIN} and {MAX}...");

    loop {
        println!("Enter your guess: ");
        
        let mut guess = String::new();
        io::stdin().read_line(&mut guess).expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };

        attempts += 1;
        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win! The number was {secret_number}.");
                println!("It took you {attempts} tries.");
                break;
            }
        }
    }
}
