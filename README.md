<img src="ui/icon.svg" alt="" width="72">

# Chisel

Stili dal vivo per la barra delle applicazioni di Windows 11, scritti in una sintassi simile al CSS.
Chisel non sostituisce la barra: modifica quella di Windows e, quando si chiude, la rimette com'era.

```css
#BackgroundFill {
  background: rgb(26 34 48 / 45%);
  backdrop-filter: blur(24px) saturate(150%);
  grain: 0.06;
}
TaskListButton { border-radius: 14px; }
TaskListButton[title^="Google Chrome"] { scale: 1.1; }
```

## Uso

Servono Windows 11 e Rust 1.88 o successivo.

```powershell
cargo build --release
.\target\release\chisel.exe
```

Si apre l'editor nel browser, su http://localhost:7411. Ogni modifica si vede subito e viene salvata.
Quando chiudi la scheda, dopo circa 20 secondi l'editor si spegne e resta attiva solo la modalità leggera,
che non ha finestre né server.

| Comando | Effetto |
|---|---|
| `chisel` | apre l'editor |
| `chisel run` | applica lo stile, senza editor |
| `chisel stop` | chiude Chisel e ripristina la barra |
| `chisel autostart on` / `off` | avvio insieme a Windows; è anche nelle impostazioni dell'editor |

Accanto all'orologio c'è l'icona di Chisel: un clic apre l'editor, il tasto destro sospende lo stile o esce.
Se la barra si riavvia due volte di fila subito dopo aver ricevuto lo stile, Chisel si sospende da solo.

Lo stile sta in `%USERPROFILE%\.chisel\style.css`. `dev` e `run` accettano un altro file come argomento.
Puoi modificarlo anche dal tuo editor di testo: con l'editor di Chisel aperto, la barra si aggiorna quando salvi.

L'avvio automatico usa una copia del programma in `%USERPROFILE%\.chisel\bin`.

## Temi

Un tema è un normale file CSS. Dall'editor puoi esportare il tuo stile, importarne uno o trascinarlo nella pagina.
Tutto questo vive solo nell'editor: la modalità leggera legge un unico file e non fa altro.
Le immagini del tuo PC non vengono incluse nel tema.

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
- **Contenuto:** `icon: url("C:/icone/app.png")`, `content: "testo"`
- **XAML:** qualsiasi proprietà scritta con la maiuscola, per esempio `HorizontalAlignment: Center`

Sfondo, bordo e angoli scritti su un pulsante valgono anche quando è attivo o sotto il puntatore.
Le proprietà del testo si ereditano: `SystemTrayFrame { color: white; }` colora tutta l'area di notifica.

Le variabili si dichiarano in `:root { --nome: valore }` e si usano con `var(--nome)`. L'editor le raccoglie in
“Variabili globali” e le suggerisce mentre scrivi `--` in un valore.

## Limiti noti

- I simboli di rete, volume e simili sono caratteri di un font speciale, quindi `font-family` li lascia com'erano.
- `backdrop-filter` sfoca ciò che sta dietro alla barra: su un singolo pulsante, sopra uno sfondo uniforme, non si nota.
- L'altezza complessiva della barra resta quella di Windows.
- Strumenti che usano la stessa diagnostica XAML, come TranslucentTB e alcune mod di Windhawk, possono entrare in conflitto.
- Il codice gira dentro Explorer: un aggiornamento di Windows può cambiare gli elementi, e un errore può far riavviare Explorer.

## Com'è fatto

| Cartella | Contenuto |
|---|---|
| `crates/tap` | la DLL caricata in Explorer: albero degli elementi, stili, selettore |
| `crates/host` | `chisel.exe`: caricamento della DLL e server dell'editor |
| `crates/core` | parser, mappatura da CSS a XAML e named pipe |
| `crates/bindgen` | rigenera i binding di Windows: `cargo run -p chisel-bindgen` |
| `ui` | l'editor, senza dipendenze |
| `design` | logo (`logo/f-taglio.svg`) e icone di prova; apri `scelta.html` |

Per lavorare su Chisel usa `cargo build --profile fast`: compila in fretta e legge `ui/` dal disco.
I test sono `cargo test` e, dentro `ui`, `node --test`.
