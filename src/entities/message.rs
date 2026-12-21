use serde::{Deserialize, Serialize};

use crate::{
    entities::{
        animation::Animation, audio::Audio, chat::Chat, chat_background::ChatBackground,
        chat_boost_added::ChatBoostAdded, chat_owner_changed::ChatOwnerChanged,
        chat_owner_left::ChatOwnerLeft, chat_shared::ChatShared, checklist::Checklist,
        checklist_tasks_added::ChecklistTasksAdded, checklist_tasks_done::ChecklistTasksDone,
        community_chat_added::CommunityChatAdded, community_chat_joined::CommunityChatJoined,
        community_chat_removed::CommunityChatRemoved, contact::Contact, dice::Dice,
        direct_message_price_changed::DirectMessagePriceChanged,
        direct_messages_topic::DirectMessagesTopic, document::Document,
        external_reply_info::ExternalReplyInfo, forum_topic_closed::ForumTopicClosed,
        forum_topic_created::ForumTopicCreated, forum_topic_edited::ForumTopicEdited,
        forum_topic_reopened::ForumTopicReopened, game::Game,
        general_forum_topic_hidden::GeneralForumTopicHidden,
        general_forum_topic_unhidden::GeneralForumTopicUnhidden, gift_info::GiftInfo,
        giveaway::Giveaway, giveaway_completed::GiveawayCompleted,
        giveaway_created::GiveawayCreated, giveaway_winners::GiveawayWinners,
        inline_keyboard_markup::InlineKeyboardMarkup, invoice::Invoice,
        link_preview_options::LinkPreviewOptions, live_photo::LivePhoto, location::Location,
        managed_bot_created::ManagedBotCreated,
        maybe_inaccessible_message::MaybeInaccessibleMessage,
        message_auto_delete_timer_changed::MessageAutoDeleteTimerChanged,
        message_entity::MessageEntity, message_origin::MessageOrigin,
        misc::message_effects::MessageEffect, paid_media_info::PaidMediaInfo,
        paid_message_price_changed::PaidMessagePriceChanged,
        paid_messages_waived::PaidMessagesWaived, passport_data::PassportData,
        photo_size::PhotoSize, poll::Poll, poll_option_added::PollOptionAdded,
        poll_option_deleted::PollOptionDeleted, proximity_alert_triggered::ProximityAlertTriggered,
        refunded_payment::RefundedPayment, rich_message::RichMessage, sticker::Sticker,
        story::Story, successful_payment::SuccessfulPayment,
        suggested_post_approval_failed::SuggestedPostApprovalFailed,
        suggested_post_approved::SuggestedPostApproved,
        suggested_post_declined::SuggestedPostDeclined, suggested_post_info::SuggestedPostInfo,
        suggested_post_paid::SuggestedPostPaid, suggested_post_refunded::SuggestedPostRefunded,
        text_quote::TextQuote, ton_wallet_transfer::TonWalletTransfer,
        unique_gift_info::UniqueGiftInfo, user::User, users_shared::UsersShared, venue::Venue,
        video::Video, video_chat_ended::VideoChatEnded,
        video_chat_participants_invited::VideoChatParticipantsInvited,
        video_chat_scheduled::VideoChatScheduled, video_chat_started::VideoChatStarted,
        video_note::VideoNote, voice::Voice, web_app_data::WebAppData, widget::Widget,
        write_access_allowed::WriteAccessAllowed,
    },
    utils::deserialize_utils::is_false,
};

