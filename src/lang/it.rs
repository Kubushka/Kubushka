//! Italian.

use crate::i18n::{Lang, Seed, Ui};

pub static LANG: Lang = Lang {
    code: "it",
    name: "Italiano",
    rtl: false,
    ui: Ui {
        write: "scrivi",
        draw: "disegna",
        lasso: "lazo",
        back: "indietro",
        find: "cerca",
        today: "oggi",
        overview: "mappa",
        home: "centra",
        save: "salva",
        attach: "allega",
        present: "presenta",
        help: "?",
        bold: "G",
        italic: "C",
        strike: "B",
        mark: "E",
        code: "codice",
        extract: "estrai",
        connect: "collega",
        bigger: "ingrandisci",
        smaller: "riduci",
        name: "nome",
        reference: "rif",
        delete: "elimina",
        copy: "copia",
        cut: "taglia",
        send_to: "invia a",
        sent_to: "inviato a {}",
        paste: "incolla",
        linked_from: "collegata da",
        in_other_books: "collegata da altri taccuini",
        book_elsewhere: "i collegamenti ad altri taccuini portano lì nel launcher e nell'app",
        no_such_book: "quel taccuino non è nella cartella",
        find_prompt: "cerca",
        name_prompt: "nome",
        new_note: "nuova nota «{}»",
        a_sketch: "uno schizzo",
        sketch_named: "schizzo «{}»",
        language: "lingua",
        loading: "caricamento…",
        unloadable: "non può essere visualizzato",
        open_here: "fai clic per aprirlo qui",
        open_tab: "fai clic per aprirlo in una nuova scheda",
        scripts_off: "script disattivati: fai clic per eseguirli",
        scripts_on: "script in esecuzione: fai clic per fermarli",
        sheet_tags_prompt: "etichette di questo foglio",
        sheet_name_prompt: "titolo di questo foglio",
        die_name_prompt: "nome di questo dado",
        connect_hint: "fai clic su ciò a cui deve rimandare — Esc annulla",
        not_on_sheet: "non è ancora su nessun foglio",
        no_such_name: "niente con questo nome",
        copied: "copiato",
        copied_ref: "{} copiato — incollalo in una nota qualsiasi",
        nowhere_back: "nessun posto in cui tornare",
        nothing_undo: "niente da annullare",
        nothing_redo: "niente da ripristinare",
        note_exists: "esiste già una nota con questo nome",
        nothing_to_link: "qui non c’è niente a cui collegarsi",
        connected: "collegato",
        self_link: "una cosa non può collegarsi a sé stessa",
        saved: "salvato — ora il file contiene sé stesso, e anche questo",
        not_saved: "non salvato",
        changed_elsewhere: "il file è cambiato da quando è stato aperto — scegli dove salvare questo",
        saved_elsewhere: "salvato altrove — {}",
        draft: "ripreso da dove avevi lasciato — non ancora salvato nel file",
        attached: "{} ora viaggia dentro il taccuino",
        too_big: "{} è troppo grande per viaggiare dentro il taccuino",
        relinked: "link che seguono il nuovo nome: {}",
        mentioned_in: "menzionata in",
        review: "ripassa",
        show_answer: "mostra",
        again: "ancora",
        hard: "difficile",
        good: "bene",
        easy: "facile",
        nothing_due: "nessuna scheda da ripassare",
        record: "registra",
        no_mic: "nessun microfono per registrare",
        history: "cronologia",
        restore: "ripristina",
        no_versions: "ancora nessuna versione precedente: ogni salvataggio ne conserva una",
        looking_back: "questa è una versione precedente: prima ripristinala o lasciala",
        merge: "unisci una copia",
        merged: "unito: {}",
        not_a_notebook: "quel file non è un taccuino",
        export_die: "esporta questo dado",
        the_die: "il dado",
        die_beneath: "il dado sotto",
        die_above: "il dado sopra",
        level_n: "livello {}",
        die_to_level: "sposta il dado al livello {}",
        go: "vai a",
        add: "aggiungi",
        view: "vista",
        file: "file",
        plugins: "plugin",
        help_me: "aiuto",
        new_die: "nuovo dado",
        move_to: "sposta",
        above: "sopra",
        beneath: "sotto",
        tree: "ad albero",
        rename: "rinomina",
        new_above: "nuovo dado sopra",
        new_beneath: "nuovo dado sotto",
        new_on_sheet: "nuovo dado sul foglio {}",
        move_up: "sposta su",
        move_down: "sposta giù",
        move_to_sheet: "sposta sul foglio {}",
        delete_sure: "elimina davvero, con tutto ciò che contiene ({})",
        print: "stampa la presentazione",
        original: "com'era all'inizio",
        lock: "chiudi a chiave",
        password: "password",
        password_again: "ancora una volta",
        wrong_password: "password errata",
        locked: "chiuso a chiave — d'ora in poi viene salvato cifrato",
        unlocked: "la chiave è tolta",
        no_lock: "qui non c'è cifratura: apri il taccuino dal disco, da localhost o via https",
        import_md: "importa Markdown",
        export_md: "esporta come Markdown",
        imported: "{} note importate",
        reader_copy: "copia per chi legge",
        read_only: "una copia per chi legge: resta com'è",
        dark_paper: "carta scura",
        light_paper: "carta chiara",
        share: "condividi",
        run_modules: "avvia i moduli",
        modules_wait: "{} pezzi di programma attendono il tuo permesso: ⋯",
        undo: "annulla",
        redo: "ripeti",
        sheet_n: "foglio {}",
        run_all: "tutti",
        run_one: "esegui",
        roll: "tira il dado",
        nothing_to_roll: "niente su cui tirare il dado",
        earlier: "prima",
        later: "dopo",
        play: "riproduci",
        pause: "pausa",
        hide_workings: "nascondi le spiegazioni",
        hide_threads: "nascondi i fili",
        show_threads: "mostra i fili",
        whole_screen: "schermo intero",
        whole_screen_off: "esci da schermo intero",
        show_workings: "mostra le spiegazioni",
        created: "creato",
        modified: "modificato",
        your_name: "il tuo nome",
        aria: "Kubushka: un taccuino su un dado",
        file_kind: "Taccuino Kubushka",
    },
    seed: Seed {
        home: "Kubushka",
        motto: "Motto",
        spiral: "spirale",
        scale: 0.94,
        kubushka: "# Kubushka
*un taccuino su un dado — e un quine*

Ogni faccia è un foglio di carta. **Fai clic dove vuoi e scrivi.** Il Markdown funziona, e così pure i [[Link]], i backlink e la transclusione. Scegli **disegna** qui sotto e il puntatore diventa una penna, con lo stesso inchiostro. Tutto ciò che c’è qui — queste parole, il dado, il programma che lo disegna — sta in un unico file, e **salva** riscrive quel file, sé stesso compreso.",
        turning: "## Girare e zoomare
- **Ctrl + trascinamento** gira il dado; lascia andare e la faccia successiva si assesta, dritta, a tutta finestra
- **Ctrl + frecce** passa alla faccia accanto
- **Ctrl + rotellina**, o un pizzico con le dita, entra nel dado che sta sotto il foglio — e ne esce
- **Alt + rotellina** è una lente per i caratteri piccoli; la rotellina da sola fa scorrere la vista
- al tocco: un dito sposta la vista, due girano e zoomano; un dito fermo afferra una nota, o dice il nome di uno strumento; un tocco avvicina i caratteri piccoli
- ciò che è stato scritto in una finestra più larga si vede intero in una stretta, e più piccolo
- **centra** rimette il foglio dritto; su un telefono mostra il foglio intero",
        wells: "## Un dado per foglio
Sotto il centro di ogni foglio sta un dado più piccolo, con sei fogli tutti suoi. Si vede solo entrando: **Ctrl + rotellina**, e ci sei sopra. Allontanati, e si scopre che anche questo dado sta sotto un foglio. E così via, in entrambe le direzioni. E **Pag ↓** porta a un dado *sotto* questo — grande quanto lui, sei fogli in più — e **Pag ↑** risale (con le dita: sotto **⋯**).",
        where_to: "## Dove andare
I puntini nell’angolo contano i fogli. [[Scrivere]] è sul due, [[Link]] sul tre, [[Disegnare]] sul quattro, [[Dadi nei dadi]] sul cinque, e il [[Colophon]] — con il codice sorgente del programma — sul sei. Fai clic su un nome, o sul filo che ne parte; **mappa** mostra tutti i dadi in una volta — e, con **3D**, nello spazio: trascina per ruotare, fai clic su un foglio o su un filo per volarci. Lì le etichette di un foglio sono scritte sul foglio. **C** porta al centro il dado sotto il puntatore, e lo spazio ruota poi intorno a esso. Il cerchio sopra un dado apre il suo menu: rinominarlo, spostarlo, eliminarlo.

![[Motto]]",
        writing: "# Scrivere
Fai clic sulla carta vuota e scrivi. Fai clic dentro una nota per modificarla: finché il cursore è al suo interno la marcatura resta visibile; quando ne esci, diventa testo composto. La piccola matita accanto a una nota fa lo stesso — anche dove un clic sulla nota seguirebbe un link o spunterebbe una casella.

- `# Titolo` dà il nome a una nota
- `**grassetto**` `*corsivo*` `~~barrato~~` `==evidenziato==`
- [ ] un’attività: fai clic sulla casella
- [x] fatta
  - **Tab** fa rientrare una riga, e prende forma una scaletta

Le lettere sono grandi come apparivano quando hai iniziato la nota. Avvicinati con lo zoom e scrivi in piccolo — nel margine di una parola, se ti va.",
        selecting: "## Selezionare
Trascina sulle parole per selezionarle. Un doppio clic prende la parola, un terzo clic l'intera nota. Oppure parti dalla carta vuota e lancia un **lazo** attorno a parole e inchiostro; lo strumento *lazo* lo fa ovunque, e così il tasto destro del mouse.

Compare una fila di strumenti. **G** *C* ~~B~~ ==E== `codice` fanno quello che dicono, **[[ ]]** trasforma le parole in un link, **collega** ti chiede di fare clic su ciò a cui devono rimandare, **estrai** le sposta in una nota tutta loro.

Su Android, tieni un dito fermo sulla carta vuota e lì comincia una nota. Un dito che resta su una nota la seleziona; un tocco sulla nota selezionata — o sulla sua matita — vi scrive. La nota si apre allora nel campo di testo del telefono stesso, abbastanza vicina da leggerla: le maniglie del telefono vi selezionano le parole e il suo menu taglia, copia e incolla. Un tocco accanto alla nota ne esce.

Trascina una nota, un’immagine o un disegno e si sposta. Nella nota in cui stai scrivendo, trascinare seleziona le parole; le due maniglie ai lati la spostano e ne regolano la larghezza. **Ctrl + Z** annulla. **Ctrl + C** copia ciò che è selezionato, **Ctrl + X** lo taglia e **Ctrl + V** lo posa dove si trova il puntatore, anche su un altro foglio. Le parole selezionate in una pagina web si possono trascinare sulla carta: diventano una nota.",
        media_hint: "Sulla carta si possono mettere anche immagini, suoni e filmati — vedi [[Immagini, suoni, filmati]], sul dado che sta sotto questo foglio.",
        styles: "## Stili
Un blocco delimitato da tre apici inversi, con `css` in apertura, è un foglio di stile per tutto il taccuino. Raggiunge le note tramite le loro etichette (`data-tag`), i loro titoli (`data-title`), oppure tutte quante (`.note`):

```css
[data-tag=\"Motto\"] {
  color: rgb(122, 35, 24);
  background: #f3dfbd;
  border-left: 4px solid #b5472f;
  border-radius: 4px;
  padding: 6px 10px;
}
```

Tutto ciò che CSS dice di un riquadro viene dipinto: sfumature a strati, bordi fatti di immagini, contorni, `::before` e `::after` — e una `animation` si muove. Anche la scrittura segue: il carattere, la grandezza, lo spazio tra lettere e righe, le ombre, dove stanno le righe.

Tutto ciò di cui è fatta una nota è, per il foglio di stile, l’elemento che una pagina web avrebbe in quel punto: un titolo è `h1`, `h2`, un paragrafo `p`, una voce di un elenco `li`, una citazione `blockquote`, una cella di una tabella `th` o `td`, le parole in grassetto e in corsivo `b` e `i`, un collegamento `a`, un’immagine `img` con la sua didascalia in `alt`. Così `h2 { color: red }` colora i titoli scritti con `##`, `li:nth-child(odd)` è una voce sì e una no, e `[data-tag=\"x\"] img { border-radius: 12px }` arrotonda le immagini nelle note con l’etichetta *x*. Vengono dipinti l’inchiostro, uno sfondo, un bordo, spazio all’interno, un’ombra, l’opacità e i filtri, il grassetto e il corsivo, le linee sotto le parole e attraverso. E ogni pezzo ha la grandezza detta, con lo spazio detto intorno: `font-size`, `margin`, `padding` e lo spessore di un bordo fanno parte dell’impaginazione della nota, e ciò che segue si sposta — `h2 { font-size: 30px; margin-top: 24px }`.

Un’etichetta stessa — una parola scritta con `#`, o l’etichetta di un foglio accanto ai suoi puntini — è `.tag`, e l’etichetta *x* è `.tag[data-name=\"x\"]`. Vengono dipinti il suo inchiostro, uno sfondo, un bordo, spazio all’interno e un’ombra, ed è scritta in grassetto o in corsivo:

```css
.tag[data-name=\"Motto\"] {
  color: #b5472f;
  font-weight: bold;
}
```",
        styled: "Questa nota porta l’etichetta #Motto — e il foglio di stile qui accanto la colora.",
        media: "## Immagini, suoni, filmati
`![una didascalia](indirizzo)` su una riga a sé mostra ciò che si trova all’indirizzo: un’immagine, un filmato, un suono, un PDF, una pagina web. Funzionano gli indirizzi del web, e anche i file che stanno accanto a questo. Oppure lascia cadere un file sulla carta — **allega** fa lo stesso — e viaggerà dentro il taccuino.

Un filmato su YouTube o Vimeo: il suo indirizzo in `![](…)`, oppure l’`<iframe …>` che il sito fornisce per l’incorporamento. E un blocco delimitato da tre apici inversi, con `html` in apertura, viene mostrato come una pagina viva.

Gli script di una pagina del genere restano disattivati finché non fai clic sulla sua intestazione. Tira il piccolo angolo di un’immagine, di un filmato o di una pagina per ridimensionarli; la dimensione viene scritta nella riga corrispondente: `![una didascalia|300](indirizzo)`.
![Kubushka](kubushka.svg)",
        keys: "## Tasti
Quando non stai scrivendo in nessuna nota — **Esc** ti fa uscire — ogni strumento ha il suo tasto: **W** scrivi, **D** disegna, **L** lazo, **B** indietro, **F** cerca, **T** oggi, **H** centra, **M** mappa, **P** presenta, **A** allega, **G** lingua, **#** le etichette del foglio. **Alt + W**, **D** o **L** cambia strumento anche mentre stai scrivendo.

**Ctrl + F** cerca: elenca ciò che trova e lo evidenzia sul foglio.",
        lists: "## Elenchi
`{{list: filtro}}` su una riga a sé elenca tutto ciò che il filtro lascia passare — una riga per ogni cosa, e ogni riga è un link. Ecco le attività aperte di questo taccuino:

{{list: is:todo}}

Un filtro è fatto di `#etichetta`, `[[Nome]]` (rimanda lì), una parola o `\"alcune parole\"` (le contiene), `sheet:here`, `die:here`, `sheet:#etichetta`, e `is:note`, `is:task`, `is:todo`, `is:done`, `is:sheet`, `is:drawing`. Uno spazio significa *e*, `|` significa *o*, `-` significa *non*, le parentesi raggruppano, `limit:5` tronca l’elenco. Senza `is:` un elenco contiene note — e i fogli che portano l’etichetta richiesta, o che sono stati iniziati o modificati quando, o da chi, esso chiede.",
        sheets: "## Fogli
Un foglio ha un titolo ed etichette proprie: fai clic sui puntini nel suo angolo, oppure premi **#** per le etichette. **Ctrl + F** trova un foglio dal suo titolo e dalle sue etichette: `#notte`, o più d’una insieme. Questo ha l’etichetta *notte*, e il foglio di stile qui sotto lo raggiunge come `.sheet`:

```css
.sheet[data-tag=\"notte\"] {
  background: #1b2238;
  color: #f1e6cd;
}
```

Le note che vi si trovano sono `.sheet[data-tag=\"notte\"] .note`. Gli elenchi trovano questi fogli con `is:sheet #notte`, e ciò che vi si trova con `sheet:#notte`.",
        sheet_ways: "## Indicare un foglio
Un foglio di stile trova un foglio dalle sue etichette, dal suo numero — i puntini, da 1 a 6 — e dal suo dado, e così le note che vi si trovano:",
        talks: "# Presentazioni
**P** — o *presenta* — fa del taccuino una presentazione: strumenti e fili si fanno da parte, e una diapositiva segue l’altra. **→** o **Spazio** va avanti, **←** torna indietro, **Esc** la chiude.

Con una nota in mano, i suoi link sono le diapositive, nell’ordine in cui sono scritti: il titolo di un foglio mostra il foglio intero, ogni altro link la nota a cui porta, e un elenco dà una diapositiva per ciascuna delle sue righe. Senza una nota in mano, i fogli del dado si susseguono, e dopo ogni foglio quelli del dado che porta.

Fai clic in questa nota, poi su *presenta*:",
        tables: "## Tabelle
Le righe che cominciano con `|` sono le righe di una tabella; la prima è l’intestazione. Un clic su una cella dell’intestazione ordina le righe secondo quella colonna. Una cella che dice `=sum`, `=avg`, `=count`, `=min` o `=max` mostra quel valore della sua colonna. I numeri si leggono come sono scritti, `3,20` o `3.20`; ciò che viene calcolato è scritto come questa lingua scrive i numeri.

| Cosa | Prezzo |
|---|---|
| pane | 3,20 |
| formaggio | 7,50 |
| vino | 12 |
| in tutto | =sum |",
        days: "## Giorni
`@2030-01-05` in un compito dice quando scade. `{{agenda}}` elenca i compiti aperti che hanno un giorno, giorno per giorno; `{{sum: …}}` somma l’ultimo numero di ciascuno.

- [ ] pagare l’affitto 950 @2030-01-05
- [ ] chiamare l’idraulico @2030-01-03

{{agenda}}

{{sum: is:todo sheet:here}}",
        templates: "## Modelli
Una nota con l’etichetta `#template/day` è ciò con cui comincia la nota di un giorno: **oggi** (**T**) la scrive nella nota nuova, con `{{title}}` e `{{date}}` già compilati. Scritta così — fuori da un blocco di codice:

```
# Piano del giorno #template/day
- [ ] 
## Appunti del {{title}}
```",
        cards: "## Schede
Una riga `domanda :: risposta` è una scheda. **ripassa** (**R**) chiede le schede in scadenza: **Invio** mostra la risposta, **1**–**4** dicono com’è andata — ancora, difficile, bene, facile — e la scheda torna dopo un tempo che cresce a ogni buona risposta.

Una scheda può occupare più righe e contenere tutto ciò che contiene una nota — un’immagine, un filmato, un suono, una formula. A una riga che finisce con `::` rispondono le righe che seguono, fino alla prossima riga vuota; e attorno a una riga che è soltanto `::`, le righe sopra chiedono e quelle sotto rispondono.

- kubushka :: un dado
- quine :: un programma che scrive sé stesso

i primi tre numeri primi ::
2
3
5",
        formulas: "## Formule e codice
Tra i segni del dollaro sta una formula, scritta come in TeX: `$a^2 + b^2 = c^2$` dentro una riga, `$$…$$` su una riga a sé. Un blocco di codice che dichiara il suo linguaggio viene colorato.",
        finding: "## Ritrovare
**cerca** (**F**), prima che si scriva qualcosa, propone le note fissate (★) e quelle visitate per ultime (↺); il pulsante **★** fissa le note selezionate. **↑ ↓** scorrono i risultati, **Invio** apre quello evidenziato. Lascia il puntatore su un link e la nota a cui porta si mostra accanto. Dove il nome della nota selezionata è detto senza link, **[[ ]]** ne fa uno. Cambia un titolo e i link che vi portano cambiano con lui.",
        pen: "## La penna
Con **disegna**, un vassoio offre sei colori e tre punte: la penna, un evidenziatore largo che lascia vedere la carta e una gomma che toglie le linee che tocca. Tieni ferma la penna per un attimo alla fine di una linea, e una linea storta diventa dritta, un cerchio storto tondo, un riquadro storto squadrato.",
        keeping: "## Conservare
Il pulsante **⋯** tiene ciò che serve più di rado. **cronologia** (**Y**) elenca ciò che il file conteneva a ogni salvataggio; un clic mostra una versione, **ripristina** la riprende — e **Ctrl + Z** lo annulla. **unisci una copia** accoglie una copia di questo taccuino modificata altrove, nota per nota. **esporta questo dado** scrive il dado in vista come un taccuino a sé. **stampa la presentazione** (**Ctrl + P**) stampa una diapositiva per pagina, e **registra** conserva ciò che si dice al microfono. **carta scura** rende scura la carta e chiaro l’inchiostro, **carta chiara** torna indietro; altrimenti la carta segue il dispositivo. Dove il browser può passare un file a un’altra app — soprattutto su un telefono — **condividi** consegna il taccuino, salvato com’è.",
        again_note: "## Ancora e ancora
Un giorno seguito da `+1w` ritorna, settimana dopo settimana; `+3d`, `+2w`, `+1m` e `+1y` contano in giorni, settimane, mesi e anni. Spunta un compito così e non sparisce: il suo giorno passa alla volta successiva, e la casella è di nuovo aperta.

- [ ] annaffiare le piante @2026-01-05+1w
- [ ] leggere il contatore @2026-01-01+1m",
        month: "## Il mese
`{{calendar}}` mostra questo mese: il giorno in cui qualcosa scade è evidenziato, oggi è in grassetto, e sotto sta, giorno per giorno, ciò che scade. `{{calendar: +1}}` è il mese prossimo, `{{calendar: 2030-01}}` un mese chiamato per nome. Un filtro lo restringe come in ogni elenco, e `is:note` lascia entrare le note che portano un giorno — un compleanno `@1815-12-10+1y` ritorna ogni anno.

{{calendar}}",
        charts: "## Grafici
`{{chart}}` sotto una tabella la disegna: la prima colonna dà il nome alle barre, e ogni colonna di numeri ne è una serie. `{{chart: line}}` traccia invece delle linee, e il nome di una colonna — `{{chart: Pioggia}}` — disegna quella colonna soltanto.

| Mese | Pioggia | Sole |
|---|---|---|
| marzo | 41 | 120 |
| aprile | 38 | 170 |
| maggio | 55 | 210 |
| giugno | 62 | 230 |

{{chart}}",
        matrices: "## Matrici e casi
Funziona anche ciò che TeX scrive tra `begin` e `end`: `pmatrix`, `bmatrix` e `vmatrix` dispongono i loro elementi in righe e colonne, `cases` distingue dei casi, e `aligned` mette le righe una sotto l’altra, allineate dove sta la `&`. Fai clic in questa nota per vedere com’è scritta.",
        arrows: "## Frecce che si tengono
Traccia una linea da una nota a un’altra e tieni ferma la penna alla fine: diventa una freccia che si tiene a entrambe. Sposta una delle note, e la freccia la segue; toglila, e la freccia se ne va con lei. Quella su questo foglio viene dalla nota sulla penna.",
        lock_note: "## La serratura
**⋯ → file → chiudi a chiave** chiede una password, due volte. Da allora il file viene scritto cifrato — le note, le loro versioni precedenti, i file che portano — e chiede la password quando lo si apre; anche la bozza che il browser conserva è sigillata. Una password vuota, due volte, toglie la serratura. Nessun altro custodisce la password: se la si dimentica, le note sono perdute. Il programma e il suo sorgente restano leggibili — non sono un segreto.",
        markdown: "## Markdown, andata e ritorno
**⋯ → aggiungi → importa Markdown** prende dei file Markdown — o un’intera cartella, compressa in zip — e fa di ciascuno una nota, su un dado tutto loro. Le immagini scelte con loro viaggiano insieme, e i link da file a file diventano link da nota a nota. **esporta come Markdown** scrive le note del dado in vista come file di questo tipo, riuniti in uno solo, con i file che mostrano. I disegni restano qui.",
        readers: "## Una copia per chi legge
**⋯ → file → copia per chi legge** scrive il dado in vista come un taccuino che si può leggere, girare, consultare e presentare, ma non modificare. È una cortesia, non una serratura: chi apre il file in un editor può comunque modificarlo.",
        together: "## Due computer
Un taccuino tenuto in una cartella condivisa o su un server può essere salvato altrove mentre è aperto qui. Di tanto in tanto guarda il suo file e accoglie ciò che l’altro ha salvato, nota per nota — appena si lascia la nota che si sta scrivendo. Se qui non c’era nulla di non salvato, il taccuino è allora ciò che è il file; altrimenti **salva** scrive le due cose insieme. Il programma di Kubushka, sul computer come sul telefono, può salvare da solo un attimo dopo che si smette di scrivere, se lo si imposta così: allora ciascuno dei due dispositivi segue l’altro da vicino. E ciò che non è ancora salvato non va perso con la finestra: il browser conserva una bozza, con i file aggiunti nel frattempo.",
        day_form: "Un giorno si scrive con l’anno davanti — `@2030-01-05` — allo stesso modo in ogni lingua; lasciata la nota, viene mostrato come lo scrive questa lingua, e lo si può anche digitare così.",
        mod_intro: "## Moduli e plugin
Un taccuino può portare con sé un programma proprio: JavaScript, scritto in un blocco di codice chiamato `module` o `plugin`. Un modulo fa cose che una nota può chiamare — macro, widget, filtri, ordinamenti, somme. Un plugin può anche agire: pulsanti sotto **⋯**, momenti di cui viene avvisato, vie per uscire dal taccuino e per entrarvi.",
        mod_room: "## Una stanza chiusa
Questi blocchi girano separati dalla pagina: senza rete, senza file, con nient’altro che ciò che viene loro passato. Ciò che arriva in un taccuino venuto da altrove non gira finché non lo permetti — **⋯**, **avvia i moduli**; ciò che scrivi qui tu stesso gira subito. `{{modules}}` elenca ogni blocco: ✓ gira, ◌ aspetta, ⚠ è fallito.",
        mod_macro: "## Macro
`kubushka.macro(name, fn)`: dove sta `{{name: …}}` si vede ciò che la funzione restituisce — Markdown, su una riga a sé o in mezzo a una riga.",
        mod_widget: "## Widget
`kubushka.widget(name, draw, click)` disegna. `draw(args, g)` fissa una dimensione e dipinge con `g.rect`, `g.line`, `g.circle`, `g.path` e `g.text`, nell’inchiostro del foglio. Ciò che `click(args, at)` restituisce viene scritto nella nota al posto dei vecchi argomenti — così un widget conserva ciò che mostra, e **Ctrl+Z** lo annulla. Fai clic sull’indicatore.",
        mod_filter: "## Filtri e ordinamenti
`kubushka.filter(name, fn)` crea una parola per gli elenchi: `name:…` lascia passare ciò a cui la funzione dice di sì. `kubushka.sorter(name, fn)` crea un ordine: `sort:name` ordina secondo ciò che la funzione restituisce. Entrambe ricevono una cosa, con `text`, `tags`, `kind` e `due`.",
        mod_calc: "## Somme proprie
`kubushka.calc(name, fn)` ricava un numero da ciò che un elenco trova: la funzione riceve l’ultimo numero di ciascun elemento, e `{{name: …}}` mostra ciò che restituisce, scritto come questa lingua scrive i numeri.",
        mod_command: "## Comandi
`kubushka.command(label, fn)` mette un pulsante sotto **⋯** — può farlo solo un blocco chiamato `plugin`. La funzione riceve la nota che si ha in mano e può cambiarla con `kubushka.change`, scriverne un’altra con `kubushka.add` o dire qualcosa con `kubushka.say`; **Ctrl+Z** lo annulla. Anche un widget può essere un pulsante: questo ordina l’elenco qui sotto.",
        mod_hook: "## Momenti
`kubushka.on(moment, fn)` fa sapere a un plugin che cosa succede: `open` quando il taccuino viene aperto; `leave` quando si lascia una nota dopo averci scritto — ciò che la funzione restituisce diventa allora il testo della nota —; `save` quando il taccuino è stato salvato. Con questo: scrivi `@today` o `@tomorrow` in un compito e lascia la nota.",
        mod_export: "## Vie d’uscita
`kubushka.exporter(label, how, fn)` mette una via d’uscita sotto **⋯**: la funzione riceve ciò che trova il filtro indicato in `how`, e ciò che restituisce viene salvato come file. Questa scrive i compiti aperti che hanno un giorno come file di calendario; portati in un calendario, arrivano con un promemoria.",
        mod_import: "## Vie d’ingresso
`kubushka.importer(label, how, fn)` mette una via d’ingresso sotto **⋯**: si sceglie un file, la funzione ne riceve il testo, e ogni testo che restituisce diventa una nota. Questa fa una tabella da un file di valori separati da virgole.",
        mod_iface: "## Interfacce
Ciò che un blocco fa, un altro può usarlo: `kubushka.provide(name, what)` offre funzioni sotto un nome, `kubushka.use(name)` le prende, in qualunque ordine stiano i blocchi. Così un modulo può essere lo strumento di altri.",
        mod_api: "## Che cosa può chiedere un blocco
`kubushka.notes(filter)` e `kubushka.tasks(filter)` danno ciò che un filtro trova, ogni cosa con `id`, `kind`, `text`, `tags`, `due` e `n`, il suo ultimo numero. `kubushka.today()`, `kubushka.lang` e `kubushka.night` dicono come stanno le cose; `kubushka.number(n)` e `kubushka.date(day)` scrivono come fa questa lingua. Un plugin può inoltre `kubushka.change(id, text)`, `kubushka.add(text)`, `kubushka.save(file, text)` e `kubushka.run(label)`. Una funzione che non ritorna viene fermata.",
        mod_sort: "Ordina elenco",
        mod_ics: "Compiti come calendario",
        mod_csv: "Tabella da un file",
        mirror_note: "## Parole per ogni lettore
Il foglio in vista c'è anche come testo semplice, sotto l'immagine: uno screen reader legge le note nel loro ordine, con titoli, elenchi, collegamenti e caselle da spuntare; la ricerca del browser trova ciò che è scritto, e la sua traduzione porta il foglio in un'altra lingua.",
        plain_note: "## Fuori dalla vista
**⋯ → vista → nascondi le spiegazioni** mette via il modo in cui il quaderno funziona: queste prime note, il suo sorgente, ogni nota con l'etichetta `#workings` e tutto ciò che sta su un foglio etichettato `workings`. Nulla va perso: resta nel file, e ciò che contiene di programma continua a girare. Un dado che non conteneva altro resta chiuso nel frattempo: non si entra, non si sovrascrive nulla. **⋯ → vista → mostra le spiegazioni** lo riporta, e così **?**.",
        chance_note: "## Il caso
**⋯ → vai a → tira il dado** (X) cade su una nota qualsiasi, ovunque si trovi. `{{roll: #tag}}` è un pulsante per una delle cose che un filtro trova, e `sort:random` mette un elenco in un altro ordine ogni giorno.

{{roll}}",
        board_note: "## Una lavagna
`{{board: todo doing done}}` mette in colonne ciò che porta queste etichette. « e » spostano una cosa nella colonna accanto; portata — dal puntatore, o da un dito che vi si è posato — va in qualsiasi colonna. La sua etichetta viene riscritta lì dove si trova.

- [ ] seminare #todo
- [ ] annaffiare #doing
- [x] raccogliere #done

{{board: todo doing done sheet:here}}",
        film_note: "## Le versioni come un film
Mentre si guarda una versione precedente (**⋯ → file → cronologia**), ‹ e › vanno indietro e avanti di una versione, ▶ le mostra una dopo l'altra, e sotto c'è un segno per ciascuna: toccane uno, o scorri lungo di essi. Il foglio resta dov'è, così si vede una nota com'era allora, e poi. **ripristina** riprende quella mostrata.",
        mod_block: "## Blocchi disegnati
`kubushka.block(name, draw, click)` dà un volto a un blocco recintato: ciò che sta fra i recinti è passato a `draw`, e ciò che `click` restituisce viene scritto lì al suo posto. Questo disegna righe di `#` e `.` come quadrati; un clic ne rovescia uno.",
        mod_leave: "## Il permesso, blocco per blocco
Il programma arrivato da altrove aspetta. Fino ad allora una nota mostra *⋯ → avvia i moduli* ovunque chiami un blocco del genere. **⋯ → avvia i moduli** elenca ciò che aspetta: un tocco su un blocco lo mostra, **esegui** lascia girare quello, **tutti** tutti. Per portare un modulo in un altro quaderno, scegli la sua nota e **⋯ → file → esporta come Markdown**; là, **⋯ → aggiungi → importa Markdown** lo posa sul foglio in vista, dove aspetta il permesso.",
        meta_note: "## Che cosa un foglio sa di sé\nOgni foglio ricorda quando è stato **creato** e quando è stato **modificato** l’ultima volta — e da chi, non appena hai detto chi sei. Fai clic sui puntini nell’angolo di un foglio, oppure premi **#**: sotto le sue etichette sta ciò che se ne sa, e lì viene chiesto **il tuo nome**. Il nome resta in questo browser; va sui fogli che modifichi e da nessun’altra parte.\n\nUna lista può chiedere tutto questo: `modified:today`, `modified:week`, `created:<2027-01-01`, `created:>=-30`, `creator:me`, `modifier:ada` — e `sort:modified` mette per primo ciò che è stato modificato per ultimo. `{{sheet}}` in una nota lo dice del foglio su cui si trova (un trattino finché non si sa nulla):\n\n{{sheet}}\n\nModificati questa settimana:\n{{list: is:sheet modified:week sort:modified limit:5}}",
        sheet_tag: "notte",
        links: "# Link
`[[Nome]]` porta alla nota il cui titolo è *Nome*. Se ancora non esiste, seguire il link la fa nascere. `[[Nome|altre parole]]` mostra altre parole, `#etichetta` è l’abbreviazione di `[[etichetta]]`, e `((b7))` indica un singolo blocco — **rif** copia un riferimento di questo tipo. Mentre scrivi un link, sotto il cursore vengono proposti i nomi a cui potrebbe portare: **↑ ↓** scelgono, **Invio** o **Tab** ne scrive uno, e così un clic o un tocco; **Esc** li manda via.

Ogni link è anche un **filo**, teso dalla parola alla sua nota — o che si avvia verso di essa, quando la nota è fuori vista. Fai clic su un filo per percorrerlo; **indietro** ti riporta al punto di partenza. Il quadrato con un filo, nell'angolo, nasconde tutti i fili e li mostra di nuovo. Su un telefono, il quadrato accanto prende tutto lo schermo.",
        backlinks: "## Backlink
Metti il cursore in una nota: le note che contengono un link *verso* di essa sono elencate nel suo angolo in alto a destra, ciascuna con la riga in cui si trova il link. Quasi tutto rimanda ad [[Kubushka]].",
        transclusion: "## Transclusione
`![[Nome]]` mostra la nota stessa, viva:
![[Motto]]",
        motto_note: "# Motto
*Alea iacta est* — il dado è tratto.",
        drawing: "# Disegnare
Scegli **disegna**: il puntatore è una penna. Con il mouse, i tratti lenti sono larghi e quelli veloci sottili; uno stilo traccia con la forza con cui premi.",
        sketches: "Lancia un lazo attorno a un po’ d’inchiostro e dagli un **nome**. Ora è una nota come tutte le altre: [[spirale]] vi conduce, e `![[spirale]]` la mostra —
![[spirale]]",
        inklink: "Anche i disegni si collegano: selezionane uno, **collega**, fai clic su una nota. La spirale porta al [[Motto]].",
        dice: "# Dadi nei dadi
Ogni foglio ha un dado sotto il suo centro. Si mostra quando ci si entra.",
        zoom_in: "Avvicinati con lo zoom — **Ctrl + rotellina**, o un pizzico con le dita — e ci entri direttamente. Porta una nota: [[Dentro]].",
        spin: "**Ctrl + trascinamento** gira il dado che si trova sotto il puntatore: quello su cui sei, o quello piccolo al centro finché si vede. Le sue facce si fermano sempre dritte.",
        zoom_out: "*Allontanati* con lo zoom, e anche questo dado sta sotto un foglio.",
        levels: "## Livelli
Il dado con cui un taccuino comincia è il **livello 0**: ogni passo verso l’interno conta uno in più, ogni passo verso l’esterno uno in meno. Il numero sta in una piccola cornice nell’angolo di ogni foglio. Premilo per vedere i sei fogli di questo dado, la mappa in **2D** e **3D** e i livelli lungo la via che attraversa quel foglio. Un dado si sposta nella mappa: il suo menu — **⋮**, o in 3D il cerchio sopra di lui — mostra in figure dove può andare: sopra un altro, sotto, sotto un foglio, un livello verso l’interno o l’esterno.",
        inside: "# Dentro
Sei su un dado che sta sotto un foglio del dado da cui provieni. Anche sotto i suoi sei fogli stanno dei dadi.

[[Dadi nei dadi|Torna fuori]] — oppure prosegui.",
        colophon: "# Colophon
Kubushka è un **quine**. Il file che hai aperto contiene un programma Rust compilato in WebAssembly, l’intero codice sorgente di quel programma, e le tue note. **salva** li riscrive tutti e tre; una copia che nessuno ha toccato si salva identica a sé stessa, byte per byte.

Il codice sorgente non è nascosto. È scritto a caratteri piccoli sui dadi che stanno sotto questo foglio: sei dadi sotto uno solo, un file per foglio. **Ctrl + rotellina** entra, **Alt + rotellina** è la lente d’ingrandimento. Oppure segui:
",
        made: "## Com’è fatto
`./build.sh` compila il crate in wasm ed esegue **weave**, un piccolo programma Rust che lega wasm, codice sorgente e note in un’unica pagina. Niente crate, niente framework: `std`, un canvas e inchiostro.",
    },
};
