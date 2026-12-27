# Install

WhatsLight is one file that runs on nearly every Linux for PCs (x86_64). It brings what it needs, so there is nothing else to install.

1. Download `WhatsLight-….AppImage` from the [newest release](https://github.com/DevEmperor/WhatsLight/releases/latest).
2. Allow the file to be run. In most file managers this is a switch in its properties. In a terminal:

   ```bash
   chmod +x ~/Downloads/WhatsLight-*.AppImage
   ```
3. Open it.

WhatsLight asks whether to install itself. With **Install**, the file is copied to `~/.local/bin`, and WhatsLight appears in the menu of your
programs, in the file manager and in the shortcuts of KDE. **Keep the downloaded file** decides what happens to the one you have opened.

![The question at the first start](pictures/install.webp)

With **Not now**, it runs from where it is. **Settings → General → Installation** brings the question back.

Next: [Link your phone](Link-your-phone).

## Just look around

```bash
~/Downloads/WhatsLight-*.AppImage --demo
```

shows made-up chats. It needs no account and never connects to WhatsApp.

## If you had the package for Arch Linux

Up to version 0.5.1, WhatsLight was a package for pacman. Quit it, remove the package, and open the AppImage:

```bash
sudo pacman -R whatslight
```

Your chats, settings and the link to your phone stay, both use the same folders.

## Remove WhatsLight

**Settings → General → Installation → Remove** deletes the program and its entries in the menus. Your chats and settings stay on the computer
for the next time. To delete those too, choose **Settings → Log out** first.

## Build it yourself

The [README](https://github.com/DevEmperor/WhatsLight#build-it-yourself) says how, for the AppImage and for a package of Arch Linux.
