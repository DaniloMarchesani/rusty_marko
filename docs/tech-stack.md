# Tech stack

## Scelte principali

| Area | Scelta | Motivo |
|---|---|---|
| Linguaggio | Rust (edizione 2024) | Prestazioni, sicurezza della memoria, eseguibile unico |
| Interfaccia | `eframe` / `egui` | Rust puro, semplice per iniziare. `TextEdit` ha un *layouter* personalizzabile per dare stile al testo mentre si scrive |
| Parser Markdown | `pulldown-cmark` | Veloce, conforme a CommonMark, supporta le estensioni GFM e restituisce la **posizione** di ogni elemento nel testo (`into_offset_iter`), necessaria per il rendering live |

## Librerie previste

Si aggiungono quando la feature corrispondente della [roadmap](roadmap.md) viene sviluppata.

| Crate | Uso | Feature roadmap |
|---|---|---|
| `eframe` 0.38 | Finestra, ciclo dell'app, egui incluso. Feature di default (backend `wgpu`) | F00 ✅ |
| `pulldown-cmark` 0.13 | Parsing Markdown. Senza feature di default: niente HTML né CLI. La feature `html` si aggiungerà per l'esportazione (F12) | F00 ✅ |
| `anyhow` | Gestione degli errori ai confini dell'app | F05 |
| `rfd` | Finestre native "Apri" e "Salva" | F05 |
| `serde` + `toml` | Salvataggio delle impostazioni | F08 |
| `directories` | Cartella di configurazione corretta per ogni sistema operativo | F08 |
| `syntect` | Colorazione della sintassi nei blocchi di codice | F07 |
| `ropey` | Buffer efficiente per file molto grandi (se serve) | F14 |
| `notify` | Ricaricare il file se cambia fuori dall'app | F14 |
| `cargo-packager` (strumento) | Installer per macOS, Windows e Linux | F15 |

## Alternative valutate

| Opzione | Perché non ora |
|---|---|
| **GPUI** + gpui-component | Il più potente per editor (lo usa Zed), ma è ancora pre-1.0 con API che cambiano spesso e una curva di apprendimento ripida. Da rivalutare se egui non basta per nascondere i simboli Markdown in stile Typora. |
| **Iced** | Editing di testo ricco più limitato |
| **Slint** | Poco adatto a un editor di testo ricco, licenza da valutare |
| **Tauri** | L'interfaccia sarebbe in HTML/JS, non in Rust |
| **comrak** | Ottimo parser, ma `pulldown-cmark` è più leggero e le posizioni nel testo si ottengono più facilmente |

## Registro delle decisioni

| Data | Decisione |
|---|---|
| 2026-12-17 | Scelti egui/eframe e pulldown-cmark per la prima versione |
| 2026-12-17 | Aggiunti `eframe` 0.38.1 e `pulldown-cmark` 0.13.6 (senza feature di default) |
