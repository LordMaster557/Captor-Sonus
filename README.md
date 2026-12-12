# Captor Sonus

**Download & Sortieren & Umsortieren – deine Musik, deine Ordner, deine Regeln.**
Captor Sonus ist eine Windows-Desktop-App (Tauri/Rust), die Musik von YouTube lädt,
sie nach deinen eigenen Regalen sortiert und dabei Metadaten von Spotify nachzieht.
Die Oberfläche gibt es auf **Deutsch, Englisch, Chinesisch (vereinfacht) und Japanisch**.

---

## Deutsch

### Was die App kann

- **YT-Download:** Link einfügen oder einfach einen Suchbegriff eintippen, Qualität
  wählen (m4a/AAC, MP3 320/192), mit **Prüfen** vorab die Titelliste anschauen und
  nur ankreuzen, was geladen werden soll. Rausch-Filter (Lyric, Live, Cover …)
  blenden Unpassendes automatisch aus.
- **Sortieren:** Die geladene Musik wandert in deine Regal-Struktur
  (`Genre\Künstler\Album`). Die Genre-Kette läuft über Merk-Dateien, deine
  bestehenden Regale und zuletzt das Netz (iTunes-Suche) mit eigenem Cache.
  **Vorschau** zeigt den Plan vorher, **Rückgängig** macht alles zurückdrehbar.
- **Spotify:** Album-/Playlist-Links ohne eigenen API-Schlüssel auflösen; jeder
  Titel wird über YouTube gesucht und nach Laufzeit abgeglichen, damit kein
  Live-Mitschnitt einschleicht. Geladen wird mit Spotify-Tags
  (Künstler, Titel, Album, Spur).
- **Platte prüfen:** Die angrenzende Trackliste gegen die Tondateien im
  Ordner abgleichen – fehlt etwas, steht es ehrlich im Log.
- **Fortschritt:** Balken mit Dateiname und Prozentsatz beim Download,
  Titel-Zähler beim Spotify-Umzug.

### Voraussetzungen

- Windows 10/11 mit der WebView2-Runtime (bei Windows 11 üblicherweise schon da).
- **Eigene Kopien** von `yt-dlp.exe` und `ffmpeg.exe`/`ffprobe.exe` in einem
  `tools`-Ordner **neben der App** – oder im PATH:
  - yt-dlp: <https://github.com/yt-dlp/yt-dlp/releases>
  - ffmpeg: <https://ffmpeg.org/download.html>
- Optional: ein `daten`-Ordner neben der App mit deinen Regeln
  (`regeln.txt`, `genre-karten.txt`, `genre-pfade.txt`, `interpreten.txt`).
  Ohne ihn läuft die App mit den Default-Regeln aus dem Repo.

### Bauen

```sh
cargo build --release   # ergibt target\release\captor-sonus.exe
```

Für Entwicklung mit Live-Frontend: `cargo tauri dev` (benötigt Node/Rust-Toolchain
nach Tauri-Doku).

### Rechtliches und Sauberhaltung

- **Keine gebündelten Fremd-Binaries:** Das Repo enthält weder yt-dlp noch
  ffmpeg noch irgendwelche Executables. Du holst sie dir selbst von den
  offiziellen Seiten und akzeptierst deren Lizenzen
  (yt-dlp: [Unlicense](https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE),
  das Zip bringt ISC/MIT-Codes von Drittanbietern mit;
  ffmpeg: [LGPL 2.1+ bzw. je nach Build GPL 2+](https://ffmpeg.org/legal.html)).
- **Kein DRM-Knacken:** Die App umgeht keinen Schutz; geladen wird, was die
  jeweiligen Quellen ohnehin ausgeben.
- **Spotify:** es werden nur öffentlich einsehbare Metadaten der Embed-Seite
  gelesen (kein API-Key, kein Spotify-Account, keine Audio-Dateien von Spotify).
- **Deine Verantwortung:** Das Laden von Audiodaten kann unter den Nutzungs-
  bedingungen von YouTube und dem jeweiligen lokalen Urheberrecht stehen.
  Prüfe das für deinen Fall selbst – die App ist ein Werkzeug, keine Erlaubnis.
- Abhängigkeiten: [Tauri](https://tauri.app) (MIT/Apache-2.0), Rust-Crate
  `reqwest`/`serde` u. a. (MIT/Apache-2.0) – siehe `Cargo.toml`.

### Lizenz

MIT – siehe [LICENSE](LICENSE).

---

## English

### What it does

Captor Sonus is a Windows desktop app (Tauri/Rust) that downloads music from
YouTube, files it into your own shelf structure, and enriches it with Spotify
metadata. The UI ships in **German, English, Simplified Chinese and Japanese**.

- **YT download:** paste a link or just type a search term, pick a quality
  (m4a/AAC, MP3 320/192), use **Check** to preview the track list and tick only
  what should be loaded. Noise filters (lyric, live, cover …) hide junk
  automatically.
- **Sorting:** downloaded music moves into your shelf structure
  (`Genre\Artist\Album`). The genre chain runs over marker files, your existing
  shelves and finally the web (iTunes lookup) with its own cache.
  **Preview** shows the plan first, **Undo** makes everything reversible.
- **Spotify:** resolve album/playlist links without your own API key; every
  title is searched on YouTube and matched by duration so no live recording
  sneaks in. Downloads carry Spotify tags (artist, title, album, track).
- **Disc check:** compares the resolved track list against the audio files
  actually in a folder – gaps are reported honestly in the log.
- **Progress:** a bar with file name and percentage while downloading, a
  title counter during a Spotify run.

### Requirements

- Windows 10/11 with the WebView2 runtime (usually preinstalled on Windows 11).
- **Your own copies** of `yt-dlp.exe` and `ffmpeg.exe`/`ffprobe.exe` in a
  `tools` folder **next to the app** – or anywhere in the PATH:
  - yt-dlp: <https://github.com/yt-dlp/yt-dlp/releases>
  - ffmpeg: <https://ffmpeg.org/download.html>
- Optional: a `daten` folder next to the app with your rules
  (`regeln.txt`, `genre-karten.txt`, `genre-pfade.txt`, `interpreten.txt`).
  Without it the app runs with the default rules from this repo.

### Build

```sh
cargo build --release   # results in target\release\captor-sonus.exe
```

For development with a live frontend: `cargo tauri dev` (Node/Rust toolchain
according to the Tauri docs).

### Legal notice

- **No bundled third-party binaries:** this repo contains neither yt-dlp nor
  ffmpeg nor any executables. You fetch them from the official pages and accept
  their licenses (yt-dlp: [Unlicense](https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE),
  the zip ships ISC/MIT third-party code; ffmpeg:
  [LGPL 2.1+ or GPL 2+ depending on the build](https://ffmpeg.org/legal.html)).
- **No DRM circumvention:** the app bypasses no protection; it downloads what
  the sources output anyway.
- **Spotify:** only publicly visible metadata of the embed page is read –
  no API key, no Spotify account, no audio files from Spotify.
- **Your responsibility:** downloading audio may fall under YouTube's terms of
  service and your local copyright law. Check that for your own case – the app
  is a tool, not a permission.

### License

MIT – see [LICENSE](LICENSE).