/// This object represents a message.
///
/// API Reference: [link](https://core.telegram.org/bots/api/#message)
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Message {
    /// Unique message identifier inside this chat; 0 for ephemeral messages. In specific instances (e.g., a message containing a video sent to a big chat), the server might automatically schedule a message instead of sending it immediately. In such cases, this field will be 0 and the relevant message will be unusable until it is actually sent.
    pub message_id: i64,

    /// *Optional*. Unique identifier of a message thread or forum topic to which the message belongs; for supergroups and private chats only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,

    /// *Optional*. Information about the direct messages chat topic that contains the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic: Option<DirectMessagesTopic>,

    /// *Optional*. Sender of the message; may be empty for messages sent to channels. For backward compatibility, if the message was sent on behalf of a chat, the field contains a fake sender user in non-channel chats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<User>,

    /// *Optional*. Sender of the message when sent on behalf of a chat. For example, the supergroup itself for messages sent by its anonymous administrators or a linked channel for messages automatically forwarded to the channel's discussion group. For backward compatibility, if the message was sent on behalf of a chat, the field *from* contains a fake sender user in non-channel chats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_chat: Option<Box<Chat>>,

    /// *Optional*. If the sender of the message boosted the chat, the number of boosts added by the user
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_boost_count: Option<i64>,

    /// *Optional*. The bot that actually sent the message on behalf of the business account. Available only for outgoing messages sent on behalf of the connected business account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_business_bot: Option<User>,

    /// *Optional*. Tag or custom title of the sender of the message; for supergroups only
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_tag: Option<String>,

    /// *Optional*. For ephemeral messages, the user who received the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver_user: Option<User>,

    /// *Optional*. For ephemeral messages, identifier of the ephemeral message inside this chat. The identifier may be reused for another ephemeral message after the message is deleted or expires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_id: Option<i64>,

    /// Date the message was sent in Unix time. It is always a positive number, representing a valid date.
    pub date: i64,

    /// *Optional*. The unique identifier for the guest query. Use this identifier with the method [answerGuestQuery](https://core.telegram.org/bots/api/#answerguestquery) to send a response message. If non-empty, the message belongs to the chat where the guest bot was summoned, which may not coincide with other existing bot chats sharing the same identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_query_id: Option<String>,

    /// *Optional*. Unique identifier of the business connection from which the message was received. If non-empty, the message belongs to a chat of the corresponding business account that is independent from any potential bot chat which might share the same identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,

    /// Chat the message belongs to
    pub chat: Box<Chat>,

    /// *Optional*. Information about the original message for forwarded messages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forward_origin: Option<MessageOrigin>,

    /// *Optional*. *True*, if the message is sent to a topic in a forum supergroup or a private chat with the bot
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_topic_message: bool,

    /// *Optional*. *True*, if the message is a channel post that was automatically forwarded to the connected discussion group
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_automatic_forward: bool,

    /// *Optional*. For replies in the same chat and message thread, the original message. Note that the [Message](https://core.telegram.org/bots/api/#message) object in this field will not contain further *reply\_to\_message* fields even if it itself is a reply. If the message is a reply to an ephemeral message, then this field may be omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_message: Option<Box<Self>>,

    /// *Optional*. Information about the message that is being replied to, which may come from another chat or forum topic
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_reply: Option<ExternalReplyInfo>,

    /// *Optional*. For replies that quote part of the original message, the quoted part of the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<TextQuote>,

    /// *Optional*. For replies to a story, the original story
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_story: Option<Story>,

    /// *Optional*. Identifier of the specific checklist task that is being replied to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_checklist_task_id: Option<i64>,

    /// *Optional*. Persistent identifier of the specific poll option that is being replied to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_poll_option_id: Option<String>,

    /// *Optional*. Bot through which the message was sent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_bot: Option<User>,

    /// *Optional*. For a message sent by a guest bot, this is the user whose original message triggered the bot's response
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_bot_caller_user: Option<User>,

    /// *Optional*. For a message sent by a guest bot, this is the chat whose original message triggered the bot's response
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_bot_caller_chat: Option<Box<Chat>>,

    /// *Optional*. Date the message was last edited in Unix time
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_date: Option<i64>,

    /// *Optional*. *True*, if the message can't be forwarded
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_protected_content: bool,

    /// *Optional*. *True*, if the message was sent by an implicit action, for example, as an away or a greeting business message, or as a scheduled message
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_from_offline: bool,

    /// *Optional*. *True*, if the message is a paid post. Note that such posts must not be deleted for 24 hours to receive the payment and can't be edited.
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_paid_post: bool,

    /// *Optional*. The unique identifier inside this chat of a media message group this message belongs to
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_group_id: Option<String>,

    /// *Optional*. Signature of the post author for messages in channels, or the custom title of an anonymous group administrator
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,

    /// *Optional*. The number of Telegram Stars that were paid by the sender of the message to send it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_star_count: Option<i64>,

    /// *Optional*. For text messages, the actual UTF-8 text of the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,

    /// *Optional*. For text messages, special entities like usernames, URLs, bot commands, etc. that appear in the text
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<MessageEntity>,

    /// *Optional*. Options used for link preview generation for the message, if it is a text message and link preview options were changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<LinkPreviewOptions>,

    /// *Optional*. Information about suggested post parameters if the message is a suggested post in a channel direct messages chat. If the message is an approved or declined suggested post, then it can't be edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_info: Option<SuggestedPostInfo>,

    /// *Optional*. Unique identifier of the message effect added to the message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_id: Option<MessageEffect>,

    /// *Optional*. Message is a rich formatted message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rich_message: Option<RichMessage>,

    /// *Optional*. Message is an animation, information about the animation. For backward compatibility, when this field is set, the *document* field will also be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,

    /// *Optional*. Message is an audio file, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Audio>,

    /// *Optional*. Message is a general file, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,

    /// *Optional*. Message is a live photo, information about the live photo. For backward compatibility, when this field is set, the *photo* field will also be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<LivePhoto>,

    /// *Optional*. Message contains paid media; information about the paid media
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media: Option<PaidMediaInfo>,

    /// *Optional*. Message is a photo, available sizes of the photo
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub photo: Vec<PhotoSize>,

    /// *Optional*. Message is a sticker, information about the sticker
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<Sticker>,

    /// *Optional*. Message is a forwarded story
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<Story>,

    /// *Optional*. Message is a video, information about the video
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<Video>,

    /// *Optional*. Message is a [video note](https://telegram.org/blog/video-messages-and-telescope), information about the video message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_note: Option<VideoNote>,

    /// *Optional*. Message is a voice message, information about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<Voice>,

    /// *Optional*. Message is an HTML widget, information about the widget
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget: Option<Widget>,

    /// *Optional*. Caption for the animation, audio, document, live photo, paid media, photo, video, voice, or widget
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,

    /// *Optional*. For messages with a caption, special entities like usernames, URLs, bot commands, etc. that appear in the caption
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub caption_entities: Vec<MessageEntity>,

    /// *Optional*. *True*, if the caption must be shown above the message media or the widget
    #[serde(default, skip_serializing_if = "is_false")]
    pub show_caption_above_media: bool,

    /// *Optional*. *True*, if the message media is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "is_false")]
    pub has_media_spoiler: bool,

    /// *Optional*. Message is a checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist: Option<Checklist>,

    /// *Optional*. Message is a shared contact, information about the contact
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<Contact>,

    /// *Optional*. Message is a dice with random value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dice: Option<Dice>,

    /// *Optional*. Message is a game, information about the game. [More about games »](https://core.telegram.org/bots/api/#games)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<Game>,

    /// *Optional*. Message is a native poll, information about the poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Poll>,

    /// *Optional*. Message is a venue, information about the venue. For backward compatibility, when this field is set, the *location* field will also be set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<Venue>,

    /// *Optional*. Message is a shared location, information about the location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,

    /// *Optional*. New members that were added to the group or supergroup and information about them (the bot itself may be one of these members)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new_chat_members: Vec<User>,

    /// *Optional*. A member was removed from the group, information about them (this member may be the bot itself)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_chat_member: Option<User>,

    /// *Optional*. Service message: chat owner has left
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_owner_left: Option<ChatOwnerLeft>,

    /// *Optional*. Service message: chat owner has changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_owner_changed: Option<ChatOwnerChanged>,

    /// *Optional*. A chat title was changed to this value
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_title: Option<String>,

    /// *Optional*. A chat photo was changed to this value
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new_chat_photo: Vec<PhotoSize>,

    /// *Optional*. Service message: the chat photo was deleted
    #[serde(default, skip_serializing_if = "is_false")]
    pub delete_chat_photo: bool,

    /// *Optional*. Service message: the group has been created
    #[serde(default, skip_serializing_if = "is_false")]
    pub group_chat_created: bool,

    /// *Optional*. Service message: the supergroup has been created. This field can't be received in a message coming through updates, because a bot can't be a member of a supergroup when it is created. It can only be found in reply\_to\_message if someone replies to the very first message in a directly created supergroup.
    #[serde(default, skip_serializing_if = "is_false")]
    pub supergroup_chat_created: bool,

    /// *Optional*. Service message: the channel has been created. This field can't be received in a message coming through updates, because a bot can't be a member of a channel when it is created. It can only be found in reply\_to\_message if someone replies to the very first message in a channel.
    #[serde(default, skip_serializing_if = "is_false")]
    pub channel_chat_created: bool,

    /// *Optional*. Service message: auto-delete timer settings changed in the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_auto_delete_timer_changed: Option<MessageAutoDeleteTimerChanged>,

    /// *Optional*. The group has been migrated to a supergroup with the specified identifier. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_to_chat_id: Option<i64>,

    /// *Optional*. The supergroup has been migrated from a group with the specified identifier. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_from_chat_id: Option<i64>,

    /// *Optional*. Specified message was pinned. Note that the [Message](https://core.telegram.org/bots/api/#message) object in this field will not contain further *reply\_to\_message* fields even if it itself is a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_message: Option<Box<MaybeInaccessibleMessage>>,

    /// *Optional*. Message is an invoice for a [payment](https://core.telegram.org/bots/api/#payments), information about the invoice. [More about payments »](https://core.telegram.org/bots/api/#payments)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice: Option<Invoice>,

    /// *Optional*. Message is a service message about a successful payment, information about the payment. [More about payments »](https://core.telegram.org/bots/api/#payments)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successful_payment: Option<SuccessfulPayment>,

    /// *Optional*. Message is a service message about a refunded payment, information about the payment. [More about payments »](https://core.telegram.org/bots/api/#payments)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refunded_payment: Option<RefundedPayment>,

    /// *Optional*. Service message: users were shared with the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub users_shared: Option<UsersShared>,

    /// *Optional*. Service message: a chat was shared with the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_shared: Option<ChatShared>,

    /// *Optional*. Service message: a regular gift was sent or received
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<GiftInfo>,

    /// *Optional*. Service message: a unique gift was sent or received
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift: Option<UniqueGiftInfo>,

    /// *Optional*. Service message: upgrade of a gift was purchased after the gift was sent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift_upgrade_sent: Option<GiftInfo>,

    /// *Optional*. The domain name of the website on which the user has logged in. [More about Telegram Login »](https://core.telegram.org/widgets/login)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connected_website: Option<String>,

    /// *Optional*. Service message: the user allowed the bot to write messages after adding it to the attachment or side menu, launching a Web App from a link, or accepting an explicit request from a Web App sent by the method [requestWriteAccess](https://core.telegram.org/bots/webapps#initializing-mini-apps), or the user was invited to the private chat with the bot by the owner of the bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_access_allowed: Option<WriteAccessAllowed>,

    /// *Optional*. Telegram Passport data
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passport_data: Option<PassportData>,

    /// *Optional*. Service message: a user in the chat triggered another user's proximity alert while sharing Live Location
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_triggered: Option<ProximityAlertTriggered>,

    /// *Optional*. Service message: user boosted the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boost_added: Option<ChatBoostAdded>,

    /// *Optional*. Service message: chat background set
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_background_set: Option<ChatBackground>,

    /// *Optional*. Service message: some tasks in a checklist were marked as done or not done
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_tasks_done: Option<ChecklistTasksDone>,

    /// *Optional*. Service message: tasks were added to a checklist
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_tasks_added: Option<ChecklistTasksAdded>,

    /// *Optional*. Service message: chat or bot added to a [Community](https://core.telegram.org/bots/api/#community)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_added: Option<CommunityChatAdded>,

    /// *Optional*. Service message: chat was joined by a user from a [Community](https://core.telegram.org/bots/api/#community)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_joined: Option<CommunityChatJoined>,

    /// *Optional*. Service message: chat or bot removed from a [Community](https://core.telegram.org/bots/api/#community)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_removed: Option<CommunityChatRemoved>,

    /// *Optional*. Service message: the price for paid messages in the corresponding direct messages chat of a channel has changed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_message_price_changed: Option<DirectMessagePriceChanged>,

    /// *Optional*. Service message: forum topic created
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_created: Option<ForumTopicCreated>,

    /// *Optional*. Service message: forum topic edited
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_edited: Option<ForumTopicEdited>,

    /// *Optional*. Service message: forum topic closed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_closed: Option<ForumTopicClosed>,

    /// *Optional*. Service message: forum topic reopened
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_reopened: Option<ForumTopicReopened>,

    /// *Optional*. Service message: the 'General' forum topic hidden
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_forum_topic_hidden: Option<GeneralForumTopicHidden>,

    /// *Optional*. Service message: the 'General' forum topic unhidden
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_forum_topic_unhidden: Option<GeneralForumTopicUnhidden>,

    /// *Optional*. Service message: a scheduled giveaway was created
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_created: Option<GiveawayCreated>,

    /// *Optional*. The message is a scheduled giveaway message
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway: Option<Giveaway>,

    /// *Optional*. A giveaway with public winners was completed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_winners: Option<GiveawayWinners>,

    /// *Optional*. Service message: a giveaway without public winners was completed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_completed: Option<GiveawayCompleted>,

    /// *Optional*. Service message: user created a bot that will be managed by the current bot
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_bot_created: Option<ManagedBotCreated>,

    /// *Optional*. Service message: the price for paid messages has changed in the chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_message_price_changed: Option<PaidMessagePriceChanged>,

    /// *Optional*. Service message: the sender of the message used a link of the other user, which allows sending messages to the user without paying Telegram Stars
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_messages_waived: Option<PaidMessagesWaived>,

    /// *Optional*. Service message: answer option was added to a poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_added: Option<PollOptionAdded>,

    /// *Optional*. Service message: answer option was deleted from a poll
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_deleted: Option<PollOptionDeleted>,

    /// *Optional*. Service message: a suggested post was approved
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_approved: Option<SuggestedPostApproved>,

    /// *Optional*. Service message: approval of a suggested post has failed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_approval_failed: Option<SuggestedPostApprovalFailed>,

    /// *Optional*. Service message: a suggested post was declined
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_declined: Option<SuggestedPostDeclined>,

    /// *Optional*. Service message: payment for a suggested post was received
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_paid: Option<SuggestedPostPaid>,

    /// *Optional*. Service message: payment for a suggested post was refunded
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_refunded: Option<SuggestedPostRefunded>,

    /// *Optional*. Service message: a transfer with a TON wallet
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ton_wallet_transfer: Option<TonWalletTransfer>,

    /// *Optional*. Service message: video chat scheduled
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_scheduled: Option<VideoChatScheduled>,

    /// *Optional*. Service message: video chat started
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_started: Option<VideoChatStarted>,

    /// *Optional*. Service message: video chat ended
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_ended: Option<VideoChatEnded>,

    /// *Optional*. Service message: new participants invited to a video chat
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_participants_invited: Option<VideoChatParticipantsInvited>,

    /// *Optional*. Service message: data sent by a Web App
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_app_data: Option<WebAppData>,

    /// *Optional*. [Inline keyboard](https://core.telegram.org/bots/features#inline-keyboards) attached to the message. `login_url` buttons are represented as ordinary `url` buttons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<InlineKeyboardMarkup>,
}

