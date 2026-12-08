use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();
    let mut cnt = 0;

    for i in 0..n {
        print!("{}", "  ".repeat(i));
        for _ in 0..(n-i) {
            cnt = if cnt < 9 {cnt + 1} else {1};
            print!("{cnt} ");
        }
        println!();
    }
}