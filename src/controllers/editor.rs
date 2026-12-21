use crate::models::duplicate_finder::DuplicateFinder;
use iced::widget::text_editor::Content;

impl DuplicateFinder {
    pub fn get_editor_text(&self) -> String {
        self.application_state.content.text()
    }

    pub fn refresh_editor(&mut self, content: String) {
        self.application_state.content = Content::with_text(&content);
    }
}
