use std::env;
use rand::RngExt;
use std::fs;

fn get_random_number() -> i32 {
    let mut rng  = rand::rng();

    rng.random_range(1..=100)// having no semi colon here makes it return
}

fn get_saved_number_or_generate_new() -> i32 {
    let contents: String = fs::read_to_string("src/saved_number.txt")
        .expect("Couldn't read file");

    if contents == "" {
        let num_to_guess: i32 = get_random_number();

        fs::write("src/saved_number.txt", num_to_guess.to_string()).expect("couldn't save");

        num_to_guess
    } else {
        contents.parse().expect("failure parsing")
    }
}

fn main() {

    let num_to_guess: i32 = get_saved_number_or_generate_new();

    let args: Vec<String> = env::args().collect();
    println!("{:?}", args);

    let guess: i32 = args[2].parse().expect("Please pass an integer");

    if num_to_guess > guess {
        println!("Higher");
    } else if num_to_guess < guess {
        println!("Lower");
    } else {
        println!("You guessed correctly!, {} was the answer.", num_to_guess);
        fs::write("src/saved_number.txt", get_random_number().to_string()).expect("couldn't save");
        println!("New random number 1 - 100 chosen. You can play again.");
    }

}
