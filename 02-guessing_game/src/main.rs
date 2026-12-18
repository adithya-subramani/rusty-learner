use std::io;
use rand::prelude::*;

fn main() {
    println!("Think you can guess the secret sauce of becoming a billionaire? Try this ->");
    let secret = rand::rng().random_range(1..=10);
    let mut input = String::new();
    loop {
        println!("Guess the number (1->10)");
        input.clear();
        io::stdin().read_line(&mut input).expect("Failed to read the input");
        let input:u32 = input.trim().parse().expect("Yo broski, this is NOT a number!");
        if secret==input {
            println!("YOU GUESSED IT!!");
            break;
        } else if secret>input {
            println!("Try a bigger number!");
        } else {
            println!("Try a smaller number!");
        }
        println!("You guessed: {input}");
    }
}
