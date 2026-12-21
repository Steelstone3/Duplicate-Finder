use crate::models::{duplicate_finder::DuplicateFinder, new_line::NewLine};
use std::collections::{HashMap, HashSet};

impl DuplicateFinder {
    pub fn find_duplicates(&mut self, editor_text: String) {
        let lines: Vec<&str> = editor_text.split('\n').collect();

        let mut counts: HashMap<&str, usize> = HashMap::with_capacity(lines.len());
        for &line in &lines {
            if !line.is_empty() {
                *counts.entry(line).or_insert(0) += 1;
            }
        }

        self.duplicate_lines = lines
            .into_iter()
            .enumerate()
            .filter_map(|(idx, line)| {
                if !line.is_empty() && counts.get(line).copied().unwrap_or(0) > 1 {
                    Some(NewLine {
                        line_number: idx + 1,
                        content: line.to_string(),
                    })
                } else {
                    None
                }
            })
            .collect();
    }

    pub fn remove_duplicates(editor_text: String) -> String {
        let mut seen = HashSet::new();
        let mut lines = Vec::new();

        for line in editor_text.lines() {
            if line.is_empty() || seen.insert(line) {
                lines.push(line);
            }
        }

        lines.join("\n")
    }
}

#[cfg(test)]
mod duplicates_should {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("", vec![])]
    #[case("\n", vec![])]
    #[case("\n\n", vec![])]
    #[case("hi\nhi", vec![NewLine { line_number: 1, content: "hi".to_string() }, NewLine { line_number: 2, content: "hi".to_string() }])]
    #[case("hi\nhi\nlow", vec![NewLine { line_number: 1, content: "hi".to_string() }, NewLine { line_number: 2, content: "hi".to_string() }])]
    #[case("high\nhi\nhi\nlow", vec![NewLine { line_number: 2, content: "hi".to_string() }, NewLine { line_number: 3, content: "hi".to_string() }])]
    #[case("\n\nhi\nhi\nlow\ntnt\nlow\nspade\nhi", vec![NewLine { line_number: 3, content: "hi".to_string() }, NewLine { line_number: 4, content: "hi".to_string() }, NewLine { line_number: 5, content: "low".to_string() }, NewLine { line_number: 7, content: "low".to_string() }, NewLine { line_number: 9, content: "hi".to_string() }])]
    fn test_find_duplicates(
        #[case] editor_text: String,
        #[case] expected_duplicates: Vec<NewLine>,
    ) {
        // Given
        let mut duplicate_finder = DuplicateFinder {
            ..Default::default()
        };

        // When
        duplicate_finder.find_duplicates(editor_text);

        // Then
        pretty_assertions::assert_eq!(expected_duplicates, duplicate_finder.duplicate_lines);
    }

    #[rstest]
    #[case("", "")]
    #[case("\n", "")]
    #[case("\n\n", "\n")]
    #[case("hi", "hi")]
    #[case("hi\nhi", "hi")]
    #[case("hi\nhi\nthere", "hi\nthere")]
    #[case("hi\nhi\nthere\nthere", "hi\nthere")]
    #[case("hi\nhi\nthere\nwhere", "hi\nthere\nwhere")]
    #[case("hi\n\nhi\nthere\n\nwhere", "hi\n\nthere\n\nwhere")]
    #[case("\n\nhi\nhi\nlow\ntnt\nlow\nspade\nhi", "\n\nhi\nlow\ntnt\nspade")]
    fn test_remove_duplicates(#[case] editor_text: String, #[case] expected_content: String) {
        // When
        let content = DuplicateFinder::remove_duplicates(editor_text);

        // Then
        pretty_assertions::assert_eq!(expected_content, content);
    }
}
