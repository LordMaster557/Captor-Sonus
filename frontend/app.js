  function wechsle(b){
    document.querySelectorAll('.eintrag').forEach(function(e){e.classList.toggle('aktiv', e.dataset.bereich===b);});
    document.getElementById('download').classList.toggle('verborgen', b!=='download');
    document.getElementById('sortieren').classList.toggle('verborgen', b!=='sortieren');
    document.getElementById('spotify').classList.toggle('verborgen', b!=='spotify');
    document.getElementById('werkzeuge').classList.toggle('verborgen', b!=='werkzeuge');
    if (b==='sortieren') ladeEinstellungen();
  }
  function look(l){
    document.documentElement.dataset.look=l;
    document.querySelectorAll('.look-knopf').forEach(function(k){k.classList.toggle('aktiv', k.dataset.look===l);});
  }

  // Phase 2: der echte Downloadueber. Rust startet yt-dlp und meldet den
  // Fortschritt hierher zurueck; das Fenster bleibt dabei frei bedienbar.
  async function startLaden(){
    var url = document.getElementById('url').value;
    var ordner = document.getElementById('ordner').value;
    var q = document.getElementById('qualitaet').value;
    var log = document.getElementById('log');
    log.textContent = '';
    // Frischer Lauf, frischer Balken: alter Zaehler und alte Prozent weg.
    dlDatei = '';
    document.getElementById('logBalken').style.width = '0';
    document.getElementById('logstatusText').textContent = '';
    document.getElementById('logstatus').classList.add('verborgen');
    // Wenn eine Pruefen-Liste sichtbar ist: nur die angekreuzten Titel laden.
    var auswahl = null;
    if (!document.getElementById('auswahl-box').classList.contains('verborgen')) {
      auswahl = Array.from(document.querySelectorAll('#auswahl-liste input[type=checkbox]:checked'))
        .map(function(k){ return k.dataset.url; });
      if (auswahl.length === 0) {
        log.textContent = t('bitte_kreuzen') + '\n';
        return;
      }
    }
    if (ordner.trim()) { await window.__TAURI__.core.invoke('speichere_ordner', { ordner: ordner }); }
    try {
      var antwort = await window.__TAURI__.core.invoke('laden', { url: url, ordner: ordner, qualitaet: q, auswahl: auswahl });
      log.textContent = antwort + '\n';
    } catch (e) {
      log.textContent = t('fehler_prefix') + e + '\n';
    }
  }
  // Ordner per nativem Dialog waehlen und das Feld fuellen.
  async function ordnerAuswaehlen(feld){
    try {
      var p = await window.__TAURI__.core.invoke('waehle_ordner');
      if (p) { document.getElementById(feld || 'ordner').value = p; }
    } catch (e) { /* abgebrochen */ }
  }
  // Beim Start den gemerkten Zielordner vorausfuellen.
  (async function(){
    try {
      var o = await window.__TAURI__.core.invoke('gespeicherter_ordner');
      if (o) {
        document.getElementById('ordner').value = o;
        document.getElementById('spOrdner').value = o;
      }
      var p = await window.__TAURI__.core.invoke('gespeicherte_sortierpfade');
      if (p && p.stapel) { document.getElementById('stapel').value = p.stapel; }
      if (p && p.regal) { document.getElementById('regal').value = p.regal; }
    } catch (e) { /* noch nichts gemerkt */ }
  })();
  // Phase 3 (erster Schliff): Regal und Stapel wirklich auslesen und zaehlen.
  async function zeigeStand(){
    var regal = document.getElementById('regal').value;
    var stapel = document.getElementById('stapel').value;
    var log = document.getElementById('sortlog');
    log.textContent = '';
    try {
      var antwort = await window.__TAURI__.core.invoke('status', { regal: regal, stapel: stapel });
      log.textContent = antwort;
    } catch (e) {
      log.textContent = t('fehler_prefix') + e + '\n';
    }
  }
  // ---------------- Regeln-&-Genre-Editor (v0.2) ----------------
  // Drei Dateien als Zeilenlisten: laden, pflegen, speichern. Die
  // Kommentar-Koepfe haelt das Backend, hier geht es nur um die Zeilen -
  // so wird aus dem Notepad-Weg ein echter Editor, ohne dass Erklaerungen
  // in den Daten-Dateien verloren gehen.
  var editorDaten = { karten: [], pfade: [], regeln: [] };
  var editorAktiv = 'karten';

  async function editorOeffnen(){
    try {
      var inhalt = await window.__TAURI__.core.invoke('editor_laden');
      editorDaten = inhalt;
      editorZeichnen();
      document.getElementById('editorSchleier').classList.remove('verborgen');
    } catch (e) {
      sortStatus(t('fehler_prefix') + e);
    }
  }

  function editorTab(welcher){
    editorAktiv = welcher;
    document.getElementById('tabKarten').classList.toggle('aktiv', welcher === 'karten');
    document.getElementById('tabPfade').classList.toggle('aktiv', welcher === 'pfade');
    document.getElementById('tabRegeln').classList.toggle('aktiv', welcher === 'regeln');
    document.getElementById('editorKarten').classList.toggle('verborgen', welcher !== 'karten');
    document.getElementById('editorPfade').classList.toggle('verborgen', welcher !== 'pfade');
    document.getElementById('editorRegeln').classList.toggle('verborgen', welcher !== 'regeln');
  }

  // Bekannte Regel-Schluessel bekommen gezwungene Kontrollen statt Freitext:
  // Enumerations werden zu Auswahlfeldern, An/Aus zu einer Checkbox - ein
  // "zwie" statt "zwei" kann dort nicht mehr passieren (User-Wunsch
  // 2026-12-17). Unbekannte Schluessel bleiben Textzeilen, damit kuenftige
  // Schluessel trotzdem funktionieren.
  var REGEL_AUSWAHL = {
    struktur: ['genre,kuenstler,album', 'genre,kuenstler', 'kuenstler,album', 'kuenstler'],
    album_ebene: ['ab zwei', 'wenn vorhanden', 'immer', 'nie']
  };
  var REGEL_HAKEN = { regal_stabil: 1, umbenennen: 1, netz: 1 };

  // Eine Zeile bauen und an das Pane haengen: links der Name, rechts der
  // Wert, dazu ein X zum Entfernen. Die Widget-Referenzen liegen am Paar,
  // damit das Speichern sammeln kann, ohne den Baum neu zu laufen.
  function editorZeileBauen(pane, feld, p){
    var zeile = document.createElement('div'); zeile.className = 'editor-zeile';
    var weg = document.createElement('button'); weg.type = 'button'; weg.className = 'weg';
    weg.textContent = '✕'; weg.title = t('editor_zeile_weg');
    weg.onclick = function(){
      var listen = editorDaten[feld].zeilen;
      var idx = listen.indexOf(p);
      if (idx >= 0) { listen.splice(idx, 1); }
      pane.removeChild(zeile);
    };
    var wahl = feld === 'regeln' ? REGEL_AUSWAHL[p.links] : null;
    var haken = feld === 'regeln' && !!REGEL_HAKEN[p.links];
    if (wahl) {
      var name = document.createElement('input'); name.type = 'text'; name.value = p.links || ''; name.readOnly = true;
      var s = document.createElement('select'); s.className = 'rechts';
      wahl.forEach(function(wert){
        var opt = document.createElement('option'); opt.value = wert; opt.textContent = wert;
        s.appendChild(opt);
      });
      s.value = wahl.includes(p.rechts) ? p.rechts : wahl[0];
      zeile.appendChild(name); zeile.appendChild(s); zeile.appendChild(weg);
      pane.appendChild(zeile);
      p._l = name; p._w = s;
      return zeile;
    }
    if (haken) {
      var key = document.createElement('input'); key.type = 'text'; key.value = p.links || ''; key.readOnly = true;
      var c = document.createElement('input'); c.type = 'checkbox'; c.className = 'hak'; c.checked = p.rechts === '1';
      zeile.appendChild(key); zeile.appendChild(c); zeile.appendChild(weg);
      pane.appendChild(zeile);
      p._l = key; p._c = c;
      return zeile;
    }
    var l = document.createElement('input'); l.type = 'text'; l.value = p.links || '';
    var r = document.createElement('input'); r.type = 'text'; r.className = 'rechts'; r.value = p.rechts || '';
    zeile.appendChild(l); zeile.appendChild(r); zeile.appendChild(weg);
    pane.appendChild(zeile);
    p._l = l; p._r = r;
    return zeile;
  }

  // Die Urteil-Zeile zeigt hochstens drei Fehler im vollen Wortlaut; der
  // Rest steht im Log - eine Liste mit 34 Eintraegen in der Statuszeile ist
  // nicht mehr lesbar (User-Test 2026-12-17).
  function fehlerKurz(liste){
    if (liste.length <= 3) { return liste.join(' | '); }
    return liste.slice(0, 3).join(' | ') + ' ' + t('sp_fertig_weitere', { n: liste.length - 3 });
  }

  function editorPaneZeichnen(paneId, feld){
    var pane = document.getElementById(paneId);
    pane.innerHTML = '';
    // editorDaten[feld] ist ein Datei-Objekt {zeilen, nachweis}; die
    // Kommentare in zeilen[].kommentar zeigt das Pane nicht - sie reisen
    // beim Speichern im Hintergrund mit (Verlust-Fix 2026-12-17).
    var listen = editorDaten[feld].zeilen;
    listen.forEach(function(p){ editorZeileBauen(pane, feld, p); });
    var hinzu = document.createElement('button'); hinzu.type = 'button';
    hinzu.className = 'editor-hinzufuegen';
    hinzu.textContent = t('editor_zeile_hinzufuegen');
    hinzu.onclick = function(){
      var neu = { kommentar: '', links: '', rechts: '' };
      listen.push(neu);
      editorZeileBauen(pane, feld, neu);
    };
    pane.appendChild(hinzu);
  }

  function editorZeichnen(){
    editorPaneZeichnen('editorKarten', 'karten');
    editorPaneZeichnen('editorPfade', 'pfade');
    editorPaneZeichnen('editorRegeln', 'regeln');
    editorTab(editorAktiv);
  }

  async function editorSpeichernJetzt(){
    for (var feld of ['karten', 'pfade', 'regeln']) {
      editorDaten[feld].zeilen = editorDaten[feld].zeilen.map(function(p){
        if (p._w) { return { kommentar: p.kommentar || '', links: p.links, rechts: p._w.value }; }
        if (p._c) { return { kommentar: p.kommentar || '', links: p.links, rechts: p._c.checked ? '1' : '' }; }
        return { kommentar: p.kommentar || '',
                 links: (p._l ? p._l.value : p.links || '').trim(),
                 rechts: (p._r ? p._r.value : p.rechts || '').trim() };
      });
    }
    try {
      await window.__TAURI__.core.invoke('editor_speichern', editorDaten);
      document.getElementById('editorSchleier').classList.add('verborgen');
      sortStatus(t('editor_gespeichert'));
    } catch (e) {
      sortStatus(t('fehler_prefix') + e);
    }
  }

  document.getElementById('editorSpeichern').onclick = editorSpeichernJetzt;
  document.getElementById('editorSchliessen').onclick = function(){
    document.getElementById('editorSchleier').classList.add('verborgen');
  };
  // "In Explorer oeffnen": der Ordner des jeweiligen Bereichs in Windows
  // Explorer oeffnen. Das Backend prueft die Existenz; leere Felder und
  // Fehler melden sich freundlich im Log des Bereichs.
  async function explorerOeffnen(feldId, logId){
    var pfad = (document.getElementById(feldId).value || '').trim();
    var log = document.getElementById(logId);
    if (!pfad) {
      log.textContent = t('explorer_braucht_ordner') + '\n';
      return;
    }
    try {
      await window.__TAURI__.core.invoke('oeffne_ordner', { pfad: pfad });
    } catch (e) {
      log.textContent = t('fehler_prefix') + e + '\n';
    }
  }
  // Phase 3: die Einstellungen aus regeln.txt in die Maske holen.
  async function ladeEinstellungen(){
    try {
      var e = await window.__TAURI__.core.invoke('einstellungen');
      document.getElementById('optStruktur').value = e.struktur;
      document.getElementById('optAlbum').value = e.album_ebene;
      document.getElementById('optNetz').checked = !!e.netz;
      document.getElementById('optUmbenennen').checked = !!e.umbenennen;
      document.getElementById('optRegalStabil').checked = !!e.regal_stabil;
    } catch (err) { /* Maske bleibt bei den Defaultwerten */ }
  }
  function sammleOpt(){
    return {
      struktur: document.getElementById('optStruktur').value,
      album_ebene: document.getElementById('optAlbum').value,
      netz: document.getElementById('optNetz').checked,
      umbenennen: document.getElementById('optUmbenennen').checked,
      regal_stabil: document.getElementById('optRegalStabil').checked
    };
  }
  function sortStatus(text){
    var s = document.getElementById('sortstatus');
    s.textContent = text || '';
    s.classList.toggle('verborgen', !text);
  }
  // Phase 3: die Vorschau als lesbare Liste: jede Datei mit Ziel und Grund.
  // Verschiebt nichts - das ist bewusst nur der Plan.
  async function zeigeVorschau(){
    var regal = document.getElementById('regal').value;
    var stapel = document.getElementById('stapel').value;
    var liste = document.getElementById('planliste');
    var zaehler = document.getElementById('planZusammenfassung');
    if (stapel.trim() && regal.trim()) {
      await window.__TAURI__.core.invoke('speichere_sortierpfade', { stapel: stapel, regal: regal });
    }
    sortStatus('');
    document.getElementById('sortlog').textContent = '';
    sortStatus(t('status_vorschau'));
    try {
      var antwort = await window.__TAURI__.core.invoke('vorschau',
        { regal: regal, stapel: stapel, opt: sammleOpt() });
      sortStatus('');
      sortLetzte = antwort.zeilen;
      sortPlanZeigen(antwort.zeilen);
    } catch (e) {
      sortStatus('');
      document.getElementById('sortlog').textContent = t('fehler_prefix') + e + '\n';
    }
  }
  // Der Plan steht als Zeilenliste im Fenster und uebersetzt seine Gruende
  // ueber t() - deshalb bleibt der letzte Plan bereit, damit ein Sprach-
  // umstieg die Liste neu zeichnen kann (sonst steht sie in der alten
  // Sprache da, waehrend die Chrome schon neu ist).
  var sortLetzte = null;
  function sortPlanZeigen(zeilen){
    var zaehler = document.getElementById('planZusammenfassung');
    var liste = document.getElementById('planliste');
    if (!liste) { return; }
    // Die Zusammenfassung zaehlt aus den Zeilen und steht in der gewaehlten
    // Sprache da - der Rust-Teil schickt nur noch Schluessel.
    var um = zeilen.filter(function(z){ return !z.bleibt; }).length;
    zaehler.textContent = t('sort_zusammenfassung', {
      alle: zeilen.length, um: um, blieben: zeilen.length - um
    });
    liste.innerHTML = '';
    zeilen.forEach(function(z){
      var d = document.createElement('div');
      d.className = 'plan' + (z.bleibt ? ' bleibt' : '');
      var anzeige = document.createElement('div'); anzeige.className = 'p-titel'; anzeige.textContent = z.anzeige;
      var w = document.createElement('span'); w.className = 'warum';
      w.textContent = z.grund ? t(z.grund, { g: z.grund_g || '' }) : '';
      var f = document.createElement('div'); f.className = 'p-datei'; f.textContent = z.datei;
      d.appendChild(anzeige); d.appendChild(w); d.appendChild(f);
      if (z.ziel) {
        var p = document.createElement('div'); p.className = 'p-ziel';
        p.textContent = '→ ' + z.ziel;
        d.appendChild(p);
      }
      // Genre aus dem Netz ohne Karte: ein Klick macht daraus eine Karte,
      // damit der naechste Plan ueber das eigene Regal-Wissen rechnet.
      if (z.grund === 'sort_herkunft_netz_neu') {
        var kbox = document.createElement('div'); kbox.className = 'p-karte';
        var kin = document.createElement('input'); kin.type = 'text';
        kin.value = z.grund_g || '';
        kin.placeholder = t('karte_ph_ordner');
        var kbtn = document.createElement('button'); kbtn.type = 'button'; kbtn.className = 'filt';
        kbtn.textContent = t('btn_karte_anlegen');
        kbtn.onclick = async function(){
          try {
            await window.__TAURI__.core.invoke('karte_anlegen',
              { netzName: z.grund_g || '', genreOrdner: kin.value });
            sortStatus(t('karte_angelegt', { n: (z.grund_g || '').toLowerCase(), g: kin.value }));
            await zeigeVorschau();
          } catch (e2) {
            sortStatus(t('fehler_prefix') + e2);
          }
        };
        kbox.appendChild(kin); kbox.appendChild(kbtn);
        d.appendChild(kbox);
      }
      liste.appendChild(d);
    });
    if (!zeilen.length) {
      zaehler.textContent = t('stapel_leer');
    }
  }
  // Der Bestaetigungs-Dialog als Promise: mittig, ruhig, in der Glas-Sprache
  // der App. Escape oder Klick nebenher zaehlen als "Nein".
  function frage(titel, text, jaLabel, neinLabel){
    return new Promise(function(entschlossen){
      var schleier = document.getElementById('schleier');
      var ja = document.getElementById('dlgJa');
      var nein = document.getElementById('dlgNein');
      document.getElementById('dlgTitel').textContent = titel;
      document.getElementById('dlgText').textContent = text;
      ja.textContent = jaLabel || t('dlg_ja');
      nein.textContent = neinLabel || t('dlg_nein');
      schleier.classList.remove('verborgen');
      function ende(wert){
        schleier.classList.add('verborgen');
        ja.removeEventListener('click', machJa);
        nein.removeEventListener('click', machNein);
        document.removeEventListener('keydown', beiEscape, true);
        entschlossen(wert);
      }
      function machJa(){ ende(true); }
      function machNein(){ ende(false); }
      function beiEscape(ev){ if (ev.key === 'Escape') { ev.stopPropagation(); ende(false); } }
      ja.addEventListener('click', machJa);
      nein.addEventListener('click', machNein);
      document.addEventListener('keydown', beiEscape, true);
      schleier.onclick = function(ev){ if (ev.target === schleier) { ende(false); } };
      ja.focus();
    });
  }
  // Das echte Verschieben: erst fragen, dann handeln.
  async function sortiereJetzt(){
    var regal = document.getElementById('regal').value;
    var stapel = document.getElementById('stapel').value;
    var okay = await frage(
      t('dlg_sort_titel'),
      t('dlg_sort_text'),
      t('dlg_sort_ja'), t('dlg_sort_nein'));
    if (!okay) return;
    if (stapel.trim() && regal.trim()) {
      await window.__TAURI__.core.invoke('speichere_sortierpfade', { stapel: stapel, regal: regal });
    }
    var log = document.getElementById('sortlog');
    log.textContent = '';
    sortStatus(t('status_einsortiert'));
    try {
      var antwort = await window.__TAURI__.core.invoke('einsortieren',
        { regal: regal, stapel: stapel, opt: sammleOpt() });
      sortStatus('');
      log.textContent = antwort + '\n';
      zeigeVorschau();
    } catch (e) {
      sortStatus('');
      log.textContent = t('fehler_prefix') + e + '\n';
    }
  }
  async function macheRueckgaengig(){
    var okay = await frage(
      t('dlg_undo_titel'),
      t('dlg_undo_text'),
      t('dlg_undo_ja'), t('dlg_undo_nein'));
    if (!okay) return;
    var log = document.getElementById('sortlog');
    log.textContent = '';
    try {
      var antwort = await window.__TAURI__.core.invoke('rueckgaengig');
      log.textContent = antwort + '\n';
      zeigeVorschau();
    } catch (e) {
      log.textContent = t('fehler_prefix') + e + '\n';
    }
  }
  // "Pruefen": zeigt vorab die gefundenen Titel, ohne zu laden. Die Liste
  // kommt als Ankreuz-Liste zurueck (Ereignis "pruefen-ergebnis").
  async function pruefeLink(){
    var url = document.getElementById('url').value;
    var log = document.getElementById('log');
    log.textContent = '';
    pruefListeZeigen([]);   // alte Liste aus dem Weg
    try {
      await window.__TAURI__.core.invoke('pruefen', { url: url });
    } catch (e) {
      log.textContent = t('fehler_prefix') + e + '\n';
    }
  }
  // Die Auswahlliste bauen: eine Zeile pro Kandidat, alle angekreuzt.
  function pruefListeZeigen(liste){
    var box = document.getElementById('auswahl-box');
    var list = document.getElementById('auswahl-liste');
    list.innerHTML = '';
    if (!liste || liste.length === 0) { box.classList.add('verborgen'); zaehlerAktualisieren(); return; }
    liste.forEach(function(k){
      var zeile = document.createElement('label');
      zeile.className = 'kand';
      var kiste = document.createElement('input');
      kiste.type = 'checkbox';
      kiste.checked = true;
      kiste.dataset.url = k.url;
      kiste.addEventListener('change', function(){
        // Manuelle Entscheidung zaehlt ab jetzt: Zeile nicht mehr ausgrauen
        // und beim naechsten Filterdurchlauf nicht neu ankreuzen.
        zeile.dataset.manuell = '1';
        zeile.classList.remove('abgewaehlt');
        var w = zeile.querySelector('.warum');
        if (w) { w.remove(); }
        zaehlerAktualisieren();
      });
      var text = document.createElement('span');
      text.textContent = k.titel;
      zeile.appendChild(kiste);
      zeile.appendChild(text);
      list.appendChild(zeile);
    });
    box.classList.remove('verborgen');
    anwendenAusschluss();
    chipZustaende();
  }
  // Ausschluss-Begriffe: Titel, die einen der Begriffe enthalten, werden
  // automatisch abgewaehlt (per Hand darf man sie wieder ankreuzen).
  function ausschlussTeile(){
    return document.getElementById('ausschluss').value.toLowerCase()
      .split(',').map(function(b){ return b.trim(); }).filter(function(b){ return b; });
  }
  function anwendenAusschluss(){
    var begriffe = ausschlussTeile();
    // "premium" immer mit dabei: Titel mit "Only with YouTube Premium" lassen
    // sich nicht laden und werden von vornherein abgewaehlt (per Hand wieder
    // ankreuzbar, solange das Ausschluss-Feld nicht erneut edited wird).
    if (begriffe.indexOf('premium') < 0) { begriffe.push('premium'); }
    document.querySelectorAll('#auswahl-liste .kand').forEach(function(z){
      var tit = z.querySelector('span').textContent.toLowerCase();
      var treffer = null;
      for (var i = 0; i < begriffe.length; i++) {
        if (tit.indexOf(begriffe[i]) >= 0) { treffer = begriffe[i]; break; }
      }
      // Hartnueckige Regel wie "premium": Raute-Titel sind Hashtag-Shorts und
      // -Clips, quasi immer Muell - auch wenn ein Musik-Marker dabei ist
      // ("#Music" hat der weisse Marker sonst gern). User-Wunsch 2026-12-12:
      // "#Lisa und das ganze #-Gedoenose". Per Hand wieder ankreuzbar.
      if (!treffer && tit.indexOf('#') >= 0) { treffer = '#'; }
      // Weisse Liste: ohne Musik-Marker fliegt der Titel raus - ausser der
      // Knopf "Nur Musik-Titel" ist aus.
      if (!treffer && nurMusikAn) {
        var hatMarke = weisseBegriffe.some(function(m){ return tit.indexOf(m) >= 0; });
        if (!hatMarke) { treffer = 'kein Musik-Marker'; }
      }
      var warum = z.querySelector('.warum');
      if (treffer) {
        // Automatisch abgewaehlt: ausgrauen und den Grund direkt daneben nennen.
        z.querySelector('input').checked = false;
        z.classList.add('abgewaehlt');
        if (!warum) {
          warum = document.createElement('span');
          warum.className = 'warum';
          z.appendChild(warum);
        }
        warum.textContent = t('abgewaehlt', { grund: treffer === 'kein Musik-Marker' ? t('grund_kein_mu') : treffer });
      } else {
        z.classList.remove('abgewaehlt');
        if (warum) { warum.remove(); }
        if (z.dataset.manuell !== '1') { z.querySelector('input').checked = true; }
      }
    });
    zaehlerAktualisieren();
  }
  // Zwei Filterrichtungen, die zusammengehören (Gedanke des Users vom
  // 2026-12-12: eher an Musik anpassen statt Rauschen aufzaehlen):
  //  - WEISSE Liste (obere Chipzeile): nur behalten, wenn der Titel einen
  //    dieser Musik-Marker traegt. Bewusst NICHT das bloße "official": das
  //    steckt auch in "(Official BTS)" und "(Official Trailer)" - deshalb
  //    "official video" und "official audio" als eigene Marker.
  //  - SCHWARZE Liste (untere Chipzeile + Ausschluss-Feld): bekannte
  //    Stoerenden, die auch hinter Musik-Markern stecken koennen, z.B.
  //    "(Official Live Video)" oder "(Cover) (Official Audio)".
  var MUSIK_MARKEN = ['official video','official audio','music','musik','ost','mv'];
  // "teaser" wieder drin, obwohl der User ihn streichen wollte: die echte
  // LiSA-Liste zeigte "(MV Teaser)" - der weisse Marker "mv" faengt ihn sonst.
  var RAUSCH_CHIPS = ['live','lyric','visualizer','cover','remix','nightcore','teaser'];
  var weisseBegriffe = MUSIK_MARKEN.slice();  // aktive Marker-Chips oben
  var nurMusikAn = true;                      // weisse Liste an/aus
  function chipZustaende(){
    var teile = ausschlussTeile();
    document.querySelectorAll('#filtzeile .filt').forEach(function(c){
      c.classList.toggle('aktiv', teile.indexOf(c.dataset.begriff) >= 0);
    });
    document.querySelectorAll('#weissZeile .filt[data-begriff]').forEach(function(c){
      c.classList.toggle('aktiv', weisseBegriffe.indexOf(c.dataset.begriff) >= 0);
    });
    var knopf = document.getElementById('nurMusikKnopf');
    knopf.classList.toggle('aktiv', nurMusikAn);
    knopf.textContent = t('nur_mu', { zustand: t(nurMusikAn ? 'an' : 'aus') });
  }
  function chipUmschalten(begriff){
    var teile = ausschlussTeile();
    var i = teile.indexOf(begriff);
    if (i >= 0) { teile.splice(i, 1); } else { teile.push(begriff); }
    document.getElementById('ausschluss').value = teile.join(', ');
    anwendenAusschluss();
    chipZustaende();
  }
  function markenUmschalten(begriff){
    var i = weisseBegriffe.indexOf(begriff);
    if (i >= 0) { weisseBegriffe.splice(i, 1); } else { weisseBegriffe.push(begriff); }
    anwendenAusschluss();
    chipZustaende();
  }
  function zaehlerAktualisieren(){
    var alle = document.querySelectorAll('#auswahl-liste .kand input').length;
    var an = document.querySelectorAll('#auswahl-liste .kand input:checked').length;
    document.getElementById('auswahl-zaehler').textContent = t('zaehler_angekreuzt', { an: an, alle: alle });
  }
  // Neue Eingabe = alte Liste ist ueberholt -> verschwinden lassen.
  document.getElementById('url').addEventListener('input', function(){ pruefListeZeigen([]); });
  document.getElementById('ausschluss').addEventListener('input', function(){ anwendenAusschluss(); chipZustaende(); });
  // Beide Chipzeilen aus ihren Listen bauen: je eine Quelle fuer Begriffe
  // und Chips, damit beide nie auseinanderlaufen koennen.
  MUSIK_MARKEN.forEach(function(begriff){
    var c = document.createElement('button');
    c.type = 'button';
    c.className = 'filt';
    c.dataset.begriff = begriff;
    c.textContent = begriff;
    c.addEventListener('click', function(){ markenUmschalten(begriff); });
    document.getElementById('weissZeile').appendChild(c);
  });
  RAUSCH_CHIPS.forEach(function(begriff){
    var c = document.createElement('button');
    c.type = 'button';
    c.className = 'filt';
    c.dataset.begriff = begriff;
    c.textContent = begriff;
    c.addEventListener('click', function(){ chipUmschalten(begriff); });
    document.getElementById('filtzeile').appendChild(c);
  });
  // Knopf schaltet die weisse Liste komplett an oder aus.
  document.getElementById('nurMusikKnopf').addEventListener('click', function(){
    nurMusikAn = !nurMusikAn;
    anwendenAusschluss();
    chipZustaende();
  });
  // Sammel-Knoepfe: uebernehmen die Kontrolle ueber die aktuelle Liste -
  // der Auto-Filter (Chips/Feld) haelt danach nicht mehr nach; ein neues
  // Pruefen beginnt mit frischem Zustand.
  function alleKand(checked){
    document.querySelectorAll('#auswahl-liste .kand').forEach(function(z){
      z.dataset.manuell = '1';
      z.classList.remove('abgewaehlt');
      var w = z.querySelector('.warum');
      if (w) { w.remove(); }
      z.querySelector('input').checked = checked;
    });
    zaehlerAktualisieren();
  }
  document.getElementById('alleAb').addEventListener('click', function(){ alleKand(false); });
  document.getElementById('alleAn').addEventListener('click', function(){ alleKand(true); });
  // yt-dlp schreibt den Fortschritt mit Wagenrücklauf (\r) in die Datei: ein
  // ganzer Schwung Prozent-Schübe landet als EINE Zeile im Log und wird im
  // Browser zur unlesbaren Wurst mit Zeilenumbrüchen (User-Wunsch 2026-12-12:
  // Log schöner machen). Neu: am \r zerlegen. Reine Fortschritts-Schübe laufen
  // nur als GEHEFTETE Statuszeile über dem Log mit (der letzte Schubs gewinnt,
  // eine Zeile, kein Umbruch); alles andere - Destination, ExtractAudio,
  // ERROR und wer weiß was noch - wandert Zeile für Zeile ins Scroll-Log und
  // räumt dabei die Statuszeile ab, damit keine veraltete Prozentzahl
  // zurückbleibt.
  function istFortschritt(s){
    return s.indexOf('[download]') === 0 && s.indexOf('Destination:') < 0
      && (s.indexOf('%') >= 0 || s.indexOf('ETA') >= 0);
  }
  // Aus einem yt-dlp-Pfad nur den Dateinamen zeigen, ohne Format-Suffix
  // ("Titel.f140.m4a" wird zu "Titel.m4a"): der Balkenzaehler soll den
  // Titel nennen, nicht die yt-dlp-Interna des Streams.
  var dlDatei = '';
  function saubererName(pfad){
    var name = pfad.split(/[\\/]/).pop() || pfad;
    return name.replace(/\.f\d+\.(?=[A-Za-z0-9]+)$/, '.');
  }
  function logHinzu(text){
    var log = document.getElementById('log');
    var status = document.getElementById('logstatus');
    var stuecke = text.split('\r');
    var forts = null;
    for (var i = 0; i < stuecke.length; i++) {
      var s = stuecke[i].replace(/\s+$/, '');
      if (!s) { continue; }
      if (istFortschritt(s)) { forts = s; continue; }
      var teile = s.split('Destination: ');
      if (teile.length > 1) { dlDatei = saubererName(teile[1]); }
      log.textContent += s + '\n';
      status.classList.add('verborgen');
    }
    if (forts) {
      // Der Balken uebersetzt den Rohtext: Prozentsatz aus der Zeile holen,
      // Dateinamen aus der letzten Destination-Zeile dazuhaengen.
      var m = forts.match(/(\d+(?:\.\d+)?)\s*%/);
      status.classList.remove('verborgen');
      if (m) {
        document.getElementById('logstatusText').textContent =
          (dlDatei ? dlDatei + ' · ' : '') + m[1] + ' %';
        document.getElementById('logBalken').style.width = Math.min(100, parseFloat(m[1])) + '%';
      } else {
        document.getElementById('logstatusText').textContent = forts;
      }
    }
    log.scrollTop = log.scrollHeight;
  }
  // Spotify-Bereich: Links aufloessen -> Ankreuz-Liste -> laden. Die Liste
  // traegt die Titel als Objekte mit (spTitel), die Haken nur den Index.
  var spTitel = [];
  function spZeit(sek){
    var m = Math.floor(sek / 60), s = sek % 60;
    return m + ':' + (s < 10 ? '0' : '') + s;
  }
  async function spLoesen(){
    var links = document.getElementById('spLinks').value;
    var status = document.getElementById('spStatus');
    var liste = document.getElementById('spListe');
    var zaehler = document.getElementById('spZusammenfassung');
    liste.innerHTML = '';
    spTitel = [];
    zaehler.textContent = '';
    document.getElementById('spLog').textContent = '';
    status.textContent = t('status_loese');
    status.classList.remove('verborgen');
    try {
      var ergebnis = await window.__TAURI__.core.invoke('spotify_loesen', { links: links });
      status.classList.add('verborgen');
      spTitel = ergebnis.titel;
      ergebnis.titel.forEach(function(titel, i){
        var zeile = document.createElement('label');
        zeile.className = 'kand';
        var kiste = document.createElement('input');
        kiste.type = 'checkbox';
        kiste.checked = true;
        kiste.dataset.i = i;
        var text = document.createElement('span');
        text.textContent = titel.kuenstler + ' - ' + titel.titel + '  (' + spZeit(titel.dauer_sek) + ')'
          + (titel.album ? '  · ' + titel.album : '');
        zeile.appendChild(kiste);
        zeile.appendChild(text);
        liste.appendChild(zeile);
      });
      zaehler.textContent = t('sp_gefunden', { n: ergebnis.titel.length })
        + (ergebnis.fehler.length ? ' ' + t('sp_fehler', { n: ergebnis.fehler.length }) : '');
      if (ergebnis.fehler.length) {
        document.getElementById('spLog').textContent = ergebnis.fehler.join('\n') + '\n';
      }
    } catch (e) {
      status.classList.add('verborgen');
      document.getElementById('spLog').textContent = t('fehler_prefix') + e + '\n';
    }
  }
  async function spLaden(){
    var log = document.getElementById('spLog');
    // Frischer Umzug, frischer Balken.
    document.getElementById('spBalkenBox').classList.add('verborgen');
    document.getElementById('spBalken').style.width = '0';
    document.getElementById('spBalkenText').textContent = '';
    var gewaehlt = Array.from(document.querySelectorAll('#spListe input[type=checkbox]:checked'))
      .map(function(k){ return spTitel[k.dataset.i]; })
      .filter(Boolean);
    if (!gewaehlt.length) {
      log.textContent = t('bitte_loesen') + '\n';
      return;
    }
    var ordner = document.getElementById('spOrdner').value.trim();
    if (!ordner) {
      log.textContent = t('bitte_ordner') + '\n';
      return;
    }
    try {
      var antwort = await window.__TAURI__.core.invoke('spotify_laden', { titel: gewaehlt, ordner: ordner });
      await window.__TAURI__.core.invoke('speichere_ordner', { ordner: ordner });
      // Der Start-Rueckweg kommt als Zahl zurueck; den Satz baut die
      // Oberflaeche in ihrer Sprache.
      log.textContent += t('sp_umzug_gestartet', { n: antwort }) + '\n';
    } catch (e) {
      log.textContent = t('fehler_prefix') + e + '\n';
    }
  }
  // Platten-Check: die angrenzende Spotify-Liste gegen die Tondateien im
  // Ordner pruefen. Der Ordner faellt auf das Zielordner-Feld zurueck.
  async function spPruefen(){
    var log = document.getElementById('spLog');
    var status = document.getElementById('spStatus');
    var ordner = document.getElementById('spPruefOrdner').value.trim()
      || document.getElementById('spOrdner').value.trim();
    if (!ordner) { log.textContent = t('bitte_ordner') + '\n'; return; }
    var gewaehlt = Array.from(document.querySelectorAll('#spListe input[type=checkbox]:checked'))
      .map(function(k){ return spTitel[k.dataset.i]; })
      .filter(Boolean);
    if (!gewaehlt.length) { log.textContent = t('bitte_loesen') + '\n'; return; }
    status.textContent = t('sp_pruefe_laeuft');
    status.classList.remove('verborgen');
    try {
      var bericht = await window.__TAURI__.core.invoke('pruefe_platte', { ordner: ordner, erwartet: gewaehlt });
      status.classList.add('verborgen');
      log.textContent = bericht.probleme.map(function(p){ return '! ' + p; }).join('\n');
      document.getElementById('spZusammenfassung').textContent =
        t('pruefe_zusammenfassung', { gut: bericht.gut, alle: bericht.alle });
    } catch (e) {
      status.classList.add('verborgen');
      log.textContent = t('fehler_prefix') + e + '\n';
    }
  }
  // Werkzeuge-Bereich: lokale Staende plus GitHub-Check fuer yt-dlp; das
  // Update laeuft ueber yt-dlps eigenes -U. Der letzte Stand bleibt
  // gespeichert, damit ein Sprach-Umstieg die Karten neu zeichnen kann.
  var wtLetzter = null;
  function werkzeugeZeigen(zustand){
    wtLetzter = zustand;
    var liste = document.getElementById('wtListe');
    liste.innerHTML = '';
    zustand.zeilen.forEach(function(z){
      var zeile = document.createElement('div');
      zeile.className = 'wt-zeile';
      var kopf = document.createElement('div');
      kopf.className = 'wt-kopf';
      var name = document.createElement('span');
      name.className = 'wt-name';
      name.textContent = z.name;
      kopf.appendChild(name);
      if (!z.version) {
        var fehlt = document.createElement('span');
        fehlt.className = 'wt-fehlt';
        fehlt.textContent = t('wt_fehlt');
        kopf.appendChild(fehlt);
      } else {
        var version = document.createElement('span');
        version.className = 'wt-version';
        version.textContent = z.version;
        kopf.appendChild(version);
        if (z.name === 'yt-dlp.exe' && zustand.yt_dlp_update) {
          var neu = document.createElement('span');
          neu.className = 'wt-version';
          neu.textContent = t('wt_neu', { v: zustand.yt_dlp_neu });
          kopf.appendChild(neu);
        }
      }
      zeile.appendChild(kopf);
      if (z.pfad) {
        var pfad = document.createElement('span');
        pfad.className = 'wt-hinweis';
        pfad.textContent = z.pfad;
        zeile.appendChild(pfad);
      }
      if (z.name === 'ffmpeg.exe' || z.name === 'ffprobe.exe') {
        var hinweis = document.createElement('span');
        hinweis.className = 'wt-hinweis';
        hinweis.textContent = t('wt_ffmpeg_hinweis') + ' ';
        var link = document.createElement('span');
        link.className = 'wt-link';
        link.textContent = 'https://ffmpeg.org/download.html';
        hinweis.appendChild(link);
        zeile.appendChild(hinweis);
      }
      liste.appendChild(zeile);
    });
    document.getElementById('wtUpdateKnopf').classList.toggle('verborgen', !zustand.yt_dlp_update);
  }
  async function werkzeugePruefen(){
    var status = document.getElementById('wtStatus');
    status.textContent = t('wt_laueft');
    status.classList.remove('verborgen');
    try {
      var zustand = await window.__TAURI__.core.invoke('werkzeuge_status');
      werkzeugeZeigen(zustand);
      status.classList.add('verborgen');
    } catch (e) {
      status.textContent = t('fehler_prefix') + e;
    }
  }
  async function werkzeugeAktualisieren(){
    var status = document.getElementById('wtStatus');
    status.textContent = t('wt_update_laueft');
    status.classList.remove('verborgen');
    try {
      var meldung = await window.__TAURI__.core.invoke('werkzeuge_aktualisieren');
      await werkzeugePruefen();
      status.textContent = meldung;
      status.classList.remove('verborgen');
    } catch (e) {
      status.textContent = t('fehler_prefix') + e;
    }
  }
  // Log-Zeilen in Farbe: als DOM gebaut, nie als innerHTML - die Payloads
  // koennen Titel und Fehlertexte aus fernen Quellen sein (Spotify, yt-dlp),
  // die duerfen im Fenster niemals zu Markup werden (Sicherheits-Check).
  function logZeileFarbig(log, ok, text){
    var span = document.createElement('span');
    span.className = ok ? 'fertig' : 'fehler';
    span.textContent = (ok ? '✓ ' : '! ') + text;
    log.appendChild(span);
    log.appendChild(document.createTextNode('\n'));
  }
  if (window.__TAURI__ && window.__TAURI__.event) {
    window.__TAURI__.event.listen('download-log', function(ev){ logHinzu(String(ev.payload)); });
    window.__TAURI__.event.listen('download-fertig', function(ev){
      var log = document.getElementById('log');
      // Das Häkchen gehoert nur den echten Erfolgsmeldungen; Code-Meldungen
      // bekommen ein Rauteile in Warnfarbe (vorher stand ✓ vor alles).
      var ok = /^(Fertig|Prüfung beendet)/.test(ev.payload);
      logZeileFarbig(log, ok, String(ev.payload));
      log.scrollTop = log.scrollHeight;
      if (ok) { document.getElementById('logBalken').style.width = '100%'; }
    });
    window.__TAURI__.event.listen('pruefen-ergebnis', function(ev){
      pruefListeZeigen(ev.payload || []);
    });
    // Spotify-Umzug: jede Zeile wandert in das Log des Spotify-Bereichs,
    // die letzte auch in die Statuszeile; am Ende das Urteil in Farbe.
    window.__TAURI__.event.listen('sp-log', function(ev){
      var log = document.getElementById('spLog');
      log.textContent += String(ev.payload) + '\n';
      log.scrollTop = log.scrollHeight;
      var status = document.getElementById('spStatus');
      status.textContent = String(ev.payload);
      status.classList.remove('verborgen');
      // Zeilen im Format "(3/12) Kuenstler - Titel" treiben den Balken:
      // Titel zaehlen, nicht Prozent - hier steht der Lauf titelweise an.
      var m = String(ev.payload).match(/^\((\d+)\/(\d+)\)/);
      if (m) {
        document.getElementById('spBalkenBox').classList.remove('verborgen');
        document.getElementById('spBalkenText').textContent = String(ev.payload);
        document.getElementById('spBalken').style.width =
          Math.round(100 * Number(m[1]) / Number(m[2])) + '%';
      }
    });
    window.__TAURI__.event.listen('sp-fertig', function(ev){
      var log = document.getElementById('spLog');
      // Das Urteil kommt als Daten ({ok, geladen, fehler}); den Satz und
      // das Haken/Zirkel-Zeichen baut die Oberflaeche in ihrer Sprache.
      var p = ev.payload || {};
      var ok = !!p.ok;
      var text = ok
        ? t('sp_fertig_ok', { n: p.geladen })
        : t('sp_fertig_mix', {
            geladen: p.geladen,
            fehl: (p.fehler || []).length,
            listen: fehlerKurz(p.fehler || [])
          });
      logZeileFarbig(log, ok, text);
      log.scrollTop = log.scrollHeight;
      document.getElementById('spStatus').textContent = text;
      if (ok) { document.getElementById('spBalken').style.width = '100%'; }
    });
  }
  // Sprach-Umstieg: dynamische Bausteine (Zaehler, Chips, Knopf-Text) nachziehn,
  // damit auch sie in der gewaehlten Sprache stehen; dann alles uebersetzen.
  window.i18nNachZug = function(){
    chipZustaende();
    zaehlerAktualisieren();
    if (wtLetzter) { werkzeugeZeigen(wtLetzter); }
    // Der Sortier-Plan uebersetzt seine Gruende ueber t(): bei Sprach-
    // umstieg neu zeichnen, sonst bleibt er in der alten Sprache stehen.
    if (sortLetzte) { sortPlanZeigen(sortLetzte); }
  };
  applyI18n();

  // CSP-freundliches Wiring: die strikte CSP (script-src 'self') verbietet
  // Inline-Handler wie onclick="..." im Markup - genau daran haengten
  // frueher alle Knopf-Aktionen. Deshalb traegt das Markup nur noch
  // data-aktion (plus optional data-arg / data-arg2), und hier haengt jede
  // Aktion als echter Listener am Element. Die Funktion steht global im
  // Fenster, weil app.js ein klassisches Skript ist.
  function aktionenVerdrahten(){
    document.querySelectorAll('[data-aktion]').forEach(function(el){
      el.addEventListener('click', function(){
        var fn = window[el.dataset.aktion];
        if (typeof fn !== 'function') { return; }
        var a1 = el.dataset.arg;
        var a2 = el.dataset.arg2;
        if (a2 !== undefined) { fn(a1, a2); }
        else if (a1 !== undefined) { fn(a1); }
        else { fn(); }
      });
    });
  }
  aktionenVerdrahten();

  // "Cover nachuesten": waehlt den Ordner durch und brennt allen m4a-Dateien
  // ohne Cover das Plattencover ein (iTunes-Suche ueber die Tags, ffmpeg als
  // attached_pic); Dateien mit Cover bleiben in Ruhe, der Lauf ist deshalb
  // gefahrlos wiederholbar. Der Bericht steht in der Werkzeuge-Statuszeile.
  async function wtCoverNachuesten(){
    var ordner = (document.getElementById('wtCoverOrdner').value || '').trim();
    var status = document.getElementById('coverStatus');
    var liste = document.getElementById('coverListe');
    status.classList.remove('verborgen');
    if (!ordner) {
      status.textContent = t('explorer_braucht_ordner');
      return;
    }
    liste.innerHTML = '';
    liste.classList.remove('verborgen');
    status.textContent = t('cover_laueft');
    try {
      // Der Command kommt sofort zurueck; die Zeilen und das Urteil reisen
      // als Ereignisse ein (Hintergrund-Thread, siehe cover.rs).
      var anzahl = await window.__TAURI__.core.invoke('cover_nachuesten', { ordner: ordner });
      status.textContent = t('cover_laueft') + ' (' + anzahl + ')';
    } catch (e) {
      status.textContent = t('fehler_prefix') + e;
    }
  }

  // Der zeilenweise Bericht aus dem Hintergrund-Lauf: eine Zeile pro Datei in
  // der Liste, das Urteil am Ende in der Statuszeile. Eine lange Einzeiler-
  // Zeile war unlesbar (User-Feedback 2026-12-17).
  if (window.__TAURI__ && window.__TAURI__.event) {
    window.__TAURI__.event.listen('cover-log', function(ev){
      var liste = document.getElementById('coverListe');
      var z = document.createElement('div');
      z.textContent = String(ev.payload);
      liste.appendChild(z);
      liste.scrollTop = liste.scrollHeight;
    });
    window.__TAURI__.event.listen('cover-fertig', function(ev){
      var b = ev.payload || {};
      document.getElementById('coverStatus').textContent = t('cover_bericht', {
        geprueft: b.geprueft, eingelegt: b.eingelegt, schon: b.hatte_schon, fehl: b.nicht_gefunden.length
      });
    });
  }

  function wtCoverWaehlen(){
    ordnerAuswaehlen('wtCoverOrdner');
  }

  // Watchdog-Herzschlag: alle fuenf Sekunden ein kleines Lebenszeichen,
  // damit das Backend ein lebendes Fenster von einem toten unterscheiden
  // kann und notfalls ehrlich anklopft statt schwarz oder weiss zu bleiben
  // (Einfrieren 2026-12-17). Scheitert der Heartbeat, ist das Fenster fort -
  // dannruft der Watchdog die MessageBox.
  setInterval(function(){
    if (window.__TAURI__ && window.__TAURI__.core) {
      window.__TAURI__.core.invoke('cs_heartbeat').catch(function(){ /* Fenster fort: Watchdog redet */ });
    }
  }, 5000);