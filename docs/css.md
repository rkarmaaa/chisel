# Guida al CSS di Chisel

Tutto quello che puoi scrivere in uno stile. Per iniziare non serve: l'editor lo scrive per te.

## Selettori

| Forma | Significato |
|---|---|
| `TaskListButton` | tipo dell'elemento, senza namespace |
| `#BackgroundFill` | nome dell'elemento |
| `[title*="Chrome"]` | nome accessibile; valgono anche `=`, `^=`, `$=` |
| `A B`, `A > B`, `A, B`, `:nth-child(2)` | come in CSS |
| `TaskListButton:active` | solo in uno stato; vedi sotto |

### Stati

`:active` (app in primo piano, o pulsante con il pannello aperto), `:hover`, `:pressed`, `:running`, `:closed`,
`:attention`, `:error`, `:paused`, `:completed`. Valgono anche per le parti di un pulsante: `#RunningIndicator:active`.

```css
TaskListButton { background: none; }
TaskListButton:active { background: #3b6cf0; }
TaskListButton:closed #Icon { opacity: .5; }
```

### Menu Start

Le regole che iniziano con `StartMenu` valgono solo per il menu Start, tutte le altre solo per la barra.

```css
StartMenu { color: #ffd27a; }
StartMenu #AcrylicBorder { background: #111111dd; border-radius: 24px; }
StartMenu #PinnedList GridViewItem:hover #ContentBorder { background: #ffffff22; }
```

Chisel si collega al menu Start solo se lo stile lo usa. Il selettore a mouse funziona sulla barra; per il menu Start
gli elementi si scelgono dall'elenco.

### Unità

Le lunghezze accettano `px`, `%`, `em`, `vw` e `vh` (anche `rem`, `svw`, `lvw`, `dvw` e simili), gli angoli `deg`,
`turn` e `rad`. `%` è relativo all'elemento che contiene, tranne per `border-radius` e `translate`, relativi
all'elemento stesso. `vw` e `vh` sono la finestra della barra: 100vh è l'altezza della barra, non dello schermo.

## Proprietà

- **Sfondo:** `background` (colore, `linear-gradient()`, `url()`), `backdrop-filter` (`blur()`, `saturate()`), `grain` da 0 a 1
- **Bordo:** `border`, `border-color`, `border-width`, `border-radius`
- **Testo:** `color`, `font-family`, `font-size`, `font-weight`, `font-style`, `letter-spacing`, `text-align`
- **Misure:** `width`, `height`, `min-*`, `max-*`, `margin`, `padding`, `gap`
- **Aspetto:** `opacity`, `display`, `visibility`, `scale`, `translate`, `rotate`
- **Immagini e contenuto:** `icon: url("C:/icone/app.png")`, `content: "testo"`
- **XAML:** qualsiasi proprietà scritta con la maiuscola, per esempio `HorizontalAlignment: Center`

Sfondo, bordo e angoli scritti su un pulsante valgono anche quando è attivo o sotto il puntatore.
Le proprietà del testo si ereditano: `SystemTrayFrame { color: white; }` colora tutta l'area di notifica.

Le variabili si dichiarano in `:root { --nome: valore }` e si usano con `var(--nome)`. L'editor le raccoglie in
“Variabili globali” e le suggerisce mentre scrivi `--` in un valore.