// Divider: all content below this line will be preserved after code regen

use super::{
    input_media::InputMedia, misc::formatting::FormattedText, reaction_type::ReactionType,
};
use crate::{
    api::Api,
    entities::{
        input_rich_message::InputRichMessage,
        misc::{
            chat_id::{CHAT_ID_CONST, ChatId},
            reply_builder::ReplyBuilder,
        },
    },
    errors::ConogramError,
    methods::{
        copy_message::CopyMessageRequest, delete_message_reaction::DeleteMessageReactionRequest,
        edit_ephemeral_message_caption::EditEphemeralMessageCaptionRequest,
        edit_ephemeral_message_media::EditEphemeralMessageMediaRequest,
        edit_ephemeral_message_reply_markup::EditEphemeralMessageReplyMarkupRequest,
        edit_ephemeral_message_text::EditEphemeralMessageTextRequest,
        edit_message_media::EditMessageMediaRequest,
        edit_message_reply_markup::EditMessageReplyMarkupRequest,
        edit_message_text::EditMessageTextRequest, forward_message::ForwardMessageRequest,
        get_custom_emoji_stickers::GetCustomEmojiStickersRequest,
        pin_chat_message::PinChatMessageRequest, send_message::SendMessageRequest,
        set_message_reaction::SetMessageReactionRequest,
        unpin_chat_message::UnpinChatMessageRequest,
    },
    request::RequestT,
};

