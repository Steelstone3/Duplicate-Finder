use crate::models::{duplicate_finder::DuplicateFinder, new_line::NewLine};

impl DuplicateFinder {
    pub fn find_search_keyword(&mut self, editor_text: String) {
        self.found_lines.clear();

        if self.search_keyword.is_empty() {
            return;
        }

        self.found_lines = editor_text
            .lines()
            .enumerate()
            .filter(|(_, line)| line.contains(&self.search_keyword))
            .map(|(index, line)| NewLine {
                line_number: index + 1,
                content: line.to_string(),
            })
            .collect();
    }

    pub fn remove_search_keyword(&self, editor_text: String) -> String {
        if self.search_keyword.is_empty() {
            return editor_text;
        }

        editor_text
            .split('\n')
            .filter(|line| !line.contains(&self.search_keyword))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn remove_search_substring(&self, editor_text: String) -> String {
        if self.search_keyword.is_empty() {
            return editor_text;
        }

        editor_text.replace(&self.search_keyword, "")
    }
}

#[cfg(test)]
mod line_search_should {
    use crate::models::duplicate_finder::DuplicateFinder;
    use crate::models::new_line::NewLine;
    use rstest::rstest;

    #[rstest]
    #[case("", "", vec![])]
    #[case("", "\n\n", vec![])]
    #[case("hi", "hi\nhi", vec![NewLine { line_number: 1, content: "hi".to_string() }, NewLine { line_number: 2, content: "hi".to_string() }])]
    #[case("hi", "hi\nhi\nlow", vec![NewLine { line_number: 1, content: "hi".to_string() }, NewLine { line_number: 2, content: "hi".to_string() }])]
    #[case("", "hi\nhi\nlow", vec![])]
    #[case("high", "high\nhi\nhi\nlow", vec![NewLine { line_number: 1, content: "high".to_string() }])]
    #[case("hi", "\n\nhi\nhi\nlow\ntnt\nlow\nspade\nhi", vec![NewLine { line_number: 3, content: "hi".to_string() }, NewLine { line_number: 4, content: "hi".to_string() }, NewLine { line_number: 9, content: "hi".to_string() }])]
    #[case("spade", "\n\nhi\nhi\nlow\ntnt\nlow\nspade\nhi", vec![NewLine { line_number: 8, content: "spade".to_string() }])]
    fn test_find_search_keyword(
        #[case] search_keyword: String,
        #[case] editor_text: String,
        #[case] expected_found_lines: Vec<NewLine>,
    ) {
        // Given
        let mut duplicate_finder = DuplicateFinder {
            search_keyword,
            ..Default::default()
        };

        // When
        duplicate_finder.find_search_keyword(editor_text);

        // Then
        pretty_assertions::assert_eq!(expected_found_lines, duplicate_finder.found_lines);
    }

    #[rstest]
    #[case("", "\n\n", "\n\n")]
    #[case("hi", "hi\nhi", "")]
    #[case("hi", "hi\nhigh", "")]
    #[case("hi", "low\nhi", "low")]
    #[case("hi", "this\nlow", "low")]
    #[case("high", "high\nhi\nhi\nlow", "hi\nhi\nlow")]
    fn test_remove_search_keyword(
        #[case] search_keyword: String,
        #[case] editor_text: String,
        #[case] expected_content: String,
    ) {
        // Given
        let duplicate_finder = DuplicateFinder {
            search_keyword,
            ..Default::default()
        };

        // When
        let content = duplicate_finder.remove_search_keyword(editor_text);

        // Then
        pretty_assertions::assert_eq!(expected_content, content);
    }

    #[rstest]
    #[case("", "", "")]
    #[case("", "\n\n", "\n\n")]
    #[case("hi", "hi\nhi", "\n")]
    #[case("hi", "hi\nhigh", "\ngh")]
    #[case("hi", "hi\nhiyep\nlow\nlow", "\nyep\nlow\nlow")]
    #[case("high", "\nhighyep\nhi\nhi\nlow", "\nyep\nhi\nhi\nlow")]
    #[case(
        "hi",
        "\n\n\nhiyep\nhi\nlow\ntnt\nlow\nspade\nhi",
        "\n\n\nyep\n\nlow\ntnt\nlow\nspade\n"
    )]
    #[case(
        "spade",
        "\n\nhi\nhi\nlow\ntnt\nlow\nspade\nhi",
        "\n\nhi\nhi\nlow\ntnt\nlow\n\nhi"
    )]
    fn test_remove_search_substring(
        #[case] search_keyword: String,
        #[case] editor_text: String,
        #[case] expected_content: String,
    ) {
        // Given
        let duplicate_finder = DuplicateFinder {
            search_keyword,
            ..Default::default()
        };

        // When
        let content = duplicate_finder.remove_search_substring(editor_text);

        // Then
        pretty_assertions::assert_eq!(expected_content, content);
    }
}
