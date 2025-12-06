use std::fs;

fn main() {
    let file = fs::read("data-1.txt").unwrap();
    let lines: Vec<&[u8]> = file.split(|b| *b == b'\n').collect();
    // check what the first byte is and swap it to + or -: L = -, R = +
    let values: Vec<i32> = lines
        .into_iter()
        .filter(|f| !f.is_empty())
        .map(|f| {
            let sign = if f[0] == b'L' { -1 } else { 1 };
            String::from_utf8_lossy(&f[1..])
                .to_string()
                .parse::<i32>()
                .unwrap_or_default()
                * sign
        })
        .collect();

    let mut sum = 50;
    let mut nzeros = 0;
    values.iter().for_each(|val| {
        let norm_val = val % 100;
        sum += norm_val;
        println!("value in: {}, norm value {}", val, norm_val);
        if sum < 0 {
            sum = 100 + sum;
            println!("{}; sum = {}", val, sum);
            if sum == 0 {
                nzeros += 1;
                println!("zero found!")
            }
        } else if sum > 99 {
            sum = sum % 100;
            println!("{}; sum = {}", val, sum);
            if sum == 0 {
                nzeros += 1;
                println!("zero found!")
            }
        } else {
            println!("{}, sum = {}", val, sum);
            if sum == 0 {
                nzeros += 1;
                println!("zero found!")
            }
        };
    });

    println!("Number of zeros is {}", nzeros);

    // values.iter().for_each(|f| println!("{}", f));

    // lines
    //     .iter()
    //     .for_each(|f| println!("{}", String::from_utf8_lossy(f)));
    // let a: Vec<Vec<u8>> = file
    //     .split(|&byte| byte == b'\n')
    //     .map(|line| line.to_vec())
    //     .collect();

    // let _b = a
    //     .iter()
    //     .for_each(|s| println!("{}", String::from_utf8(s.clone()).unwrap()));
    // let text = String::from_utf8(file).unwrap();
    // println!("{}", String::from_utf8(a[0].clone()).unwrap());
}
