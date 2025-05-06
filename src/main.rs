use std::{env, fs, process};

fn main() {
    let args : Vec<String> = env::args().collect();
    
    let config : Config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problems parsing arguements: {err}");
        process::exit(1);
    });

    run(config);
}

fn run(config: Config) {
    let contents = fs::read_to_string(&config.file_path).expect("Cant read this file");
    
    println!("{}, {}", config.query, config.file_path);
    println!("{}", contents);
}

struct Config {
    query: String,
    file_path: String
}

impl Config {
    fn build(args: &Vec<String>) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not Enough Arguements");
        }
        Ok(Config { query: args[1].clone(), file_path: args[2].clone()})
    }
}
