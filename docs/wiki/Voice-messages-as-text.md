# Voice messages as text

![A voice message with its text below](pictures/voice-dark.webp)

Move the pointer over a voice message and click the button beside it. The text appears below the message, a long one scrolls. A click on a word
plays from there, and the normal search finds the text later.

**Everything happens on your computer.** The sound is never sent anywhere. The other side does not see it either: transcribing does not mark a
message as played. Audio files and videos work too.

## The speech model

WhatsLight comes without it. The first click offers the download, about 700 MB. It understands 25 European languages and recognises them by
itself.

If you use [Handy](https://handy.computer) for dictating, with the model Parakeet Ultra, there is nothing to download. Both use the same
file.

## Settings

![The settings for transcription](pictures/speech.webp)

**Settings → Transcription → Transcribe automatically** turns new voice messages into text as they arrive, even when the chat is closed.
It is off by default. You need the speech model on your computer. To let WhatsLight download the voice messages, turn on
**Settings → Storage → Audio**.

Older messages, locked chats, your own messages, audio files and videos are left alone. Turning the switch off stops automatic
transcriptions in progress and keeps the text you already have. You can still transcribe individual messages by hand.

- **Runs on** names the graphics card or the processor. **Automatic** is right for most computers
- **Unload the model** says how long the model stays in memory after a message. The next one is faster while it is there
- **Delete all transcripts** removes the texts, the voice messages stay

A graphics card needs its Vulkan driver, see [Troubleshooting](Troubleshooting#transcribing-is-slow-or-fails).

## Record and listen

The microphone beside the text field records. You can pause, listen before sending, and throw it away. The number beside a voice message changes
its speed. The next one plays by itself, also while you read another chat, and the media keys of your keyboard pause it.

The small microphone tells who listened. In the chat list it is green until the message was heard, and grey from then on. In the chat it is green
on a message you have not heard, and turns green on your own once the other person listened.
