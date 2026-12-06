use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();
    let mut current: usize = 0;

    for i in 1..=n {
        if i % 2 != 0 {
            for _ in 0..n {
                current += 1;
                print!("{current} ");
            }
        } else {
            current += n;
            for j in 0..n {
                print!("{} ", current - j);
            }
        }
        println!();
    }
}