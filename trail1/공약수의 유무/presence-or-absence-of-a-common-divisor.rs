use std::io;

fn main() {
    let mut input = String::new();

    io::stdin().read_line(&mut input).unwrap();
    let mut iter = input.split_whitespace().map(|s| s.parse::<u16>().unwrap());
    let a = iter.next().unwrap();
    let b = iter.next().unwrap();
    let target_gcd = 960;
    let mut exists = false;

    for i in 1..=target_gcd {
        if i * i > target_gcd {
            break;
        }
        if target_gcd % i == 0 {
            let pair = target_gcd / i;
            if (a <= i && i <= b) || (a <= pair && pair <= b) {
                exists = true;
                break;
            }
        }
    }

    if exists {
        println!("1");
    } else {
        println!("0");
    }
}