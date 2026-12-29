# Languages

The language of the app and the languages you write in are two settings. So the app can be in English while it checks your German, or the other
way round. Both are at the top of **Settings → General**.

![The settings in German](pictures/german.webp)

## Language of the app

WhatsLight speaks English and German. It follows your desktop until you choose one, and a new choice counts from the next start.

A few things stay in English: the search words of the emoji, the list of what is new, and this guide.

## Spelling

While you type, words that none of your languages knows get a wavy line. A click with the right mouse button on such a word offers better ones,
first those in the language of your message. The same menu adds the word to your own dictionary, takes it out again, or leads to the languages.

![Choosing the languages for the spelling](pictures/spelling.webp)

**Settings → General → Spelling** has the languages. Choose as many as you write in. At first these are the languages of your desktop and of the app.

- Dictionaries for Hunspell that are installed on your system are there already
- For about 80 more languages and countries there is a download button. The files come from
  [LibreOffice](https://github.com/LibreOffice/dictionaries), and nothing is loaded without your click
- The bin deletes one that you downloaded
- Each word is checked only by the languages that use its letters, so a Greek word in an English message is no mistake as long as you have no
  Greek dictionary
- Links, mail addresses, names after an @ and words with digits are left out

Your own words are in `~/.local/share/whatslight/hunspell/words.txt`, one in each line. They count for all languages.

## Transcribing

[Voice messages as text](Voice-messages-as-text) recognises the language by itself.
