//! Pure line-range parsing and querying.

/// 1-indexed, inclusive line range. `end = None` means "to EOF".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: usize,
    pub end: Option<usize>,
}

impl Range {
    /// Parse a single range spec. Forms: "5", "5-", "-20", "5-20".
    pub fn parse(s: &str) -> Result<Self, String> {
        let s = s.trim();
        if s.is_empty() {
            return Err("empty range".into());
        }

        // A leading '-' means open-start ("-20" → 1..=20). Any other '-'
        // splits start and end. No '-' at all means a single-line range
        // ("5" → 5..=5).
        let dash = if s.starts_with('-') {
            Some(0)
        } else {
            s.find('-')
        };

        let (start_str, end_str) = match dash {
            Some(0) => ("", &s[1..]),
            Some(i) => (&s[..i], &s[i + 1..]),
            None => (s, s),
        };

        let start: usize = if start_str.is_empty() {
            1
        } else {
            start_str.parse().map_err(|_| format!("invalid start '{}'", start_str))?
        };

        let end: Option<usize> = if end_str.is_empty() {
            None
        } else {
            let e: usize = end_str.parse().map_err(|_| format!("invalid end '{}'", end_str))?;
            Some(e)
        };

        if let Some(e) = end {
            if start > e {
                return Err(format!("start {} greater than end {}", start, e));
            }
        }

        Ok(Range { start, end })
    }

    /// Inclusive containment check for a 1-indexed line number.
    pub fn contains(&self, line_num: usize) -> bool {
        unimplemented!()
    }
}

#[cfg(test)]
mod parse_tests {
    use super::Range;

    #[test]
    fn parse_single_line() {
        assert_eq!(Range::parse("5").unwrap(), Range { start: 5, end: Some(5) });
    }

    #[test]
    fn parse_open_ended_end() {
        assert_eq!(Range::parse("5-").unwrap(), Range { start: 5, end: None });
    }

    #[test]
    fn parse_open_start() {
        assert_eq!(Range::parse("-20").unwrap(), Range { start: 1, end: Some(20) });
    }

    #[test]
    fn parse_bounded() {
        assert_eq!(Range::parse("5-20").unwrap(), Range { start: 5, end: Some(20) });
    }

    #[test]
    fn parse_empty_err() {
        assert!(Range::parse("").is_err());
    }

    #[test]
    fn parse_non_numeric_err() {
        assert!(Range::parse("abc").is_err());
    }

    #[test]
    fn parse_reversed_err() {
        assert!(Range::parse("20-5").is_err());
        assert!(Range::parse("5-0").is_err());
    }

    #[test]
    fn parse_malformed_double_dash_err() {
        assert!(Range::parse("-5-").is_err());
    }

    #[test]
    fn parse_extra_garbage_err() {
        assert!(Range::parse("5-20x").is_err());
        assert!(Range::parse("5.5").is_err());
    }
}