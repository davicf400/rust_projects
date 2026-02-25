
use std::error::Error;
use std::fs;





pub fn run(config: Config)-> Result<(), Box<dyn Error>>{
  let contents = fs::read_to_string(config.filename)?; //contents reecebe o valor que no arquivo txt (nao gostei disso abstrai demais)
  
   for line in search(&config.query, &contents){
    println!("{}", line);
   }
   Ok(())
}


pub struct Config{

    pub query: String,
    pub filename: String,
}

impl Config{

pub fn new(args:&[String]) -> Result<Config, &str>{
    if args.len() < 3{
        return Err("not enough arguments");
    }
    let query = args[1].clone();
    let filename = args[2].clone();
    Ok(Config { query, filename })
}
}



pub fn search<'a>(query:&str, contents: &'a str)-> Vec<&'a str>{
    let mut results = Vec::new();
for line in contents.lines(){
    if line.contains(query){
        results.push(line);
    }
    
}
results}


#[cfg(test)]
mod tests{
    use super::*;
    fn one_result(){
        let query = "duct";
        let contents = "somethin and nothing here";

        assert_eq!(vec!["something, nothing"], search(query,contents));
    }
}