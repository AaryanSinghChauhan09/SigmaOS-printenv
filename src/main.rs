#![forbid(unsafe_code)]
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        println!("Usage: printenv [OPTION]... [VARIABLE]...\n\nPrint the values of the specified environment VARIABLE(s).\nWith no VARIABLE, print the values of all environment variables.\n\n      --help        display this help and exit\n      --version     output version information and exit");
        return ExitCode::SUCCESS;
    }
    if args.is_empty() {
        let mut envs: Vec<_> = env::vars().collect();
        envs.sort();
        for (k, v) in envs {
            println!("{k}={v}");
        }
        return ExitCode::SUCCESS;
    }
    let mut status = ExitCode::SUCCESS;
    for name in &args {
        match env::var(name) {
            Ok(v) => println!("{v}"),
            Err(_) => {
                eprintln!("printenv: ‘{name}’: No such file or directory");
                status = ExitCode::from(1);
            }
        }
    }
    status
}
