# tubesize · Design system

Linee guida grafiche di tubesize. Si basano su due fonti:

- la **palette dell'artefatto di riferimento**: nero prugna, verde bosco e menta, con lo stile "sfondo scuro" del logotipo;
- le **Apple Human Interface Guidelines** (HIG): chiarezza, deferenza verso il contenuto, profondità tramite i materiali.

La regola che vale sopra tutte è che tubesize è **monocromatico**. Si usa un solo colore di riferimento, il menta, sopra un fondo prugna, e le gerarchie si costruiscono con opacità e chiaroscuro del menta, non con altre tinte. L'unica eccezione ammessa è il rosso di sistema per gli errori bloccanti.

---

## 1. Logo

### Marchio: la "s" a tubo

Il marchio è una **s minuscola disegnata come un tubo**. È fatta di due curve a 90° (due gomiti), come una tubazione che cambia direzione. A metà altezza c'è una **riduzione**: il tratto superiore è spesso (4,4 unità), quello inferiore è sottile (2,6 unità) e una piccola raccordatura conica li unisce. La "s" sta per *size*, e la riduzione racconta il dimensionamento dei diametri.

| File | Uso |
|---|---|
| `assets/logo.svg` | App icon / favicon: marchio menta su quadrato prugna, raggio 8/32 |
| `assets/logo-mark.svg` | Marchio menta senza fondo, per superfici scure |
| `assets/logo-mark-dark.svg` | Marchio prugna senza fondo, per superfici chiare o menta |

Geometria (viewBox 32×32):

- tratto superiore: da (23,5; 7,5) verso sinistra, poi un gomito di raggio 4,25 fino a y = 16. Spessore 4,4, terminale tondo;
- riduzione: trapezio da x 14,5 a x 17,7, da 4,4 a 2,6 di altezza;
- tratto inferiore: poi un gomito di raggio 4,25 fino a (8,5; 24,5). Spessore 2,6, terminale tondo.

### Logotipo

- Testo **`tubesize`**, sempre minuscolo, in una parola sola.
- Font Inter 600, tracking **−0,045 em**: stretto, fluido, come il logotipo dell'artefatto.
- Colore: menta `#3BFEBA` sul fondo scuro, prugna `#140B0F` sul fondo menta o chiaro.
- Marchio e logotipo sono allineati sulla linea mediana, a una distanza pari a ¼ dell'altezza del marchio.

### Regole

- Il marchio è monocromatico: niente sfumature, ombre colorate o contorni.
- Area di rispetto attorno al marchio: almeno metà del suo lato.
- Dimensione minima: 16 px per la favicon, 24 px nell'interfaccia.
- Combinazioni ammesse: menta su prugna (versione primaria), prugna su menta e prugna su bianco.
- Non ammesse: menta su bianco (contrasto troppo basso) e il marchio su foto o planimetrie.

---

## 2. Colore

### Palette di riferimento

| Nome | Hex | Ruolo |
|---|---|---|
| Nero prugna | `#140B0F` | Fondo dell'app, base |
| Verde bosco | `#256652` | Alone di sfondo, simboli pieni sulla tavola |
| Menta | `#3BFEBA` | **Colore di riferimento**: logo, accento, stato attivo, dati in evidenza |
| Bianco | `#FFFFFF` | Testo primario, fondo della tavola di disegno |

### Token dell'interfaccia (tema scuro)

| Token | Valore | Uso |
|---|---|---|
| `--bg` | `#140B0F` | Fondo |
| `--mint` | `#3BFEBA` | Accento unico |
| `--on-mint` | `#140B0F` | Testo e icone sopra il menta |
| `--ink` | `#FFFFFF` | Etichetta primaria |
| `--mute` | `rgba(235,235,245,.64)` | Etichetta secondaria (come la *secondaryLabel* delle HIG) |
| `--faint` | `rgba(235,235,245,.38)` | Etichetta terziaria, intestazioni di sezione |
| `--sep` | `rgba(255,255,255,.09)` | Separatori |
| `--fill` | `rgba(255,255,255,.08)` | Fondo di controlli e campi |
| `--fill2` | `rgba(255,255,255,.14)` | Hover dei controlli |
| `--mat` | `rgba(24,14,19,.72)` + blur 30 px | Materiale di barra laterale e ispettore |
| `--card` | `rgba(255,255,255,.05)` | Card nei pannelli |
| `--red` | `#FF453A` | Solo per errori bloccanti |

**Sfondo dell'app.** È il nero prugna con un alone verde al centro, come nella versione "sfondo scuro" del logotipo:
`radial-gradient(70% 60% at 55% 45%, #1E3A31 0%, transparent 70%), #140B0F`.

**Scala tonale del menta.** Le gerarchie si ottengono con opacità del menta, non con altri colori:

