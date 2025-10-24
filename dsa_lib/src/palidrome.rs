
// OPTIMIZED SOLUTION

// pub fn is_palindromeh(mut s: String) -> bool {
//     // s.to_lowercase();
//     let mut chars = s.chars().filter(|c| c.is_alphanumeric());
// //        let (mut left, mut right) = (0, s.len());
//     while let (Some(c1), Some(c2)) = (chars.next(), chars.next_back()) {
//         if !c1.eq_ignore_ascii_case(&c2) {
//             return false;
//         }
//     }
// true
// }


#[allow(dead_code)]
pub fn is_palindrome(s: String) -> bool {
    if !s.is_ascii() {
        return false;
    }

    let chars: Vec<char> = s
        .chars()
        .filter(|x| x.is_alphanumeric())
        .map(|x| x.to_ascii_lowercase())
        .collect();

    if chars.is_empty() {
        return true;
    }

    let (mut left, mut right) = (0, chars.len() - 1);

    while left < right {
        if chars[left] != chars[right] {
            return false;
        }
        left += 1;
        right -= 1;
    }

    true
}


#[cfg(test)]
mod tests {
    use super::*; // import the parent module (so we can call is_palindrome)

    #[test]
    fn test_basic_palindromes() {
        assert!(is_palindrome(String::from("racecar")));
        assert!(is_palindrome(String::from("A man, a plan, a canal: Panama")));
        assert!(is_palindrome(String::from("a")));
    }

    #[test]
    fn test_non_palindromes() {
        assert!(!is_palindrome(String::from("rust")));
        assert!(!is_palindrome(String::from("openai")));
    }

    #[test]
    fn test_empty_string() {
        assert!(is_palindrome(String::from("")));
    }
}


