use std::env;
use std::process::Command;
use std::os::unix::process::CommandExt;

fn main() {
    let args: Vec<String> = env::args().collect();
    if &args[1] != "eval" { print!("pthy only works on eval hook"); }
    let to_eval = &args[2];

    // Messy code right here
    if to_eval.starts_with("#") { std::process::exit(1); }
    if to_eval == "" { std::process::exit(1); }
    if to_eval == "then" { std::process::exit(1); }
    if to_eval == "fi" { std::process::exit(1); }
    if to_eval.starts_with(". ") { std::process::exit(1); }
    if to_eval.starts_with("source ") { std::process::exit(1); }
    if to_eval.starts_with("/") { std::process::exit(1); }
    if to_eval.starts_with("$") { std::process::exit(1); }
    if to_eval.starts_with("set ") { std::process::exit(1); }
    if to_eval.starts_with("exec ") { std::process::exit(1); }
    if to_eval.starts_with("echo ") { std::process::exit(1); }
    if to_eval.starts_with("export ") { std::process::exit(1); }
    if to_eval == "exit" { std::process::exit(1); }
    if to_eval.starts_with("exit ") { std::process::exit(1); }
    if to_eval.starts_with("cd ") { std::process::exit(1); }
    if to_eval.starts_with("pwd") { std::process::exit(1); }
    if to_eval.starts_with("read ") { std::process::exit(1); }
    if to_eval.starts_with("if [ ") { std::process::exit(1); }
    if to_eval.starts_with("hook ") { std::process::exit(1); }
    // if it reaches here, it is something we should attempt to execute
    
    // if it isn't in PATH, it fails
    let split = shell_words::split(to_eval).unwrap();
    let path = &split[0];

    let _ = Command::new(path)
        .args(&split[1..])
        .exec();

    // if it reaches here, we tell YOM it failed to run by exiting with 1
    println!("pthy failed");
    std::process::exit(1);
}
