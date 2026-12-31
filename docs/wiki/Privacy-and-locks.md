# Privacy and locks

![The privacy settings](pictures/privacy.webp)

## Lock WhatsLight

**App lock** asks for a code when WhatsLight starts, after a while without use, and together with the screen. Alt+L locks it at once.
Notifications then show no names and no text.

**Privacy screen** blurs the chats while you use another window. Move the pointer over WhatsLight to see them.

## Locked chats

**Lock chat** in the menu of a chat puts it into a folder that opens with a code. **Hide locked chats** takes that folder out of the list as well.
Typing your secret code into the search opens it.

## What others see

**Who can see my personal info** has the same switches as WhatsApp: last seen, profile picture, about, status, groups, calls and read receipts.
They count for your whole account, also on the phone.

**Read receipts** go both ways: set to **Nobody**, others do not see that you have read their messages, and you do not see it of them. Groups always
have them, and so do voice messages that were listened to.

**What others notice from this computer** changes nothing on your phone:

| Setting | What it does |
|---|---|
| Send read receipts | When you open a chat, only with an answer, or never, see [Read without a receipt](Chats-and-lists#read-without-a-receipt) |
| Show that I listened to voice messages | Without it, the microphone does not turn blue for the others |
| Show that I viewed a status | Without it, you are not in the list of those who saw it |
| Show when I am typing | Without it, nobody sees "typing…" |
| Appear online | Without it, nobody sees you online because of WhatsLight. You do not see then who else is online or typing |

- **Link previews** can be switched off, because loading a preview shows your IP address to the page
- **Blocked contacts** lists and changes them

## Reports from WhatsApp

**Account information** requests the report about your account, which WhatsApp makes within a few days.

## What is stored, and what is sent

The messages and keys on your disk are encrypted, and the key is in the password store of your desktop. Files that you downloaded are not
encrypted, so that other programs can open them. [Who could read it](Storage-and-backup#who-could-read-it) says more.

WhatsLight has no servers and collects nothing. It talks to WhatsApp, to GitHub once a day for [new versions](Updates), and to others only for what
you use: OpenStreetMap for places, KLIPY for GIFs, and Hugging Face for the speech model. The
[privacy policy](https://github.com/DevEmperor/WhatsLight/blob/main/PRIVACY_POLICY.md) lists all of it.
