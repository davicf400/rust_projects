
use std::env;
use std:: process;
use::minigrep::Config;


fn main() {
   let args: Vec<String> = env::args().collect(); // funcao que captura o que vem do terminal

    let config = Config::new(&args).unwrap_or_else(|err| {
        println!("problem parsing arguments: {}", err );
        process::exit(1);
    });
   println!("searchin for {}", config.query);
   println!("in file{}", config.filename);

 if let Err(e) = minigrep::run(config){
    println!("app error{}", e);
    process:: exit(1);
 }
}

