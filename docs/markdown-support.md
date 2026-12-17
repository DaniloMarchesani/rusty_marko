# Markdown supportato

Riferimenti: [CommonMark Spec](https://spec.commonmark.org/) e
[GitHub Flavored Markdown (GFM)](https://github.github.com/gfm/), che estende CommonMark.

## Principio del rendering live

1. Il documento è **sempre testo Markdown puro**. Quello che si salva è esattamente quello che si scrive.
2. Dopo ogni modifica il testo viene analizzato e ogni elemento riceve uno stile in base alla sua posizione.
3. I **simboli** di sintassi (`#`, `**`, `` ` ``, `>`...) vengono **attenuati** (grigio chiaro, più piccoli).
4. Obiettivo successivo: **nascondere** i simboli e mostrarli solo nella riga dove si trova il cursore,
   come in Typora o Obsidian.

## Sintassi e stato

Legenda: ⬜ da fare · 🟨 in corso · ✅ fatto

### CommonMark (milestone M1)

| Elemento | Sintassi | Rendering | Stato |
|---|---|---|---|
| Titoli 1-6 | `# H1` … `###### H6` | Testo più grande e in grassetto, decrescente per livello | ⬜ |
| Titoli setext | testo sottolineato con `===` (H1) o `---` (H2) | Come i titoli | ⬜ |
| Corsivo | `*testo*` o `_testo_` | Corsivo | ⬜ |
| Grassetto | `**testo**` o `__testo__` | Grassetto | ⬜ |
| Grassetto + corsivo | `***testo***` | Entrambi | ⬜ |
| Codice in linea | `` `codice` `` | Font monospazio, sfondo | ⬜ |
| Blocco di codice | ```` ``` ```` o `~~~` (anche con lingua) o rientro di 4 spazi | Monospazio, sfondo a blocco | ⬜ |
| Citazione | `> testo` | Barra laterale, colore attenuato | ⬜ |
| Lista puntata | `-`, `*` o `+` seguiti da spazio | Simbolo sostituito da un pallino | ⬜ |
| Lista numerata | `1.` o `1)` | Numero evidenziato | ⬜ |
| Link | `[testo](url "titolo")` | Testo colorato e sottolineato, url attenuato | ⬜ |
| Autolink | `<https://...>` | Come un link | ⬜ |
| Immagine | `![alt](percorso)` | All'inizio come link, poi anteprima (F09) | ⬜ |
| Linea orizzontale | `---`, `***` o `___` su una riga | Linea a tutta larghezza | ⬜ |
| Escape | `\*` | Il carattere resta letterale | ⬜ |
| HTML in linea | `<br>`, `<kbd>`... | Mostrato come testo attenuato | ⬜ |

### Estensioni GFM (milestone M2)

| Elemento | Sintassi | Rendering | Stato |
|---|---|---|---|
| Barrato | `~~testo~~` | Testo barrato | ⬜ |
| Tabelle | righe con `\|` e riga `---` di separazione | Colonne allineate, intestazione in grassetto | ⬜ |
| Checklist | `- [ ]` / `- [x]` | Checkbox cliccabile che modifica il testo | ⬜ |
| Autolink esteso | `https://...` senza `<>` | Come un link | ⬜ |
| Note a piè di pagina | `[^1]` | Apice colorato | ⬜ |

## Casi particolari da testare

- `**grassetto *corsivo* dentro**` (enfasi annidata)
- `2 * 3 * 4` non deve diventare corsivo
- `#titolo` senza spazio **non** è un titolo
- Una riga `---` subito sotto un paragrafo è un titolo setext H2, non una linea
- Testo dentro un blocco di codice non riceve altri stili
