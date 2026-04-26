//! 2026-04-24

pub fn digital_root(n: i64) -> i64 {
    let sum = match n {
        0 => 0,
        _ => digital_root(n / 10) + n % 10,
    };
    if sum > 9 {
        digital_root(sum)
    } else {
        sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(digital_root(16), 7);
    }
    #[test]
    fn case2() {
        assert_eq!(digital_root(132189), 6);
    }
    #[test]
    fn case3() {
        assert_eq!(digital_root(493193), 2);
    }
}
