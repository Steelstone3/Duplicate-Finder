use crate::commands::messages::Message;
use iced::{Task, clipboard};

pub fn copy_text_to_clipboard(content: String) -> Task<Message> {
    let normalized = content.replace("\r\n", "\n");
    clipboard::write(normalized)
}
