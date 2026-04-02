use std::env;
use std::fs;
//use std::str::Lines;
fn main() {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1]; // args[0] is the program name
    let contents = fs::read_to_string(filename).expect("Could not read file");

    //here are the vectors to store the paragraphs and the parentheses check
    let lines: Vec<&str> = contents.lines().collect();
    let mut parentheses_check: Vec<(char, usize, usize)> = Vec::new();

    for (i, item) in lines.iter().enumerate() {
        for (j, char) in item.chars().enumerate() {
            if char == '(' || char == '[' || char == '{' {
                parentheses_check.push((char, i, j));
            } else if char == ')' || char == ']' || char == '}' {
                let top = parentheses_check.pop();
                if top.is_none() {
                    println!(
                        "Unmatched closing parenthesis: {} at line {}, column {}",
                        char,
                        i + 1,
                        j + 1
                    );
                    continue;
                }
                let (open_char, open_i, open_j) = top.unwrap();
                if (char == ')' && open_char != '(')
                    || (char == ']' && open_char != '[')
                    || (char == '}' && open_char != '{')
                {
                    println!(
                        "Mismatched parentheses: {} at line {}, column {} does not match {} at line {}, column {}",
                        char,
                        i + 1,
                        j + 1,
                        open_char,
                        open_i + 1,
                        open_j + 1
                    );
                } else {
                    println!(
                        "Matched parentheses: {} at line {}, column {} and {} at line {}, column {}",
                        open_char,
                        open_i + 1,
                        open_j + 1,
                        char,
                        i + 1,
                        j + 1
                    );
                }
            }
        }
    }
    if !parentheses_check.is_empty() {
        for (char, i, j) in parentheses_check {
            println!(
                "Unmatched opening parenthesis: {} at line {}, column {}",
                char,
                i + 1,
                j + 1
            );
        }
    }
}
