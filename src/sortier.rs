// Captor Sonus - Phase 3: der Sortierer.
// Die Grundregeln kommen aus dem alten Musik-Sorter (C#, Version 0.9.x) und wurden
// hier nach Rust uebersetzt: Genre-Erkennungueber Kette (Merk-Datei -> Regal ->
// Netz -> Cache), Genre-Karten, Genre-Pfade, Struktur (Genre/Kuenstler/Album),
// Album-Ebene, Umbenennen, Doppelungen, Vorschau vor dem Einsortieren und Rueckgaengig.
// Die Regel-Dateien liegen im Ordner "daten" neben der App (oder in der Ablage).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

// ------------------------------------------------------------------ Grundlegend

fn ist_audio(p: &Path) -> bool {
    match p.extension().and_then(|e| e.to_str()) {
        Some(e) => matches!(
            e.to_lowercase().as_str(),
            "m4a" | "mp3" | "opus" | "flac" | "wav" | "ogg" | "aac" | "m4b"
        ),
        None => false,
    }
}

fn zaehle(dir: &Path) -> u64 {
    let mut sum = 0u64;
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                sum += zaehle(&p);
            } else if ist_audio(&p) {
                sum += 1;
            }
        }
    }
    sum
}

fn sammle_audio(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        let mut kinder: Vec<PathBuf> = Vec::new();
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                kinder.push(p);
            } else if ist_audio(&p) {
                out.push(p);
            }
        }
        kinder.sort();
        for k in kinder {
            sammle_audio(&k, out);
        }
    }
}

fn zeilen_anzahl(p: &Path) -> usize {
    std::fs::read_to_string(p)
        .map(|t| t.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0)
}

// ------------------------------------------------------------------ Daten-Ordner

// Findet den Ordner mit regeln.txt und den Merk-Dateien: zuerst neben der App
// (daten\), dann das Quelldatenverzeichnis ( fuer Test-Laeufe aus dem Bau-
// Verzeichnis heraus). So bleibt die App portabel; personalisierte Ablageorte
// bleiben bewusst aus dem Code raus (Release bei GitHub).
fn daten_ordner() -> Option<PathBuf> {
    let mut kandi: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            kandi.push(dir.join("daten"));
        }
    }
    kandi.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("daten"));
    for k in kandi {
        if k.join("regeln.txt").exists() {
            return Some(k);
        }
    }
    None
}

// Wie daten_ordner, aber anlegbar: fuer Cache-Dateien (Netz-Antworten merken).
fn daten_ordner_schreibbar() -> Option<PathBuf> {
    if let Some(d) = daten_ordner() {
        return Some(d);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let d = dir.join("daten");
            if std::fs::create_dir_all(&d).is_ok() {
                return Some(d);
            }
        }
    }
    None
}

fn merker_ordner() -> Option<PathBuf> {
    daten_ordner()
}

// ------------------------------------------------------------------ Einstellungen

#[derive(Clone)]
pub struct Einstellungen {
    pub struktur: String,
    pub album_ebene: String,
    pub regal_stabil: bool,
    pub umbenennen: bool,
    pub netz: bool,
    pub welt: String,
}

impl Default for Einstellungen {
    fn default() -> Self {
        Einstellungen {
            struktur: "genre,kuenstler,album".into(),
            album_ebene: "ab zwei".into(),
            regal_stabil: true,
            umbenennen: true,
            netz: true,
            welt: "jk".into(),
        }
    }
}

// Liest regeln.txt: die eigenen Grundregeln (struktur, album_ebene, netz, ...).
fn lese_einstellungen() -> Einstellungen {
    let mut e = Einstellungen::default();
    if let Some(ordner) = daten_ordner() {
        if let Ok(t) = std::fs::read_to_string(ordner.join("regeln.txt")) {
            for zeile in t.lines() {
                let z = zeile.trim();
                if z.is_empty() || z.starts_with('#') {
                    continue;
                }
                if let Some((k, w)) = z.split_once('=') {
                    let k = k.trim().to_lowercase();
                    let w = w.trim();
                    match k.as_str() {
                        "struktur" => e.struktur = w.to_string(),
                        "album_ebene" => e.album_ebene = w.to_string(),
                        "regal_stabil" => e.regal_stabil = w == "1",
                        "umbenennen" => e.umbenennen = w == "1",
                        "netz" => e.netz = w == "1",
                        "welt" => e.welt = w.to_string(),
                        _ => {}
                    }
                }
            }
        }
    }
    e
}

#[derive(serde::Serialize)]
pub struct EinstellungsAntwort {
    pub struktur: String,
    pub album_ebene: String,
    pub regal_stabil: bool,
    pub umbenennen: bool,
    pub netz: bool,
    pub welt: String,
}

#[tauri::command]
pub fn einstellungen() -> Result<EinstellungsAntwort, String> {
    let e = lese_einstellungen();
    Ok(EinstellungsAntwort {
        struktur: e.struktur,
        album_ebene: e.album_ebene,
        regal_stabil: e.regal_stabil,
        umbenennen: e.umbenennen,
        netz: e.netz,
        welt: e.welt,
    })
}

// Feuernsteuerung aus der Oberflaeche: fuegt sich ueber die regeln.txt.
#[derive(serde::Deserialize, Default)]
pub struct Optionen {
    pub struktur: Option<String>,
    pub album_ebene: Option<String>,
    pub netz: Option<bool>,
    pub umbenennen: Option<bool>,
    pub regal_stabil: Option<bool>,
}

fn wirksame_optionen(opt: &Optionen) -> Einstellungen {
    let mut e = lese_einstellungen();
    if let Some(s) = opt.struktur.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        e.struktur = s.to_string();
    }
    if let Some(a) = opt.album_ebene.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        e.album_ebene = a.to_string();
    }
    if let Some(n) = opt.netz {
        e.netz = n;
    }
    if let Some(u) = opt.umbenennen {
        e.umbenennen = u;
    }
    if let Some(r) = opt.regal_stabil {
        e.regal_stabil = r;
    }
    e
}

// ------------------------------------------------------------------ Merk-Dateien

// Liest die Interpreten-Merk-Datei ein: Kuenstler (klein geschrieben) -> Genre.
fn lese_interpreten() -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(ordner) = merker_ordner() {
        if let Ok(t) = std::fs::read_to_string(ordner.join("interpreten.txt")) {
            for zeile in t.lines() {
                let z = zeile.trim();
                if z.is_empty() || z.starts_with('#') || !z.contains('=') {
                    continue;
                }
                if let Some((k, w)) = z.split_once('=') {
                    let kuenstler = k.trim().to_lowercase();
                    let genre = w.split('|').next().unwrap_or("").trim().to_string();
                    if !kuenstler.is_empty() && !genre.is_empty() {
                        map.insert(kuenstler, genre);
                    }
                }
            }
        }
    }
    map
}