pub enum InputEditMessageText {
    Text(String),
    FormattedText(FormattedText),
    RichText(InputRichMessage),
}

impl From<&str> for InputEditMessageText {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for InputEditMessageText {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<FormattedText> for InputEditMessageText {
    fn from(value: FormattedText) -> Self {
        Self::FormattedText(value)
    }
}

impl From<InputRichMessage> for InputEditMessageText {
    fn from(value: InputRichMessage) -> Self {
        Self::RichText(value)
    }
}

pub enum InputMessageText {
    String(String),
    FormattedText(FormattedText),
}

impl From<&str> for InputMessageText {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for InputMessageText {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<FormattedText> for InputMessageText {
    fn from(value: FormattedText) -> Self {
        Self::FormattedText(value)
    }
}

impl From<MaybeInaccessibleMessage> for Option<Message> {
    fn from(value: MaybeInaccessibleMessage) -> Self {
        match value {
            MaybeInaccessibleMessage::Message(m) => Some(m),
            MaybeInaccessibleMessage::InaccessibleMessage(_) => None,
        }
    }
}

impl<'a> From<&'a MaybeInaccessibleMessage> for Option<&'a Message> {
    fn from(value: &'a MaybeInaccessibleMessage) -> Self {
        match value {
            MaybeInaccessibleMessage::Message(m) => Some(m),
            MaybeInaccessibleMessage::InaccessibleMessage(_) => None,
        }
    }
}

impl Message {
    /// Static version of [``Message::get_url()``](Message::get_url())
    pub fn make_url(chat_id: impl Into<ChatId>, message_id: impl Into<i64>) -> String {
        match chat_id.into() {
            ChatId::Username(username) => {
                format!("https://t.me/{username}/{}", message_id.into())
            }
            ChatId::Id(id) => format!(
                "https://t.me/c/{}/{}",
                -id - 1000000000000,
                message_id.into()
            ),
        }
    }

