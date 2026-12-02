use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();
    let mut cnt = 0;

    for _ in 0..n {
        for _ in 0..n {
            cnt = if cnt >= 9 {1} else {cnt + 1};
            print!("{cnt}");
        }
        println!();
    }
}