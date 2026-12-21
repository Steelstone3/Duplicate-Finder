use iced::Task;

use crate::{
    commands::messages::Message, controllers::copy_to_clipboard::copy_text_to_clipboard,
    models::duplicate_finder::DuplicateFinder,
};

impl DuplicateFinder {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::MenuBar => Task::none(),
            Message::SelectedTabChanged(tab_identifier) => {
                self.switch_tab(tab_identifier);
                Task::none()
            }
            Message::FileNew => {
                *self = DuplicateFinder::default();
                Task::none()
            }
            Message::EditUndo => Task::none(),
            Message::EditRedo => Task::none(),
            Message::ViewPrependLineNumbersPressed => {
                let editor_content = self.get_editor_text();
                let content = self.toggle_prepend_line_numbers(editor_content);
                self.refresh_editor(content);
                Task::none()
            }
            Message::ViewThemeChanged => {
                self.switch_theme();
                Task::none()
            }
            Message::EditorChanged(action) => {
                self.application_state.content.perform(action);
                Task::none()
            }
            Message::CopyTextToClipboard => copy_text_to_clipboard(self.get_editor_text()),
            Message::DuplicateSearchPressed => {
                let editor_content = self.get_editor_text();
                let content = self.remove_prepend(editor_content);
                self.refresh_editor(content);
                self.find_duplicates(self.get_editor_text());
                Task::none()
            }
            Message::TrimNewlineWhitespacePressed => {
                let editor_content = self.get_editor_text();
                let content = self.remove_prepend(editor_content);
                self.refresh_editor(content);
                let content = self.trim_lines(self.get_editor_text());
                self.refresh_editor(content);
                Task::none()
            }
            Message::DuplicateRemovePressed => {
                let editor_content = self.get_editor_text();
                let content = self.remove_prepend(editor_content);
                self.refresh_editor(content);
                let filtered_content = self.remove_duplicates(self.get_editor_text());
                self.refresh_editor(filtered_content);
                self.find_duplicates(self.get_editor_text());
                Task::none()
            }
            Message::SearchKeywordChanged(search_keyword) => {
                self.search_keyword = search_keyword;
                Task::none()
            }
            Message::FindLinesPressed => {
                self.find_search_keyword(self.get_editor_text());
                Task::none()
            }
            Message::FoundLinesSubStringRemovedPressed => {
                let editor_content = self.get_editor_text();
                let content = self.remove_prepend(editor_content);
                self.refresh_editor(content);
                let filtered_content = self.remove_search_substring(self.get_editor_text());
                self.refresh_editor(filtered_content);
                self.find_search_keyword(self.get_editor_text());
                Task::none()
            }
            Message::FoundLinesRemovedPressed => {
                let editor_content = self.get_editor_text();
                let content = self.remove_prepend(editor_content);
                self.refresh_editor(content);
                let filtered_content = self.remove_search_keyword(self.get_editor_text());
                self.refresh_editor(filtered_content);
                self.find_search_keyword(self.get_editor_text());
                Task::none()
            }
        }
    }
}
