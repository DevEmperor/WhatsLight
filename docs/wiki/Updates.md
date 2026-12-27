# Updates

WhatsLight looks for new versions itself. Once a day it asks GitHub which version is the newest. If there is a new one, a notification and a
card above the chat list say so. **Nothing is installed without your click.**

![The card above the chat list](pictures/update.webp)

Press **Update**. The new version is loaded, checked and put in the place of the old one. WhatsLight starts again as soon as nothing would be
interrupted, such as a call, a recording or an open dialog. Your chats and settings stay.

A click on the card or the notification shows what is new. You always find that under **Settings → General → What is new**, together with
the versions before.

![What is new in the next version](pictures/update-news.webp)

The cross on the card hides it until the version after. The settings still offer the update.

## How it is protected

The list of versions is signed with the release key of WhatsLight, and it names the size and the checksum of the file. WhatsLight checks both before
it installs anything, and deletes what does not match. Somebody who changes the file on the way, or even at GitHub, cannot give you a wrong
version without that key.

## Without asking GitHub

Switch off **Settings → General → Check once a day**. You can load the file from the
[releases](https://github.com/DevEmperor/WhatsLight/releases) yourself: quit WhatsLight in the menu of its tray icon, open the new file, and press
**Replace**.

If you have built WhatsLight as a package, it only tells you about a new version and opens the page with the download.