    #[must_use]
    pub fn get_url(&self) -> String {
        if let Some(username) = &self.chat.username {
            format!("https://t.me/{username}/{}", self.message_id)
        } else {
            format!(
                "https://t.me/c/{}/{}",
                -self.chat.id - 1000000000000,
                self.message_id
            )
        }
    }

    /// ID of the message author
    #[must_use]
    pub fn from_id(&self) -> i64 {
        if let Some(sender_chat) = &self.sender_chat {
            sender_chat.id
        } else if let Some(sender_bot) = &self.sender_business_bot {
            sender_bot.id
        } else if let Some(from_user) = &self.from {
            from_user.id
        } else {
            0
        }
    }

    #[must_use]
    pub const fn is_ephemeral(&self) -> bool {
        self.ephemeral_message_id.is_some()
    }

    /// For ephemeral messages, ID of the user who received the messag
    #[must_use]
    pub fn receiver_user_id(&self) -> Option<i64> {
        self.receiver_user.as_ref().map(|u| u.id)
    }

    /// Returns `text` or `caption` if `text` is empty
    #[must_use]
    pub const fn get_text(&self) -> &Option<String> {
        if self.text.is_some() {
            &self.text
        } else {
            &self.caption
        }
    }

    /// Returns `entities` or `caption_entities` if `entities` is empty
    #[must_use]
    pub const fn get_entities(&self) -> &Vec<MessageEntity> {
        if !self.entities.is_empty() {
            &self.entities
        } else {
            &self.caption_entities
        }
    }

