use crate::models::duplicate_finder::DuplicateFinder;

impl DuplicateFinder {
    pub fn extract_urls(editor_text: String) -> String {
        const PREFIXES: [&str; 3] = ["https://", "http://", "www."];

        editor_text
            .split_inclusive('\n')
            .map(|chunk| {
                let (line, ending) = match chunk.strip_suffix('\n') {
                    Some(prefix) => (prefix, "\n"),
                    None => (chunk, ""),
                };

                let extracted = PREFIXES
                    .iter()
                    .filter_map(|prefix| line.find(prefix))
                    .min()
                    .map(|start| {
                        let rest = &line[start..];
                        match rest.find(char::is_whitespace) {
                            Some(end) => &rest[..end],
                            None => rest,
                        }
                    })
                    .unwrap_or(line);

                format!("{extracted}{ending}")
            })
            .collect()
    }
}

#[cfg(test)]
mod url_extractor_should {
    use rstest::rstest;

    use crate::models::duplicate_finder::DuplicateFinder;

    #[rstest]
    #[case("", "")]
    #[case("abc", "abc")]
    #[case("abc\nacc\n", "abc\nacc\n")]
    #[case(
        "abc https://www.youtube.com/watch?v=qjaLTEpK9kg",
        "https://www.youtube.com/watch?v=qjaLTEpK9kg"
    )]
    #[case(
        "abc https://www.youtube.com/watch?v=q_fs75lx4iM",
        "https://www.youtube.com/watch?v=q_fs75lx4iM"
    )]
    #[case(
        "abc www.youtube.com/watch?v=qjaLTEpK9kg",
        "www.youtube.com/watch?v=qjaLTEpK9kg"
    )]
    #[case(
        "abc https://www.youtube.com/watch?v=qjaLTEpK9kg\nabc https://www.youtube.com/watch?v=q_fs75lx4iM",
        "https://www.youtube.com/watch?v=qjaLTEpK9kg\nhttps://www.youtube.com/watch?v=q_fs75lx4iM"
    )]
    #[case(
        "abc https://www.youtube.com/watch?v=qjaLTEpK9kg\nabc https://www.youtube.com/watch?v=qjaLTEpK9kg\n\n",
        "https://www.youtube.com/watch?v=qjaLTEpK9kg\nhttps://www.youtube.com/watch?v=qjaLTEpK9kg\n\n"
    )]
    fn test_find_search_keyword(#[case] editor_text: String, #[case] expected_content: String) {
        // When
        let content = DuplicateFinder::extract_urls(editor_text);

        // Then
        pretty_assertions::assert_eq!(expected_content, content);
    }
}
