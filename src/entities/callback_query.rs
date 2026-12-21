use serde::{Deserialize, Serialize};

use crate::entities::{maybe_inaccessible_message::MaybeInaccessibleMessage, user::User};

/// This object represents an incoming callback query from a callback button in an [inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) or in a [rich message](https://core.telegram.org/bots/api/#richmessage). If the button that originated the query belongs to a message sent by the bot, the field *message* will be present, unless the field *inline\_message\_id* is used instead as specified by the parameter *callback\_query\_mode* of the method [setMySettings](https://core.telegram.org/bots/api/#setmysettings). If the button belongs to a message sent via the bot (in [inline mode](https://core.telegram.org/bots/api/#inline-mode)), the field *inline\_message\_id* will be present. Exactly one of the fields *data* or *game\_short\_name* will be present.
///
/// API Reference: [link](https://core.telegram.org/bots/api/#callbackquery)
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CallbackQuery {
    /// Unique identifier for this query
    pub id: String,

    /// Sender
    pub from: User,

    /// *Optional*. Message sent by the bot with the callback button that originated the query
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<Box<MaybeInaccessibleMessage>>,

    /// *Optional*. Identifier of the message sent via the bot in inline mode, that originated the query. Can also be present for messages sent by the bot, depending on the parameter *callback\_query\_mode* of the method [setMySettings](https://core.telegram.org/bots/api/#setmysettings).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,

    /// Global identifier, uniquely corresponding to the chat to which the message with the callback button was sent. Useful for high scores in [games](https://core.telegram.org/bots/api/#games).
    pub chat_instance: String,

    /// *Optional*. Data associated with the callback button. Be aware that the message that originated the query can contain no callback buttons with this data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,

    /// *Optional*. Short name of a [Game](https://core.telegram.org/bots/api/#game) to be returned, serves as the unique identifier for the game
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_short_name: Option<String>,
}

// Divider: all content below this line will be preserved after code regen
use super::message::Message;
use crate::{api::Api, methods::answer_callback_query::AnswerCallbackQueryRequest};

impl CallbackQuery {
    /// Use this method to send answers to callback queries sent from [inline keyboards](https://core.telegram.org/bots/features#inline-keyboards). The answer will be displayed to the user as a notification at the top of the chat screen or as an alert. On success, *True* is returned.
    ///
    /// Alternatively, the user can be redirected to the specified Game URL. For this option to work, you must first create a game for your bot via [@BotFather](https://t.me/botfather) and accept the terms. Otherwise, you may use links like `t.me/your_bot?start=XXXX` that open your bot with a parameter.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#answercallbackquery)
    pub fn answer<'a>(&'a self, api: &'a Api) -> AnswerCallbackQueryRequest<'a> {
        api.answer_callback_query(&self.id)
    }

    /// An alert will be shown by the client instead of a notification at the top of the chat screen
    /// Use this method to send answers to callback queries sent from [inline keyboards](https://core.telegram.org/bots/features#inline-keyboards). The answer will be displayed to the user as a notification at the top of the chat screen or as an alert. On success, *True* is returned.
    ///
    /// Alternatively, the user can be redirected to the specified Game URL. For this option to work, you must first create a game for your bot via [@BotFather](https://t.me/botfather) and accept the terms. Otherwise, you may use links like `t.me/your_bot?start=XXXX` that open your bot with a parameter.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#answercallbackquery)
    pub fn alert<'a>(
        &'a self,
        api: &'a Api,
        text: impl Into<String>,
    ) -> AnswerCallbackQueryRequest<'a> {
        api.answer_callback_query(&self.id)
            .show_alert(true)
            .text(text)
    }

    /// Notification at the top of the chat screen will be shown instead of alert
    /// Use this method to send answers to callback queries sent from [inline keyboards](https://core.telegram.org/bots/features#inline-keyboards). The answer will be displayed to the user as a notification at the top of the chat screen or as an alert. On success, *True* is returned.
    ///
    /// Alternatively, the user can be redirected to the specified Game URL. For this option to work, you must first create a game for your bot via [@BotFather](https://t.me/botfather) and accept the terms. Otherwise, you may use links like `t.me/your_bot?start=XXXX` that open your bot with a parameter.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#answercallbackquery)
    pub fn snackbar<'a>(
        &'a self,
        api: &'a Api,
        text: impl Into<String>,
    ) -> AnswerCallbackQueryRequest<'a> {
        api.answer_callback_query(&self.id)
            .show_alert(false)
            .text(text)
    }

    /// Backwards compatibility (Bot API <7.0)
    ///
    /// _Optional._ Message sent by the bot with the callback button that originated the query
    #[must_use]
    pub fn message(&self) -> Option<&Message> {
        self.message.as_ref().and_then(|m| m.as_ref().into())
    }
}
