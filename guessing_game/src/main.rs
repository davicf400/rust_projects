
use std::io;
use std :: cmp :: Ordering;
use rand:: Rng;
fn main() {
    println!("Welcome to guess the number!!!");

let number = rand:: thread_rng().gen_range(1, 101);

    println!("please input your guess");
loop {
      let mut guess: String = String:: new();

    io:: stdin()
    .read_line(&mut guess)
    .expect("Failed to read line");
println!("you guessed:{guess}");
println!("the secret number is {number}");

let guess: u32 = guess.trim().parse().expect("type a number");

match guess.cmp(&number){
    Ordering::Equal => {
        println!("you win");
        break;}
    Ordering::Less => println!("too small"),
    Ordering::Greater =>println!("too big"),
}
}
  
}
