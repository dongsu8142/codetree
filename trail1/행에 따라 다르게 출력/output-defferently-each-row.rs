use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();
    let mut sum = 0;
    for i in 1..=n {
        for _ in 0..n {
            sum += if i % 2 == 0 {2} else {1};
            print!("{sum} ");
        }
        println!();
    }
}