| Opacità | Uso |
|---|---|
| 100 % | Selezione, testo in evidenza |
| 45 % | Bordo in hover |
| 16–20 % | Fondo dello stato attivo, tinte dei simboli |
| 6 % | Fondo delle tessere |

### Tavola di disegno (fondo bianco)

| Elemento | Colore |
|---|---|
| Linee e simboli | `#140B0F` |
| Simboli pieni (generatori, sottocentrali, collettori) | `#256652` con testo bianco |
| Tinte di simbolo (separatore, satellite, UTA, montante) | `#E3FBF2` |
| Selezione | menta al 55–75 % |
| Testo delle etichette | `#140B0F`, testo secondario `#5A4A51` |
| Circuito sfavorito | etichetta con bordo `#256652` di 2 px e fondo `#E3FBF2` |

**Scala di utilizzo dei tubi.** È monocromatica e va dal chiaro allo scuro:
`#8FE0C2` (basso) → `#2EA076` (50 %) → `#256652` (80 %) → `#140B0F` (al limite).

### Contrasti (WCAG)

| Coppia | Rapporto |
|---|---|
| Menta su prugna | 14,8 : 1 |
| Bianco su prugna | 19,4 : 1 |
| Menta su verde bosco | 5,2 : 1 |
| Bianco su verde bosco | 6,8 : 1 |
| `#5A4A51` su bianco | 8,3 : 1 |

Tutte le coppie usate per il testo superano 4,5 : 1.

---

## 3. Tipografia

- **Famiglia:** `-apple-system, BlinkMacSystemFont, "SF Pro Text", Inter, system-ui, sans-serif`. Su Apple si usa SF Pro, come chiedono le HIG; altrove Inter, che è anche il font dell'artefatto.
- **Logotipo:** Inter 600, −0,045 em.
- I numeri tecnici usano sempre `font-variant-numeric: tabular-nums`.

Scala (dimensioni di macOS):

| Stile | Dimensione / peso | Uso |
|---|---|---|
| Title 2 | 17 px / 700, −0,015 em | Titolo dell'ispettore |
| Headline | 15 px / 600 | Titolo della barra laterale |
| Body | 13 px / 400–500 | Testo, controlli |
| Callout | 12 px / 500 | Etichette dei campi, tabelle, segmented |
| Caption | 11 px / 600, maiuscolo, +0,04 em | Intestazioni di sezione |
| Caption 2 | 9 px / 400 | Etichette delle tessere componenti |
| Valore grande | 22 px / 700, −0,02 em, menta | Portata e prevalenza nei Risultati |

---

## 4. Layout

```
┌───────────── toolbar 54 px (materiale traslucido) ─────────────┐
│ [s] tubesize  Nome progetto   [▸ ╱ ⟂ ✥] [∟] [⤢]    ↶ ↷ │ ⊕ ▭ ⇩ ⌂ │
├──────────┬──────────────────────────────────┬───────────────────┤
│Componenti│  Piani (pill)        Tubo nuovo ▾ │ [Prop|Prog|Ris|Dist]│
│ [Cerca]  │ ┌──────────────────────────────┐ │                   │
│ ▾ Centr. │ │                              │ │    Ispettore      │
│ ▢▢▢▢     │ │   Tavola (bianca, r 14)      │ │                   │
│ ▾ Valv.  │ │                              │ │                   │
│ ▢▢▢▢     │ └──────────────────────────────┘ │                   │
│ 236 px   │  suggerimento · scala · legenda  │      344 px       │
└──────────┴──────────────────────────────────┴───────────────────┘
```

- **Griglia di 4 pt.** Gli spazi tra gli elementi sono 4, 6, 8, 10, 12, 14 o 16 px.
- **Raggi:** 7 px per i controlli, 10 px per card e tessere, 14 px per la tavola, 16 px per le finestre di dialogo.
- **Sotto i 1100 px** la barra laterale passa a 216 px, l'ispettore a 300 px e la griglia dei componenti a 3 colonne.
- **Sotto i 900 px** le colonne si impilano. La barra dei componenti diventa una fascia alta al massimo 240 px.

---

## 5. Componenti

### Toolbar

- Il fondo è `rgba(20,11,15,.6)` con `backdrop-filter: saturate(180%) blur(20px)` e un separatore in basso.
- Gli strumenti di disegno (Seleziona, Tubo, Scala, Mano) formano un **controllo segmentato**. Lo strumento attivo ha fondo menta e icona prugna.
- Gli interruttori (Ortogonale) e le azioni (Adatta, Annulla, Ripeti, Nuovo, Apri, Salva, Esempio) sono **pulsanti icona** senza bordo, in `--mute`. Quando sono attivi hanno fondo menta al 16 % e icona menta.
- Le icone sono lineari, in stile SF Symbols: tratto 1,6 su 20×20, estremità e giunzioni tonde.

