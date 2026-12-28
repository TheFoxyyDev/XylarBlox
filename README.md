<div align="center">

<picture>
  <source media="(prefers-color-scheme: light)" srcset="assets/XylarBloxDARK.png">
  <img src="assets/XylarBloxWHITE.png" alt="XylarBlox logo" width="128">
</picture>

# XylarBlox

**Roblox and Roblox Studio on Linux and Windows, with a launcher you'll want to look at.**

[![Release](https://img.shields.io/badge/release-latest-111111?style=for-the-badge)](https://github.com/XylarBloxHQ/XylarBlox/releases/latest)
[![License](https://img.shields.io/badge/license-GPL--3.0-111111?style=for-the-badge)](LICENSE)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows-111111?style=for-the-badge)](#install)
[![Performance](https://img.shields.io/badge/performance-benchmarks-111111?style=for-the-badge)](docs/performance.md)
[![Discord](https://img.shields.io/badge/discord-join-111111?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/CQ6Et3Kws7)

[Install](#install) · [Themes](#themes) · [Features](#features) · [Build](docs/building.md) · [Help](#help)

<img src="assets/screenshots/launcher.png" alt="The XylarBlox home page and settings" width="860">

</div>

On Linux, XylarBlox downloads the macOS Roblox client, keeps it up to date and runs it through [Rosemary](https://github.com/microlift/rosemary). On Windows, it opens the Roblox you already have and adds its own settings, mods and performance options. You press one button and play.

## Install

Download the file for your system from the [latest release](https://github.com/XylarBloxHQ/XylarBlox/releases/latest). All of them are for x86-64.

| System | File | How to install it |
| --- | --- | --- |
| Fedora 44 or newer | `.rpm` | `sudo dnf install ./XylarBlox-v*-x86_64.rpm` |
| Arch, CachyOS, EndeavourOS and Manjaro | `.pkg.tar.zst` | `sudo pacman -U ./XylarBlox-v*-x86_64.pkg.tar.zst` |
| Linux Mint 21 or newer, Ubuntu 22.04 or newer and most other distributions | `.AppImage` | `chmod +x XylarBlox-v*.AppImage`, then open it |
| Windows 10 and 11 | `Windows-x64.zip` | Unpack it and open `XylarBlox\bin\XylarBlox.exe`. Needs Roblox from [roblox.com](https://www.roblox.com/download) |
| Linux, by hand | `.tar.gz` | Unpack it and run `bin/xylarblox`. Needs GTK 4.18 and libadwaita 1.9 |

Then start XylarBlox and press **Get Roblox**.

**The Windows version is experimental.** It has its own [pre-release](https://github.com/XylarBloxHQ/XylarBlox/releases/tag/v0.55.0-alpha.1), which isn't signed yet, and it isn't in the latest release. [XylarBlox on Windows](docs/windows.md) explains what it changes and how to remove it.

On Gentoo, you can [compile XylarBlox and Rosemary for your own processor](docs/gentoo.md) with one command.

You can also [build it yourself](docs/building.md) as a Flatpak or with Nix.

## Themes

Eight looks, four of them with a live background. The motion pauses while you play and follows your system's reduced animation setting.

<img src="assets/screenshots/themes.webp" alt="The XylarBlox themes side by side" width="860">

| Theme | What it looks like |
| --- | --- |
| **Monochrome** | Black and white, with lines that draw themselves in |
| **Mac Tahoe** | Light glass over a gray grid |
| **Noctalia** | Midnight blue with lilac accents |
| **Topo Drift** | Contour lines of a landscape that keeps shifting |
| **White Sakura** | A white tree over misty water, with falling petals |
| **Event Horizon** | A black hole and its spinning disk |
| **Paper Tide** | Layers of gray paper moving like waves |
| **Material**      | Soft tonal surfaces with rounded pill buttons  |

Pick yours in **Settings → General → App theme**. Right below it, **Font → Wide** gives titles and buttons a broader look.

> [!NOTE]
> The **material** theme pulls colors from your matugen setup. This only works if you have one installed. If you do not it falls back to end4's default colors.

## Features

Most of these work on both systems. The ones marked *Linux* need Rosemary or Linux itself.

**Play**
- Roblox Player and Roblox Studio in one place. On Linux they are installed and updated for you
- Opens Roblox links from your browser, and place files from your file manager (*Linux*)
- Recent servers, with one click to go back
- VR through OpenXR (*Linux*)

**Tune**
- Ultra Performance preset that lightens the graphics and keeps lights and shadows
- Low-end PC preset with the lowest quality and no shadows, for weak laptops
- Holds your PC's fastest power profile while you play
- FPS cap and graphics API or renderer. Frame pacing and a choice of graphics card on *Linux*
- On Windows: process priority, fewer resources in the background, compressed game files and a check of Windows settings that cost FPS
- FastFlags editor that knows Roblox's allowlist
- Picks the faster renderer by itself: OpenGL on older built-in AMD graphics, Metal through Vulkan elsewhere (*Linux*)
- Gamescope with FSR upscaling: Roblox draws fewer pixels and still fills the screen (*Linux*)
- MangoHud overlay and launch wrappers such as gamemode (*Linux*)

**Make it yours**
- Custom sounds, cursors, fonts and textures. The classic Roblox footsteps and pointers are on *Linux*
- Mods are switched off automatically if they make Roblox crash
- Discord status, playtime counter and system tray

**Stay private** (all optional, in **Settings → Privacy**)
- Hide your personal files from Roblox, which can otherwise see your whole disk (*Linux*)
- Block Roblox's telemetry and crash-report servers, voice chat or any address you choose (*Linux*)
- Cut Roblox off from your keyring, SSH keys and other desktop services, and stop it leaving memory dumps (*Linux*)
- Ask before a website opens Roblox
- Keep no server history, and clean up after every session or sign out (*Linux*)
- Lock XylarBlox's folders so other accounts on your computer can't read them (*Linux*)
- Diagnostics archives leave out cookies and join tickets

The [privacy policy](PRIVACY.md) lists every service XylarBlox contacts.

## Help

- Ask on [Discord](https://discord.gg/CQ6Et3Kws7).
- Found a bug? Create an archive in **Settings → General** with the diagnostics button and attach it to an [issue](https://github.com/XylarBloxHQ/XylarBlox/issues).
- Looking for logs or mods? See [where XylarBlox keeps its files](docs/files.md).
- Trying the Custom Roblox UI beta? See [what it does and what it can't do](docs/custom-ui.md).

## Code signing policy

Windows builds aren't signed yet. We are applying to the [SignPath Foundation](https://signpath.org). The [code signing policy](docs/windows.md#code-signing-policy) says who builds, reviews and approves them.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [AI usage policy](AI_USAGE_POLICY.md) first, then follow [the build guide](docs/building.md).

Want XylarBlox in your language? [Translate it on Crowdin](https://crowdin.com/project/xylarblox), no coding needed.

## Contributors

| | |
| :---: | :---: |
| [<img src="https://github.com/mrmariixx.png?size=96" width="64" alt=""><br>**Mrmariix**](https://github.com/mrmariixx) | [<img src="https://github.com/KingAR1000.png?size=96" width="64" alt=""><br>**KingAR1000**](https://github.com/KingAR1000) |

## Credits

- [Quadra](https://github.com/QuadraHQ/Quadra), the MIT-licensed launcher XylarBlox is based on
- [Rosemary](https://github.com/microlift/rosemary), which runs macOS apps on Linux
- [GTK](https://gtk.org) and [libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/)

## License

XylarBlox is licensed under [GPL-3.0-only](LICENSE). The parts that come from Quadra keep their [MIT license notice](LICENSE-QUADRA).

XylarBlox isn't affiliated with or endorsed by Roblox Corporation.
