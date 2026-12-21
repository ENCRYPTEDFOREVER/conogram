use conogram_derives::Request;
use serde::Serialize;

use crate::entities::bot_full_info::BotFullInfo;

/// A simple method for testing your bot's authentication token. Requires no parameters. Returns information about the bot in the form of a [BotFullInfo](https://core.telegram.org/bots/api/#botfullinfo) object.
///
/// API Reference: [link](https://core.telegram.org/bots/api/#getme)
#[derive(Debug, Clone, Serialize, Request)]
#[conogram(result = BotFullInfo)]
pub struct GetMeParams {}

// Divider: all content below this line will be preserved after code regen
