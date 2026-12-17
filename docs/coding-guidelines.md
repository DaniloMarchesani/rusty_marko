# Regole di codice

## Lingua

- **Codice, nomi, commenti, commit e nomi dei branch: inglese.**
- **Documentazione in `docs/`: italiano.**

## Stile e qualità

- Edizione Rust **2024** (vedi `Cargo.toml`).
- La formattazione è quella di `cargo fmt`, senza eccezioni.
- `cargo clippy --all-targets -- -D warnings` deve passare: un warning ignorato si giustifica con
  `#[allow(...)]` e un commento che spiega perché.
- Nomi: `snake_case` per funzioni e variabili, `PascalCase` per tipi e trait, `SCREAMING_SNAKE_CASE` per costanti.
- Funzioni brevi e con un solo compito. Se una funzione ha bisogno di un commento per ogni blocco,
  probabilmente va divisa.
- Visibilità minima: tutto è privato finché non serve fuori dal modulo (`pub(crate)` prima di `pub`).

## Errori

- Niente `unwrap()` o `expect()` nel codice dell'app, tranne quando un errore è impossibile per costruzione
  (con un commento che lo spiega). Nei test sono permessi.
- Gli errori di I/O (file non trovato, permessi...) si mostrano all'utente, non devono far chiudere l'app.
- Si usa `anyhow::Result` ai confini dell'app (`app`, `io`), e tipi di errore dedicati nei moduli
  di libreria quando servono.

## Test

- Ogni regola di rendering Markdown ha almeno un test in `markdown` (input → stili attesi con le posizioni).
- Un bug corretto porta con sé un test che lo riproduce.
- I test non devono aprire finestre: la logica da testare sta fuori da `ui`.

## Prestazioni

- Il parsing gira a ogni modifica e il layouter di egui a ogni frame: il risultato del parsing va messo in
  cache e ricalcolato solo quando il testo cambia.
- Obiettivo: scrittura fluida su un file di 10.000 righe.

## Dipendenze

- Una nuova dipendenza si aggiunge con `cargo add` e si annota in [tech-stack.md](tech-stack.md) con il motivo.
- Prima di aggiungerla si verifica che sia mantenuta e che la licenza sia compatibile (MIT / Apache-2.0 preferite).

## Documentazione nel codice

- Gli elementi `pub` hanno un commento `///` che dice cosa fanno.
- I commenti spiegano il **perché**, non il cosa.
