use std::io::{self, Write};
use rand::Rng;
use std::cmp::Ordering;

fn main() {
    println!("--- 🐍 Snake | 💧 Water | 🔫 Gun ---");
    println!("Rules: Snake drinks Water, Water douses Gun, Gun kills Snake.");

    loop {
        let options = vec!["snake", "water", "gun"];
        
        // 1. Get Computer Choice
        let computer_choice = options[rand::thread_rng().gen_range(0..3)];

        // 2. Get User Choice
        print!("\nEnter choice (snake/water/gun) or 'quit': ");
        io::stdout().flush().unwrap();

        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input).expect("Failed to read line");
        let user_choice = user_input.trim().to_lowercase();

        if user_choice == "quit" {
            println!("Thanks for playing!");
            break;
        }

        if !options.contains(&user_choice.as_str()) {
            println!("❌ Invalid choice! Try again.");
            continue;
        }

        println!("Computer chose: {}", computer_choice);

        // 3. Show Winner
        if user_choice == computer_choice {
            println!("🤝 It's a tie!");
        } else if (user_choice == "snake" && computer_choice == "water") ||
                  (user_choice == "water" && computer_choice == "gun")   ||
                  (user_choice == "gun" && computer_choice == "snake") {
            println!("🏆 You win!");
        } else {
            println!("💀 You lose!");
        }
    }
}
