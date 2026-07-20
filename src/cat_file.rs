pub enum PrintMode {
    Pretty,
    Kind,
}

pub fn get_print_value(contents: &str, mode: PrintMode) -> Option<&str> {
    Some(match mode {
        PrintMode::Pretty => &contents[contents.find('\0')? + 1..],
        PrintMode::Kind => &contents[..contents.find(' ')?],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pretty_returns_text_after_null() {
        let result = get_print_value("kind\0pretty value", PrintMode::Pretty);
        assert_eq!(result, Some("pretty value"));
    }

    #[test]
    fn pretty_returns_empty_when_null_at_end() {
        assert_eq!(get_print_value("kind\0", PrintMode::Pretty), Some(""));
    }

    #[test]
    fn pretty_returns_rest_after_first_null() {
        let result = get_print_value("kind\0first\0second", PrintMode::Pretty);
        assert_eq!(result, Some("first\0second"));
    }

    #[test]
    fn pretty_returns_none_without_null() {
        assert_eq!(get_print_value("kind pretty", PrintMode::Pretty), None);
    }

    #[test]
    fn pretty_handles_null_at_beginning() {
        let result = get_print_value("\0pretty", PrintMode::Pretty);
        assert_eq!(result, Some("pretty"));
    }

    #[test]
    fn kind_returns_text_before_space() {
        let result = get_print_value("kind pretty", PrintMode::Kind);
        assert_eq!(result, Some("kind"));
    }

    #[test]
    fn kind_returns_empty_when_space_at_beginning() {
        assert_eq!(get_print_value(" leading", PrintMode::Kind), Some(""));
    }

    #[test]
    fn kind_returns_none_without_space() {
        assert_eq!(get_print_value("kind", PrintMode::Kind), None);
    }

    #[test]
    fn kind_uses_first_space_only() {
        let result = get_print_value("kind pretty value", PrintMode::Kind);
        assert_eq!(result, Some("kind"));
    }

    #[test]
    fn kind_preserves_null_character_after_space() {
        let result = get_print_value("kind \0pretty", PrintMode::Kind);
        assert_eq!(result, Some("kind"));
    }

    #[test]
    fn empty_string_returns_none_for_both_modes() {
        assert_eq!(get_print_value("", PrintMode::Pretty), None);
        assert_eq!(get_print_value("", PrintMode::Kind), None);
    }

    #[test]
    fn delimiters_in_reverse_order() {
        let input = "kind \0pretty";
        assert_eq!(get_print_value(input, PrintMode::Kind), Some("kind"));
        assert_eq!(get_print_value(input, PrintMode::Pretty), Some("pretty"));
    }
}
