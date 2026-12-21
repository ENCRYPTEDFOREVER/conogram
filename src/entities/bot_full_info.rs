use serde::{Deserialize, Serialize};

/// This object contains full information about the bot itself.
///
/// API Reference: [link](https://core.telegram.org/bots/api/#botfullinfo)
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BotFullInfo {
    /// Unique identifier for this bot. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    pub id: i64,

    /// Always *True*
    pub is_bot: bool,

    /// Bot's first name
    pub first_name: String,

    /// *Optional*. Bot's username
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    /// *Optional*. If non-empty, the list of all [active usernames](https://telegram.org/blog/topics-in-groups-collectible-usernames#collectible-usernames) of the bot
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active_usernames: Vec<String>,

    /// *True*, if the bot can be added to groups
    pub can_join_groups: bool,

    /// *True*, if [privacy mode](https://core.telegram.org/bots/features#privacy-mode) is disabled for the bot
    pub can_read_all_group_messages: bool,

    /// *True*, if the bot supports guest queries from chats it is not a member of
    pub supports_guest_queries: bool,

    /// *True*, if the bot supports inline queries
    pub supports_inline_queries: bool,

    /// *Optional*. Placeholder for inline queries, which is shown in the input field after the bot's username; omitted if the default placeholder is used
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_query_placeholder: Option<String>,

    /// *True*, if the bot requests the location of the user with every inline query
    pub needs_inline_query_location: bool,

    /// *True*, if the bot can be connected to a user account to manage it
    pub can_connect_to_business: bool,

    /// *True*, if the bot has a main Web App
    pub has_main_web_app: bool,

    /// *True*, if the bot has forum topic mode enabled in private chats
    pub has_topics_enabled: bool,

    /// *True*, if the bot allows users to create and delete topics in private chats
    pub allows_users_to_create_topics: bool,

    /// *True*, if topics in private chats with the bot are shown in a sidebar
    pub has_topic_sidebar: bool,

    /// *True*, if other bots can be created to be controlled by the bot
    pub can_manage_bots: bool,

    /// *True*, if the bot supports join request queries and can be assigned to process them
    pub supports_join_request_queries: bool,
}

// Divider: all content below this line will be preserved after code regen

use crate::entities::user::User;

impl BotFullInfo {
    /// Backwards compatibility with Bot API <= 10.4
    #[must_use]
    pub fn full_name(&self) -> String {
        self.first_name.clone()
    }

    /// Backwards compatibility with Bot API <= 10.4
    #[must_use]
    pub fn user(&self) -> User {
        User {
            id: self.id,
            is_bot: true,
            first_name: self.first_name.clone(),
            username: self.username.clone(),
            ..Default::default()
        }
    }
}
