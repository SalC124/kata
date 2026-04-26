//! 2026-04-23

pub fn get_middle(s: &str) -> &str {
    let char_count = s.chars().count();
    let is_even = (char_count & 1) == 0;

    let start = if is_even {
        char_count / 2 - 1
    } else {
        char_count / 2
    };

    let end = if is_even {
        start + 2
    } else {
        start + 1
    };

    return &s[start..end];
}

#[test]
fn example_tests() {
    assert_eq!(get_middle("test"), "es");
    assert_eq!(get_middle("testing"), "t");
    assert_eq!(get_middle("middle"), "dd");
    assert_eq!(get_middle("A"), "A");
    assert_eq!(get_middle("of"), "of");
}
