use std::io;
use rand::Rng;
use std::cmp::Ordering; // for enums Less, Greater, Equal

fn main() {
    println!("Guess the number!");
    let secret_number = rand::thread_rng().gen_range(1..=100);  // 1..=100 ⇔  [1, 100] 

    loop {
        println!("Please input your guess.");
        let mut guess = String::new();  // create a *mutable* variable guess and assign it to a String
                                        // object

        println!("The secret number is {secret_number}.");
    
        /*                  getting user input 
         * io.stdin is a std::io::Stdin object to handle standard input
         * passing *reference* of guess into read_line so user input can be appended. 
         * references are immutable by default, hence need *mut*.
         * */
        io::stdin()  
            .read_line(&mut guess)  
            .expect("Failed to read line");
        println!("You guessed {guess}.");   // read_line captured the \n at the end of user input
        /* use `guess` to store input string without whitespace and parsed into a u32 */
        let guess: u32 = match guess.trim().parse() {
            // Ok and Err are enums from Result type:
            // if an Ok (valid) value is parsed, assign it to variable guess, else the (outer) loop
            // continues
            Ok(num) => num, 
            Err(_) => continue
        };
                                                                                
        /* cmp takes a reference and returns an Ordering enum, and can be called on any 2 things that
         * can be compared */
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal =>  {
                println!("Correct! You win!");
                break;
            }
        }
    }
    println!("The secret number is {secret_number}.");
}
