# Chisel

Stili dal vivo per la barra delle applicazioni di Windows 11, scritti in una sintassi simile al CSS.
Chisel non sostituisce la barra: modifica quella di Windows e, quando si chiude, la rimette com'era.

```css
#BackgroundFill {
  background: rgb(26 34 48 / 45%);
  backdrop-filter: blur(24px) saturate(150%);
  grain: 0.06;
}
TaskListButton #BackgroundElement { border-radius: 14px; }
TaskListButton[title^="Google Chrome"] #IconPanel { scale: 1.1; }
```

## Uso

Servono Windows 11 e Rust 1.88 o successivo.

```powershell
cargo build --release
.\target\release\chisel.exe dev   # inspector su http://localhost:7411
.\target\release\chisel.exe run   # uso quotidiano, senza inspector
```

Lo stile sta in `%USERPROFILE%\.chisel\style.css`. Puoi passare un altro file come argomento.
Con `dev` puoi modificarlo anche dal tuo editor: la barra si aggiorna quando salvi.

## Selettori

| Forma | Significato |
|---|---|
| `TaskListButton` | tipo dell'elemento, senza namespace |
| `#BackgroundFill` | nome dell'elemento |
| `[title*="Chrome"]` | nome accessibile; valgono anche `=`, `^=`, `$=` |
| `A B`, `A > B`, `A, B`, `:nth-child(2)` | come in CSS |

## Proprietà

- **Sfondo:** `background` (colore, `linear-gradient()`, `url()`), `backdrop-filter` (`blur()`, `saturate()`), `grain` da 0 a 1
- **Bordo:** `border`, `border-color`, `border-width`, `border-radius`
- **Testo:** `color`, `font-family`, `font-size`, `font-weight`, `font-style`, `letter-spacing`, `text-align`
- **Misure:** `width`, `height`, `min-*`, `max-*`, `margin`, `padding`, `gap`
- **Aspetto:** `opacity`, `display`, `visibility`, `scale`, `translate`, `rotate`
- **Contenuto:** `icon: url("C:/icone/app.png")`, `content: "testo"`
- **XAML:** qualsiasi proprietà scritta con la maiuscola, per esempio `HorizontalAlignment: Center`

Le variabili si dichiarano in `:root { --nome: valore }` e si usano con `var(--nome)`.

## Limiti noti

- Windows imposta da sé sfondo e bordo dei pulsanti attivi, premuti o sotto il puntatore: in quegli
  stati `background` su `#BackgroundElement` non ha effetto.
- `scale` e `rotate` non funzionano sugli elementi che Windows anima, come `#Icon`. Usa `#IconPanel`.
- Le icone di rete, volume e simili sono caratteri di un font speciale: `font-family` su tutti i `TextBlock` le
  sostituisce con dei quadratini. Per l'orologio usa `DateTimeIconContent TextBlock`.
- L'altezza complessiva della barra resta quella di Windows.
- Strumenti che usano la stessa diagnostica XAML, come TranslucentTB e alcune mod di Windhawk, possono entrare in conflitto.
- Il codice gira dentro Explorer: un aggiornamento di Windows può cambiare gli elementi, e un errore può far riavviare Explorer.

## Com'è fatto

| Cartella | Contenuto |
|---|---|
| `crates/tap` | la DLL caricata in Explorer: albero degli elementi, stili, selettore |
| `crates/host` | `chisel.exe`: caricamento della DLL e server dell'inspector |
| `crates/core` | parser, mappatura da CSS a XAML e named pipe |
| `crates/bindgen` | rigenera i binding di Windows: `cargo run -p chisel-bindgen` |
| `ui` | l'inspector, senza dipendenze |

Per lavorare su Chisel usa `cargo build --profile fast`: compila in fretta e legge `ui/` dal disco.
I test sono `cargo test` e, dentro `ui`, `node --test`.