// Liest genre-pfade.txt: geordnete Regeln (Muster -> Pfad), erste Uebertimmung gilt.
fn lese_genre_pfade() -> Vec<(String, String)> {
    let mut regeln = Vec::new();
    if let Some(ordner) = merker_ordner() {
        if let Ok(t) = std::fs::read_to_string(ordner.join("genre-pfade.txt")) {
            for zeile in t.lines() {
                let z = zeile.trim();
                if z.is_empty() || z.starts_with('#') || !z.contains('=') {
                    continue;
                }
                if let Some((k, w)) = z.split_once('=') {
                    regeln.push((k.trim().to_string(), w.trim().to_string()));
                }
            }
        }
    }
    regeln
}

// Liest genre-karten.txt: Netz-Name (klein) -> dein Genre-Ordner.
fn lese_genre_karten() -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(ordner) = merker_ordner() {
        if let Ok(t) = std::fs::read_to_string(ordner.join("genre-karten.txt")) {
            for zeile in t.lines() {
                let z = zeile.trim();
                if z.is_empty() || z.starts_with('#') || !z.contains('=') {
                    continue;
                }
                if let Some((k, w)) = z.split_once('=') {
                    map.insert(k.trim().to_lowercase(), w.trim().to_string());
                }
            }
        }
    }
    map
}

// Der Netz-Cache: lied-richtungen.txt mit "Kuenstler = Genre". Was das Programm
// einmal aus dem Netz erfahren hat, muss es nicht jedes Mal neu fragen.
fn lese_cache() -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(ordner) = daten_ordner() {
        if let Ok(t) = std::fs::read_to_string(ordner.join("lied-richtungen.txt")) {
            for zeile in t.lines() {
                let z = zeile.trim();
                if z.is_empty() || z.starts_with('#') || !z.contains('=') {
                    continue;
                }
                if let Some((k, w)) = z.split_once('=') {
                    map.insert(k.trim().to_lowercase(), w.trim().to_string());
                }
            }
        }
    }
    map
}

fn cache_merken(kuenstler: &str, genre: &str) {
    let Some(ordner) = daten_ordner_schreibbar() else { return };
    let pfad = ordner.join("lied-richtungen.txt");
    let mut text = std::fs::read_to_string(&pfad).unwrap_or_default();
    let unter = format!("{} =", kuenstler.to_lowercase());
    if text.lines().any(|l| l.trim().to_lowercase().starts_with(&unter)) {
        return;
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("{kuenstler} = {genre}\n"));
    let _ = std::fs::write(&pfad, text);
}

// Ordnet ein Genre den Regal-Pfad zu (z.B. "J-Rock" -> "J-Musik\J-Rock").
// Muster duerfen mit * enden (Praefix-Treffer); {Genre} wird ersetzt.
fn pfad_fuer_genre(genre: &str, regeln: &[(String, String)]) -> String {
    let g = genre.to_lowercase();
    for (muster, pfad) in regeln {
        let m = muster.to_lowercase();
        let passt = match m.strip_suffix('*') {
            Some(rest) => g.starts_with(rest),
            None => g == m,
        };
        if passt {
            return pfad.replace("{Genre}", genre);
        }
    }
    genre.to_string()
}

// --------------------------------------------------------------- Tags und Namen

// Die relevanten Tags einer Tondatei (aus ffprobe), damit Kuenstler/Album aus
// den echten Metadaten kommen und nicht nur aus dem Dateinamen geraten wird.
pub struct Tags {
    pub kuenstler: String,
    pub album: String,
    pub titel: String,
    /// Track-Nummer (0 = unbekannt), z.B. als Tag "track=7" oder "7/45".
    pub spur: u32,
}

pub(crate) fn lese_tags(pfad: &Path) -> Option<Tags> {
    let ff = crate::download::finde_werkzeug("ffprobe.exe")?;
    let mut befehl = std::process::Command::new(ff);
    crate::download::verberge_fenster(&mut befehl);
    let ausgabe = befehl
        .arg("-v")
        .arg("quiet")
        .arg("-show_entries")
        .arg("format_tags")
        .arg("-of")
        .arg("default=noprint_wrappers=1")
        .arg(pfad)
        .output()
        .ok()?;
    if !ausgabe.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&ausgabe.stdout);
    let mut tags = Tags { kuenstler: String::new(), album: String::new(), titel: String::new(), spur: 0 };
    for zeile in text.lines() {
        if let Some((k, w)) = zeile.split_once('=') {
            let w = w.trim();
            let mut key = k.trim().to_string();
            if let Some(rest) = key.strip_prefix("TAG:") {
                key = rest.to_string();
            }
            match key.to_lowercase().as_str() {
                "artist" | "albumartist" | "composer" => {
                    if tags.kuenstler.is_empty() {
                        tags.kuenstler = w.to_string();
                    }
                }
                "album" => tags.album = w.to_string(),
                "title" => tags.titel = w.to_string(),
                "track" => {
                    // "7" oder "7/45": nur die vordere Zahl zaehlt.
                    tags.spur = w.split('/').next().unwrap_or("").trim().parse().unwrap_or(0);
                }
                _ => {}
            }
        }
    }
    if tags.kuenstler.is_empty() && tags.album.is_empty() && tags.titel.is_empty() {
        return None;
    }
    Some(tags)
}

// Video-Kram, den im Namen steht: "(Official Music Video)", "【MV full】" usw.
// Solche Klamotten am Ende des Titels fallen beim Umbenennen weg.
const KLAMMERN: [(char, char); 3] = [('(', ')'), ('[', ']'), ('\u{3010}', '\u{3011}')];

fn ist_video_kram(inhalt: &str) -> bool {
    let z = inhalt.to_lowercase();
    [
        "official", "video", "mv", "music", "audio", "lyric", "visualizer", "visual", "hd",
        "4k", "clip", "teaser", "preview", "full",
    ]
    .iter()
    .any(|w| z.contains(w))
}

// Schneidet Klammer-Gruppen mit Video-Kram vom Ende ab, mehrfach falls noetig.
fn schneide_video_kram_ab(titel: &str) -> String {
    let mut t = titel.trim().to_string();
    loop {
        let zeichen: Vec<char> = t.chars().collect();
        let Some(&zu) = zeichen.last() else { break };
        let Some(&(offen, _)) = KLAMMERN.iter().find(|(_, g)| *g == zu) else { break };
        // Suche die passende Oeffnung von hinten.
        let Some(pos) = (0..zeichen.len()).rev().find(|&i| zeichen[i] == offen) else { break };
        let inhalt: String = zeichen[pos + 1..zeichen.len() - 1].iter().collect();
        if !ist_video_kram(&inhalt) {
            break;
        }
        t = zeichen[..pos].iter().collect::<String>();
        t = t.trim().to_string();
    }
    t
}

