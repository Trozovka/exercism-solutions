pub fn factors(n: u64) -> Vec<u64> {
    let mut result = Vec::new();
    let mut n = n;
    let mut d = 2;

    while d * d <= n {
        while n % d == 0 {
            result.push(d);
            n /= d;
        }
        d += 1;
    }
    if n > 1 {
        result.push(n);
    }

    result
}