### Barra laterale dei componenti

- Il fondo è il materiale `--mat` con blur, con un campo di ricerca in cima.
- I componenti sono divisi in **gruppi richiudibili** (Centrale, Valvolame, Terminali, Rete). L'intestazione è in Caption maiuscolo `--faint` con una freccia di apertura.
- Ogni componente è una **tessera quadrata** di 42 px, con raggio 10, fondo menta al 6 % e bordo interno menta al 16 %. Contiene l'icona menta su 38 px.
- **Etichetta:** 9 px, breve (Sfera, 3 vie, Bilanc.), su una riga, con i puntini se troppo lunga.
- **Hover e focus:**
  - la tessera si ingrandisce a **1,2×** con un'animazione a molla di 0,22 s e prende un'ombra;
  - l'etichetta breve sparisce e al suo posto compare quella **completa e più grande**: 11,5 px / 600, prugna su pillola menta.
  - Sulle colonne laterali la pillola si allinea al bordo, così non esce dal pannello.
- **Selezionata:** fondo menta al 16 %, bordo menta di 1,5 px, etichetta menta in grassetto.

### Ispettore

- Le quattro schede (Proprietà, Progetto, Risultati, Distinta) formano un controllo segmentato. Il segmento attivo è bianco al 20 %, come i controlli segmentati di macOS.
- Le intestazioni di sezione sono in Caption maiuscolo `--faint`.
- I dati sono raccolti in card `--card` di raggio 10. I valori chiave sono in menta 22 px.
- Le tabelle hanno righe alterne al 2,5 % di bianco, separatori `--sep` e numeri allineati a destra.

### Tavola di disegno

- Ha fondo bianco, raggio 14, un'ombra ampia e morbida e un bordo di 1 px bianco al 6 %.
- Le etichette dei tubi riportano materiale e DN, portata e velocità. Le etichette degli stacchi riportano Δp cumulato. Sono su fondo bianco al 92 %, con raggio 5–6 e bordo prugna al 16 %.

### Finestre di dialogo

- Sono un foglio con il materiale `rgba(40,28,34,.92)`, blur 40 px, raggio 16 e un'ombra profonda.
- Si aprono con un'animazione *pop*, da scala 0,94 a 1 in 0,22 s.
- I pulsanti sono allineati a destra; l'azione primaria è menta.

### Pulsanti e campi

| Tipo | Aspetto |
|---|---|
| Pulsante normale | Fondo `--fill`, nessun bordo, raggio 7, altezza minima 30 px, peso 500 |
| Pulsante primario o attivo (`.on`) | Fondo menta, testo prugna |
| Campo | Fondo bianco al 6 %, bordo di 1 px bianco al 7 %, raggio 7 |

Il **focus** è un anello di 3 px di menta al 50 %, al posto del contorno del browser.

---

## 6. Simboli impiantistici

Tutti i simboli sono **monocromatici** e vengono disegnati dalla stessa funzione `icon()` con due temi:

| Tema | Tratto | Pieni | Tinte | Uso |
|---|---|---|---|---|
| `ICV` | `#140B0F` | `#256652` | `#E3FBF2` | Tavola bianca |
| `ICT` | `#3BFEBA` | `#3BFEBA` | menta al 20 % | Tessere scure |

- Il tratto è di 1,5 unità, con estremità e giunzioni tonde e rettangoli con raggio 2,5.
- I simboli seguono la convenzione UNI per le valvole (farfalla, sfera, ritegno), e la loro forma resta riconoscibile senza colore.
- I generatori sono pieni: la caldaia ha una fiamma, la PdC un ventilatore con la sigla.

---

## 7. Movimento

| Animazione | Valori |
|---|---|
| Curva a molla | `cubic-bezier(.3, 1.35, .5, 1)` per l'ingrandimento delle tessere, le etichette e le finestre di dialogo |
| Durate | 0,12 s per opacità, 0,15 s per colori, 0,2–0,22 s per scala |
| Pressione dei pulsanti | `scale(.97)` |

Con `prefers-reduced-motion` tutte le animazioni sono disattivate.

---

## 8. Accessibilità

- Ogni pulsante icona ha `aria-label` e `title` con la scorciatoia (V, T, H, O, F, ⌘Z).
- Il contenuto delle tessere è leggibile anche dal lettore di schermo, grazie all'etichetta completa in `aria-label`.
- Il contrasto del testo è sempre almeno 4,5 : 1 (vedi §2).
- La tastiera arriva a ogni controllo, e le tessere mostrano il focus come l'hover.
- Le informazioni non dipendono mai dal solo colore: la scala dei tubi usa anche lo spessore della linea, proporzionale al DN, e il circuito sfavorito usa anche un bordo più spesso.
