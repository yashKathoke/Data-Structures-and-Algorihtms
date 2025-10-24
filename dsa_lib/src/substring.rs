#![allow(dead_code)]
/// Finds the starting byte index of one string within another.
///
/// # Arguments
///
/// * `haystack`: The main string slice where the search is performed.
/// * `needle`: The pattern string slice to search for within the `haystack`.
///
/// # Returns
///
/// The starting index of substring if found else None, e.g., `Option<usize>`.
pub fn find_substring_naive(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }

    let h_bytes = haystack.as_bytes();
    let n_bytes = needle.as_bytes();
    let h_len = h_bytes.len();
    let n_len = n_bytes.len();

    if n_len > h_len {
        return None;
    }

    for i in 0..=h_len - n_len {
        if &h_bytes[i..i + n_len] == n_bytes {
            return Some(i);
        }
    }
    None
}


pub fn compute_lps(pattern: &[u8]) -> Vec<usize> {
    let mut lps = vec![0; pattern.len()];
    let mut len = 0;
    let mut i = 1;

    while i < pattern.len() {
        if pattern[i] == pattern[len] {
            len += 1;
            lps[i] = len;
            i += 1;
        } else if len != 0 {
            len = lps[len - 1];
        } else {
            lps[i] = 0;
            i += 1;
        }
    }

    lps
}

pub fn find_substring_kmp(haystack: &str, needle: &str) -> Option<usize> {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();

    if n.is_empty() {
        return Some(0);
    }
    if n.len() > h.len() {
        return None;
    }

    let lps = compute_lps(n);
    let (mut i, mut j) = (0, 0);

    while i < h.len() {
        if h[i] == n[j] {
            i += 1;
            j += 1;

            if j == n.len() {
                return Some(i - j);
            }
        } else if j != 0 {
            j = lps[j - 1];
        } else {
            i += 1;
        }
    }

    None
}
