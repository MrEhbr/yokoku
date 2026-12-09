# Telegram

With a Telegram bot set up, Yokoku sends notifications to a chat with you, a
group or a channel, in place of [ntfy](./ntfy.md). Set
`notifications.service` to `telegram`, or pick **Telegram** under **Send
through** on the Settings page's **Notifications**.

## Connect

| Setting | |
|---|---|
| `notifications.telegram.token` | The bot's token |
| `notifications.telegram.chat_id` | The chat to write to; empty for no notifications |
| `notifications.telegram.topic_id` | In a group with topics, the topic to write to; unset for the General topic |
| `notifications.telegram.url` | The Bot API: `https://api.telegram.org`, or the address of your own Bot API server |

1. Message [@BotFather](https://t.me/BotFather), send `/newbot` and follow
   its questions. It answers with the bot's token, like
   `123456789:AAF…`.
2. Open a chat with your new bot and send it any message: a bot may only
   write to someone who wrote to it first. For a group, add the bot to the
   group; for a channel, make it an administrator.
3. Open `https://api.telegram.org/bot<token>/getUpdates` in a browser, with
   the token in place of `<token>`, and copy `chat.id` from the message you
   sent. A group's id starts with `-`. A public channel can use its
   `@name` instead.
4. For a topic in a group with topics, copy the topic's link in Telegram,
   like `https://t.me/c/1234567890/42`, and set the topic to its last
   number, `42`.

**Send test notification** under **Telegram** sends a notification about a
series in your library, as for an import, marked as a test, and shows *Sent a
test notification to* the chat, or why it failed:

| Message | Cause |
|---|---|
| Set the bot token first | `notifications.telegram.token` is empty |
| Set the chat first | `notifications.telegram.chat_id` is empty |
| notification service unavailable | Telegram isn't reachable, or the address is wrong |
| notification service refused the notification: HTTP 401 Unauthorized: Unauthorized | The token is wrong |
| notification service refused the notification: HTTP 400 Bad Request: Bad Request: chat not found | The chat id is wrong, or you haven't messaged the bot yet |
| notification service refused the notification: HTTP 400 Bad Request: Bad Request: message thread not found | The topic is wrong, or isn't in that chat |
| notification service refused the notification: HTTP 403 Forbidden: Forbidden: bot was blocked by the user | Unblock the bot in Telegram |

The test works with either service chosen; notifications only go through
the one under **Send through**.

## What Notifies

The same switches as for ntfy choose [what notifies](./ntfy.md#what-notifies).
An import shows the backdrop of the series or movie, its title and the
episodes by name; a grab or download is a short message without the picture.
With [`web.url`](../configuration/index.md#web-address) set, an import's **Open
in Yokoku** button opens the series or movie, a grab's or download's title does
the same, and **Open Queue** opens the **Queue** for imports to review or that
failed.

Imports that need review and failed imports ring; the others arrive silently.