// --------------------------------------------------------------- Regal und Netz

// Emoticons und Similar-Symbole: hübsch im Chat, störend im Dateinamen. Diese
// Bereiche werden rausgeputzt (User-Wunsch 2026-12-12: "gehören die nicht in
// die Titel").
fn ist_zierzeichen(c: char) -> bool {
    matches!(c as u32,
        0x1F000..=0x1FAFF   // Emoticons, Symbole, Flaggen, Zusatz-Symbole
        | 0x2600..=0x27BF   // Sonnchen, Herz, Haken und Verwandtes
        | 0x2B00..=0x2BFF   // Sterne & Co.
        | 0xFE00..=0xFE0F   // Variations-Selektoren
        | 0x200D | 0x20E3   // Verbinder und Keycaps
    )
}

// Macht aus einem Titel einen Windows-freundlichen, lesbaren Namen: Emoticons
// raus, verbotene Zeichen (/:*?"<>|) werden zu "-"), Steuerzeichen zu Leer-
// zeichen, Leerlinge zusammengeräumt, Punkte/Leerzeichen am Ende abgeschnitten
// (Windows mag keine Punkte am Ende). Ohne das scheitert das Verschieben mit
// "os error 123", sobald ein Tag ein ":" oder "|" mitbringt - yt-dlp hat den
// Dateinamen auf der Platte zwar bereinigt, das Umbenennen aus dem Tag heraus
// würde die rohen Zeichen sonst wieder ins Regal zurueckschleusen.
fn saeuber(titel: &str) -> String {
    let mut zeichen = String::with_capacity(titel.len());
    for c in titel.chars() {
        if ist_zierzeichen(c) {
            continue;
        }
        let c = match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if (c as u32) < 0x20 => ' ',
            c => c,
        };
        zeichen.push(c);
    }
    let zusammen: String = zeichen.split_whitespace().collect::<Vec<_>>().join(" ");
    zusammen.trim_matches(['.', ' ']).to_string()
}

// Index ueber das Regal: jeder Kuenstler-Ordner, der schon da steht, zaehlt als
// Hinweis auf sein Genre (z.B. Regal\J-Musik\J-Rock\LiSA -> LiSA = J-Rock).
fn regal_index(regal: &Path) -> HashMap<String, (String, String)> {
    let mut map = HashMap::new();
    let Ok(familien) = std::fs::read_dir(regal) else { return map };
    for f in familien.flatten() {
        let fam = f.path();
        if !fam.is_dir() {
            continue;
        }
        let Ok(genres) = std::fs::read_dir(&fam) else { continue };
        for g in genres.flatten() {
            let gen = g.path();
            if !gen.is_dir() {
                continue;
            }
            let genre_name = gen.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let Ok(kuenstler_ordner) = std::fs::read_dir(&gen) else { continue };
            for k in kuenstler_ordner.flatten() {
                let kp = k.path();
                if !kp.is_dir() {
                    continue;
                }
                let name = kp.file_name().unwrap_or_default().to_string_lossy().into_owned();
                if zaehle(&kp) > 0 {
                    map.entry(name.to_lowercase()).or_insert((name, genre_name.clone()));
                }
            }
        }
    }
    map
}

fn url_kodieren(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

// Fragt bei iTunes an (ohne Schluessel, oeffentliche Suche): welcher Genre-Name
// kommt fuer den Kuenstler zurueck? Die Genre-Karten uebersetzen dann ins Regal.
fn netz_genre(kuenstler: &str) -> Option<String> {
    let url = format!(
        "https://itunes.apple.com/search?term={}&entity=song&limit=5",
        url_kodieren(kuenstler)
    );
    let antwort = ureq::get(&url).call().ok()?;
    let text = antwort.into_string().ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    let treffer = json.get("results")?.as_array()?;
    let erster = treffer.first()?;
    let genre = erster.get("primaryGenreName")?.as_str()?;
    if genre.trim().is_empty() {
        None
    } else {
        Some(genre.trim().to_string())
    }
}

// Netz-Name ueber die Genre-Karten in deinen Ordnernamen uebersetzen; fehlt die
// Karte, bleibt der Name (fuer Windows bereinigt) - die Vorschau zeigt es ehrlich an.
fn genre_aus_netz(roh: &str, karten: &HashMap<String, String>) -> (String, bool) {
    let key = roh.trim().to_lowercase();
    if let Some(g) = karten.get(&key) {
        return (g.clone(), true);
    }
    let bereinigt: String = roh
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            _ => c,
        })
        .collect();
    (bereinigt.trim().to_string(), false)
}

// --------------------------------------------------------------- Plan

// Ein geplanter Umzug: von wo nach wo, mit Anzeigename und Begruendung.
// Die Begruendung reist als Schluessel-Code plus Parameter mit (grund/grund_g):
// uebersetzt sie das Fenster in seiner Sprache, statt deutsche Rohtexte
// durch die Oberflaeche zu tragen.
pub struct Plan {
    pub quelle: PathBuf,
    pub ziel: Option<PathBuf>,
    pub anzeige: String,
    pub grund: String,
    pub grund_g: String,
    pub bleibt: bool,
}

#[derive(serde::Serialize, Clone)]
pub struct PlanZeile {
    pub datei: String,
    pub anzeige: String,
    pub ziel: Option<String>,
    pub grund: String,
    pub grund_g: String,
    pub bleibt: bool,
}

#[derive(serde::Serialize)]
pub struct VorschauAntwort {
    pub zeilen: Vec<PlanZeile>,
}

fn pruefe(regal: &str, stapel: &str) -> Result<(PathBuf, PathBuf), String> {
    if regal.trim().is_empty() || stapel.trim().is_empty() {
        return Err("Bitte Regal-Ordner und Stapel-Ordner angeben.".into());
    }
    let r = PathBuf::from(regal.trim());
    let s = PathBuf::from(stapel.trim());
    if !r.exists() {
        return Err(format!("Regal-Ordner existiert nicht: {}", r.display()));
    }
    if !s.exists() {
        return Err(format!("Stapel-Ordner existiert nicht: {}", s.display()));
    }
    Ok((r, s))
}

// Halber Plan: was wir ueber eine Datei wissen, bevor die Struktur feststeht.
struct RohPlan {
    quelle: PathBuf,
    dateiname: String,
    kuenstler: String,
    titel: String,
    album: String,
    spur: u32,
    genre: Option<String>,
    herkunft: String,
}

