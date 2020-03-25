// need to bring Rng trait into scope to use gen_range
use rand::Rng;
// enum over possible comparisons to ensure all are covered by a branch
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    // get a random number generator for this thread and generate 
    let secret = rand::thread_rng().gen_range(1, 100);

    loop {
        println!("Input your guess.");

        // call new associated function from String to get a String object
        let mut guess = String::new();
        // get a stdin handle and read line into String, pass by reference
        io::stdin()
            .read_line(&mut guess)
            // panic with error message if the result isn't valid
            .expect("Failed to read line");

        // match the Result object to either of its enum values: Ok or Err,
        // and store result of whichever match happens
        // note: unpacking mechanic can either store or end execution of block
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,  // deconstruct ok value
            Err(_) => continue,  // try again
        };

        println!("You guessed: {}", guess);

        // match over all Ordering enum values
        match guess.cmp(&secret) {
            Ordering::Equal => {
                println!("Good job!");
                break;
            }
            Ordering::Less => println!("Too small..."),
            Ordering::Greater => println!("Too large..."),
        }
    }
}
