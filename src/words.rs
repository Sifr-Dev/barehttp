pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_words() {
        assert_eq!(count_words("a b  c"), 3);
    }
}