// Rechnet den Plan fuer alle Audiodateien im Stapel. Die Genre-Kette:
// Merk-Datei -> Regal -> Netz (iTunes) -> Cache ist schon beim Schreiben gefuellt;
// hier zaehlt nur, was die Kette ergab. Unbekanntes bleibt im Stapel.
fn plane(regal: &Path, stapel: &Path, opt: &Optionen) -> Result<Vec<Plan>, String> {
    let e = wirksame_optionen(opt);
    let merker = lese_interpreten();
    let pfade = lese_genre_pfade();
    let karten = lese_genre_karten();
    let cache = lese_cache();
    let index = regal_index(regal);

    let mut dateien = Vec::new();
    sammle_audio(stapel, &mut dateien);
    dateien.sort();

    let mut roh: Vec<RohPlan> = Vec::new();
    for f in dateien {
        let stamm = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let dateiname = f
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let (fk, ftitel) = match stamm.split_once(" - ") {
            Some((k, t)) => (saeuber(k), saeuber(t)),
            None => (String::new(), saeuber(&stamm)),
        };
        let tags = lese_tags(&f);

        // Kuenstler-Kandidaten: echtes Etikett zuerst, dann der Dateiname.
        let mut kandidaten: Vec<String> = Vec::new();
        if let Some(t) = &tags {
            if !t.kuenstler.trim().is_empty() {
                kandidaten.push(saeuber(t.kuenstler.trim()));
            }
        }
        if !fk.is_empty() && !kandidaten.iter().any(|k| k.eq_ignore_ascii_case(&fk)) {
            kandidaten.push(fk.clone());
        }

        let mut genre: Option<String> = None;
        let mut herkunft = String::new();
        for k in &kandidaten {
            let lower = k.to_lowercase();
            if let Some(g) = merker.get(&lower) {
                genre = Some(g.clone());
                herkunft = "sort_herkunft_merker".into();
                break;
            }
        }
        if genre.is_none() {
            for k in &kandidaten {
                if let Some(g) = cache.get(&k.to_lowercase()) {
                    genre = Some(g.clone());
                    herkunft = "sort_herkunft_cache".into();
                    break;
                }
            }
        }
        if genre.is_none() {
            for k in &kandidaten {
                if let Some((_, g)) = index.get(&k.to_lowercase()) {
                    genre = Some(g.clone());
                    herkunft = "sort_herkunft_regal".into();
                    break;
                }
            }
        }
        if genre.is_none() && e.netz {
            for k in &kandidaten {
                if let Some(raw) = netz_genre(k) {
                    let (g, gekannt) = genre_aus_netz(&raw, &karten);
                    if !g.is_empty() {
                        herkunft = if gekannt {
                            "sort_herkunft_netz_karte".into()
                        } else {
                            "sort_herkunft_netz_neu".into()
                        };
                        cache_merken(k, &g);
                        genre = Some(g);
                        break;
                    }
                }
            }
        }

        let kuenstler = kandidaten.first().cloned().unwrap_or_default();
        let titel = tags
            .as_ref()
            .map(|t| t.titel.trim().to_string())
            .filter(|t| !t.is_empty())
            .unwrap_or(ftitel);
        let album = tags.as_ref().map(|t| t.album.trim().to_string()).unwrap_or_default();

        roh.push(RohPlan {
            quelle: f,
            dateiname: saeuber(&dateiname),
            kuenstler,
            titel: saeuber(&titel),
            album: saeuber(&album),
            spur: tags.as_ref().map(|t| t.spur).unwrap_or(0),
            genre,
            herkunft,
        });
    }

    // "ab zwei": ein Album-Ordner entsteht erst, wenn zwei Titel zusammenkommen.
    let mut album_zahl: HashMap<(String, String), usize> = HashMap::new();
    for r in &roh {
        if !r.album.is_empty() {
            *album_zahl
                .entry((r.kuenstler.to_lowercase(), r.album.to_lowercase()))
                .or_insert(0) += 1;
        }
    }

    let mut eintraege = Vec::new();
    for r in roh {
        let anzeige_kuenstler = if r.kuenstler.is_empty() { "?".to_string() } else { r.kuenstler.clone() };
        let titel_net = schneide_video_kram_ab(&r.titel);
        let anzeige = if titel_net.is_empty() {
            anzeige_kuenstler.clone()
        } else {
            format!("{anzeige_kuenstler} - {titel_net}")
        };

        let Some(genre) = r.genre else {
            eintraege.push(Plan {
                quelle: r.quelle,
                ziel: None,
                anzeige,
                grund: "sort_unklar".into(),
                grund_g: String::new(),
                bleibt: true,
            });
            continue;
        };

        // OST-Sonderregel: ein Soundtrack bleibt genau so zusammen, wie Spotify
        // ihn listet - das ganze Album als ein Ordner unter dem Genre-Ordner,
        // ohne Kuenstler-Zerlegung (und die Titelnummer im Namen fuer die
        // Reihenfolge auf der Festplatte).
        let ist_ost = genre.eq_ignore_ascii_case("OST");

        // Kuenstler-Ordner: der, den du im Regal schon hast, wenn regal_stabil.
        let mut kuenstler_ordner = anzeige_kuenstler.clone();
        if e.regal_stabil {
            if let Some((name, _)) = index.get(&anzeige_kuenstler.to_lowercase()) {
                kuenstler_ordner = name.clone();
            }
        }

        // Struktur von aussen nach innen bauen.
        let mut teile: Vec<String> = Vec::new();
        let mut album_ordner: Option<String> = None;
        if !r.album.is_empty() {
            album_ordner = Some(r.album.clone());
        } else if e.album_ebene == "immer" {
            album_ordner = Some("Single".into());
        }
        if let Some(a) = &album_ordner {
            if !ist_ost
                && e.album_ebene == "ab zwei"
                && album_zahl
                    .get(&(r.kuenstler.to_lowercase(), a.to_lowercase()))
                    .copied()
                    .unwrap_or(0)
                    < 2
            {
                album_ordner = None;
            }
        }
        for teil in e.struktur.split(',').map(|s| s.trim().to_lowercase()) {
            match teil.as_str() {
                "genre" => {
                    for stueck in pfad_fuer_genre(&genre, &pfade).split('\\') {
                        if !stueck.trim().is_empty() {
                            teile.push(stueck.trim().to_string());
                        }
                    }
                }
                // Bei OST laesst die Struktur die Kuenstler-Ebene weg: das
                // Album bleibt als Ganzes unter dem Genre-Ordner zusammen.
                "kuenstler" if !ist_ost => teile.push(kuenstler_ordner.clone()),
                "album" => {
                    if let Some(a) = &album_ordner {
                        teile.push(a.clone());
                    }
                }
                _ => {}
            }
        }
        if !ist_ost && !teile.iter().any(|t| t.eq_ignore_ascii_case(&kuenstler_ordner)) {
            teile.push(kuenstler_ordner.clone());
        }

        // Dateiname: beim Umbenennen "Kuenstler - Titel", sonst wie gehabt.
        let endung = r
            .quelle
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy()))
            .unwrap_or_default();
        // Bei OST kommt die Spotify-Nummer vor den Namen, damit der
        // Explorer-Ordner die Reihenfolge der Trackliste zeigt.
        let nummer_vorn = if ist_ost && r.spur > 0 {
            format!("{:02} - ", r.spur)
        } else {
            String::new()
        };
        let dateiname_ziel = if e.umbenennen && !titel_net.is_empty() {
            format!("{nummer_vorn}{anzeige_kuenstler} - {titel_net}{endung}")
        } else {
            r.dateiname.clone()
        };

        let mut ziel = regal.to_path_buf();
        for t in &teile {
            ziel.push(t);
        }
        ziel.push(&dateiname_ziel);

        if ziel.exists() {
            eintraege.push(Plan {
                quelle: r.quelle,
                ziel: None,
                anzeige,
                grund: "sort_doppelung".into(),
                grund_g: String::new(),
                bleibt: true,
            });
            continue;
        }

        // Die Herkunft ist schon ein Schluessel-Code (sort_herkunft_*); der
        // Genre-Name reist als Parameter mit und wird im Fensteruebersetzt.
        let grund = if r.herkunft.is_empty() {
            "sort_genre_nur".to_string()
        } else {
            r.herkunft.clone()
        };
        eintraege.push(Plan {
            quelle: r.quelle,
            ziel: Some(ziel),
            anzeige,
            grund,
            grund_g: genre,
            bleibt: false,
        });
    }
    Ok(eintraege)
}

