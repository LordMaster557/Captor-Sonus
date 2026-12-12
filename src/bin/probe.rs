// Diagnose-Helfer (nicht Teil der App): startet yt-dlp genau wie pruefen()
// und zeigt Titel-Anzahl, Exit-Code und die stderr-Ende, damit die Todesursache
// von "Code 120" sichtbar wird.
// Aufruf: probe.exe [stderr-modus]   modus: null | pipe | file
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

fn main() {
    let modus = std::env::args().nth(1).unwrap_or_else(|| "pipe".to_string());
    let yt = r"C:\Users\Master\Documents\Strata\Workspace\JMusic\captor-sonus\target\release\tools\yt-dlp.exe";

    let mut befehl = Command::new(yt);
    befehl
        .arg("--simulate")
        .arg("--print")
        .arg("%(title)s")
        .arg("--playlist-end")
        .arg("15")
        .arg("ytsearch15:LiSA")
        .stdout(Stdio::piped());

    // Modus "fileout": stdout direkt in eine Temp-Datei schreiben (keine Röhre),
    // stderr ins Nichts. Das ist der Kandidat fuer den App-Fix.
    if modus == "fileout" {
        let stdout_pfad = std::env::temp_dir().join("probe-stdout.log");
        let datei = std::fs::File::create(&stdout_pfad).expect("datei");
        befehl.stdout(Stdio::from(datei));
        befehl.stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            befehl.creation_flags(0x0800_0000);
        }
        let mut kind = befehl.spawn().expect("start");
        let status = kind.wait().expect("wait");
        let inhalt = std::fs::read_to_string(&stdout_pfad).unwrap_or_default();
        let titel = inhalt.lines().filter(|z| !z.trim().is_empty()).count();
        println!("=== FILEOUT TITEL: {titel}  EXIT: {:?}", status.code());
        return;
    }

    let stderr_datei = match modus.as_str() {
        "null" => {
            befehl.stderr(Stdio::null());
            None
        }
        "file" => {
            let pfad = std::env::temp_dir().join("probe-stderr.log");
            match std::fs::File::create(&pfad) {
                Ok(d) => {
                    befehl.stderr(Stdio::from(d));
                    Some(pfad)
                }
                Err(_) => {
                    befehl.stderr(Stdio::null());
                    None
                }
            }
        }
        _ => {
            befehl.stderr(Stdio::piped());
            None
        }
    };

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        befehl.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let mut kind = befehl.spawn().expect("yt-dlp startet nicht");

    // stderr als zweite Röhre mitlesen (bei modus=pipe), damit nix vollläuft
    let stderr_rueckgabe = if modus == "pipe" {
        let stderr = kind.stderr.take().expect("stderr");
        Some(std::thread::spawn(move || {
            let mut zeilen = Vec::new();
            for z in BufReader::new(stderr).lines().map_while(|z| z.ok()) {
                zeilen.push(z);
            }
            zeilen
        }))
    } else {
        None
    };

    let stdout = kind.stdout.take().expect("stdout");
    let mut titel = 0usize;
    for zeile in BufReader::new(stdout).lines().map_while(|z| z.ok()) {
        titel += 1;
        println!("T {zeile}");
    }
    let status = kind.wait().expect("wait");
    println!("=== TITEL: {titel}  EXIT: {:?}", status.code());

    if let Some(h) = stderr_rueckgabe {
        let zeilen = h.join().unwrap_or_default();
        println!("--- stderr Ende ({} Zeilen) ---", zeilen.len());
        for z in zeilen.iter().skip(zeilen.len().saturating_sub(12)) {
            println!("E {z}");
        }
    }
    if let Some(pfad) = stderr_datei {
        let _ = writeln!(std::io::stdout(), "--- stderr-Datei: {} ---", pfad.display());
    }
}