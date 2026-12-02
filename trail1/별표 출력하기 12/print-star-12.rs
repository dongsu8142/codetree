use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    let max_row = if n <= 1 { n } else { n - (n % 2) };

    for row in 1..=max_row {
        let last_col = if row == 1 { n } else { max_row };

        for col in 1..=last_col {
            if col > 1 {
                print!(" ");
            }

            if row == 1 || (col % 2 == 0 && col >= row) {
                print!("*");
            } else {
                print!(" ");
            }
        }
        println!();
    }
}