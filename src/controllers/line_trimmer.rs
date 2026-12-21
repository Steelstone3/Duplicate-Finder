use crate::models::duplicate_finder::DuplicateFinder;

impl DuplicateFinder {
    pub fn trim_lines(&self, editor_text: String) -> String {
        let mut result = String::with_capacity(editor_text.len());
        let mut consecutive_newlines = 0;

        for ch in editor_text.chars() {
            if ch != '\n' {
                consecutive_newlines = 0;
                result.push(ch);
                continue;
            }

            consecutive_newlines += 1;
            if consecutive_newlines <= 2 {
                result.push(ch);
            }
        }

        result
    }
}

#[cfg(test)]
mod line_search_should {
    use crate::models::duplicate_finder::DuplicateFinder;
    use rstest::rstest;

    #[rstest]
    #[case("", "")]
    #[case("\n", "\n")]
    #[case("\n\n", "\n\n")]
    #[case("\n\n\n", "\n\n")]
    #[case("hi\nhi", "hi\nhi")]
    #[case("hi\n\nhi", "hi\n\nhi")]
    #[case("hi\n\n\nhi", "hi\n\nhi")]
    #[case("hi\n\n\n\n\nhi", "hi\n\nhi")]
    fn test_trim_lines(#[case] editor_text: String, #[case] expected_editor_text: String) {
        // Given
        let duplicate_finder = DuplicateFinder {
            content: editor_text.clone(),
            ..Default::default()
        };

        // When
        let content = duplicate_finder.trim_lines(editor_text.clone());

        // Then
        pretty_assertions::assert_eq!(expected_editor_text, content)
    }
}
