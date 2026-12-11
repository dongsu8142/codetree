use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    for i in 1..=n {
        for j in 1..=(n - i + 1) {
            if j != 1 {
                print!(" / ");
            }
            print!("{i} * {j} = {}", i * j);
        }
        println!();
    }
}