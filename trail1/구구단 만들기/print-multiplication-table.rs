use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let mut iter = input.split_whitespace().map(|s| s.parse::<u8>().unwrap());
    let a = iter.next().unwrap();
    let b = iter.next().unwrap();
    
    for i in 1..=9 {
        for (idx, j) in (a..=b).rev().step_by(2).enumerate() {
            if idx > 0 {print!(" / ")}
            print!("{j} * {i} = {}", i * j);
        }
        println!();
    }
}