// --------------------------------------------------------------- Befehle

#[tauri::command]
pub fn status(regal: String, stapel: String) -> Result<String, String> {
    if regal.trim().is_empty() || stapel.trim().is_empty() {
        return Err("Bitte Regal-Ordner und Stapel-Ordner angeben.".into());
    }
    let r = PathBuf::from(regal.trim());
    let s = PathBuf::from(stapel.trim());
    if !r.exists() {
        return Err(format!("Regal-Ordner existiert nicht: {}", r.display()));
    }
    if !s.exists() {
        return Err(format!("Stapel-Ordner existiert nicht: {}", s.display()));
    }

    let mut out = String::new();
    out.push_str(&format!("Regal: {}\n", r.display()));
    if let Ok(entries) = std::fs::read_dir(&r) {
        let mut zeilen: Vec<(String, u64)> = Vec::new();
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                let n = zaehle(&p);
                zeilen.push((p.file_name().unwrap_or_default().to_string_lossy().into_owned(), n));
            }
        }
        zeilen.sort_by(|a, b| b.1.cmp(&a.1));
        for (name, n) in zeilen.iter().take(12) {
            out.push_str(&format!("  {name:<24} {n:>5} Dateien\n"));
        }
    }
    out.push_str(&format!(
        "Stapel: {}  ->  {} Audiodateien zum Einsortieren\n",
        s.display(),
        zaehle(&s)
    ));
    Ok(out)
}

/// Ein Paar aus einer Daten-Datei: links der Name (aus dem Netz bzw. der
/// Schluessel), rechts der Wert (Genre-Ordner bzw. Pfad bzw. Einstellung).
/// `kommentar` traegt die Kommentare und leeren Zeilen, die in der
/// Originaldatei direkt vor dem Paar standen - Abschnitts-Hinweise wie
/// "Runde 20, auf Zuruf" ueberleben so das Speichern; sie sind einmal
/// verloren gegangen (User-Verlust 2026-12-17).
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Paar {
    #[serde(default)]
    pub kommentar: String,
    pub links: String,
    pub rechts: String,
}

/// Eine Datei in Editor-Form: die Zeilen (mit ihren vorausgehenden
/// Kommentaren) plus alles, was nach der letzten Zeile stand.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Datei {
    pub zeilen: Vec<Paar>,
    pub nachweis: String,
}

/// Alles, was der Editor brauche: die drei Dateien in Editor-Form.
#[derive(serde::Serialize)]
pub struct EditorInhalt {
    pub karten: Datei,
    pub pfade: Datei,
    pub regeln: Datei,
}

/// Eine Datei in Zeilen und Kommentar-Puffer teilen: jeder Kommentar und
/// jede leere Zeile wird gepuffert und wandert zum naechsten Paar - oder in
/// den Nachweis, wenn hinter dem letzten Paar nichts mehr kommt.
fn datei_teile(pfad: &std::path::Path) -> (Vec<Paar>, String) {
    let roh = std::fs::read_to_string(pfad).unwrap_or_default();
    let mut kommentar = String::new();
    let mut paare = Vec::new();
    for zeile in roh.lines() {
        let z = zeile.trim();
        if z.is_empty() || z.starts_with('#') {
            kommentar.push_str(zeile);
            kommentar.push('\n');
            continue;
        }
        match z.split_once('=') {
            Some((l, r)) => paare.push(Paar {
                kommentar: std::mem::take(&mut kommentar),
                links: l.trim().to_string(),
                rechts: r.trim().to_string(),
            }),
            None => paare.push(Paar {
                kommentar: std::mem::take(&mut kommentar),
                links: z.to_string(),
                rechts: String::new(),
            }),
        }
    }
    (paare, kommentar)
}

/// Eine Datei in Editor-Form schreiben: Kommentare vor ihrem Paar, die
/// Paare im Stil der Datei (`mit_leerzeichen`: Karten und Pfade leben von
/// " links = rechts ", regeln.txt von "links=rechts"), der Nachweis am Ende.
/// Vor dem Ueberschreiben liegt eine *.sicherung-Kopie des alten Inhalts
/// daneben - eine Generation, bei jedem Speichern ueberschrieben
/// (User-Wunsch 2026-12-17).
fn datei_schreiben(
    pfad: &std::path::Path,
    datei: &Datei,
    mit_leerzeichen: bool,
) -> Result<(), String> {
    if let Ok(alt) = std::fs::read(pfad) {
        let mut sicherung = pfad.as_os_str().to_os_string();
        sicherung.push(".sicherung");
        let _ = std::fs::write(&sicherung, alt);
    }
    let mut inhalt = String::new();
    for p in &datei.zeilen {
        if p.links.trim().is_empty() {
            continue;
        }
        inhalt.push_str(&p.kommentar);
        if mit_leerzeichen {
            inhalt.push_str(&format!("{} = {}\n", p.links.trim(), p.rechts.trim()));
        } else {
            inhalt.push_str(&format!("{}={}\n", p.links.trim(), p.rechts.trim()));
        }
    }
    inhalt.push_str(&datei.nachweis);
    std::fs::write(pfad, inhalt).map_err(|e| format!("{} schreiben: {e}", pfad.display()))
}

