use std::fs;

fn main() {
    let a = 1;
    let b = 2;
    let c = a + b;
    let txt = "Hello world".to_string();
    println!("{}, {}", txt, c);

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
        println!("===ITERATION=== [val = {}]", val);
        let sum_init = sum;
        sum += val;
        if sum == 0 {
            nzeros += 1
        };
        println!("sum = {}", sum);
        nzeros += sum.abs() / 100; // this should take care of the 0 result case
        sum %= 100;
        println!("sum after %100 = {}", sum);
        if sum < 0 {
            sum = 100 + sum;
            println!("{}; sum = {}", val, sum);
            if sum_init != 0 {
                // skip nzeros addtions if we started with 0
                nzeros += 1
            };
        } else if sum > 99 {
            sum = sum % 100;
            if sum_init != 0 {
                // skip nzeros addtions if we started with 0
                nzeros += 1
            };
            println!("{}; sum = {}", val, sum);
        } else {
            println!("{}, sum = {}", val, sum);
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
