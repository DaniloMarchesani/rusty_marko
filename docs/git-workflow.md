# Git workflow

Usiamo una versione semplificata di **Git Flow** con tre livelli di branch:
`develop` → **feature** → **task** (sotto-branch).

```
main ─────────────●──────────────────────────●────────  (solo release, con tag vX.Y.Z)
                   \                        /
develop ────────────●──────●───────────────●──────────  (integrazione)
                     \    /                 \
feature/03-markdown-parser ●──●──●           ...
                       \   /  \  /
task/03.1-pulldown-wrapper ●    ●  task/03.2-span-model
```

## Branch permanenti

| Branch | Scopo | Chi ci scrive |
|---|---|---|
| `main` | Codice rilasciato. Ogni commit su `main` è una versione con tag. | Solo merge da `develop` (o `hotfix/*`) |
| `develop` | Integrazione: contiene tutte le feature finite. Deve sempre compilare. | Solo merge da `feature/*` |

## Branch temporanei

| Tipo | Nome | Parte da | Si unisce in |
|---|---|---|---|
| Feature | `feature/<ID>-<nome>` | `develop` | `develop` |
| Task (sotto-branch) | `task/<ID>.<n>-<nome>` | la sua `feature/*` | la sua `feature/*` |
| Fix su develop | `fix/<nome>` | `develop` | `develop` |
| Hotfix su release | `hotfix/<versione>-<nome>` | `main` | `main` **e** `develop` |

- `<ID>` è l'identificativo della feature nella [roadmap](roadmap.md) (es. `03`), `<n>` il numero della task (es. `03.2`).
- Nomi in minuscolo, parole separate da `-`, in inglese. Esempi:
  `feature/03-markdown-parser`, `task/03.2-span-model`.

> **Perché `task/` e non `feature/03-markdown-parser/span-model`?**
> Git non permette di avere insieme un branch `a/b` e un branch `a/b/c`: la prima diventerebbe sia un file
> che una cartella dentro `.git/refs`. Con un prefisso diverso per le task il problema non si pone.

## Ciclo di vita di una feature

```sh
# 1. Crea la feature da develop
git switch develop && git pull
git switch -c feature/03-markdown-parser

# 2. Crea una task dalla feature
git switch -c task/03.1-pulldown-wrapper
# ... lavoro e commit ...

# 3. Task finita: merge nella feature
git switch feature/03-markdown-parser
git merge --no-ff task/03.1-pulldown-wrapper
git branch -d task/03.1-pulldown-wrapper

# 4. Ripeti 2-3 per ogni task della feature

# 5. Feature finita (tutte le task chiuse, roadmap aggiornata): merge in develop
git switch develop
git merge --no-ff feature/03-markdown-parser
git branch -d feature/03-markdown-parser
```

Se il repository è su GitHub, i passaggi 3 e 5 si fanno con una Pull Request invece del merge locale.

### Regole

- Si usa sempre `--no-ff`: ogni task e ogni feature resta visibile nella storia come un blocco a sé.
- Se `develop` va avanti mentre una feature è aperta, si porta `develop` dentro la feature
  (`git merge develop`) prima del merge finale, e si risolvono i conflitti lì.
- Una task deve essere piccola: idealmente da poche ore a un paio di giorni di lavoro.
- Un branch si cancella dopo il merge.

## Checklist prima di ogni merge

- [ ] `cargo fmt --check` senza differenze
- [ ] `cargo clippy --all-targets -- -D warnings` senza warning
- [ ] `cargo test` passa
- [ ] L'app si avvia (`cargo run`) e la funzionalità è stata provata a mano
- [ ] [roadmap.md](roadmap.md) aggiornata (checkbox, stato, registro sviluppi)

## Messaggi di commit

Formato [Conventional Commits](https://www.conventionalcommits.org/), in inglese:

```
<tipo>(<ambito>): <descrizione breve all'imperativo>
```

| Tipo | Quando |
|---|---|
| `feat` | Nuova funzionalità |
| `fix` | Correzione di un bug |
| `refactor` | Modifica del codice senza cambiare il comportamento |
| `test` | Aggiunta o modifica di test |
| `docs` | Solo documentazione |
| `style` | Formattazione, nessuna modifica logica |
| `perf` | Miglioramento delle prestazioni |
| `chore` | Build, dipendenze, configurazione |

Esempi: `feat(markdown): map heading spans to text styles`, `docs(roadmap): close task 03.1`.

## Release

1. Quando una milestone della roadmap è completa, si fa merge di `develop` in `main`.
2. Si aggiorna `version` in `Cargo.toml` e si crea il tag: `git tag -a v0.1.0 -m "v0.1.0"`.
3. Versioni secondo [SemVer](https://semver.org/lang/it/): finché siamo sotto `1.0.0` la versione minore
   (`0.X.0`) corrisponde a una milestone.
