//! Deutsch.

use crate::i18n::{Help, Lang, Seed, Ui};

pub static LANG: Lang = Lang {
    code: "de",
    name: "Deutsch",
    rtl: false,
    ui: Ui {
        write: "schreiben",
        draw: "zeichnen",
        lasso: "Lasso",
        back: "zurück",
        find: "suchen",
        today: "heute",
        overview: "Übersicht",
        home: "ausrichten",
        save: "speichern",
        attach: "anhängen",
        present: "vortragen",
        help: "?",
        bold: "F",
        italic: "K",
        strike: "D",
        mark: "M",
        code: "Code",
        extract: "auslagern",
        connect: "verbinden",
        bigger: "größer",
        smaller: "kleiner",
        name: "benennen",
        reference: "Ref",
        delete: "löschen",
        copy: "kopieren",
        cut: "ausschneiden",
        send_to: "senden an",
        sent_to: "gesendet an {}",
        paste: "einfügen",
        linked_from: "verwiesen von",
        in_other_books: "verwiesen aus anderen Notizbüchern",
        book_elsewhere: "Links in andere Notizbücher führen im Launcher und in der App dorthin",
        no_such_book: "dieses Notizbuch liegt nicht im Ordner",
        find_prompt: "suchen",
        name_prompt: "Name",
        new_note: "neue Notiz „{}“",
        a_sketch: "eine Zeichnung",
        sketch_named: "Zeichnung „{}“",
        language: "Sprache",
        loading: "lädt…",
        unloadable: "lässt sich nicht anzeigen",
        open_here: "klick, um es hier zu öffnen",
        open_tab: "klick, um es in einem neuen Tab zu öffnen",
        scripts_off: "Skripte sind aus: klick, um sie auszuführen",
        scripts_on: "Skripte laufen: klick, um sie anzuhalten",
        sheet_tags_prompt: "Schlagwörter dieses Blattes",
        sheet_name_prompt: "Titel dieses Blattes",
        die_name_prompt: "Name dieses Würfels",
        connect_hint: "klick auf das, worauf dies verweisen soll — Esc bricht ab",
        not_on_sheet: "das steht noch auf keinem Blatt",
        no_such_name: "nichts mit diesem Namen",
        copied: "kopiert",
        copied_ref: "{} kopiert — füge es in eine beliebige Notiz ein",
        nowhere_back: "kein Weg zurück",
        nothing_undo: "nichts rückgängig zu machen",
        nothing_redo: "nichts zu wiederholen",
        note_exists: "eine Notiz mit diesem Namen gibt es schon",
        nothing_to_link: "dort ist nichts, worauf man verweisen könnte",
        connected: "verbunden",
        self_link: "nichts kann auf sich selbst verweisen",
        saved: "gespeichert — die Datei enthält jetzt sich selbst, und dies",
        not_saved: "nicht gespeichert",
        changed_elsewhere: "die Datei wurde seit dem Öffnen geändert — wähle, wohin dies gespeichert wird",
        saved_elsewhere: "anderswo gespeichert — {}",
        draft: "dort weitergemacht, wo du aufgehört hast — noch nicht in der Datei gespeichert",
        attached: "{} reist jetzt im Notizbuch mit",
        too_big: "{} ist zu groß, um im Notizbuch mitzureisen",
        relinked: "Verweise, die dem neuen Namen folgen: {}",
        mentioned_in: "erwähnt in",
        review: "abfragen",
        show_answer: "zeigen",
        again: "nochmal",
        hard: "schwer",
        good: "gut",
        easy: "leicht",
        nothing_due: "keine Karten fällig",
        record: "aufnehmen",
        no_mic: "kein Mikrofon zum Aufnehmen",
        history: "Verlauf",
        restore: "wiederherstellen",
        no_versions: "noch keine früheren Fassungen: jedes Speichern bewahrt eine",
        looking_back: "dies ist eine frühere Fassung: erst wiederherstellen oder verlassen",
        merge: "Kopie zusammenführen",
        merged: "zusammengeführt: {}",
        not_a_notebook: "diese Datei ist kein Notizbuch",
        export_die: "diesen Würfel ausgeben",
        the_die: "der Würfel",
        die_beneath: "Würfel darunter",
        die_above: "Würfel darüber",
        level_n: "Ebene {}",
        die_to_level: "Würfel auf Ebene {} legen",
        go: "gehen zu",
        add: "hinzufügen",
        view: "Ansicht",
        file: "Datei",
        plugins: "Plugins",
        help_me: "Hilfe",
        die_into: "in den Würfel unter diesem Blatt",
        die_out: "aus diesem Würfel hinaus",
        new_die: "neuer Würfel",
        move_to: "verschieben",
        above: "darüber",
        beneath: "darunter",
        tree: "als Baum",
        rename: "umbenennen",
        new_above: "neuer Würfel darüber",
        new_beneath: "neuer Würfel darunter",
        new_on_sheet: "neuer Würfel auf Blatt {}",
        move_up: "nach oben",
        move_down: "nach unten",
        move_to_sheet: "auf Blatt {} legen",
        delete_sure: "wirklich löschen, mit allem darin ({})",
        print: "Vortrag drucken",
        original: "wie es zuerst war",
        lock: "abschließen",
        password: "Passwort",
        password_again: "noch einmal",
        wrong_password: "falsches Passwort",
        locked: "abgeschlossen — von nun an wird verschlüsselt gespeichert",
        unlocked: "das Schloss ist ab",
        no_lock: "hier gibt es keine Verschlüsselung: das Notizbuch von der Platte, von localhost oder über https öffnen",
        import_md: "Markdown aufnehmen",
        export_md: "als Markdown ausgeben",
        imported: "{} Notizen aufgenommen",
        reader_copy: "Kopie zum Lesen",
        read_only: "eine Kopie zum Lesen: sie bleibt, wie sie ist",
        dark_paper: "dunkles Papier",
        light_paper: "helles Papier",
        share: "teilen",
        run_modules: "Module laufen lassen",
        modules_wait: "{} Programmstücke warten auf deine Erlaubnis: ⋯",
        undo: "zurück",
        redo: "wieder",
        sheet_n: "Blatt {}",
        run_all: "alle",
        run_one: "ausführen",
        roll: "würfeln",
        nothing_to_roll: "nichts da, worum sich würfeln ließe",
        earlier: "früher",
        later: "später",
        play: "abspielen",
        pause: "anhalten",
        hide_workings: "Erklärungen ausblenden",
        hide_threads: "Fäden ausblenden",
        show_threads: "Fäden zeigen",
        whole_screen: "Vollbild",
        whole_screen_off: "Vollbild verlassen",
        show_workings: "Erklärungen einblenden",
        created: "angelegt",
        modified: "geändert",
        your_name: "dein Name",
        aria: "Kubushka: ein Notizbuch auf einem Würfel",
        file_kind: "Kubushka-Notizbuch",
    },
    help: Help {
        title: "Wie ein Notizbuch funktioniert",
        idea: "Die Idee",
        about: "Umherkommen",
        writing: "Schreiben",
        sheet: "Ein Blatt",
        sheet_is: "ist eine Seite. Schreib und zeichne darauf, wo du willst.",
        die: "Ein Würfel",
        die_is: "hat sechs Blätter, so wie ein Ordner Seiten hat.",
        under: "Ein Würfel unter einem Blatt",
        under_is: "liegt unter der Mitte jedes Blattes: ein Ordner im Ordner. So ist immer noch Platz.",
        beneath: "Ein Würfel unter einem Würfel",
        beneath_is: "ist so groß wie er und hat sechs weitere Blätter.",
        level: "Die Zahl in der Ecke",
        level_is: "ist die Ebene: wie viele Würfel tief du bist.",
        six: "ein anderes Blatt dieses Würfels",
        six_how: "drück auf die Zahl in der Ecke des Blattes",
        next: "das Blatt nebenan",
        next_m: "Strg + Pfeiltaste oder Strg + Ziehen",
        next_t: "zwei Finger gemeinsam über das Glas bewegen",
        wheel_in: "Strg + Mausrad nach vorn",
        into_t: "zwei Finger in der Mitte des Blattes spreizen, bis der Würfel das Fenster füllt",
        wheel_out: "Strg + Mausrad zurück",
        out_t: "zwei Finger auf einem ganzen Blatt zusammenziehen",
        small: "Kleingedrucktes",
        small_m: "Alt + Mausrad holt es heran, das Mausrad allein verschiebt",
        small_t: "zwei Finger spreizen; ein Finger verschiebt",
        new_note: "eine neue Notiz",
        new_m: "auf freies Papier klicken und schreiben",
        new_t: "auf freies Papier tippen und schreiben",
        new_a: "einen Finger auf freiem Papier ruhig halten",
        change: "eine Notiz ändern",
        change_m: "hineinklicken oder auf den kleinen Stift daneben",
        change_t: "darauf tippen oder auf den kleinen Stift daneben",
        change_a: "auf den kleinen Stift daneben tippen",
        shape: "Überschrift, Liste, Kästchen, fett",
        link: "ein Verweis auf eine andere Notiz",
        link_how: "[[ schreiben und einen Namen wählen",
        menu: "was sich mit einer Notiz tun lässt",
        menu_m: "die rechte Maustaste darauf",
        menu_t: "einen Finger darauf ruhen lassen",
        moving: "Notiz, Bild oder Tinte verschieben",
        moving_m: "ziehen",
        moving_t: "einen Finger darauf ruhen lassen, dann bewegen",
        several: "mehrere auswählen",
        several_m: "auf freiem Papier um sie herum ziehen",
        several_t: "das Lasso nehmen und um sie herum zeichnen",
        undo_m: "Strg + Z, so oft du willst",
        undo_t: "so oft du willst",
        rest_m: "Lass den Zeiger auf einer Schaltfläche ruhen, und sie sagt, was sie tut.",
        rest_t: "Halte einen Finger auf eine Schaltfläche, und sie sagt, was sie tut.",
        more: "mehr in den ersten Notizen",
        t_write: "auf freies Papier klicken und dort schreiben",
        t_draw: "der Zeiger ist eine Feder",
        t_lasso: "um Notizen und Tinte herum zeichnen und sie zusammen auswählen",
        t_back: "dorthin, wo du vorher warst",
        t_find: "Notizen und Blätter nach den Wörtern darin",
        t_today: "die Notiz von heute; gibt es keine, beginnt sie",
        t_home: "stellt das Blatt gerade und zeigt es ganz",
        t_map: "alle Würfel und ihre Blätter auf einen Blick",
        t_present: "ein Vortrag: ein Blatt nach dem anderen, ohne die Werkzeuge",
        t_review: "fragt die fälligen Karten ab – Zeilen wie Frage :: Antwort",
        t_attach: "legt ein Bild, einen Ton, einen Film oder eine Datei ins Notizbuch",
        t_save: "schreibt alles in die Datei des Notizbuchs",
        t_help: "wie ein Notizbuch funktioniert",
        t_level: "die sechs Blätter dieses Würfels und der Weg zu den anderen",
        t_threads: "die Linien vom Verweis zur Notiz",
        t_into: "der kleinere Würfel unter der Mitte dieses Blattes, mit sechs eigenen Blättern",
        t_out: "zurück auf das Blatt, unter dem dieser Würfel liegt",
        t_beneath: "ein Würfel, so groß wie dieser, mit sechs weiteren Blättern",
        t_above: "wieder hinauf zum Würfel über diesem",
        t_roll: "geht zu irgendeiner Notiz, wie der Zufall es will",
        t_room: "die Übersicht im Raum: dreh sie und flieg zu einem Blatt",
        t_tree: "die Übersicht als Liste von Namen, wie Ordner",
        t_record: "bewahrt als Notiz auf, was ins Mikrofon gesprochen wird",
        t_import_md: "macht aus jeder Markdown-Datei eine Notiz",
        t_workings: "nimmt die ersten Notizen und das Programm aus dem Blick; nichts geht verloren",
        t_share: "gibt das Notizbuch an eine andere App",
        t_history: "jedes Speichern bleibt erhalten: sieh dir ein früheres an oder hol es zurück",
        t_merge: "übernimmt, was in einer anderen Kopie dieses Notizbuchs geändert wurde",
        t_lock: "schreibt die Datei verschlüsselt und fragt nach einem Passwort",
        t_export_md: "die Notizen dieses Würfels als Markdown-Dateien",
        t_reader_copy: "ein Notizbuch, das man lesen, aber nicht ändern kann",
        t_export_die: "dieser Würfel als eigenes Notizbuch",
        t_print: "eine Folie je Seite",
        t_run_modules: "lässt die kleinen Programme dieses Notizbuchs laufen",
        t_extract: "verschiebt die Wörter in eine eigene Notiz",
        t_connect: "klick danach an, wohin das führen soll",
        t_name: "ein Name für diese Zeichnung, damit Verweise sie finden",
        t_reference: "kopiert einen Zeiger auf genau diese Stelle",
        t_send_to: "verschiebt es auf ein anderes Blatt",
        t_plugins: "was die kleinen Programme dieses Notizbuchs anbieten",
        t_die_menu: "umbenennen, verschieben, löschen oder daneben einen neuen anlegen",
    },
    seed: Seed {
        home: "Kubushka",
        motto: "Motto",
        spiral: "Spirale",
        scale: 0.93,
        kubushka: "# Kubushka
*ein Notizbuch auf einem Würfel*

Das hier ist ein Blatt Papier. **Klick auf eine freie Stelle und schreib** — auf Android hältst du einen Finger darauf. Mit **zeichnen** wird der Zeiger zur Feder, und **speichern** bewahrt alles in dieser einen Datei.

**?** zeigt, wie alles geht, mit der Maus oder mit den Fingern. Auf dem Telefon steht es unter **⋯**.",
        turning: "## Umherkommen
- **Ein anderes Blatt**: drück auf die Zahl in der Ecke und wähle. Oder **Strg + Pfeiltaste**; oder bewege zwei Finger gemeinsam.
- **In den Würfel unter einem Blatt**: **Strg + Mausrad** oder **I**; oder spreize zwei Finger in der Mitte des Blattes.
- **Wieder hinaus**: andersherum, oder **O**; oder zieh zwei Finger zusammen.
- **Ein Würfel unter diesem**, mit sechs weiteren Blättern: **Bild ↓**, und mit **Bild ↑** zurück.
- **Kleingedrucktes** holt **Alt + Mausrad** heran, oder zwei Finger. Das Mausrad allein, oder ein Finger, verschiebt die Ansicht.

Verirrt? **Übersicht** zeigt alles, was es gibt, **zurück** führt dorthin, wo du warst, **ausrichten** stellt das Blatt gerade.",
        wells: "## Wie es gebaut ist
- Ein **Blatt** ist eine Seite, so wie diese.
- Ein **Würfel** hat sechs Blätter, so wie ein Ordner Seiten hat.
- Unter der Mitte jedes Blattes liegt wieder ein Würfel: ein Ordner im Ordner. So ist immer noch Platz.
- Die Zahl in der Ecke ist die **Ebene**: wie viele Würfel tief du bist. Dieser Würfel ist Ebene 0.",
        where_to: "## Was du dir als Nächstes ansiehst
- [[Schreiben]]: Notizen, Listen, Auswählen und Verschieben
- [[Verweise]]: von Notiz zu Notiz — und Tabellen, Karten, Diagramme
- [[Zeichnen]]: die Feder
- [[Würfel in Würfeln]]: mehr Platz, und die Ebenen
- [[Kolophon]]: wie das alles gemacht ist; die Datei enthält ihren eigenen Quelltext",
        writing: "# Schreiben
Klick auf leeres Papier und schreib. Klick in eine Notiz, um sie zu ändern: Solange die Schreibmarke darin steht, sieht man die Auszeichnung; verlässt du sie, wird Satz daraus. Der kleine Stift neben einer Notiz tut dasselbe — auch dort, wo ein Klick in die Notiz selbst einem Verweis folgen oder ein Kästchen abhaken würde.

- `# Überschrift` gibt einer Notiz ihren Namen
- `**fett**` `*kursiv*` `~~gestrichen~~` `==markiert==`
- [ ] eine Aufgabe: klick auf das Kästchen
- [x] erledigt
  - **Tab** rückt eine Zeile ein, und eine Gliederung wächst

Die Buchstaben sind so groß, wie sie aussahen, als du die Notiz begonnen hast. Zoom hinein und du schreibst klein — an den Rand eines Wortes, wenn du magst.",
        selecting: "## Auswählen und Verschieben
- **Wörter**: zieh darüber. Ein zweiter Klick nimmt das Wort, ein dritter die ganze Notiz.
- **Eine Notiz**: die rechte Maustaste, oder ein Finger, der darauf ruht.
- **Mehrere**: zieh auf leerem Papier um sie herum, oder nimm das **Lasso**.
- **Verschieben**: zieh eine Notiz, ein Bild, eine Zeichnung. Solange du in einer Notiz schreibst, bewegen die zwei Griffe an ihren Seiten sie und stellen ihre Breite ein.
- **Mitnehmen**: **Strg + C** kopiert, **Strg + X** schneidet aus, **Strg + V** legt ab, auch auf einem anderen Blatt. Auf einer Webseite markierte Wörter lassen sich aufs Papier ziehen.
- **Zurücknehmen**: **Strg + Z**.

Was ausgewählt ist, hat eine Reihe Werkzeuge: **[[ ]]** macht aus den Wörtern einen Verweis, **verbinden** fragt, wohin sie führen sollen, **auslagern** verschiebt sie in eine eigene Notiz, **senden an** bringt eine Notiz auf ein anderes Blatt.

Auf Android hältst du einen Finger auf leeres Papier, und dort beginnt eine Notiz. Ein Tippen auf eine ausgewählte Notiz, oder auf ihren Stift, schreibt darin — im Textfeld des Telefons, mit dem Menü des Telefons. Ein Tippen daneben verlässt die Notiz.",
        media_hint: "Auch Bilder, Ton und Film lassen sich aufs Papier bringen — siehe [[Bilder, Ton, Film]], auf dem Würfel unter diesem Blatt.",
        styles: "## Stile
Ein Block zwischen drei Backticks mit `css` ist ein Stylesheet für das ganze Notizbuch. Es erreicht Notizen über ihre Schlagwörter (`data-tag`), ihre Überschriften (`data-title`) oder alle zugleich (`.note`):

```css
[data-tag=\"Motto\"] {
  color: rgb(122, 35, 24);
  background: #f3dfbd;
  border-left: 4px solid #b5472f;
  border-radius: 4px;
  padding: 6px 10px;
}
```

Was CSS über einen Kasten sagt, wird gemalt: Verläufe in Schichten, Ränder aus Bildern, Umrisse, `::before` und `::after` — und eine `animation` läuft. Auch die Schrift folgt: ihre Art, ihre Größe, der Raum zwischen Buchstaben und Zeilen, Schatten, wo die Zeilen stehen.

Alles, woraus eine Notiz besteht, ist für das Stylesheet das Element, das eine Webseite dort hätte: eine Überschrift ist `h1`, `h2`, ein Absatz `p`, ein Eintrag einer Liste `li`, ein Zitat `blockquote`, eine Zelle einer Tabelle `th` oder `td`, fette und schräge Wörter `b` und `i`, ein Link `a`, ein Bild `img` mit seiner Unterschrift in `alt`. So färbt `h2 { color: red }` die Überschriften, die mit `##` geschrieben sind, `li:nth-child(odd)` ist jeder zweite Eintrag, und `[data-tag=\"x\"] img { border-radius: 12px }` rundet die Bilder in Notizen mit dem Schlagwort *x*. Gemalt werden Tinte, Grund, Rand, Platz innen, Schatten, Deckkraft und Filter, fett und schräg, Linien unter und durch die Wörter. Und ein Stück ist so groß wie gesagt, mit dem Platz darum, der gesagt ist: `font-size`, `margin`, `padding` und die Breite eines Rands gehören dazu, wie die Notiz gesetzt wird, und was folgt, rückt weiter — `h2 { font-size: 30px; margin-top: 24px }`.

Ein Schlagwort selbst — ein Wort, das mit `#` geschrieben ist, oder ein Schlagwort eines Blattes neben seinen Augen — ist `.tag`, und das Schlagwort *x* ist `.tag[data-name=\"x\"]`. Gemalt werden seine Tinte, ein Grund, ein Rand, Platz innen und ein Schatten, und es wird fett oder schräg geschrieben:

```css
.tag[data-name=\"Motto\"] {
  color: #b5472f;
  font-weight: bold;
}
```",
        styled: "Diese Notiz trägt das Schlagwort #Motto — und das Stylesheet nebenan färbt sie ein.",
        media: "## Bilder, Ton, Film
`![eine Bildunterschrift](Adresse)` in einer eigenen Zeile zeigt, was an der Adresse liegt: ein Bild, einen Film, einen Ton, ein PDF, eine Webseite. Adressen im Netz funktionieren, ebenso Dateien neben dieser hier. Oder lass eine Datei aufs Papier fallen — **anhängen** tut dasselbe —, und sie reist im Notizbuch mit.

Ein Film auf YouTube oder Vimeo: seine Adresse in `![](…)` oder das `<iframe …>`, das die Seite zum Einbetten anbietet. Und ein Block zwischen drei Backticks mit `html` wird als lebendige Seite gezeigt.

Skripte in so einer Seite bleiben aus, bis du auf ihren Kopf klickst. Zieh an der kleinen Ecke eines Bildes, eines Films oder einer Seite, um die Größe zu ändern; sie wird in die Zeile geschrieben: `![eine Beschriftung|300](Adresse)`.
![Kubushka](kubushka.svg)",
        keys: "## Tasten
Solange in keiner Notiz geschrieben wird — **Esc** verlässt sie — hat jedes Werkzeug seine Taste: **W** schreiben, **D** zeichnen, **L** Lasso, **B** zurück, **F** suchen, **T** heute, **H** ausrichten, **M** Übersicht, **P** vortragen, **A** anhängen, **G** Sprache, **#** die Schlagwörter des Blattes. **Alt + W**, **D** oder **L** wechselt das Werkzeug auch mitten im Schreiben.

**Strg + F** sucht: es listet auf, was es findet, und markiert es auf dem Blatt.",
        lists: "## Listen
`{{list: Filter}}` in einer eigenen Zeile listet alles auf, was der Filter durchlässt — je eine Zeile, jede Zeile ein Verweis. Hier die offenen Aufgaben dieses Notizbuchs:

{{list: is:todo}}

Ein Filter besteht aus `#Schlagwort`, `[[Name]]` (verweist dorthin), einem Wort oder `\"mehreren Wörtern\"` (enthält sie), `sheet:here`, `die:here`, `sheet:#Schlagwort` und `is:note`, `is:task`, `is:todo`, `is:done`, `is:sheet`, `is:drawing`. Ein Leerzeichen heißt *und*, `|` heißt *oder*, `-` heißt *nicht*, Klammern fassen zusammen, `limit:5` kürzt die Liste. Ohne `is:` enthält eine Liste Notizen — und die Blätter, die das gefragte Schlagwort tragen oder dann, oder von dem, begonnen oder geändert wurden, wonach sie fragt.",
        sheets: "## Blätter
Ein Blatt hat einen eigenen Titel und eigene Schlagwörter: klick auf die Augen in seiner Ecke, oder drück **#** für die Schlagwörter. **Strg + F** findet ein Blatt über seinen Titel und über seine Schlagwörter: `#nacht`, oder mehrere auf einmal. Dieses hier trägt *nacht*, und das Stylesheet darunter erreicht es als `.sheet`:

```css
.sheet[data-tag=\"nacht\"] {
  background: #1b2238;
  color: #f1e6cd;
}
```

Die Notizen darauf sind `.sheet[data-tag=\"nacht\"] .note`. Listen finden solche Blätter mit `is:sheet #nacht` und was auf ihnen liegt mit `sheet:#nacht`.",
        sheet_ways: "## Blätter ansprechen
Ein Stylesheet findet ein Blatt über seine Schlagwörter, über seine Nummer — die Augen, 1 bis 6 — und über seinen Würfel, und ebenso die Notizen, die darauf liegen:",
        talks: "# Vorträge
**P** — oder *vortragen* — macht aus dem Notizbuch einen Vortrag: Werkzeuge und Fäden treten zur Seite, und ein Bild folgt auf das andere. **→** oder die **Leertaste** geht weiter, **←** zurück, **Esc** beendet ihn.

Ist eine Notiz zur Hand, sind ihre Verweise die Bilder, in der Reihenfolge, in der sie dastehen: die Überschrift eines Blattes zeigt das ganze Blatt, jeder andere Verweis die Notiz, zu der er führt, und eine Liste gibt ein Bild für jede ihrer Zeilen. Ohne Notiz zur Hand folgen die Blätter des Würfels aufeinander, und nach jedem Blatt die des Würfels, der auf ihm liegt.

Klick in diese Notiz, dann auf *vortragen*:",
        tables: "## Tabellen
Zeilen, die mit `|` beginnen, sind die Zeilen einer Tabelle, die erste ist ihr Kopf. Ein Klick auf eine Zelle des Kopfs ordnet die Zeilen nach dieser Spalte. Eine Zelle mit `=sum`, `=avg`, `=count`, `=min` oder `=max` zeigt das von ihrer Spalte. Zahlen werden gelesen, wie sie geschrieben sind, `3,20` oder `3.20`; was ausgerechnet wird, steht so da, wie diese Sprache Zahlen schreibt.

| Ding | Preis |
|---|---|
| Brot | 3,20 |
| Käse | 7,50 |
| Wein | 12 |
| zusammen | =sum |",
        days: "## Tage
`@2030-01-05` in einer Aufgabe sagt, wann sie fällig ist. `{{agenda}}` zählt die offenen Aufgaben auf, die einen Tag haben, Tag für Tag; `{{sum: …}}` zählt die letzte Zahl einer jeden zusammen.

- [ ] Miete zahlen 950 @2030-01-05
- [ ] Klempner anrufen @2030-01-03

{{agenda}}

{{sum: is:todo sheet:here}}",
        templates: "## Vorlagen
Mit einer Notiz, die `#template/day` trägt, beginnt die Notiz eines Tages: **heute** (**T**) schreibt sie in die neue Notiz, `{{title}}` und `{{date}}` werden ausgefüllt. So geschrieben — außerhalb eines Codeblocks:

```
# Tagesplan #template/day
- [ ] 
## Notizen zum {{title}}
```",
        cards: "## Karten
Eine Zeile `Frage :: Antwort` ist eine Karte. **abfragen** (**R**) fragt die Karten ab, die fällig sind: **Enter** zeigt die Antwort, **1** bis **4** sagen, wie es ging — nochmal, schwer, gut, leicht —, und die Karte kommt nach einer Zeit wieder, die mit jeder guten Antwort wächst.

Eine Karte kann über mehrere Zeilen gehen und alles enthalten, was eine Notiz enthält — ein Bild, einen Film, einen Ton, eine Formel. Auf eine Zeile, die mit `::` endet, antworten die Zeilen darunter, bis zur nächsten leeren Zeile; und um eine Zeile, die nur aus `::` besteht, fragen die Zeilen darüber und antworten die Zeilen darunter.

- kubushka :: ein Würfel
- quine :: ein Programm, das sich selbst ausgibt

die ersten drei Primzahlen ::
2
3
5",
        formulas: "## Formeln und Code
Zwischen Dollarzeichen steht eine Formel, geschrieben wie in TeX: `$a^2 + b^2 = c^2$` in einer Zeile, `$$…$$` auf einer Zeile für sich. Ein Codeblock, der seine Sprache nennt, wird eingefärbt.",
        finding: "## Wiederfinden
**suchen** (**F**) bietet, bevor etwas getippt ist, die angehefteten Notizen an (★) und die zuletzt besuchten (↺); der Knopf **★** heftet die ausgewählten Notizen an. **↑ ↓** gehen durch die Funde, **Enter** öffnet den markierten. Ruht der Zeiger auf einem Verweis, zeigt sich daneben die Notiz, zu der er führt. Wo der Name der ausgewählten Notiz ohne Verweis steht, macht **[[ ]]** einen daraus. Ändere eine Überschrift, und die Verweise auf sie ändern sich mit.",
        pen: "## Der Stift
Bei **zeichnen** hält eine Ablage sechs Farben und drei Spitzen bereit: den Stift, einen breiten Marker, durch den das Papier scheint, und einen Radierer, der die Linien wegnimmt, die er berührt. Halte den Stift am Ende einer Linie einen Augenblick still, und eine krumme Linie wird gerade, ein krummer Kreis rund, ein krummes Viereck eckig.",
        keeping: "## Aufbewahren
Der Knopf **⋯** hält bereit, was seltener gebraucht wird. **Verlauf** (**Y**) zählt auf, was die Datei bei jedem Speichern enthielt; ein Klick zeigt eine Fassung, **wiederherstellen** holt sie zurück — und **Strg + Z** nimmt das wieder zurück. **Kopie zusammenführen** nimmt eine Kopie dieses Notizbuchs auf, die anderswo geändert wurde, Notiz für Notiz. **diesen Würfel ausgeben** schreibt den Würfel im Blick als eigenes Notizbuch. **Vortrag drucken** (**Strg + P**) druckt jede Folie auf eine Seite, und **aufnehmen** behält, was ins Mikrofon gesprochen wird. **dunkles Papier** macht das Papier dunkel und die Tinte hell, **helles Papier** dreht es zurück; ohne das richtet sich das Papier nach dem Gerät. Wo der Browser eine Datei an eine andere App weitergeben kann — meist auf dem Telefon —, reicht **teilen** das Notizbuch weiter, gespeichert, wie es ist.",
        again_note: "## Immer wieder
Ein Tag, auf den `+1w` folgt, kommt wieder, Woche für Woche; `+3d`, `+2w`, `+1m` und `+1y` zählen in Tagen, Wochen, Monaten und Jahren. Hake eine solche Aufgabe ab, und sie ist nicht fort: Der Tag rückt auf das nächste Mal, und das Kästchen ist wieder offen.

- [ ] Blumen gießen @2026-01-05+1w
- [ ] Zähler ablesen @2026-01-01+1m",
        month: "## Der Monat
`{{calendar}}` zeigt diesen Monat: Ein Tag, an dem etwas fällig ist, ist markiert, der heutige steht fett, und darunter steht Tag für Tag, was fällig ist. `{{calendar: +1}}` ist der nächste Monat, `{{calendar: 2030-01}}` ein Monat beim Namen. Ein Filter engt ein wie bei jeder Liste, und `is:note` lässt die Notizen herein, die einen Tag tragen — ein Geburtstag `@1815-12-10+1y` kommt jedes Jahr wieder.

{{calendar}}",
        charts: "## Diagramme
`{{chart}}` unter einer Tabelle zeichnet sie: Die erste Spalte benennt die Balken, und jede Spalte mit Zahlen ist eine Reihe davon. `{{chart: line}}` zeichnet stattdessen Linien, und der Name einer Spalte — `{{chart: Regen}}` — zeichnet diese Spalte allein.

| Monat | Regen | Sonne |
|---|---|---|
| März | 41 | 120 |
| April | 38 | 170 |
| Mai | 55 | 210 |
| Juni | 62 | 230 |

{{chart}}",
        matrices: "## Matrizen und Fälle
Auch was TeX zwischen `begin` und `end` schreibt, geht: `pmatrix`, `bmatrix` und `vmatrix` setzen ihre Einträge in Zeilen und Spalten, `cases` unterscheidet Fälle, und `aligned` setzt Zeilen untereinander, ausgerichtet dort, wo das `&` steht. Klick in diese Notiz, um zu sehen, wie es geschrieben ist.",
        arrows: "## Pfeile, die festhalten
Zieh eine Linie von einer Notiz zu einer anderen und halte den Stift an ihrem Ende still: Sie wird ein Pfeil, der sich an beiden festhält. Verschiebe eine der Notizen, und der Pfeil kommt mit; nimm eine weg, und der Pfeil geht mit ihr. Der auf diesem Blatt kommt von der Notiz über den Stift.",
        lock_note: "## Das Schloss
**⋯ → Datei → abschließen** fragt zweimal nach einem Passwort. Von da an wird die Datei verschlüsselt geschrieben — die Notizen, ihre früheren Fassungen, die Dateien, die sie tragen — und fragt beim Öffnen nach dem Passwort; auch der Entwurf, den der Browser aufhebt, ist versiegelt. Zweimal ein leeres Passwort nimmt das Schloss wieder ab. Niemand sonst bewahrt das Passwort auf: Ist es vergessen, sind die Notizen verloren. Das Programm und sein Quelltext bleiben lesbar — sie sind kein Geheimnis.",
        markdown: "## Markdown, hinein und hinaus
**⋯ → hinzufügen → Markdown aufnehmen** nimmt Markdown-Dateien — oder einen ganzen Ordner davon, als Zip gepackt — und macht aus jeder eine Notiz, auf einem eigenen Würfel. Die Bilder, die mit ausgewählt werden, reisen mit, und Verweise von Datei zu Datei werden Verweise von Notiz zu Notiz. **als Markdown ausgeben** schreibt die Notizen des Würfels im Blick wieder als solche Dateien, in eine gepackt, samt den Dateien, die sie zeigen. Zeichnungen bleiben zurück.",
        readers: "## Eine Kopie zum Lesen
**⋯ → Datei → Kopie zum Lesen** schreibt den Würfel im Blick als Notizbuch, das sich lesen, drehen, durchsuchen und vortragen lässt, aber nicht ändern. Das ist eine Höflichkeit, kein Schloss: Wer die Datei in einem Editor öffnet, kann sie trotzdem ändern.",
        together: "## Zwei Rechner
Ein Notizbuch in einem geteilten Ordner oder auf einem Server kann anderswo gespeichert werden, während es hier offen liegt. Es sieht von Zeit zu Zeit nach seiner Datei und nimmt auf, was der andere gespeichert hat, Notiz für Notiz — sobald die Notiz verlassen ist, an der gerade geschrieben wird. War hier nichts ungespeichert, ist das Notizbuch dann, was die Datei ist; sonst schreibt **speichern** beides zusammen. Kubushkas eigenes Programm, auf dem Rechner wie auf dem Telefon, kann von selbst speichern, kurz nachdem das Schreiben aufhört, wenn man es so einstellt: Dann folgt von zwei Geräten jedes dem anderen dicht. Und was noch nicht gespeichert ist, geht mit dem Fenster nicht verloren: Der Browser hebt einen Entwurf auf, samt den Dateien, die seither hineingelegt wurden.",
        day_form: "Ein Tag wird mit dem Jahr voran geschrieben — `@2030-01-05` —, in jeder Sprache gleich; ist die Notiz verlassen, wird er so gezeigt, wie diese Sprache ihn schreibt, und so darf er auch getippt werden.",
        mod_intro: "## Module und Plugins
Ein Notizbuch kann eigenes Programm mitführen: JavaScript, geschrieben in einem Codeblock namens `module` oder `plugin`. Ein Modul macht Dinge, die eine Notiz rufen kann — Makros, Widgets, Filter, Sortierungen, Summen. Ein Plugin kann außerdem handeln: Knöpfe unter **⋯**, Augenblicke, von denen es erfährt, Wege aus dem Notizbuch hinaus und hinein.",
        mod_room: "## Ein geschlossener Raum
Diese Blöcke laufen abgeschirmt von der Seite: ohne Netz, ohne Dateien, mit nichts als dem, was ihnen gereicht wird. Was in einem Notizbuch von anderswo kommt, läuft erst, wenn du es erlaubst — **⋯**, **Module laufen lassen**; was du hier selbst schreibst, läuft sofort. `{{modules}}` zählt jeden Block auf: ✓ er läuft, ◌ er wartet, ⚠ er ist gescheitert.",
        mod_macro: "## Makros
`kubushka.macro(name, fn)`: Wo `{{name: …}}` steht, wird gezeigt, was die Funktion zurückgibt — Markdown, in einer eigenen Zeile oder mitten in einer.",
        mod_widget: "## Widgets
`kubushka.widget(name, draw, click)` zeichnet. `draw(args, g)` legt eine Größe fest und malt mit `g.rect`, `g.line`, `g.circle`, `g.path` und `g.text`, in der Tinte des Blatts. Was `click(args, at)` zurückgibt, wird anstelle der alten Angaben in die Notiz geschrieben — so behält ein Widget, was es zeigt, und **Strg+Z** nimmt es zurück. Klick auf den Balken.",
        mod_filter: "## Filter und Sortierungen
`kubushka.filter(name, fn)` macht ein Wort für Listen: `name:…` lässt durch, wozu die Funktion ja sagt. `kubushka.sorter(name, fn)` macht eine Reihenfolge: `sort:name` ordnet nach dem, was die Funktion zurückgibt. Beide bekommen ein Ding gereicht, mit `text`, `tags`, `kind` und `due`.",
        mod_calc: "## Eigene Summen
`kubushka.calc(name, fn)` macht aus dem, was eine Liste findet, eine Zahl: Die Funktion bekommt von jedem die letzte Zahl, und `{{name: …}}` zeigt, was sie zurückgibt — so geschrieben, wie diese Sprache Zahlen schreibt.",
        mod_command: "## Befehle
`kubushka.command(label, fn)` legt einen Knopf unter **⋯** — das darf nur ein Block namens `plugin`. Die Funktion bekommt die Notiz, die gerade in der Hand ist, und kann sie mit `kubushka.change` ändern, mit `kubushka.add` eine weitere schreiben oder mit `kubushka.say` etwas melden; **Strg+Z** nimmt es zurück. Auch ein Widget kann ein Knopf sein: Dieser sortiert die Liste darunter.",
        mod_hook: "## Augenblicke
`kubushka.on(moment, fn)` lässt ein Plugin erfahren, was geschieht: `open`, wenn das Notizbuch geöffnet wird; `leave`, wenn eine Notiz nach dem Schreiben verlassen wird — was die Funktion zurückgibt, ist dann der Text der Notiz —; `save`, wenn das Notizbuch gespeichert wurde. Mit diesem hier: `@today` oder `@tomorrow` in eine Aufgabe schreiben und die Notiz verlassen.",
        mod_export: "## Wege hinaus
`kubushka.exporter(label, how, fn)` legt einen Weg hinaus unter **⋯**: Die Funktion bekommt, was der Filter in `how` findet, und was sie zurückgibt, wird als Datei gespeichert. Dieser schreibt die offenen Aufgaben, die einen Tag haben, als Kalenderdatei; in einen Kalender geholt, bringen sie eine Erinnerung mit.",
        mod_import: "## Wege hinein
`kubushka.importer(label, how, fn)` legt einen Weg hinein unter **⋯**: Eine Datei wird gewählt, die Funktion bekommt ihren Text, und jeder Text, den sie zurückgibt, wird eine Notiz. Dieser macht aus einer Datei mit kommagetrennten Werten eine Tabelle.",
        mod_iface: "## Schnittstellen
Was ein Block macht, kann ein anderer benutzen: `kubushka.provide(name, what)` bietet Funktionen unter einem Namen an, `kubushka.use(name)` holt sie — gleich, in welcher Reihenfolge die Blöcke stehen. So kann ein Modul das Werkzeug anderer sein.",
        mod_api: "## Was ein Block erfragen kann
`kubushka.notes(filter)` und `kubushka.tasks(filter)` geben, was ein Filter findet, jedes mit `id`, `kind`, `text`, `tags`, `due` und `n`, seiner letzten Zahl. `kubushka.today()`, `kubushka.lang` und `kubushka.night` sagen, wie es steht; `kubushka.number(n)` und `kubushka.date(day)` schreiben so, wie diese Sprache es tut. Ein Plugin darf außerdem `kubushka.change(id, text)`, `kubushka.add(text)`, `kubushka.save(file, text)` und `kubushka.run(label)`. Eine Funktion, die nicht zurückkommt, wird angehalten.",
        mod_sort: "Liste sortieren",
        mod_ics: "Aufgaben als Kalender",
        mod_csv: "Tabelle aus Datei",
        mirror_note: "## Worte für alle, die lesen
Das Blatt im Blick liegt auch als schlichter Text unter dem Bild: Ein Bildschirmleser liest die Notizen der Reihe nach, mit Überschriften, Listen, Verweisen und Kästchen zum Abhaken; die Suche des Browsers findet, was geschrieben steht, und seine Übersetzung überträgt das Blatt in eine andere Sprache.",
        plain_note: "## Aus dem Blick
**⋯ → Ansicht → Erklärungen ausblenden** räumt weg, wie das Notizbuch funktioniert: diese ersten Notizen, seinen Quelltext, jede Notiz mit dem Schlagwort `#workings` und alles auf einem Blatt mit dem Schlagwort `workings`. Verloren geht nichts: Es bleibt in der Datei, und was es an Programm enthält, läuft weiter. Ein Würfel, der nichts anderes enthielt, ist solange verschlossen: kein Weg hinein, nichts zu überschreiben. **⋯ → Ansicht → Erklärungen einblenden** holt es zurück, ebenso **?**.",
        chance_note: "## Zufall
**⋯ → gehen zu → würfeln** (X) landet auf irgendeiner Notiz, wo immer sie liegt. `{{roll: #tag}}` ist ein Knopf für eines der Dinge, die ein Filter findet, und `sort:random` bringt eine Liste jeden Tag in eine andere Reihenfolge.

{{roll}}",
        board_note: "## Eine Tafel
`{{board: todo doing done}}` stellt in Spalten, was diese Schlagwörter trägt. « und » rücken etwas eine Spalte weiter; getragen — mit dem Zeiger oder mit einem Finger, der darauf geruht hat — kommt es in jede Spalte. Sein Schlagwort wird dort umgeschrieben, wo es steht.

- [ ] säen #todo
- [ ] gießen #doing
- [x] ernten #done

{{board: todo doing done sheet:here}}",
        film_note: "## Fassungen als Film
Während eine frühere Fassung betrachtet wird (**⋯ → Datei → Verlauf**), gehen ‹ und › eine Fassung zurück und vor, ▶ zeigt sie nacheinander, und darunter steht für jede eine Marke: eine antippen oder an ihnen entlangfahren. Das Blatt bleibt, wo es ist, so sieht man eine Notiz, wie sie damals war, und danach. **wiederherstellen** holt die gezeigte zurück.",
        mod_block: "## Gezeichnete Blöcke
`kubushka.block(name, draw, click)` gibt einem eingezäunten Block ein Gesicht: Was zwischen den Zäunen steht, bekommt `draw`, und was `click` zurückgibt, wird stattdessen dorthin geschrieben. Dieser zeichnet Zeilen aus `#` und `.` als Quadrate; ein Klick dreht eines um.",
        mod_leave: "## Erlaubnis, Block für Block
Programm, das von anderswo kam, wartet. Bis dahin zeigt eine Notiz *⋯ → Module laufen lassen* überall dort, wo sie einen solchen Block aufruft. **⋯ → Module laufen lassen** listet auf, was wartet: Ein Tipp auf einen Block zeigt ihn, **ausführen** lässt diesen einen laufen, **alle** alle. Um ein Modul in ein anderes Notizbuch zu tragen, seine Notiz auswählen und **⋯ → Datei → als Markdown ausgeben**; dort legt **⋯ → hinzufügen → Markdown aufnehmen** es auf das Blatt im Blick, wo es auf Erlaubnis wartet.",
        meta_note: "## Was ein Blatt von sich weiß\nJedes Blatt hält fest, wann es **angelegt** und wann es zuletzt **geändert** wurde — und von wem, sobald du gesagt hast, wer du bist. Klick auf die Augen in der Ecke eines Blattes oder drück **#**: unter seinen Schlagwörtern steht, was von ihm bekannt ist, und dort wird nach **dein Name** gefragt. Der Name bleibt in diesem Browser; er kommt auf die Blätter, die du änderst, und sonst nirgendwohin.\n\nEine Liste kann nach all dem fragen: `modified:today`, `modified:week`, `created:<2027-01-01`, `created:>=-30`, `creator:me`, `modifier:ada` — und `sort:modified` stellt das zuletzt Geänderte nach vorn. `{{sheet}}` in einer Notiz sagt es von dem Blatt, auf dem sie liegt (ein Strich, solange nichts bekannt ist):\n\n{{sheet}}\n\nDiese Woche geändert:\n{{list: is:sheet modified:week sort:modified limit:5}}",
        sheet_tag: "nacht",
        links: "# Verweise
`[[Name]]` führt zu der Notiz mit der Überschrift *Name*. Gibt es sie noch nicht, beginnt man sie, indem man dem Verweis folgt. `[[Name|andere Worte]]` zeigt andere Worte, `#Schlagwort` ist kurz für `[[Schlagwort]]`, und `((b7))` zeigt auf einen einzelnen Block — **Ref** kopiert einen solchen Zeiger. Während du einen Verweis schreibst, werden unter der Schreibmarke die Namen angeboten, zu denen er führen könnte: **↑ ↓** wählen, **Enter** oder **Tab** schreibt einen aus, ein Klick oder Tipp ebenso; **Esc** schickt sie fort.

Jeder Verweis ist auch ein **Faden**, gespannt vom Wort zu seiner Notiz — oder er bricht zu ihr auf, wenn sie außer Sicht ist. Klick auf einen Faden, um ihm zu folgen; **zurück** bringt dich wieder her. Das Quadrat mit dem Faden, in der Ecke, blendet alle Fäden aus und wieder ein; auf dem Telefon steht es unter **⋯ → Ansicht**.",
        backlinks: "## Rückverweise
Setz die Schreibmarke in eine Notiz: Die Notizen, die *auf sie* verweisen, erscheinen an ihrer rechten oberen Ecke, jede mit der Zeile, in der ihr Verweis steht. Auf [[Kubushka]] verweist fast alles.",
        transclusion: "## Transklusion
`![[Name]]` zeigt die Notiz selbst, lebendig:
![[Motto]]",
        motto_note: "# Motto
*Alea iacta est* — der Würfel ist gefallen.",
        drawing: "# Zeichnen
Wähle **zeichnen**: Der Zeiger ist eine Feder. Mit der Maus werden langsame Striche breit und schnelle fein; ein Stift zeichnet so kräftig, wie du drückst.",
        sketches: "Wirf ein Lasso um etwas Tinte und wähle **benennen**. Jetzt ist sie eine Notiz wie jede andere: [[Spirale]] führt zu ihr, und `![[Spirale]]` zeigt sie —
![[Spirale]]",
        inklink: "Auch Zeichnungen verweisen: wähle eine aus, **verbinden**, klick auf eine Notiz. Die Spirale führt zum [[Motto]].",
        dice: "# Würfel in Würfeln
Unter der Mitte jedes Blattes liegt ein Würfel. Er zeigt sich auf dem Weg hinein.",
        zoom_in: "Zoom hinein — **Strg + Mausrad** oder Spreizgeste —, und du bist sofort auf ihm. Er trägt eine Notiz: [[Innen]].",
        spin: "**Strg + Ziehen** dreht den Würfel unter dem Zeiger: den, auf dem du bist, oder den kleinen in der Mitte, solange er zu sehen ist. Seine Seiten kommen immer aufrecht zur Ruhe.",
        zoom_out: "Zoom *hinaus*, und auch dieser Würfel liegt unter einem Blatt.",
        levels: "## Ebenen
Der Würfel, mit dem ein Notizbuch beginnt, ist **Ebene 0**: Jeder Schritt hinein zählt eins hinauf, jeder Schritt hinaus eins hinunter. Die Zahl steht in einem kleinen Rahmen in der Ecke jedes Blattes. Ein Druck darauf zeigt die sechs Blätter dieses Würfels, die Übersicht in **2D** und **3D** und die Ebenen auf dem Weg durch dieses Blatt. Verlegt wird ein Würfel in der Übersicht: Sein Menü – **⋮**, in 3D der Kreis über ihm – zeigt in Bildern, wohin er kann: über einen anderen, darunter, unter ein Blatt, eine Ebene hinein oder hinaus.

**3D**: Ziehen dreht den Raum, ein Klick auf ein Blatt oder einen Faden fliegt hin. Die Schlagwörter eines Blattes stehen dort auf dem Blatt. **C** holt den Würfel unter dem Zeiger in die Mitte, und der Raum dreht sich dann um ihn. Der Kreis über einem Würfel öffnet sein Menü: umbenennen, verschieben, löschen.",
        inside: "# Innen
Du bist auf einem Würfel, der unter einem Blatt des Würfels liegt, von dem du kommst. Auch unter seinen sechs Blättern liegen Würfel.

[[Würfel in Würfeln|Wieder hinaus]] — oder immer weiter.",
        colophon: "# Kolophon
Kubushka ist ein **Quine**. Die Datei, die du geöffnet hast, enthält ein Rust-Programm, übersetzt nach WebAssembly, den gesamten Quelltext dieses Programms und deine Notizen. **speichern** schreibt alle drei wieder hinaus; eine unberührte Kopie speichert sich Byte für Byte als sie selbst.

Der Quelltext ist nicht versteckt. Er steht kleingedruckt auf den Würfeln unter diesem Blatt: sechs Würfel unter einem, eine Datei pro Blatt. **Strg + Mausrad** führt hinein, **Alt + Mausrad** ist die Lupe. Oder folge:
",
        made: "## Wie es gemacht ist
`./build.sh` übersetzt das Crate nach wasm und startet **weave**, ein kleines Rust-Programm, das wasm, Quelltext und Notizen zu einer Seite bindet. Keine Crates, keine Frameworks: `std`, ein Canvas und Tinte.",
    },
};
