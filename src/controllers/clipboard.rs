use std::sync::Arc;

use crate::{commands::messages::Message, models::duplicate_finder::DuplicateFinder};
use iced::{Task, clipboard, widget::text_editor};

impl DuplicateFinder {
    pub fn copy_text_to_clipboard(&self) -> Task<Message> {
        clipboard::write(self.get_editor_text())
    }

    pub fn paste_from_clipboard(&self) -> Task<Message> {
        clipboard::read().map(Message::ReplaceEditorFromClipboard)
    }

    pub fn replace_editor_from_clipboard(&mut self, clipboard_text: Option<String>) {
        let Some(text) = clipboard_text else {
            return;
        };

        self.application_state
            .content
            .perform(text_editor::Action::SelectAll);

        self.application_state
            .content
            .perform(text_editor::Action::Edit(text_editor::Edit::Paste(
                Arc::new(text),
            )));
    }
}
