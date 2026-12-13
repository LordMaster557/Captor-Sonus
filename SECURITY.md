# Security policy / Sicherheitsrichtlinie

**English**

Thank you for caring about the security of Captor Sonus. Here is how the app is built
and where the trust boundaries lie.

**Trust boundaries and safeguards**

- **No shell execution.** yt-dlp and ffmpeg are started as argument arrays
  (`Command::new(...).arg(...)`), never through a shell — no command injection via
  links, search terms, titles or filenames.
- **HTTPS only.** The three network endpoints (Spotify embed page, iTunes genre
  search, GitHub releases API) are called over HTTPS with fixed hosts.
- **Sanitized paths.** Every path component that comes from tags, titles or the
  shelf is cleaned (`saeuber`): path separators become `-`, control characters
  are dropped, leading/trailing dots are trimmed — path traversal from remote
  metadata is not possible.
- **Remote text never becomes markup.** The frontend renders log lines and titles
  as text nodes (`textContent` / DOM nodes), never via `innerHTML`.
- **No bundled binaries.** The app ships no yt-dlp/ffmpeg; you bring your own
  copies from the official sources. The `tools` folder therefore trusts *you*,
  which is the right side of the boundary.
- **Local only.** The WebView2 window loads local assets; no remote web content
  is rendered inside the app.

**Known limitations (by design / upstream)**

- `yt-dlp -U` (the tools-pane update) replaces the binary from GitHub over HTTPS
  **without checksum verification** — that is yt-dlp's own upstream mechanism.
  If you prefer, pin yt-dlp versions manually in the `tools` folder.
- The app downloads what the sources publish; whether that is permitted depends
  on the source's terms of service and your local copyright law (see the
  README disclaimer). The app contains no DRM circumvention.

**Reporting a vulnerability**

Please open a [GitHub issue](https://github.com/LordMaster557/Captor-Sonus/issues)
with the label `security`, or — if the issue is sensitive — use GitHub's private
vulnerability reporting on the repository ("Security" tab → "Report a
vulnerability") if it is enabled. German and English are both welcome. We aim to
respond within a week.

---

**Deutsch**

Danke, dass du dich für die Sicherheit von Captor Sonus interessierst. Kurz
zusammengefasst: keine Shell-Ausführung (Argument-Arrays statt Shell), nur
HTTPS-Endpunkte mit festen Hosts, gereinigte Pfadkomponenten gegen
Pfad-Traversal aus fremden Metadaten, fremde Texte werden im Fenster nie zu
Markup, keine gebündelten Fremd-Binaries (du bringst yt-dlp/ffmpeg selbst mit),
und das WebView-Fenster lädt nur lokale Assets.

Bekannte Grenzen by design: das yt-dlp-Selbst-Update (`-U`) ersetzt die Binary
von GitHub über HTTPS ohne Prüfsumme (Mechanismus von yt-dlp selbst); die
Erlaubnis zum Laden hängt von Quellbedingungen und lokalem Recht ab (siehe
README-Disclaimer). Kein DRM-Knacken.

**Meldungen:** bitte als Issue mit Label `security` oder — bei sensiblen
Inhalten — über die private Vulnerability-Reporting-Funktion des Repos. Deutsch
und Englisch willkommen; Antwort innerhalb einer Woche angestrebt.