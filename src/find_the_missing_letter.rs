//! 2026-04-24

pub fn find_missing_letter(chars: &[char]) -> char {
    let alphabet: [char; 52] = std::array::from_fn(|i| {
        let i = i as u8;
        if i < 26 {
            (b'a' + i) as char
        } else {
            (b'A' + i % 26) as char
        }
    });

    let start = alphabet.iter().position(|&i| i == chars[0]).unwrap();
    for (i, char) in chars.iter().enumerate() {
        if char != &alphabet[start + i] {
            return alphabet[start + i];
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::find_missing_letter;

    #[test]
    fn example_test_1() {
        assert_eq!(find_missing_letter(&['a', 'b', 'c', 'd', 'f']), 'e');
    }
    #[test]
    fn example_test_2() {
        assert_eq!(find_missing_letter(&['O', 'Q', 'R', 'S']), 'P');
    }
}
