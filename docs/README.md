# Documentazione di Rusty Marko

Rusty Marko è un editor desktop per file Markdown, leggero come un blocco note, scritto in Rust.
Il Markdown viene reso **mentre scrivi**: `## Titolo` diventa subito un titolo, `**testo**` diventa grassetto,
e il file salvato resta sempre Markdown standard.

## Indice

| Documento | Contenuto |
|---|---|
| [roadmap.md](roadmap.md) | Milestone, feature, task, stato di avanzamento e registro degli sviluppi |
| [git-workflow.md](git-workflow.md) | Branch, nomi, merge, commit, release |
| [project-structure.md](project-structure.md) | Struttura delle cartelle e responsabilità dei moduli |
| [coding-guidelines.md](coding-guidelines.md) | Regole di scrittura del codice, test, qualità |
| [tech-stack.md](tech-stack.md) | Librerie scelte e motivazioni |
| [markdown-support.md](markdown-support.md) | Sintassi Markdown supportata e comportamento del rendering live |

## Regole d'oro

1. Ogni sviluppo parte da una voce della [roadmap](roadmap.md) e ha il suo branch.
2. Niente lavoro diretto su `main` o `develop`: si passa sempre da un branch e un merge.
3. Prima di ogni merge: `cargo fmt`, `cargo clippy` e `cargo test` devono passare.
4. Quando una task o una feature è finita, si aggiorna la roadmap nello stesso merge.
5. Se una decisione cambia (libreria, struttura, regola), si aggiorna il documento relativo.