/// Der Editor-Ladevorgang: drei Dateien in Editor-Form. Fehlt eine Datei,
/// kommt einfach eine leere Liste - anlegen kann sie der Editor.
#[tauri::command]
pub fn editor_laden() -> Result<EditorInhalt, String> {
    let ordner = merker_ordner()
        .ok_or_else(|| "Die Regeln- und Merker-Dateien wurden nicht gefunden.".to_string())?;
    let (zeilen, nachweis) = datei_teile(&ordner.join("genre-karten.txt"));
    let karten = Datei { zeilen, nachweis };
    let (zeilen, nachweis) = datei_teile(&ordner.join("genre-pfade.txt"));
    let pfade = Datei { zeilen, nachweis };
    let (zeilen, nachweis) = datei_teile(&ordner.join("regeln.txt"));
    let regeln = Datei { zeilen, nachweis };
    Ok(EditorInhalt { karten, pfade, regeln })
}

/// Der Editor-Speichervorgang: schreibt die drei Dateien in Editor-Form,
/// jede mit ihren Kommentaren an ihren Platz.
#[tauri::command]
pub fn editor_speichern(karten: Datei, pfade: Datei, regeln: Datei) -> Result<(), String> {
    let ordner = merker_ordner()
        .ok_or_else(|| "Die Regeln- und Merker-Dateien wurden nicht gefunden.".to_string())?;
    datei_schreiben(&ordner.join("genre-karten.txt"), &karten, true)?;
    datei_schreiben(&ordner.join("genre-pfade.txt"), &pfade, true)?;
    datei_schreiben(&ordner.join("regeln.txt"), &regeln, false)?;
    Ok(())
}

// "Karte anlegen": ein Genre, das das Netz brachte und noch keine Karte
// hatte, bekommt mit einem Klick eine: das Paar wandert an genre-karten.txt
// (Der Kommentar-Kopf bleibt, wie er ist), und der naechste Plan rechnet
// ueber die Karte, statt wieder bei der Netz-Frage zu landen. So waechst
// das eigene Regal-Wissen Zeile fuer Zeile - die Karten sind die Datenbank.
#[tauri::command]
pub fn karte_anlegen(netz_name: String, genre_ordner: String) -> Result<(), String> {
    let links = netz_name.trim().to_lowercase();
    let rechts = genre_ordner.trim().to_string();
    if links.is_empty() || rechts.is_empty() {
        return Err(
            "Bitte beide Felder ausfuellen: den Namen aus dem Netz und den Genre-Ordner.".into(),
        );
    }
    let ordner = merker_ordner()
        .ok_or_else(|| "Die Regeln- und Merker-Dateien wurden nicht gefunden.".to_string())?;
    let pfad = ordner.join("genre-karten.txt");
    let mut inhalt = std::fs::read_to_string(&pfad).unwrap_or_default();
    if !inhalt.is_empty() && !inhalt.ends_with('\n') {
        inhalt.push('\n');
    }
    inhalt.push_str(&format!("{links} = {rechts}\n"));
    std::fs::write(&pfad, inhalt)
        .map_err(|e| format!("Die Karte liess sich nicht schreiben: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn merker() -> Result<String, String> {
    let ordner = merker_ordner()
        .ok_or_else(|| "Die Regeln- und Merker-Dateien wurden nicht gefunden.".to_string())?;
    let mut out = String::new();
    out.push_str(&format!("Ordner: {}\n", ordner.display()));

    if let Ok(t) = std::fs::read_to_string(ordner.join("regeln.txt")) {
        out.push_str("Regeln:\n");
        for zeile in t.lines() {
            let z = zeile.trim();
            if z.is_empty() || z.starts_with('#') {
                continue;
            }
            out.push_str(&format!("  {z}\n"));
        }
    } else {
        out.push_str("regeln.txt wurde nicht gefunden.\n");
    }

    out.push_str("Merker (Zeilen):\n");
    for (name, datei) in [
        ("Interpreten", "interpreten.txt"),
        ("Alben", "alben.txt"),
        ("Lied-Richtungen", "lied-richtungen.txt"),
        ("Genre-Karten", "genre-karten.txt"),
        ("Genre-Pfade", "genre-pfade.txt"),
    ] {
        out.push_str(&format!(
            "  {name:<16} {:>5}\n",
            zeilen_anzahl(&ordner.join(datei))
        ));
    }
    Ok(out)
}

// Die Vorschau: der Plan als Liste, gruppiert ueber die Zielordner im Text.
// Verschiebt nichts - das ist bewusst nur der Plan, der erst nach dem Klick
// ausgefuehrt wird.
#[tauri::command]
pub fn vorschau(regal: String, stapel: String, opt: Optionen) -> Result<VorschauAntwort, String> {
    let (r, s) = pruefe(&regal, &stapel)?;
    let eintraege = plane(&r, &s, &opt)?;

    let mut zeilen: Vec<PlanZeile> = eintraege
        .iter()
        .map(|e| PlanZeile {
            datei: saeuber(&e.quelle.file_name().unwrap_or_default().to_string_lossy()),
            anzeige: e.anzeige.clone(),
            ziel: e.ziel.as_ref().map(|z| {
                z.strip_prefix(&r)
                    .unwrap_or(z)
                    .to_string_lossy()
                    .into_owned()
            }),
            grund: e.grund.clone(),
            grund_g: e.grund_g.clone(),
            bleibt: e.bleibt,
        })
        .collect();
    zeilen.sort_by(|a, b| {
        b.ziel
            .clone()
            .unwrap_or_else(|| "\u{1f}zz".into())
            .cmp(&a.ziel.clone().unwrap_or_else(|| "\u{1f}zz".into()))
            .then(a.datei.cmp(&b.datei))
    });

    // Die Zusammenfassung zaehlt das Fenster selbst aus den Zeilen und
    // uebersetzt sie in seiner Sprache - hier reist nur der Plan.
    Ok(VorschauAntwort { zeilen })
}

fn rueckweg_datei() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.join("rueckgaengig.txt")))
        .unwrap_or_else(|| PathBuf::from("rueckgaengig.txt"))
}

