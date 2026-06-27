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
            start_str
                .parse()
                .map_err(|_| format!("invalid start '{}'", start_str))?
        };

        if start == 0 {
            return Err("line numbers are 1-indexed".into());
        }

        let end: Option<usize> = if end_str.is_empty() {
            None
        } else {
            let e: usize = end_str
                .parse()
                .map_err(|_| format!("invalid end '{}'", end_str))?;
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
        if line_num < self.start {
            return false;
        }
        match self.end {
            Some(e) => line_num <= e,
            None => true,
        }
    }
}

/// A set of `Range`s. Answers `contains(line_num)` for any 1-indexed line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RangeSet(Vec<Range>);

impl RangeSet {
    /// Parse a comma-separated list of range specs.
    /// Each entry in `strs` is one comma-separated chunk (clap's `value_delimiter = ','`).
    pub fn parse_many(strs: &[String]) -> Result<Self, String> {
        let mut ranges = Vec::with_capacity(strs.len());
        for chunk in strs {
            for piece in chunk.split(',') {
                let r = Range::parse(piece)?;
                ranges.push(r);
            }
        }
        Ok(RangeSet(ranges))
    }

    pub fn contains(&self, line_num: usize) -> bool {
        self.0.iter().any(|r| r.contains(line_num))
    }
}

#[cfg(test)]
mod parse_tests {
    use super::Range;

    #[test]
    fn parse_single_line() {
        assert_eq!(
            Range::parse("5").unwrap(),
            Range {
                start: 5,
                end: Some(5)
            }
        );
    }

    #[test]
    fn parse_open_ended_end() {
        assert_eq!(
            Range::parse("5-").unwrap(),
            Range {
                start: 5,
                end: None
            }
        );
    }

    #[test]
    fn parse_open_start() {
        assert_eq!(
            Range::parse("-20").unwrap(),
            Range {
                start: 1,
                end: Some(20)
            }
        );
    }

    #[test]
    fn parse_bounded() {
        assert_eq!(
            Range::parse("5-20").unwrap(),
            Range {
                start: 5,
                end: Some(20)
            }
        );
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
    fn parse_zero_start_err() {
        assert!(Range::parse("0").is_err());
        assert!(Range::parse("0-5").is_err());
    }

    #[test]
    fn parse_extra_garbage_err() {
        assert!(Range::parse("5-20x").is_err());
        assert!(Range::parse("5.5").is_err());
    }
}

#[cfg(test)]
mod contains_tests {
    use super::Range;

    #[test]
    fn contains_bounded_inside() {
        let r = Range {
            start: 5,
            end: Some(10),
        };
        assert!(r.contains(5));
        assert!(r.contains(7));
        assert!(r.contains(10));
    }

    #[test]
    fn contains_bounded_outside() {
        let r = Range {
            start: 5,
            end: Some(10),
        };
        assert!(!r.contains(4));
        assert!(!r.contains(11));
        assert!(!r.contains(0));
    }

    #[test]
    fn contains_open_ended_high() {
        let r = Range {
            start: 5,
            end: None,
        };
        assert!(r.contains(5));
        assert!(r.contains(100));
        assert!(r.contains(usize::MAX));
    }

    #[test]
    fn contains_open_ended_low() {
        let r = Range {
            start: 5,
            end: None,
        };
        assert!(!r.contains(4));
        assert!(!r.contains(0));
    }

    #[test]
    fn contains_open_start() {
        let r = Range {
            start: 1,
            end: Some(20),
        };
        assert!(r.contains(1));
        assert!(r.contains(20));
        assert!(!r.contains(0));
    }

    #[test]
    fn contains_single_line() {
        let r = Range {
            start: 7,
            end: Some(7),
        };
        assert!(r.contains(7));
        assert!(!r.contains(6));
        assert!(!r.contains(8));
    }
}

#[cfg(test)]
mod rangeset_tests {
    use super::RangeSet;

    #[test]
    fn empty_set_contains_nothing() {
        let rs = RangeSet::parse_many(&[]).unwrap();
        assert!(!rs.contains(1));
        assert!(!rs.contains(100));
    }

    #[test]
    fn single_range_string() {
        let rs = RangeSet::parse_many(&["10-20".into()]).unwrap();
        assert!(rs.contains(10));
        assert!(rs.contains(15));
        assert!(rs.contains(20));
        assert!(!rs.contains(9));
        assert!(!rs.contains(21));
    }

    #[test]
    fn comma_separated_multi_range() {
        let rs = RangeSet::parse_many(&["10-20,30-40".into()]).unwrap();
        assert!(rs.contains(15));
        assert!(rs.contains(35));
        assert!(!rs.contains(25));
    }

    #[test]
    fn comma_separated_with_single() {
        let rs = RangeSet::parse_many(&["2-3,7".into()]).unwrap();
        assert!(rs.contains(2));
        assert!(rs.contains(3));
        assert!(rs.contains(7));
        assert!(!rs.contains(4));
    }

    #[test]
    fn empty_piece_err() {
        assert!(RangeSet::parse_many(&["10,,20".into()]).is_err());
    }

    #[test]
    fn invalid_piece_err() {
        assert!(RangeSet::parse_many(&["10-abc".into()]).is_err());
    }
}
