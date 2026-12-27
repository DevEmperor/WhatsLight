# Security

WhatsLight holds private messages and the keys of a linked device. A weakness in it matters, so please report it.

## Reporting

Please do not open a public issue. Use one of these instead:

- [Report a vulnerability](https://github.com/DevEmperor/WhatsLight/security/advisories/new) here at GitHub. Only you and I can read it.
- Write to contact@devemperor.net.

It helps to know

- what somebody could do with it, and what they need for that, for example a message to the user
- how to repeat it, with made-up chats if possible (`whatslight --demo`)
- the version of WhatsLight and the distribution

You get an answer within a week. Once a new version solves the problem, the changelog says what it was, and names you if you like. Please
wait until then before you write about it elsewhere.

A weakness in the protocol itself belongs to [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust), one in the engine often also to
[ZapFast](https://github.com/crmne/zapfast). If you are not sure, write to me and I pass it on.

## Versions

Only the newest version gets corrections.

## What to expect of WhatsLight

- Whoever copies the files of WhatsLight from the disk must not be able to read messages or use the linked device. The key for them is in
  the password store of the desktop. Downloaded photos and files are not encrypted.
- Nothing that somebody sends, such as a damaged picture, video or PDF, may run code or read files.
- A link is never opened by itself, and one that only looks like a known address asks first.
- Only WhatsApp and the services named in the [privacy policy](../PRIVACY_POLICY.md) are contacted.
- The app lock keeps curious people away. It does not protect against somebody who controls the account on the computer.
- Whoever runs programs under the same user can read the password store and is outside of what WhatsLight can protect against.

The messages are encrypted end to end with the Signal protocol, as implemented by whatsapp-rust. No independent expert has checked
WhatsLight yet. If you are one, you are very welcome.