// Verschiebt alles Gemeckte ins Regal und schreibt das Rueckweg-Log vor jedem
// einzelnen Umzug mit - auch ein abgebrochener Lauf bleibt damit
// rueckwaegs faehig. Das Log waechst ueber Laeufe hinweg, bis "Rueckgaengig"
// es wieder leert. Nicht Gemerktes bleibt im Stapel. Bei Namensgleichheit wird
// uebersprungen.
#[tauri::command]
pub fn einsortieren(regal: String, stapel: String, opt: Optionen) -> Result<String, String> {
    let (r, s) = pruefe(&regal, &stapel)?;
    let eintraege = plane(&r, &s, &opt)?;
    let verschiebbar: Vec<&Plan> = eintraege.iter().filter(|e| !e.bleibt).collect();
    if verschiebbar.is_empty() {
        return Ok("Nichts zu verschieben (alles bleibt im Stapel).".into());
    }

    use std::io::Write;
    let log = rueckweg_datei();
    // Aeltere Logs (frueher mit join("\n") geschrieben) enden ggf. ohne
    // Zeilenumbruch. Das wird einmal vorab per normaler Lesung geprueft: am
    // Append-Handle geht kein Read (Windows verweigert das mit os error 5).
    let mut umbruch_noetig = std::fs::read(&log)
        .map(|b| !b.is_empty() && b.last().copied() != Some(b'\n'))
        .unwrap_or(false);
    let mut verschoben = 0;
    let mut uebersprungen = 0;
    for e in verschiebbar {
        let ziel = e.ziel.clone().unwrap();
        if ziel.exists() {
            uebersprungen += 1;
            continue;
        }
        if let Some(parent) = ziel.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|f| format!("Ordner lies sich nicht anlegen ({}): {f}", parent.display()))?;
        }
        // Journal zuerst, Umzug danach: faellt das Log fehlen, ist noch nichts
        // umgezogen. Faellt der Umzug fehlen, bleibt eine harmlose Phantom-Zeile
        // im Log, die rueckgaengig() ueberspringt. (Die fruehere Reihenfolge
        // lies einen abgebrochenen Lauf genau einmal eine Datei ohne Log ziehen.)
        let mut journal = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log)
            .map_err(|f| format!("Rueckweg-Log lies sich nicht oeffnen: {f}"))?;
        if umbruch_noetig {
            writeln!(journal).map_err(|f| format!("Rueckweg-Log: {f}"))?;
            umbruch_noetig = false;
        }
        writeln!(journal, "{}\t{}", e.quelle.display(), ziel.display())
            .map_err(|f| format!("Rueckweg-Log lies sich nicht schreiben: {f}"))?;
        std::fs::rename(&e.quelle, &ziel).map_err(|f| {
            format!("Verschieben fehlgeschlagen ({} -> {}): {f}", e.quelle.display(), ziel.display())
        })?;
        verschoben += 1;
    }

    let mut out = format!("{verschoben} Datei(en) verschoben.");
    if uebersprungen > 0 {
        out.push_str(&format!(" {uebersprungen} wegen Namensgleichheit übersprungen."));
    }
    out.push_str("\nMit 'Rückgängig' lässt sich alles zurückdrehen.");
    Ok(out)
}

