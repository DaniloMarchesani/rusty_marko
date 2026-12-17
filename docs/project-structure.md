# Struttura del progetto

Un solo pacchetto Cargo con una **libreria** (`src/lib.rs`) che contiene tutta la logica e un **binario**
(`src/main.rs`) minimo che avvia la finestra. Questo schema segue la
[guida ufficiale di Cargo](https://doc.rust-lang.org/cargo/guide/project-layout.html) e permette di testare
la logica senza aprire l'interfaccia.

```
rusty_marko/
├── Cargo.toml
├── Cargo.lock
├── assets/                 # font, icone, risorse incluse nell'app
├── docs/                   # documentazione di progetto (questa cartella)
├── src/
│   ├── main.rs             # avvio: crea la finestra eframe e lancia App
│   ├── lib.rs              # dichiara i moduli pubblici
│   ├── app.rs              # struct App: stato globale e ciclo di update dell'interfaccia
│   ├── editor.rs           # modulo editor (dichiara i sottomoduli)
│   ├── editor/
│   │   ├── buffer.rs       # testo del documento, modifiche, stato "modificato"
│   │   └── history.rs      # undo / redo
│   ├── markdown.rs         # modulo markdown
│   ├── markdown/
│   │   ├── parser.rs       # testo → lista di elementi con la loro posizione (byte range)
│   │   └── style.rs        # elemento → stile logico (H1, grassetto, codice, simbolo da attenuare...)
│   ├── ui.rs               # modulo ui
│   ├── ui/
│   │   ├── editor_view.rs  # widget dell'editor: applica gli stili al testo (layouter egui)
│   │   ├── menu.rs         # barra dei menu
│   │   ├── status_bar.rs   # barra di stato (riga, colonna, parole)
│   │   └── theme.rs        # colori, font, tema chiaro/scuro
│   ├── io.rs               # apri, salva, salva con nome, file recenti
│   └── config.rs           # impostazioni utente (lettura e scrittura su disco)
└── tests/                  # test di integrazione (es. "## x" produce uno stile H2)
```

La struttura viene creata a poco a poco seguendo la [roadmap](roadmap.md): un file si aggiunge quando
serve davvero, non prima.

## Responsabilità e dipendenze tra moduli

```
main.rs ──► app ──► ui ──► markdown
                │     └──► editor
                ├──► io
                └──► config
```

| Modulo | Fa | Non fa |
|---|---|---|
| `markdown` | Analizza il testo e produce stili **logici** con le loro posizioni | Non conosce egui: niente colori, font o widget |
| `editor` | Gestisce testo, modifiche, undo/redo | Non disegna nulla |
| `ui` | Trasforma gli stili logici in stili visivi e disegna | Non fa parsing né accesso ai file |
| `io` | Legge e scrive file | Non mostra finestre di dialogo da solo: riceve i percorsi |
| `config` | Carica e salva le impostazioni | — |
| `app` | Collega tutto e tiene lo stato | Logica complessa: va delegata ai moduli |

La regola più importante: **`markdown` ed `editor` non dipendono da `egui`**. Così si possono testare
da soli e, se un giorno si cambia framework grafico (es. GPUI), si riscrive solo `ui`.

## Convenzioni sui moduli

- Un modulo con sottomoduli si dichiara con `nome.rs` accanto alla cartella `nome/`, **non** con `nome/mod.rs`.
- I test unitari stanno nello stesso file, in fondo, dentro `#[cfg(test)] mod tests { ... }`.
- I test che usano più moduli insieme stanno in `tests/`.

## Quando passare a un workspace

Se il progetto cresce (per esempio con un secondo frontend o una CLI), si divide in un workspace Cargo con i
crate in `crates/` (`crates/marko-core`, `crates/marko-gui`). Fino ad allora un solo pacchetto è più semplice.
