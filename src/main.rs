use std::{fs::File, io::Read};

fn main() {
    let mut file = File::open("input.txt").expect("Can't open file!");
    let mut contents = String::new();
    file.read_to_string(&mut contents).expect("Unable to read to line.");

    let total = optimize_code(&(contents.lines().collect()));

    println!("Result is {}", total)
}

fn optimize_code(line: &String) -> i32 {
    for i in 1..=line.len() {
        if repeats(line, i) {
            return i as i32
        }
    }

    line.len() as i32
}

fn repeats(line: &String, len: usize) -> bool {
    let mut char_vec: Vec<char> = vec!['?'; len];
    let mut i = 0;
    for ch in line.chars() {
        if ch != '?' && char_vec[i] == '?' {
            char_vec[i] = ch
        } else if ch != '?' && char_vec[i] != ch {
            return false
        }
        i = (i + 1) % len;
    }

    i = 0;
    for ch in line.chars() {
        if ch != '?' && char_vec[i] != ch {
            return false
        }
        i = (i + 1) % len;
    }

    true
}