// Dreht alle seit dem letzten Rueckgaengig gemerkten Umzuege zurueck (Ziel ->
// Quelle) und leert das Log.
#[tauri::command]
pub fn rueckgaengig() -> Result<String, String> {
    let log = rueckweg_datei();
    if !log.exists() {
        return Err("Keine Änderung zum Rückgängig vorhanden.".into());
    }
    let t = std::fs::read_to_string(&log).map_err(|f| format!("Rueckweg-Log nicht lesbar: {f}"))?;
    let mut zurueck = 0;
    for zeile in t.lines() {
        let mut teile = zeile.split('\t');
        let (Some(von), Some(nach)) = (teile.next(), teile.next()) else { continue };
        let von = PathBuf::from(von);
        let nach = PathBuf::from(nach);
        if !nach.exists() || von.exists() {
            continue;
        }
        if let Some(parent) = von.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if std::fs::rename(&nach, &von).is_ok() {
            zurueck += 1;
        }
    }
    let _ = std::fs::remove_file(&log);
    Ok(format!("{zurueck} Datei(en) zurück verschoben. Log geleert."))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Der Editor darf bei seinem Rundlauf keine Erklaerung verlieren - auch
    // nicht die Kommentare ZWISCHEN den Paaren (ein Verlust ist passiert,
    // 2026-12-17) - und schreibt im Stil der Datei (Karten mit " = ",
    // regeln ohne Leerzeichen).
    #[test]
    fn editor_rundlauf_haelt_kommentare_und_stil() {
        let dir = std::env::temp_dir().join("cs-editor-rundlauf-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let karten_pfad = dir.join("genre-karten.txt");
        std::fs::write(
            &karten_pfad,
            "# Erklaerung eins\n\nj-pop = J-Pop\n# Abschnitt zur Mitte\njrock = J-Rock\n# Nachweis am Ende\n",
        )
        .unwrap();
        let (zeilen, nachweis) = datei_teile(&karten_pfad);
        assert_eq!(zeilen.len(), 2);
        assert_eq!(zeilen[0].links, "j-pop");
        assert_eq!(zeilen[0].rechts, "J-Pop");
        assert!(zeilen[0].kommentar.starts_with("# Erklaerung eins"));
        assert!(zeilen[1].kommentar.contains("# Abschnitt zur Mitte"));
        assert!(nachweis.contains("# Nachweis am Ende"));
        datei_schreiben(&karten_pfad, &Datei { zeilen, nachweis }, true).unwrap();
        let roh = std::fs::read_to_string(&karten_pfad).unwrap();
        assert!(roh.contains("# Abschnitt zur Mitte\njrock = J-Rock\n"));
        assert!(roh.ends_with("# Nachweis am Ende\n"));
        // regeln.txt lebt ohne Leerzeichen um das Gleichzeichen:
        let regeln_pfad = dir.join("regeln.txt");
        std::fs::write(&regeln_pfad, "# Kopf\nnetz=1\n").unwrap();
        let (zeilen, nachweis) = datei_teile(&regeln_pfad);
        datei_schreiben(&regeln_pfad, &Datei { zeilen, nachweis }, false).unwrap();
        assert_eq!(std::fs::read_to_string(&regeln_pfad).unwrap(), "# Kopf\nnetz=1\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn genre_pfade_ordnet_zu() {
        let regeln = vec![
            ("J-Rock".to_string(), "J-Musik\\J-Rock".to_string()),
            ("J-*".to_string(), "J-Musik\\{Genre}".to_string()),
            ("K-*".to_string(), "J-Musik\\{Genre}".to_string()),
            ("OST".to_string(), "OST".to_string()),
            ("Pop".to_string(), "Musik\\Pop".to_string()),
            ("*".to_string(), "Musik\\{Genre}".to_string()),
        ];
        assert_eq!(pfad_fuer_genre("J-Rock", &regeln), "J-Musik\\J-Rock");
        assert_eq!(pfad_fuer_genre("J-Pop", &regeln), "J-Musik\\J-Pop");
        assert_eq!(pfad_fuer_genre("K-Rock", &regeln), "J-Musik\\K-Rock");
        assert_eq!(pfad_fuer_genre("OST", &regeln), "OST");
        assert_eq!(pfad_fuer_genre("Pop", &regeln), "Musik\\Pop");
        assert_eq!(pfad_fuer_genre("Irdisches", &regeln), "Musik\\Irdisches");
    }

    #[test]
    fn video_kram_faellt_ab() {
        assert_eq!(
            schneide_video_kram_ab("Never Gonna Give You Up (Official Music Video)"),
            "Never Gonna Give You Up"
        );
        assert_eq!(schneide_video_kram_ab("Diva 【MV full】"), "Diva");
        assert_eq!(schneide_video_kram_ab("Yoru ni Kakeru (Official Video) [4K]"), "Yoru ni Kakeru");
        assert_eq!(schneide_video_kram_ab("Bohemian Rhapsody"), "Bohemian Rhapsody");
        assert_eq!(schneide_video_kram_ab("Song (Deluxe)"), "Song (Deluxe)");
    }

    #[test]
    fn genre_karten_uebersetzen() {
        let mut karten = HashMap::new();
        karten.insert("j-pop".to_string(), "J-Pop".to_string());
        let (g, gekannt) = genre_aus_netz("J-Pop", &karten);
        assert_eq!(g, "J-Pop");
        assert!(gekannt);
        let (g2, gekannt2) = genre_aus_netz("Hip Hop/Rap", &karten);
        assert_eq!(g2, "Hip Hop-Rap");
        assert!(!gekannt2);
    }

    #[test]
    fn url_wird_kodiert() {
        assert_eq!(url_kodieren("a b&c=d"), "a%20b%26c%3Dd");
        assert_eq!(url_kodieren("Ritter Status"), "Ritter%20Status");
    }

    #[test]
    #[ignore]
    fn netz_fragt_itunes_an() {
        // Laeuft nur mit --ignored: echte Netz-Nachfrage, damit die Genre-Kette
        // (iTunes -> Genre-Karten) einmal wirklich durchgerechnet wird.
        if let Some(g) = netz_genre("LiSA") {
            let karten = lese_genre_karten();
            let (gemappt, gekannt) = genre_aus_netz(&g, &karten);
            assert!(!gemappt.is_empty());
            println!("iTunes sagt fuer LiSA: '{g}' -> Regal-Genre '{gemappt}' (Karte: {gekannt})");
        } else {
            panic!("iTunes lieferte keine Antwort - Netz-Kette kaputt?");
        }
    }

    #[test]
    fn namen_werden_sauber() {
        assert_eq!(saeuber("LLOUD Official - so kiss me 💜🔥"), "LLOUD Official - so kiss me");
        assert_eq!(
            saeuber("Always Lalisa | Exclusive Scene : DMV"),
            "Always Lalisa - Exclusive Scene - DMV"
        );
        assert_eq!(saeuber("  Titel   mit  Leerzeichen  "), "Titel mit Leerzeichen");
        assert_eq!(saeuber("Ende mit Punkten..."), "Ende mit Punkten");
        assert_eq!(saeuber("Name mit *Stern* und ?Frage?"), "Name mit -Stern- und -Frage-");
    }

    #[test]
    fn plane_merkt_und_baut_pfad() {
        // Ein echter Stapel- und Regal-Ordner im Temp: die Merk-Kette soll aus
        // regeln.txt/interpreten.txt arbeiten, ohne Netz und ohne Tags.
        let basis = std::env::temp_dir().join("captor-sonus-sortier-test");
        let stapel = basis.join("stapel");
        let regal = basis.join("regal");
        let _ = std::fs::remove_dir_all(&basis);
        std::fs::create_dir_all(&stapel).unwrap();
        std::fs::create_dir_all(&regal).unwrap();
        std::fs::write(stapel.join("Aimer - Kagayaku Natsu e.m4a"), b" leer ").unwrap();

        let opt = Optionen { netz: Some(false), ..Default::default() };
        let eintraege = plane(&regal, &stapel, &opt).unwrap();
        assert_eq!(eintraege.len(), 1);
        let e = &eintraege[0];
        assert!(!e.bleibt, "gemerkter Kuenstler muss umziehen");
        let ziel = e.ziel.clone().unwrap();
        let ende: Vec<String> = ziel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        let schwanz: Vec<&str> = ende.iter().map(|s| s.as_str()).collect();
        assert_eq!(
            schwanz[schwanz.len() - 5..],
            ["regal", "J-Musik", "J-Pop", "Aimer", "Aimer - Kagayaku Natsu e.m4a"],
            "Pfad soll Genre-Pfad + Kuenstler ohne Album-Ordner sein"
        );
        let _ = std::fs::remove_dir_all(&basis);
    }

    #[test]
    fn ost_faellt_nicht_nach_kuenstler_zerlegt() {
        // OST-Sonderregel: das Genre kommt hier ueber den Regal-Index (Regal
        // kennt den Kuenstler schon unter OST). Der Ziel-Pfad darf KEINE
        // Kuenstler-Ebene enthalten: OST direkt, dann die Datei.
        let basis = std::env::temp_dir().join("captor-sonus-sortier-test-ost");
        let stapel = basis.join("stapel");
        let regal = basis.join("regal");
        let _ = std::fs::remove_dir_all(&basis);
        std::fs::create_dir_all(&stapel).unwrap();
        // Der Regal-Index liest drei Ebenen (Familie\Genre\Kuenstler) und
        // zaehlt nur Kuenstler-Ordner mit Inhalt: dort holt sich der Test
        // sein Genre OST, ohne die live-nen Merk-Dateien anzufassen.
        let bekannt = regal.join("JK").join("OST").join("Testkuenstler");
        std::fs::create_dir_all(&bekannt).unwrap();
        std::fs::write(bekannt.join("alt.m4a"), b" leer ").unwrap();
        std::fs::write(stapel.join("Testkuenstler - Titel.m4a"), b" leer ").unwrap();

        let opt = Optionen { netz: Some(false), ..Default::default() };
        let eintraege = plane(&regal, &stapel, &opt).unwrap();
        assert_eq!(eintraege.len(), 1);
        let e = &eintraege[0];
        assert!(!e.bleibt, "bekanntes Genre OST muss umziehen");
        let ziel = e.ziel.clone().unwrap();
        let ende: Vec<String> = ziel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        let schwanz: Vec<&str> = ende.iter().map(|s| s.as_str()).collect();
        assert_eq!(
            schwanz[schwanz.len() - 3..],
            ["regal", "OST", "Testkuenstler - Titel.m4a"],
            "OST-Datei gehoert ohne Kuenstler-Ebene direkt unter den Genre-Ordner"
        );
        let _ = std::fs::remove_dir_all(&basis);
    }
}