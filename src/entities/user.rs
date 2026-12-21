use serde::{Deserialize, Serialize};

use crate::utils::deserialize_utils::is_false;

/// This object represents a Telegram user or bot.
///
/// API Reference: [link](https://core.telegram.org/bots/api/#user)
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    /// Unique identifier for this user or bot. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    pub id: i64,

    /// *True*, if this user is a bot
    pub is_bot: bool,

    /// User's or bot's first name
    pub first_name: String,

    /// *Optional*. User's or bot's last name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,

    /// *Optional*. User's or bot's username
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    /// *Optional*. [IETF language tag](https://en.wikipedia.org/wiki/IETF_language_tag) of the user's language
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,

    /// *Optional*. *True*, if this user is a Telegram Premium user
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_premium: bool,

    /// *Optional*. *True*, if this user added the bot to the attachment menu
    #[serde(default, skip_serializing_if = "is_false")]
    pub added_to_attachment_menu: bool,
}

// Divider: all content below this line will be preserved after code regen

use crate::{
    api::Api, entities::misc::chat_id::ChatId,
    methods::delete_all_message_reactions::DeleteAllMessageReactionsRequest,
};

impl User {
    #[must_use]
    pub fn get_url(&self) -> String {
        if let Some(username) = &self.username {
            format!("https://t.me/{username}")
        } else {
            // Will only work in bot api
            format!("tg://user?id={}", self.id)
        }
    }

    #[must_use]
    pub fn full_name(&self) -> String {
        match &self.last_name {
            Some(last) => format!("{} {}", self.first_name, last),
            None => self.first_name.clone(),
        }
    }

    #[must_use]
    pub fn mention_html(&self) -> String {
        if let Some(username) = &self.username {
            format!("@{username}")
        } else {
            format!(
                "<a href=\"tg://user?id={}\">{}</a>",
                self.id,
                self.full_name()
            )
        }
    }

    /// Use this method to remove up to 10000 recent reactions in a group or a supergroup chat added by a given user or chat. The bot must have the 'can\_delete\_messages' administrator right in the chat. Returns *True* on success.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#deleteallmessagereactions)
    pub fn delete_all_message_reactions<'a>(
        &'a self,
        api: &'a Api,
        chat_id: impl Into<ChatId>,
    ) -> DeleteAllMessageReactionsRequest<'a> {
        api.delete_all_message_reactions(chat_id).user_id(self.id)
    }
}