    /// Returns vec of `custom_emoji_id` present in the message
    pub fn get_custom_emoji_ids(&self) -> Vec<String> {
        self.get_entities()
            .iter()
            .filter_map(|ent| ent.custom_emoji_id.as_ref())
            .map(String::from)
            .collect()
    }

    pub fn get_custom_emoji_stickers<'a>(
        &'a self,
        api: &'a Api,
    ) -> GetCustomEmojiStickersRequest<'a> {
        api.get_custom_emoji_stickers(self.get_custom_emoji_ids())
    }

    #[must_use]
    pub fn file_uid(&self) -> Option<String> {
        if let Some(m) = self.photo.first() {
            Some(m.file_unique_id.clone())
        } else if let Some(m) = &self.animation {
            Some(m.file_unique_id.clone())
        } else if let Some(m) = &self.audio {
            Some(m.file_unique_id.clone())
        } else if let Some(m) = &self.document {
            Some(m.file_unique_id.clone())
        } else if let Some(m) = &self.video {
            Some(m.file_unique_id.clone())
        } else if let Some(m) = &self.video_note {
            Some(m.file_unique_id.clone())
        } else if let Some(m) = &self.voice {
            Some(m.file_unique_id.clone())
        } else {
            self.sticker.as_ref().map(|m| m.file_unique_id.clone())
        }
    }

    #[must_use]
    pub fn file_id(&self) -> Option<String> {
        if let Some(m) = self.photo.first() {
            Some(m.file_id.clone())
        } else if let Some(m) = &self.animation {
            Some(m.file_id.clone())
        } else if let Some(m) = &self.audio {
            Some(m.file_id.clone())
        } else if let Some(m) = &self.document {
            Some(m.file_id.clone())
        } else if let Some(m) = &self.video {
            Some(m.file_id.clone())
        } else if let Some(m) = &self.video_note {
            Some(m.file_id.clone())
        } else if let Some(m) = &self.voice {
            Some(m.file_id.clone())
        } else {
            self.sticker.as_ref().map(|m| m.file_id.clone())
        }
    }

    #[must_use]
    pub fn get_formatted_text(&self) -> Option<FormattedText> {
        if let (Some(text), entities) = (self.get_text(), self.get_entities()) {
            Some(FormattedText::with_text(text.clone(), entities.clone()))
        } else {
            None
        }
    }

