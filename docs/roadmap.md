# Roadmap

Qui si tiene traccia di tutto lo sviluppo. Ogni **milestone** è una versione, ogni **feature** è un branch
`feature/<ID>-<nome>`, ogni **task** è un sotto-branch `task/<ID>.<n>-<nome>` che si unisce nella sua feature.
Le feature finite si uniscono in `develop`. Dettagli in [git-workflow.md](git-workflow.md).

**Legenda stato:** ⬜ da fare · 🟨 in corso · ✅ fatto · ⏸️ in pausa · ❌ annullato

## Come aggiornare questo file

1. Quando inizi una feature: stato 🟨 nella tabella delle milestone e nella sezione della feature.
2. Quando una task viene unita nella feature: spunta la checkbox `- [x]`.
3. Quando la feature viene unita in `develop`: stato ✅ e una riga nel [registro sviluppi](#registro-sviluppi).
4. Nuove idee: in [Backlog](#backlog), finché non vengono assegnate a una milestone.

---

## Panoramica

| Milestone | Versione | Obiettivo | Stato |
|---|---|---|---|
| M0 | `v0.0.1` | Fondamenta: progetto, documentazione, finestra vuota | 🟨 |
| M1 | `v0.1.0` | MVP: scrivere, vedere il Markdown reso live, aprire e salvare file | ⬜ |
| M2 | `v0.2.0` | GFM, colorazione del codice, impostazioni | ⬜ |
| M3 | `v0.3.0` | Strumenti di scrittura: cerca, sommario, immagini, esportazione | ⬜ |
| M4 | `v1.0.0` | Rifinitura, prestazioni, installer | ⬜ |

---

## M0 — Fondamenta (`v0.0.1`)

### F00 · Setup del progetto — 🟨
Branch: `feature/00-project-setup`

- [x] `task/00.1-docs` — Cartella `docs/` con regole, struttura, stack e roadmap
- [ ] `task/00.2-dependencies` — Aggiungere `eframe` e `pulldown-cmark` al `Cargo.toml`
- [ ] `task/00.3-module-skeleton` — `lib.rs`, `main.rs` minimo, moduli vuoti come in [project-structure.md](project-structure.md)
- [ ] `task/00.4-ci` — GitHub Actions: `fmt`, `clippy`, `test` su macOS, Windows e Linux

**Fatto quando:** `cargo run` apre una finestra vuota intitolata "Rusty Marko" e la CI è verde.

---

## M1 — MVP (`v0.1.0`)

### F01 · Interfaccia base — ⬜
Branch: `feature/01-app-shell`

- [ ] `task/01.1-window` — Finestra con dimensioni minime, titolo con il nome del file
- [ ] `task/01.2-layout` — Barra dei menu, area dell'editor, barra di stato
- [ ] `task/01.3-theme` — Tema chiaro e scuro, font di base

### F02 · Editor di testo — ⬜
Branch: `feature/02-editor-core`

- [ ] `task/02.1-text-buffer` — Buffer del documento con stato "modificato"
- [ ] `task/02.2-editor-view` — `TextEdit` multilinea a tutta pagina, con scroll
- [ ] `task/02.3-undo-redo` — Annulla e ripeti (`Cmd/Ctrl+Z`, `Cmd/Ctrl+Shift+Z`)
- [ ] `task/02.4-status-info` — Riga, colonna e numero di parole nella barra di stato

### F03 · Parser Markdown — ⬜
Branch: `feature/03-markdown-parser`

- [ ] `task/03.1-pulldown-wrapper` — Funzione `parse(&str)` che usa `pulldown-cmark` con le posizioni
- [ ] `task/03.2-span-model` — Tipo `StyledSpan { range, style }` con stili logici (H1-H6, enfasi, codice, simbolo...)
- [ ] `task/03.3-marker-detection` — Individuare i simboli di sintassi (`#`, `**`, `` ` ``) per poterli attenuare
- [ ] `task/03.4-tests` — Test per tutti gli elementi e i casi particolari di [markdown-support.md](markdown-support.md)
- [ ] `task/03.5-cache` — Ricalcolare il parsing solo quando il testo cambia

### F04 · Rendering live — ⬜
Branch: `feature/04-live-rendering`

- [ ] `task/04.1-layouter` — Layouter egui che trasforma gli `StyledSpan` in un `LayoutJob`
- [ ] `task/04.2-headings` — Titoli H1-H6 con dimensioni diverse
- [ ] `task/04.3-inline` — Corsivo, grassetto, codice in linea, link
- [ ] `task/04.4-blocks` — Blocchi di codice, citazioni, liste, linea orizzontale
- [ ] `task/04.5-dim-markers` — Simboli di sintassi attenuati
- [ ] `task/04.6-hide-markers` — *(sperimentale)* Simboli nascosti tranne che nella riga del cursore

### F05 · Gestione file — ⬜
Branch: `feature/05-file-io`

- [ ] `task/05.1-open-save` — Nuovo, Apri, Salva, Salva con nome (`rfd`)
- [ ] `task/05.2-shortcuts` — `Cmd/Ctrl+N`, `O`, `S`, `Shift+S`
- [ ] `task/05.3-unsaved-guard` — Avviso se si chiude o si apre un altro file con modifiche non salvate
- [ ] `task/05.4-open-from-cli` — `rusty_marko file.md` apre il file direttamente
- [ ] `task/05.5-errors` — Errori di lettura e scrittura mostrati all'utente

---

## M2 — GFM e personalizzazione (`v0.2.0`)

### F06 · Estensioni GFM — ⬜
Branch: `feature/06-gfm`

- [ ] `task/06.1-strikethrough` — Barrato
- [ ] `task/06.2-task-lists` — Checklist con checkbox cliccabile
- [ ] `task/06.3-tables` — Tabelle allineate
- [ ] `task/06.4-autolinks` — Link senza `<>`, apertura nel browser con `Cmd/Ctrl+clic`

### F07 · Colorazione del codice — ⬜
Branch: `feature/07-code-highlighting`

- [ ] `task/07.1-syntect` — Integrare `syntect` nei blocchi di codice con lingua
- [ ] `task/07.2-themes` — Tema di colorazione coerente con il tema chiaro o scuro

### F08 · Impostazioni — ⬜
Branch: `feature/08-settings`

- [ ] `task/08.1-config-file` — File di configurazione TOML nella cartella dell'utente
- [ ] `task/08.2-settings-ui` — Finestra impostazioni: font, dimensione, tema, larghezza del testo
- [ ] `task/08.3-recent-files` — Elenco dei file recenti e riapertura dell'ultimo file

---

## M3 — Strumenti di scrittura (`v0.3.0`)

### F09 · Immagini — ⬜
Branch: `feature/09-images` — anteprima delle immagini locali e remote sotto la riga `![]()`

### F10 · Cerca e sostituisci — ⬜
Branch: `feature/10-find-replace` — `Cmd/Ctrl+F`, `Cmd/Ctrl+H`, maiuscole/minuscole, evidenziazione dei risultati

### F11 · Sommario — ⬜
Branch: `feature/11-outline` — pannello laterale con i titoli, clic per saltare alla sezione

### F12 · Esportazione — ⬜
Branch: `feature/12-export` — esportazione in HTML (e poi PDF)

### F13 · Scorciatoie di formattazione — ⬜
Branch: `feature/13-format-shortcuts` — `Cmd/Ctrl+B` grassetto, `Cmd/Ctrl+I` corsivo, `Cmd/Ctrl+1..6` titoli, continuazione automatica delle liste con Invio

---

## M4 — Versione 1.0 (`v1.0.0`)

### F14 · Prestazioni e robustezza — ⬜
Branch: `feature/14-performance` — file grandi (`ropey`), parsing incrementale, ricarica se il file cambia fuori dall'app (`notify`), salvataggio automatico

### F15 · Distribuzione — ⬜
Branch: `feature/15-packaging` — icona dell'app, installer per macOS (`.dmg`), Windows (`.msi`) e Linux (`.AppImage`/`.deb`), associazione ai file `.md`

---

## Backlog

Idee non ancora pianificate:

- Schede per più file aperti
- Modalità concentrazione (solo il paragrafo corrente in evidenza)
- Formule matematiche (LaTeX)
- Diagrammi Mermaid
- Controllo ortografico
- Modalità sorgente pura (Markdown senza stili)

---

## Registro sviluppi

Una riga per ogni feature unita in `develop` e per ogni release.

| Data | Branch | Descrizione |
|---|---|---|
| 2026-12-17 | `task/00.1-docs` | Creata la documentazione di progetto in `docs/` |
