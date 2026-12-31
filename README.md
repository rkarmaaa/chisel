<img src="ui/icon.svg" alt="" width="72">

# Chisel

**Personalizza la barra delle applicazioni di Windows 11 e guarda ogni modifica dal vivo.**

![Poche righe di CSS cambiano sfondo, pulsanti, app attiva e indicatori della barra](docs/dal-css-alla-barra.gif)

Chisel non sostituisce la barra: cambia l'aspetto di quella di Windows. Quando lo chiudi, torna com'era.

- **Non serve saper programmare.** Scegli un elemento, cambia i valori, vedi subito il risultato.
- **Se conosci il CSS, scrivilo.** Il codice è accanto ai campi, con suggerimenti mentre scrivi, e i due restano allineati.
- **È leggero.** Con l'editor chiuso usa circa 2,5 MB di memoria privata e quasi nessuna CPU.

## Provalo

Servono Windows 11 e [Rust](https://rustup.rs) 1.88 o successivo.

```powershell
cargo build --release
```

```powershell
.\target\release\chisel.exe
```

L'editor si apre nel browser.

## Come si usa

![L'editor: a sinistra gli elementi, al centro i campi, a destra il CSS](docs/editor.jpg)

1. **Scegli cosa cambiare** dall'elenco a sinistra, oppure premi *Seleziona sulla barra* e clicca un punto della barra.
2. **Cambia i valori** al centro. In alto trovi gli stati, per esempio l'app attiva o il mouse sopra.
3. **Chiudi la scheda** quando hai finito. Lo stile è già salvato e resta attivo.

Per riaprire l'editor o sospendere lo stile usa l'icona di Chisel accanto all'orologio.
Per averlo a ogni accensione, attiva *Avvia con Windows* nelle impostazioni.

## Temi

![I cinque temi inclusi: Vetro, Isole, Aurora, Carta ed Essenziale](docs/temi.png)

Parti da un tema incluso e modificalo. Puoi esportare il tuo in un file `.css` e importare quelli degli altri.
Le immagini che usi restano sul tuo PC: non vengono incluse nel tema.

## Scrivere il CSS

```css
:root { --accento: #3b6cf0; }

#BackgroundFill { background: #121212; }
TaskListButton { border-radius: 14px; }
TaskListButton:active { background: var(--accento); }
```

La [guida al CSS](docs/css.md) elenca selettori, stati, unità, proprietà e menu Start.

## Se qualcosa va storto

- **Vuoi la barra originale:** tasto destro sull'icona di Chisel, poi *Esci e ripristina la barra*. Oppure `chisel stop`.
- **La barra si riavvia più volte:** Chisel se ne accorge e sospende lo stile da solo.
- **Un'altra app modifica la barra:** TranslucentTB e alcune mod di Windhawk possono entrare in conflitto con Chisel.

Chisel lavora dentro Esplora risorse. Un aggiornamento di Windows può cambiare gli elementi della barra e rendere
inefficaci alcune regole.

## Limiti noti

- L'altezza complessiva della barra resta quella di Windows.
- I simboli di rete e volume sono caratteri speciali: `font-family` non li cambia.
- La sfocatura agisce su ciò che sta dietro alla barra, quindi su uno sfondo uniforme non si nota.
- Gli elementi del menu Start si scelgono dall'elenco, non con il mouse.

## Comandi

| Comando | Effetto |
|---|---|
| `chisel` | apre l'editor |
| `chisel run` | applica lo stile, senza editor |
| `chisel stop` | chiude Chisel e ripristina la barra |
| `chisel autostart on` / `off` | attiva o disattiva l'avvio con Windows |

Lo stile sta in `%USERPROFILE%\.chisel\style.css`. Puoi modificarlo anche con un altro programma: se l'editor è aperto,
la barra si aggiorna quando salvi. `chisel dev` e `chisel run` accettano un altro file come argomento.

## Lavorare al codice

| Cartella | Contenuto |
|---|---|
| `crates/core` | lettura del CSS e conversione nelle proprietà di Windows |
| `crates/tap` | la DLL che applica gli stili dentro la barra e il menu Start |
| `crates/host` | `chisel.exe`: collegamento, server dell'editor, icona accanto all'orologio |
| `crates/bindgen` | rigenera i binding di Windows: `cargo run -p chisel-bindgen` |
| `ui` | l'editor: HTML, CSS e JavaScript senza framework; il pannello CSS usa [CodeMirror](https://codemirror.net) (licenza MIT) |
| `design` | logo, icone di prova e una palette scura (`palette-scura.css`) |

`cargo build --profile fast` compila in fretta e legge `ui/` dal disco: per vedere una modifica basta ricaricare la pagina.
CodeMirror è già pronto in `ui/codemirror.js`; per aggiornarlo, in `ui/codemirror`: `npm ci` e `npm run build`.
I test sono `cargo test` e, dentro `ui`, `node --test`. Prima di cambiare l'interfaccia leggi [DESIGN.md](DESIGN.md).
