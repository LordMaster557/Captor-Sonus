<div align="center">

# 🎵 Captor Sonus

**The downloader & sorter for your music library — fetched from YouTube with Spotify metadata, filed into your own shelves.**

Built with Tauri 2 · Rust · WebView2

[![Version](https://img.shields.io/badge/version-0.1.2-50dcff?style=for-the-badge)](https://github.com/LordMaster557/Captor-Sonus/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-0078d4?style=for-the-badge)]()
[![Tauri 2](https://img.shields.io/badge/Tauri%202-Rust-5b8cff?style=for-the-badge)]()
[![License](https://img.shields.io/badge/license-MIT-9a6bff?style=for-the-badge)](LICENSE)

**🇬🇧 English** · [🇩🇪 Deutsch](README.de.md)

### ⬇ Download

[![Download the latest release](https://img.shields.io/badge/⬇%20Download-Captor%20Sonus%20v0.1.2-50dcff?style=for-the-badge&logo=github&logoColor=white)](https://github.com/LordMaster557/Captor-Sonus/releases/latest)

The release contains two pieces:
`Captor-Sonus_v0.1.2_portable.zip` (unzip the folder, drop in your tools, double-click) · `Captor-Sonus_v0.1.2_Source-Code.zip` (complete source code)

</div>

---

## Why Captor Sonus?

Most of what you actually listen to lives on YouTube — but fetching it by hand is tedious, the metadata is a mess, and your carefully curated shelf ends up as a pile in the download folder. Captor Sonus runs the whole chain in one window: fetch the audio at good quality, pull clean metadata from Spotify's public pages, match the right take by duration, and file everything into genre/artist/album shelves that follow *your* rules — with a preview before every move and an undo after it.

No accounts, no telemetry, no installer, no subscription. One folder, double-click, done.

And the name says it all: *captor* captures, *sonus* is Latin for **sound** — the two halves this app joins.

---

## 🎨 Looks & screens

Dark glass with two accents (Klar in cyan, Tinte in violet) and the interface in German, English, 中文 and 日本語. Scrollbars, progress bars and dialogs all speak the same house design.

|  YT download · check first  |  YT download · running |
|:---:|:---:|
| ![YT link check](screenshots/Captor_Sonus_YT-Link-Check.png) | ![YT link download](screenshots/Captor_Sonus_YT-Link-Download.png) |

|  Spotify · resolve & check  |  Spotify · running |
|:---:|:---:|
| ![Spotify link check](screenshots/Captor_Sonus_Spotify-Link-Check.png) | ![Spotify download](screenshots/Captor_Sonus_Spotify-Link-Download_2.png) |

|  Sort · preview of every move  |  Tools · versions & yt-dlp update |
|:---:|:---:|
| ![Sorter check](screenshots/Captor_Sonus_Sorter-Check_2.png) | ![Update check](screenshots/Captor_Sonus_Update-Check.png) |

---

## ✨ Features

<table>
<tr>
<td width="50%" valign="top">

### ⬇ Download
- Paste a link **or just type a search term**
- Quality: m4a/AAC, MP3 320 or 192 kbps
- **Check** previews the track list first — tick only what you want
- Noise-filter chips (lyric, live, cover …) hide junk automatically
- Progress bar with file name and percentage

### 🎧 Spotify metadata
- Paste album/playlist links — resolved **without your own API key**
- Audio comes from YouTube, matched by duration so no live recording sneaks in
- Saved as `Artist - Title.m4a` with Spotify tags (artist, title, album, track)
- **Disc check** compares the resolved track list against the files on disk

</td>
<td width="50%" valign="top">

### 🗂 Sort
- Genre chain: marker files → your existing shelves → web (iTunes) with cache
- Your rules: structure, album-folder threshold, OST special case
- **Preview** shows every move before it happens — **undo** reverses it all
- Pile → shelf in one click, reversible

### 🛠 Tools & languages
- Tools pane: versions of yt-dlp / ffmpeg / ffprobe next to the app,
  plus a one-click **yt-dlp update** against the newest GitHub release
- Interface in German, English, 中文 and 日本語
- Two looks (Klar / Tinte), dark glass, themed scrollbars
- Portable: one folder, no install, no admin rights

</td>
</tr>
</table>

---

## 📥 Install

**Portable:** unzip `Captor-Sonus_v0.1.2_portable.zip` anywhere you like and double-click `captor-sonus.exe`. No installation, no admin rights.

**Your own tools:** Captor Sonus ships **no** third-party binaries. Put your own copies of `yt-dlp.exe` and `ffmpeg.exe` / `ffprobe.exe` into a `tools` folder next to the exe — or anywhere in the `PATH`:

- yt-dlp: <https://github.com/yt-dlp/yt-dlp/releases>
- ffmpeg: <https://ffmpeg.org/download.html>

**Runtime:** Windows 10/11 (x64) with the WebView2 runtime (preinstalled on Windows 11). Your rules and memories live in a `daten\` folder next to the exe — move the folder and everything moves with it.

---

## ⚖️ Fair use & disclaimer

Captor Sonus **contains no DRM circumvention and breaks no protection**: it downloads what the sources publish anyway and reads only publicly visible metadata (the Spotify embed page, iTunes genre search). No audio files are ever taken from Spotify itself.

Whether downloading audio is permitted depends on the terms of service of the source and on your local copyright law. Check that for your own case — the app is a tool, not a permission.

Third-party licenses of the tools you bring along: [yt-dlp](https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE) (Unlicense; the release zip ships ISC/MIT third-party code) and [ffmpeg](https://ffmpeg.org/legal.html) (LGPL 2.1+, or GPL 2+ depending on the build). Fetch them from the official pages only.

---

<details>
<summary><b>🛠️ For developers: build from source</b></summary>

```
git clone https://github.com/LordMaster557/Captor-Sonus.git
cd Captor-Sonus
cargo build --release
# output: target\release\captor-sonus.exe
```

- **Stack:** Tauri 2 (Rust backend, single HTML frontend), ureq for HTTP, rfd for folder pickers, ffprobe for tag reads.
- **Tests:** `cargo test` covers the genre chain, the plan logic, the disc check and the search-name cleanup.
- **i18n:** interface strings live in `frontend/sprachen.js` (DE/EN/ZH/JA); backend verdicts travel as key codes so the window translates them.
- **Note:** a few backend log lines are still German while the message localization is rolled out step by step.

</details>

---

## 🐞 Something wrong? Tell us.

Captor Sonus grows from what people actually run into. If something crashes, misbehaves or just looks wrong, [open an issue](https://github.com/LordMaster557/Captor-Sonus/issues); German and English are both welcome. The log pane inside the app plus steps to reproduce helps enormously. Feature wishes live in the same place.

## 📄 License

Captor Sonus is open source under the [MIT License](LICENSE): free to use for any purpose, free to redistribute, free to modify. © 2026 Captor Sonus.

<div align="center">

**Captor Sonus v0.1.0 · made with ♥ for people whose music lives on three different shelves**

Part of our desktop audio family — also try [Auris](https://github.com/LordMaster557/Auris), the music player for everything Captor Sonus organizes.

</div>