use mini_grep::{search, search_case_insensitive};
use std::error::Error;
use std::fs;
use std::net;
use std::{env, process};
pub struct Config {
    pub query: String,
    pub file_path: String,
    // 大小写敏感
    pub case_insensitive: bool,
}
impl Config {
    //传递了命令行参数就按命令行参数去解析,没传就按环境变量去解析
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }
        let query = args[1].clone();
        let file_path = args[2].clone();
        //传递了命令行参数的大小写敏感
        let mut case_insensitive = String::new();
        if args.len() > 3 {
            case_insensitive = args[3].clone();
        }
        //环境变量的大小写是否敏感
        let ignore_case = env::var("IGNORE_CASE").is_ok();
        if case_insensitive.eq("true") || case_insensitive.eq("false") {
            return Ok(Config {
                query,
                file_path,
                case_insensitive: case_insensitive == "true",
            });
        } else {
            return Ok(Config {
                query,
                file_path,
                case_insensitive: ignore_case,
            });
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(12138);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.case_insensitive {
        //大小写敏感
        search_case_insensitive(&config.query, &contents)
    } else {
        //大小写不敏感
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(())
}