    pub fn reply<'a>(
        &'a self,
        api: &'a Api,
        text: impl Into<InputMessageText>,
    ) -> SendMessageRequest<'a> {
        ReplyBuilder::reply(api, self).text(text)
    }

    /// Reply to the message, must work the same way as using the 'reply' option in official Telegram clients
    pub fn reply_<'a>(&'a self, api: &'a Api) -> ReplyBuilder<'a> {
        ReplyBuilder::reply(api, self)
    }

    /// The same as `Message::reply().entities()`
    pub fn reply_entities<'a>(
        &'a self,
        api: &'a Api,
        text: impl Into<String>,
        entities: impl IntoIterator<Item = MessageEntity>,
    ) -> SendMessageRequest<'a> {
        self.reply_(api)
            .text(FormattedText::with_text(text, entities))
    }

    /// Use this method to remove a message from the list of pinned messages in a chat. In private chats and channel direct messages chats, all messages can be unpinned. Conversely, the bot must be an administrator with the 'can\_pin\_messages' right or the 'can\_edit\_messages' right to unpin messages in groups and channels respectively. Returns *True* on success.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#unpinchatmessage)
    pub fn unpin<'a>(&'a self, api: &'a Api) -> UnpinChatMessageRequest<'a> {
        api.unpin_chat_message(self.chat.id)
    }

    /// Use this method to add a message to the list of pinned messages in a chat. In private chats and channel direct messages chats, all non-service messages can be pinned. Conversely, the bot must be an administrator with the 'can\_pin\_messages' right or the 'can\_edit\_messages' right to pin messages in groups and channels respectively. Returns *True* on success.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#pinchatmessage)
    pub fn pin<'a>(&'a self, api: &'a Api) -> PinChatMessageRequest<'a> {
        api.pin_chat_message(self.chat.id, self.message_id)
    }

    /// Use this method to forward messages of any kind. Service messages and messages with protected content can't be forwarded. On success, the sent [Message](https://core.telegram.org/bots/api/#message) is returned.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#forwardmessage)
    pub fn forward<'a>(
        &'a self,
        api: &'a Api,
        to_chat_id: impl Into<ChatId>,
    ) -> ForwardMessageRequest<'a> {
        api.forward_message(to_chat_id, self.chat.id, self.message_id)
    }

    /// Use this method to edit animation, audio, document, live photo, photo, or video messages, or to replace a text or a rich message with a media. If a message is part of a message album, then it can be edited only to an audio for audio albums, only to a document for document albums and to a photo, a live photo, or a video otherwise. When an inline message is edited, a new file can't be uploaded; use a previously uploaded file via its file\_id or specify a URL. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api/#message) is returned, otherwise *True* is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#editmessagemedia)
    pub fn edit_media<'a>(
        &'a self,
        api: &'a Api,
        media: impl Into<InputMedia>,
    ) -> EditMessageMediaRequest<'a> {
        api.edit_message_media(media)
            .chat_id(self.chat.id)
            .message_id(self.message_id)
    }

    /// Use this method to edit only the reply markup of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, *True* is returned.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#editephemeralmessagereplymarkup)
    pub fn edit_reply_markup_ephemeral<'a>(
        &'a self,
        api: &'a Api,
    ) -> EditEphemeralMessageReplyMarkupRequest<'a> {
        api.edit_ephemeral_message_reply_markup(
            self.chat.id,
            self.receiver_user_id().unwrap_or_default(),
            self.ephemeral_message_id.unwrap_or_default(),
        )
    }

    /// Use this method to edit the caption of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, *True* is returned.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#editephemeralmessagecaption)
    pub fn edit_caption_ephemeral<'a>(
        &'a self,
        api: &'a Api,
    ) -> EditEphemeralMessageCaptionRequest<'a> {
        api.edit_ephemeral_message_caption(
            self.chat.id,
            self.receiver_user_id().unwrap_or_default(),
            self.ephemeral_message_id.unwrap_or_default(),
        )
    }

    /// Use this method to edit the media of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, *True* is returned.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#editephemeralmessagemedia)
    pub fn edit_media_ephemeral<'a>(
        &'a self,
        api: &'a Api,
        media: impl Into<InputMedia>,
    ) -> EditEphemeralMessageMediaRequest<'a> {
        api.edit_ephemeral_message_media(
            self.chat.id,
            self.receiver_user_id().unwrap_or_default(),
            self.ephemeral_message_id.unwrap_or_default(),
            media,
        )
    }

    /// Use this method to edit an ephemeral text message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, *True* is returned.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#editephemeralmessagetext)
    pub fn edit_text_ephemeral<'a>(
        &'a self,
        api: &'a Api,
        text: impl Into<InputEditMessageText>,
    ) -> EditEphemeralMessageTextRequest<'a> {
        let r = api.edit_ephemeral_message_text(
            self.chat.id,
            self.receiver_user_id().unwrap_or_default(),
            self.ephemeral_message_id.unwrap_or_default(),
        );

        match text.into() {
            InputEditMessageText::Text(text) => r.text(text),
            InputEditMessageText::FormattedText(ft) => {
                let (text, entities) = ft.build();
                r.text(text).entities(entities)
            }
            InputEditMessageText::RichText(rm) => r.rich_message(rm),
        }
    }

    /// Use this method to edit text, rich and [game](https://core.telegram.org/bots/api/#games) messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api/#message) is returned, otherwise *True* is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#editmessagetext)
    pub fn edit_text<'a>(
        &'a self,
        api: &'a Api,
        text: impl Into<InputEditMessageText>,
    ) -> EditMessageTextRequest<'a> {
        let r = api
            .edit_message_text()
            .message_id(self.message_id)
            .chat_id(self.chat.id);

        match text.into() {
            InputEditMessageText::Text(text) => r.text(text),
            InputEditMessageText::FormattedText(ft) => {
                let (text, entities) = ft.build();
                r.text(text).entities(entities)
            }
            InputEditMessageText::RichText(rm) => r.rich_message(rm),
        }
    }

    /// Use this method to copy messages of any kind. Service messages, paid media messages, giveaway messages, giveaway winners messages, and invoice messages can't be copied. A quiz [poll](https://core.telegram.org/bots/api/#poll) can be copied only if the value of the field *correct\_option\_id* is known to the bot. The method is analogous to the method [forwardMessage](https://core.telegram.org/bots/api/#forwardmessage), but the copied message doesn't have a link to the original message. Returns the [MessageId](https://core.telegram.org/bots/api/#messageid) of the sent message on success.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#copymessage)
    pub fn copy<'a>(&'a self, api: &'a Api, chat_id: impl Into<ChatId>) -> CopyMessageRequest<'a> {
        api.copy_message(chat_id, self.chat.id, self.message_id)
    }

    /// Use this method to edit only the reply markup of messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api/#message) is returned, otherwise *True* is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#editmessagereplymarkup)
    pub fn edit_reply_markup<'a>(&'a self, api: &'a Api) -> EditMessageReplyMarkupRequest<'a> {
        api.edit_message_reply_markup()
            .message_id(self.message_id)
            .chat_id(self.chat.id)
    }

    /// Use this method to edit only the reply markup of messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api/#message) is returned, otherwise *True* is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#editmessagereplymarkup)
    pub fn delete_reply_markup<'a>(&'a self, api: &'a Api) -> EditMessageReplyMarkupRequest<'a> {
        api.edit_message_reply_markup()
            .message_id(self.message_id)
            .chat_id(self.chat.id)
            .reply_markup(InlineKeyboardMarkup::empty())
    }

    /// Use this method to delete a message, including service messages, with the following limitations:
    /// \- A message can only be deleted if it was sent less than 48 hours ago.
    /// \- Service messages about a supergroup, channel, or forum topic creation can't be deleted.
    /// \- A dice message in a private chat can only be deleted if it was sent more than 24 hours ago.
    /// \- Bots can delete outgoing messages in private chats, groups, and supergroups.
    /// \- Bots can delete incoming messages in private chats.
    /// \- Bots granted *can\_post\_messages* permissions can delete outgoing messages in channels.
    /// \- If the bot is an administrator of a group, it can delete any message there.
    /// \- If the bot has *can\_delete\_messages* administrator right in a supergroup or a channel, it can delete any message there.
    /// \- If the bot has *can\_manage\_direct\_messages* administrator right in a channel, it can delete any message in the corresponding direct messages chat.
    /// Returns *True* on success.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#deletemessage)
    pub async fn delete<'a>(&'a self, api: &'a Api) -> Result<bool, ConogramError> {
        if self.is_ephemeral() {
            api.delete_ephemeral_message(
                self.chat.id,
                self.receiver_user_id().unwrap_or_default(),
                self.ephemeral_message_id.unwrap_or_default(),
            )
            .wrap()
            .await
        } else {
            api.delete_message(self.chat.id, self.message_id)
                .wrap()
                .await
        }
    }

    /// Internal conogram method. Returns `Ok(false)` instead of `Err` if the message can't be deleted
    pub async fn delete_exp<'a>(&'a self, api: &'a Api) -> Result<bool, ConogramError> {
        if self.is_ephemeral() {
            api.delete_ephemeral_message_exp(
                self.chat.id,
                self.receiver_user_id().unwrap_or_default(),
                self.ephemeral_message_id.unwrap_or_default(),
            )
            .await
        } else {
            api.delete_message_exp(self.chat.id, self.message_id).await
        }
    }

    /// Use this method to remove a reaction from a message in a group or a supergroup chat. The bot must have the 'can\_delete\_messages' administrator right in the chat. Returns *True* on success.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#deletemessagereaction)
    pub fn delete_reaction<'a>(
        &'a self,
        api: &'a Api,
        actor_id: impl Into<i64>,
    ) -> DeleteMessageReactionRequest<'a> {
        let actor_id = actor_id.into();
        if actor_id < CHAT_ID_CONST {
            api.delete_message_reaction(self.chat.id, self.message_id)
                .actor_chat_id(actor_id)
        } else {
            api.delete_message_reaction(self.chat.id, self.message_id)
                .user_id(actor_id)
        }
    }

    /// Use this method to copy messages of any kind. Service messages, paid media messages, giveaway messages, giveaway winners messages, and invoice messages can't be copied. A quiz [poll](https://core.telegram.org/bots/api/#poll) can be copied only if the value of the field *correct\_option\_id* is known to the bot. The method is analogous to the method [forwardMessage](https://core.telegram.org/bots/api/#forwardmessage), but the copied message doesn't have a link to the original message. Returns the [MessageId](https://core.telegram.org/bots/api/#messageid) of the sent message on success.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#copymessage)
    pub fn copy_to<'a>(
        &'a self,
        api: &'a Api,
        chat_id: impl Into<ChatId>,
    ) -> CopyMessageRequest<'a> {
        api.copy_message(chat_id, self.chat.id, self.message_id)
    }

    /// Use this method to change the chosen reactions on a message. Service messages of some types can't be reacted to. Automatically forwarded messages from a channel to its discussion group have the same available reactions as messages in the channel. Bots can't use paid reactions. Returns *True* on success.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#setmessagereaction)
    pub fn set_reactions<'a>(
        &'a self,
        api: &'a Api,
        reactions: impl IntoIterator<Item = impl Into<ReactionType>>,
    ) -> SetMessageReactionRequest<'a> {
        api.set_message_reaction(self.chat.id, self.message_id)
            .reaction(reactions)
    }

    /// Use this method to change the chosen reactions on a message. Service messages of some types can't be reacted to. Automatically forwarded messages from a channel to its discussion group have the same available reactions as messages in the channel. Bots can't use paid reactions. Returns *True* on success.
    ///
    /// API Reference: [link](https://core.telegram.org/bots/api/#setmessagereaction)
    pub fn delete_my_reactions<'a>(&'a self, api: &'a Api) -> SetMessageReactionRequest<'a> {
        let reactions: [ReactionType; 0] = [];
        self.set_reactions(api, reactions)
    }

    /// The same as [`message.set_reactions([reaction])`](Self::set_reactions)
    pub fn react<'a>(
        &'a self,
        api: &'a Api,
        reaction: impl Into<ReactionType>,
    ) -> SetMessageReactionRequest<'a> {
        self.set_reactions(api, [reaction.into()])
    }
}
