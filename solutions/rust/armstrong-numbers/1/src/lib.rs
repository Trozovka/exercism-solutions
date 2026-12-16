pub fn is_armstrong_number(num: u32) -> bool {
    let digits = num.to_string();
    let power = digits.len() as u32;

    let mut sum: u64 = 0;
    for ch in digits.chars() {
        let d = ch.to_digit(10).unwrap() as u64;
        sum += d.pow(power);
    }

    sum == num as u64
}
