<div align="center">

# 🎵 Captor Sonus

**Der Downloader & Sortierer für deine Musik-Bibliothek — von YouTube geholt, mit Spotify-Metadaten, in deine eigenen Regale eingeordnet.**

Gebaut mit Tauri 2 · Rust · WebView2

[![Version](https://img.shields.io/badge/version-0.1.0-50dcff?style=for-the-badge)](https://github.com/LordMaster557/Captor-Sonus/releases/latest)
[![Plattform](https://img.shields.io/badge/platform-Windows%20x64-0078d4?style=for-the-badge)]()
[![Tauri 2](https://img.shields.io/badge/Tauri%202-Rust-5b8cff?style=for-the-badge)]()
[![Lizenz](https://img.shields.io/badge/license-MIT-9a6bff?style=for-the-badge)](LICENSE)

[🇬 English](README.md) · **🇩🇪 Deutsch**

### ⬇ Download

[![Download the latest release](https://img.shields.io/badge/⬇%20Download-Captor%20Sonus%20v0.1.0-50dcff?style=for-the-badge&logo=github&logoColor=white)](https://github.com/LordMaster557/Captor-Sonus/releases/latest)

Der Release enthält zwei Stück:
`Captor-Sonus_v0.1.0_portable.zip` (Ordner entpacken, eigene Werkzeuge hinlegen, Doppelklick) · `Captor-Sonus_v0.1.0_Source-Code.zip` (kompletter Quellcode)

</div>

---

## Warum Captor Sonus?

Die meisten Dinge, die du wirklich hörst, liegen auf YouTube — aber das manuelle Mitschleppen ist mühsam, die Metadaten sind ein Durcheinander, und das gepflegte Regal landet als Haufen im Download-Ordner. Captor Sonus fährt die ganze Kette in einem Fenster: Ton in guter Qualität holen, saubere Metadaten von den öffentlichen Spotify-Seiten ziehen, die richtige Aufnahme nach Laufzeit abgleichen und alles in Genre-/Künstler-/Album-Regale legen, die *deine* Regeln folgen — mit Vorschau vor jedem Zug und Rückgängig danach.

Keine Konten, keine Telemetrie, kein Installer, kein Abo. Ein Ordner, Doppelklick, fertig.

Und der Name sagt es: *captor* fängt, *sonus* ist lateinisch für **Klang** — die zwei Hälften, die diese App verbindet.

---

## 🎨 Aussehen & Ansichten

Dunkles Glas mit zwei Akzenten (Klar in Cyan, Tinte in Violett) und der Oberfläche auf Deutsch, Englisch, 中文 und 日本語. Scrollbalken, Fortschritts-Balken und Dialoge sprechen alle dieselbe Haussprache.

|  YT-Download · erst prüfen  |  YT-Download · läuft |
|:---:|:---:|
| ![YT-Link-Check](screenshots/Captor_Sonus_YT-Link-Check.png) | ![YT-Link-Download](screenshots/Captor_Sonus_YT-Link-Download.png) |

|  Spotify · auflösen & prüfen  |  Spotify · läuft |
|:---:|:---:|
| ![Spotify-Link-Check](screenshots/Captor_Sonus_Spotify-Link-Check.png) | ![Spotify-Download](screenshots/Captor_Sonus_Spotify-Link-Download_2.png) |

|  Sortieren · Vorschau jeder Bewegung  |  Werkzeuge · Stände & yt-dlp-Update |
|:---:|:---:|
| ![Sortier-Check](screenshots/Captor_Sonus_Sorter-Check_2.png) | ![Update-Check](screenshots/Captor_Sonus_Update-Check.png) |

---

## ✨ Funktionen

<table>
<tr>
<td width="50%" valign="top">

### ⬇ Download
- Link einfügen **oder einfach einen Suchbegriff eintippen**
- Qualität: m4a/AAC, MP3 mit 320 oder 192 kbps
- **Prüfen** zeigt die Titelliste vorab — ankreuzen, was geladen werden soll
- Rausch-Filter-Chips (Lyric, Live, Cover …) blenden Unpassendes automatisch aus
- Fortschritts-Balken mit Dateiname und Prozentsatz

### 🎧 Spotify-Metadaten
- Album-/Playlist-Links einfügen — aufglösen **ohne eigenen API-Schlüssel**
- Der Ton kommt von YouTube, nach Laufzeit abgeglichen, damit kein Live-Mitschnitt einschleicht
- Gespeichert als `Künstler - Titel.m4a` mit Spotify-Tags (Künstler, Titel, Album, Spur)
- **Platten-Check** gleicht die aufgelöste Trackliste mit den Dateien auf der Platte ab

</td>
<td width="50%" valign="top">

### 🗂 Sortieren
- Genre-Kette: Merk-Dateien → deine bestehenden Regale → Netz (iTunes) mit Cache
- Deine Regeln: Struktur, Album-Ordner-Schwelle, OST-Sonderfall
- **Vorschau** zeigt jeden Zug, bevor er passiert — **Rückgängig** dreht alles zurück
- Stapel → Regal auf einen Klick, umkehrbar

### 🛠 Werkzeuge & Sprachen
- Werkzeuge-Fenster: Stände von yt-dlp / ffmpeg / ffprobe neben der App,
  dazu ein Klick-Update für **yt-dlp** gegen die neueste GitHub-Version
- Oberfläche auf Deutsch, Englisch, 中文 und Japanisch
- Zwei Looks (Klar / Tinte), dunkles Glas, passende Scrollbalken
- Portabel: ein Ordner, kein Install, keine Admin-Rechte

</td>
</tr>
</table>

---

## 📥 Installation

**Portabel:** `Captor-Sonus_v0.1.0_portable.zip` entpacken, wo es dir passt, und `captor-sonus.exe` doppelklicken. Kein Install, keine Admin-Rechte.

**Eigene Werkzeuge:** Captor Sonus bringt **keine** Fremd-Binaries mit. Lege deine eigenen Kopien von `yt-dlp.exe` und `ffmpeg.exe` / `ffprobe.exe` in einen `tools`-Ordner neben der exe — oder irgendwohin im `PATH`:

- yt-dlp: <https://github.com/yt-dlp/yt-dlp/releases>
- ffmpeg: <https://ffmpeg.org/download.html>

**Laufzeit:** Windows 10/11 (x64) mit der WebView2-Runtime (auf Windows 11 vorinstalliert). Deine Regeln und Merk-Dateien liegen in einem `daten\`-Ordner neben der exe — Ordner verschieben, alles zieht mit.

---

## ⚖️ Faire Nutzung & Disclaimer

Captor Sonus **umgeht kein DRM und bricht keine Schutze**: Es lädt, was die Quellen ohnehin veröffentlicht, und liest nur öffentlich sichtbare Metadaten (die Spotify-Embed-Seite, iTunes-Genre-Suche). Von Spotify selbst werden niemals Audio-Dateien entnommen.

Ob das Laden von Audiodaten erlaubt ist, hängt von den Nutzungsbedingungen der Quelle und deinem lokalen Urheberrecht ab. Prüfe das für deinen Fall — die App ist ein Werkzeug, keine Erlaubnis.

Lizenzen der Werkzeuge, die du selbst mitbringst: [yt-dlp](https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE) (Unlicense; das Release-Zip bringt ISC/MIT-Codes von Drittanbietern mit) und [ffmpeg](https://ffmpeg.org/legal.html) (LGPL 2.1+, je nach Build GPL 2+). Hole sie nur von den offiziellen Seiten.

---

<details>
<summary><b>🛠️ Für Entwickler: aus dem Quellcode bauen</b></summary>

```
git clone https://github.com/LordMaster557/Captor-Sonus.git
cd Captor-Sonus
cargo build --release
# Ausgabe: target\release\captor-sonus.exe
```

- **Stack:** Tauri 2 (Rust-Backend, ein HTML-Frontend), ureq für HTTP, rfd für Ordner-Auswahl, ffprobe fürs Tag-Lesen.
- **Tests:** `cargo test` deckt Genre-Kette, Plan-Logik, Platten-Check und die Namens-Säuberung ab.
- **i18n:** Oberflächentexte liegen in `frontend/sprachen.js` (DE/EN/ZH/JA); Backend-Urteile reisen als Schlüssel-Codes mit, damit das Fenster sie übersetzt.
- **Hinweis:** Einzelne Backend-Logzeilen sind noch deutsch, solange die Meldung-Lokalisierung Schritt für Schritt ausgerollt wird.

</details>

---

## 🐞 Etwas kaputt? Sag es uns.

Captor Sonus wächst aus dem, was die Leute wirklich trifft. Wenn etwas abstürzt, sich komisch verhält oder nur falsch aussieht: [öffne ein Issue](https://github.com/LordMaster557/Captor-Sonus/issues); Deutsch und Englisch sind beide willkommen. Das Log-Fenster in der App plus Schritte zum Nachstellen helfen ungemein. Wunschfeatures haben denselben Platz.

## 📄 Lizenz

Captor Sonus ist Open Source unter der [MIT-Lizenz](LICENSE): frei für jeden Zweck, frei zum Weitergeben, frei zum Ändern. © 2026 Captor Sonus.

<div align="center">

**Captor Sonus v0.1.0 · made with ♥ for people whose music lives on three different shelves**

Teil unserer Desktop-Audio-Familie — probier auch [Auris](https://github.com/LordMaster557/Auris), den Musik-Player für alles, was Captor Sonus ordnet.

</div>