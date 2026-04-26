//! 2026-04-22

pub fn solution(word: &str, ending: &str) -> bool {
    let word: Vec<char> = word.chars().rev().collect();
    let ending: Vec<char> = ending.chars().rev().collect();

    if word.len() < ending.len() {
        return false;
    }

    for i in 0..(ending.len()) {
        if word[i] != ending[i] {
            return false;
        }
    }
    return true;
}

fn _cheating(word: &str, ending: &str) -> bool {
    word.ends_with(ending)
}

pub fn better_solution(word: &str, ending: &str) -> bool {
    !(ending.len() > word.len()) // return false if ending > word
        && word
            .chars() // turn it into chars, not u8s
            .rev() // only the ending needs to be checked
            .zip(ending.chars().rev()) // iterator of (word item, ending item)s
            .all(|(w, e)| w == e) // all have to pass or return false
}

pub fn elegant_solution(word: &str, ending: &str) -> bool {
    let mut word_chars = word.chars().rev();

    for ending in ending.chars().rev() {
        if Some(ending) != word_chars.next() {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() {
        assert_eq!(true, solution("abc", "c"));
    }
    #[test]
    fn case_2() {
        assert_eq!(false, solution("strawberry", "banana"));
    }

    #[test]
    fn better_case_1() {
        assert_eq!(true, solution("abc", "c"));
    }
    #[test]
    fn better_case_2() {
        assert_eq!(false, solution("strawberry", "banana"));
    }

    #[test]
    fn elegant_case_1() {
        assert_eq!(true, solution("abc", "c"));
    }
    #[test]
    fn elegant_case_2() {
        assert_eq!(false, solution("strawberry", "banana"));
    }
}
