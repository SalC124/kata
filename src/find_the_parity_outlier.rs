//! 2026-04-23

pub fn find_outlier(values: &[i32]) -> i32 {
    let mut even_count: i32 = 0;
    let mut odd_count: i32 = 0;
    let mut last_even: i32 = 0;
    let mut last_odd: i32 = 0;

    for val in values {
        if (val & 1) == 0 {
            even_count += 1;
            last_even = *val;
        } else {
            odd_count += 1;
            last_odd = *val;
        }
        if even_count == 1 && odd_count > 1 {
            return last_even;
        } else if odd_count == 1 && even_count > 1 {
            return last_odd;
        }
    }
    -1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() {
        let t1 = [2, 6, 8, -10, 3];
        assert_eq!(3, find_outlier(&t1));
    }
    #[test]
    fn case_2() {
        let t2 = [
            206847684, 1056521, 7, 17, 1901, 21104421, 7, 1, 35521, 1, 7781,
        ];
        assert_eq!(206847684, find_outlier(&t2));
    }
    #[test]
    fn case_3() {
        let t3 = [std::i32::MAX, 0, 1];
        assert_eq!(0, find_outlier(&t3));
    }
}
