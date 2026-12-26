//! Français.

use crate::i18n::{Help, Lang, Seed, Ui};

pub static LANG: Lang = Lang {
    code: "fr",
    name: "Français",
    rtl: false,
    ui: Ui {
        write: "écrire",
        draw: "dessiner",
        lasso: "lasso",
        back: "retour",
        find: "chercher",
        today: "aujourd’hui",
        overview: "plan",
        home: "recadrer",
        save: "enregistrer",
        attach: "joindre",
        present: "présenter",
        help: "?",
        bold: "G",
        italic: "I",
        strike: "B",
        mark: "S",
        code: "code",
        extract: "extraire",
        connect: "relier",
        bigger: "agrandir",
        smaller: "réduire",
        name: "nommer",
        reference: "réf",
        delete: "supprimer",
        copy: "copier",
        cut: "couper",
        send_to: "envoyer vers",
        sent_to: "envoyé vers {}",
        paste: "coller",
        linked_from: "lié depuis",
        in_other_books: "lié depuis d'autres carnets",
        book_elsewhere: "les liens vers d'autres carnets y mènent dans le lanceur et dans l'appli",
        no_such_book: "ce carnet n'est pas dans le dossier",
        find_prompt: "chercher",
        name_prompt: "nom",
        new_note: "nouvelle note « {} »",
        a_sketch: "un dessin",
        sketch_named: "dessin « {} »",
        language: "langue",
        loading: "chargement…",
        unloadable: "ne peut pas être affiché",
        open_here: "cliquez pour l’ouvrir ici",
        open_tab: "cliquez pour l’ouvrir dans un nouvel onglet",
        scripts_off: "scripts désactivés : cliquez pour les exécuter",
        scripts_on: "scripts en cours : cliquez pour les arrêter",
        sheet_tags_prompt: "étiquettes de cette feuille",
        sheet_name_prompt: "titre de cette feuille",
        die_name_prompt: "nom de ce dé",
        connect_hint: "cliquez sur ce vers quoi ceci doit pointer — Échap annule",
        not_on_sheet: "ce n’est encore sur aucune feuille",
        no_such_name: "rien ne porte ce nom",
        copied: "copié",
        copied_ref: "{} copié — collez-le dans n’importe quelle note",
        nowhere_back: "nulle part où revenir",
        nothing_undo: "rien à annuler",
        nothing_redo: "rien à rétablir",
        note_exists: "une note porte déjà ce nom",
        nothing_to_link: "rien ici vers quoi pointer",
        connected: "relié",
        self_link: "rien ne peut pointer vers soi-même",
        saved: "enregistré — le fichier se contient désormais lui-même, avec ceci",
        not_saved: "non enregistré",
        changed_elsewhere: "le fichier a changé depuis son ouverture — choisissez où enregistrer ceci",
        saved_elsewhere: "enregistré ailleurs — {}",
        draft: "reprise là où vous en étiez — pas encore enregistré dans le fichier",
        attached: "{} voyage désormais dans le carnet",
        too_big: "{} est trop volumineux pour voyager dans le carnet",
        relinked: "liens qui suivent le nouveau nom : {}",
        mentioned_in: "mentionné dans",
        review: "réviser",
        show_answer: "montrer",
        again: "encore",
        hard: "difficile",
        good: "bien",
        easy: "facile",
        nothing_due: "aucune carte à réviser",
        record: "enregistrer le son",
        no_mic: "pas de microphone pour enregistrer",
        history: "historique",
        restore: "restaurer",
        no_versions: "pas encore de versions antérieures : chaque enregistrement en garde une",
        looking_back: "ceci est une version antérieure : restaurez-la ou quittez-la d'abord",
        merge: "fusionner une copie",
        merged: "fusionné : {}",
        not_a_notebook: "ce fichier n'est pas un carnet",
        export_die: "exporter ce dé",
        the_die: "le dé",
        die_beneath: "le dé du dessous",
        die_above: "le dé du dessus",
        level_n: "niveau {}",
        die_to_level: "mettre le dé au niveau {}",
        go: "aller à",
        add: "ajouter",
        view: "affichage",
        file: "fichier",
        plugins: "plugins",
        help_me: "aide",
        die_into: "dans le dé sous cette feuille",
        die_out: "hors de ce dé",
        new_die: "nouveau dé",
        move_to: "déplacer",
        above: "au-dessus",
        beneath: "en dessous",
        tree: "en arbre",
        rename: "renommer",
        new_above: "nouveau dé au-dessus",
        new_beneath: "nouveau dé en dessous",
        new_on_sheet: "nouveau dé sur la feuille {}",
        move_up: "monter",
        move_down: "descendre",
        move_to_sheet: "mettre sur la feuille {}",
        delete_sure: "vraiment supprimer, avec tout son contenu ({})",
        print: "imprimer l'exposé",
        original: "tel qu'il était d'abord",
        lock: "verrouiller",
        password: "mot de passe",
        password_again: "encore une fois",
        wrong_password: "mot de passe erroné",
        locked: "verrouillé — il est désormais enregistré chiffré",
        unlocked: "le verrou est ôté",
        no_lock: "pas de chiffrement ici : ouvrez le carnet depuis le disque, localhost ou en https",
        import_md: "importer du Markdown",
        export_md: "exporter en Markdown",
        imported: "{} notes importées",
        reader_copy: "copie pour lecteurs",
        read_only: "une copie pour lecteurs : elle reste telle quelle",
        dark_paper: "papier sombre",
        light_paper: "papier clair",
        share: "partager",
        run_modules: "lancer les modules",
        modules_wait: "{} morceaux de programme attendent votre accord : ⋯",
        undo: "annuler",
        redo: "rétablir",
        sheet_n: "feuille {}",
        run_all: "tous",
        run_one: "lancer",
        roll: "lancer le dé",
        nothing_to_roll: "rien sur quoi lancer le dé",
        earlier: "avant",
        later: "après",
        play: "lire",
        pause: "pause",
        hide_workings: "masquer les explications",
        hide_threads: "masquer les fils",
        show_threads: "montrer les fils",
        whole_screen: "plein écran",
        whole_screen_off: "quitter le plein écran",
        show_workings: "afficher les explications",
        created: "créée",
        modified: "modifiée",
        your_name: "votre nom",
        aria: "Kubushka : un carnet sur un dé",
        file_kind: "Carnet Kubushka",
    },
    help: Help {
        title: "Comment marche un carnet",
        idea: "L’idée",
        about: "Se déplacer",
        writing: "Écrire",
        sheet: "Une feuille",
        sheet_is: "est une page. Écrivez et dessinez où vous voulez.",
        die: "Un dé",
        die_is: "porte six feuilles, comme un dossier contient des pages.",
        under: "Un dé sous une feuille",
        under_is: "se trouve sous le milieu de chacune : un dossier dans le dossier. Il y a donc toujours de la place.",
        beneath: "Un dé au-dessous d’un dé",
        beneath_is: "est aussi grand que lui et porte six feuilles de plus.",
        level: "Le nombre dans le coin",
        level_is: "est le niveau : de combien de dés vous êtes descendu.",
        six: "une autre feuille de ce dé",
        six_how: "appuyez sur le nombre dans le coin de la feuille",
        next: "la feuille d’à côté",
        next_m: "Ctrl + flèche, ou Ctrl + glisser",
        next_t: "déplacez deux doigts ensemble sur le verre",
        wheel_in: "Ctrl + molette, vers l’avant",
        into_t: "écartez deux doigts au milieu de la feuille, jusqu’à ce que le dé remplisse la fenêtre",
        wheel_out: "Ctrl + molette, vers l’arrière",
        out_t: "rapprochez deux doigts sur une feuille entière",
        small: "petits caractères",
        small_m: "Alt + molette les rapproche, la molette seule fait glisser",
        small_t: "écartez deux doigts ; un doigt fait glisser",
        new_note: "une nouvelle note",
        new_m: "cliquez sur le papier libre et écrivez",
        new_t: "touchez le papier libre et écrivez",
        new_a: "gardez un doigt immobile sur le papier libre",
        change: "modifier une note",
        change_m: "cliquez dedans, ou sur le petit crayon à côté",
        change_t: "touchez-la, ou le petit crayon à côté",
        change_a: "touchez le petit crayon à côté",
        shape: "titre, liste, case à cocher, gras",
        link: "un lien vers une autre note",
        link_how: "écrivez [[ et choisissez un nom",
        menu: "ce qu’on peut faire d’une note",
        menu_m: "le bouton droit de la souris dessus",
        menu_t: "gardez un doigt dessus",
        moving: "déplacer une note, une image, de l’encre",
        moving_m: "faites-la glisser",
        moving_t: "gardez un doigt dessus, puis déplacez-le",
        several: "en choisir plusieurs",
        several_m: "tracez un tour autour d’elles sur le papier libre",
        several_t: "prenez le lasso et tracez un tour autour d’elles",
        undo_m: "Ctrl + Z, autant de fois que vous voulez",
        undo_t: "autant de fois que vous voulez",
        rest_m: "Laissez le pointeur sur un bouton : il dit ce qu’il fait.",
        rest_t: "Gardez un doigt sur un bouton : il dit ce qu’il fait.",
        more: "la suite, dans les premières notes",
        t_write: "cliquez sur le papier libre et écrivez là",
        t_draw: "le pointeur est une plume",
        t_lasso: "tracez un tour autour de notes et d’encre pour les choisir ensemble",
        t_back: "là où vous étiez avant",
        t_find: "notes et feuilles, d’après les mots qu’elles portent",
        t_today: "la note du jour ; elle commence s’il n’y en a pas",
        t_home: "remet la feuille droite et la montre en entier",
        t_map: "tous les dés et leurs feuilles d’un coup d’œil",
        t_present: "un exposé : une feuille après l’autre, sans les outils",
        t_review: "interroge les cartes du jour – des lignes comme question :: réponse",
        t_attach: "met une image, un son, un film ou un fichier dans le carnet",
        t_save: "écrit tout dans le fichier du carnet",
        t_help: "comment marche un carnet",
        t_level: "les six feuilles de ce dé, et le chemin vers les autres",
        t_threads: "les lignes qui vont du lien à la note",
        t_into: "le dé plus petit sous le milieu de cette feuille, avec ses six feuilles",
        t_out: "retour à la feuille sous laquelle se trouve ce dé",
        t_beneath: "un dé aussi grand que celui-ci, avec six feuilles de plus",
        t_above: "remonte au dé au-dessus de celui-ci",
        t_roll: "va à une note, au hasard",
        t_room: "le plan dans l’espace : tournez-le et volez vers une feuille",
        t_tree: "le plan en liste de noms, comme des dossiers",
        t_record: "garde en note ce qui est dit au micro",
        t_import_md: "fait une note de chaque fichier Markdown",
        t_workings: "retire de la vue les premières notes et le programme ; rien n’est perdu",
        t_share: "passe le carnet à une autre application",
        t_history: "chaque enregistrement est gardé : regardez-en un ancien, ou reprenez-le",
        t_merge: "reprend ce qui a été changé dans une autre copie de ce carnet",
        t_lock: "chiffre le fichier et demande un mot de passe",
        t_export_md: "les notes de ce dé en fichiers Markdown",
        t_reader_copy: "un carnet qu’on peut lire, mais pas modifier",
        t_export_die: "ce dé en carnet à part",
        t_print: "une diapositive par page",
        t_run_modules: "laisse tourner les petits programmes de ce carnet",
        t_extract: "déplace les mots dans une note à eux",
        t_connect: "cliquez ensuite sur ce vers quoi cela doit mener",
        t_name: "un nom pour ce dessin, afin que les liens le trouvent",
        t_reference: "copie un renvoi à cet endroit précis",
        t_send_to: "le déplace sur une autre feuille",
        t_plugins: "ce que proposent les petits programmes de ce carnet",
        t_die_menu: "le renommer, le déplacer, le supprimer, ou en créer un à côté",
    },
    seed: Seed {
        home: "Kubushka",
        motto: "Devise",
        spiral: "spirale",
        scale: 0.92,
        kubushka: "# Kubushka
*un carnet sur un dé*

Ceci est une feuille de papier. **Cliquez à un endroit libre et écrivez** — sur Android, gardez-y un doigt. Avec **dessiner**, le pointeur est une plume, et **enregistrer** garde le tout dans ce seul fichier.

**?** montre comment tout se fait, à la souris ou aux doigts. Sur un téléphone, c’est sous **⋯**.",
        turning: "## Se déplacer
- **Une autre feuille** : appuyez sur le nombre dans le coin et choisissez. Ou **Ctrl + flèche** ; ou déplacez deux doigts ensemble.
- **Dans le dé sous une feuille** : **Ctrl + molette**, ou **I** ; ou écartez deux doigts au milieu de la feuille.
- **En ressortir** : dans l’autre sens, ou **O** ; ou rapprochez deux doigts.
- **Un dé au-dessous de celui-ci**, avec six feuilles de plus : **Page suivante**, et **Page précédente** pour remonter.
- **Les petits caractères** se rapprochent avec **Alt + molette**, ou avec deux doigts. La molette seule, ou un doigt, fait glisser la vue.

Perdu ? Le **plan** montre tout ce qu’il y a, **retour** mène là où vous étiez, **recadrer** remet la feuille droite.",
        wells: "## Comment c’est fait
- Une **feuille** est une page, comme celle-ci.
- Un **dé** porte six feuilles, comme un dossier contient des pages.
- Sous le milieu de chaque feuille se trouve un autre dé : un dossier dans le dossier. Il y a donc toujours de la place.
- Le nombre dans le coin est le **niveau** : de combien de dés vous êtes descendu. Ce dé est au niveau 0.",
        where_to: "## Que regarder ensuite
- [[Écrire]] : notes, listes, choisir et déplacer
- [[Liens]] : de note en note — et tableaux, cartes, graphiques
- [[Dessiner]] : la plume
- [[Des dés dans les dés]] : plus de place, et les niveaux
- [[Colophon]] : comment tout cela est fait ; le fichier contient son propre code source",
        writing: "# Écrire
Cliquez sur du papier vide et écrivez. Cliquez dans une note pour la modifier : tant que le curseur s’y trouve, le balisage est visible ; quand vous la quittez, il devient typographie. Le petit crayon à côté d’une note fait de même — même là où un clic dans la note suivrait un lien ou cocherait une case.

- `# Titre` donne son nom à une note
- `**gras**` `*italique*` `~~barré~~` `==surligné==`
- [ ] une tâche : cliquez sur la case
- [x] fait
  - **Tab** décale une ligne, et un plan se dessine

Les lettres ont la taille qu’elles avaient à l’écran quand vous avez commencé la note. Zoomez et vous écrivez petit — dans la marge d’un mot, si le cœur vous en dit.",
        selecting: "## Choisir et déplacer
- **Des mots** : glissez dessus. Un deuxième clic prend le mot, un troisième toute la note.
- **Une note** : le bouton droit de la souris, ou un doigt qui reste dessus.
- **Plusieurs** : tracez un tour autour d’elles sur le papier vide, ou prenez le **lasso**.
- **Déplacer** : faites glisser une note, une image, un dessin. Pendant que vous écrivez dans une note, les deux poignées à ses côtés la déplacent et règlent sa largeur.
- **Emporter** : **Ctrl + C** copie, **Ctrl + X** coupe, **Ctrl + V** dépose, sur une autre feuille aussi. Des mots marqués sur une page web se glissent sur le papier.
- **Revenir en arrière** : **Ctrl + Z**.

Ce qui est choisi a une rangée d’outils : **[[ ]]** fait des mots un lien, **relier** demande où ils doivent mener, **extraire** les met dans une note à eux, **envoyer vers** envoie une note sur une autre feuille.

Sur Android, gardez un doigt sur le papier vide : une note y commence. Touchez une note choisie, ou son crayon, pour y écrire — dans le champ de texte du téléphone, avec le menu du téléphone. Touchez à côté pour la quitter.",
        media_hint: "Images, son et film se posent aussi sur le papier — voir [[Images, son, film]], sur le dé posé sous cette feuille.",
        styles: "## Styles
Un bloc entre trois accents graves suivi de `css` est une feuille de style pour tout le carnet. Elle atteint les notes par leurs étiquettes (`data-tag`), leurs titres (`data-title`), ou toutes à la fois (`.note`) :

```css
[data-tag=\"Devise\"] {
  color: rgb(122, 35, 24);
  background: #f3dfbd;
  border-left: 4px solid #b5472f;
  border-radius: 4px;
  padding: 6px 10px;
}
```

Tout ce que CSS dit d’une boîte est peint : dégradés en couches, bordures faites d’images, contours, `::before` et `::after` — et une `animation` s’anime. L’écriture suit aussi : sa police, sa taille, l’espace entre les lettres et les lignes, les ombres, la place des lignes.

Tout ce dont une note est faite est, pour la feuille de style, l’élément qu’une page web aurait à cet endroit : un titre est `h1`, `h2`, un paragraphe `p`, une entrée de liste `li`, une citation `blockquote`, une cellule de tableau `th` ou `td`, les mots en gras et en italique `b` et `i`, un lien `a`, une image `img` avec sa légende dans `alt`. Ainsi `h2 { color: red }` colore les titres écrits avec `##`, `li:nth-child(odd)` est une entrée sur deux, et `[data-tag=\"x\"] img { border-radius: 12px }` arrondit les images des notes portant l’étiquette *x*. Sont peints l’encre, un fond, une bordure, de la place à l’intérieur, une ombre, l’opacité et les filtres, le gras et l’italique, les traits sous les mots et à travers. Et un élément a la taille dite, avec la place dite autour de lui : `font-size`, `margin`, `padding` et l’épaisseur d’une bordure font partie de la mise en page de la note, et ce qui suit se décale — `h2 { font-size: 30px; margin-top: 24px }`.

Une étiquette elle-même — un mot écrit avec `#`, ou l’étiquette d’une feuille à côté de ses points — est `.tag`, et l’étiquette *x* est `.tag[data-name=\"x\"]`. Son encre, un fond, une bordure, de la place à l’intérieur et une ombre sont peints, et elle s’écrit en gras ou en italique :

```css
.tag[data-name=\"Devise\"] {
  color: #b5472f;
  font-weight: bold;
}
```",
        styled: "Cette note porte l’étiquette #Devise — et la feuille de style d’à côté la colore.",
        media: "## Images, son, film
`![une légende](adresse)` seul sur sa ligne montre ce qui se trouve à l’adresse : une image, un film, un son, un PDF, une page web. Les adresses du web fonctionnent, tout comme les fichiers voisins de celui-ci. Ou déposez un fichier sur le papier — **joindre** fait de même — et il voyage dans le carnet.

Un film sur YouTube ou Vimeo : son adresse dans `![](…)`, ou le `<iframe …>` que le site propose pour l’intégrer. Et un bloc entre trois accents graves suivi de `html` s’affiche comme une page vivante.

Les scripts d'une telle page restent désactivés jusqu'à ce que vous cliquiez sur son en-tête. Tirez sur le petit coin d'une image, d'un film ou d'une page pour en changer la taille ; elle est inscrite dans sa ligne : `![une légende|300](adresse)`.
![Kubushka](kubushka.svg)",
        keys: "## Touches
Tant qu'on n'écrit dans aucune note — **Échap** la quitte — chaque outil a sa touche : **W** écrire, **D** dessiner, **L** lasso, **B** retour, **F** chercher, **T** aujourd’hui, **H** recadrer, **M** plan, **P** présenter, **A** joindre, **G** la langue, **#** les étiquettes de la feuille. **Alt + W**, **D** ou **L** change d'outil même en pleine écriture.

**Ctrl + F** cherche : ce qui est trouvé est listé, et surligné sur la feuille.",
        lists: "## Listes
`{{list: filtre}}` seul sur sa ligne énumère tout ce que le filtre laisse passer — une ligne par chose, chaque ligne un lien. Voici les tâches ouvertes de ce carnet :

{{list: is:todo}}

Un filtre se compose de `#étiquette`, `[[Nom]]` (y renvoie), un mot ou `\"quelques mots\"` (les contient), `sheet:here`, `die:here`, `sheet:#étiquette`, et `is:note`, `is:task`, `is:todo`, `is:done`, `is:sheet`, `is:drawing`. Un espace veut dire *et*, `|` veut dire *ou*, `-` veut dire *sauf*, les parenthèses regroupent, `limit:5` raccourcit la liste. Sans `is:`, une liste contient des notes — et les feuilles qui portent l’étiquette demandée, ou qui ont été commencées ou modifiées quand, ou par qui, elle le demande.",
        sheets: "## Feuilles
Une feuille a son titre et ses propres étiquettes : cliquez sur les points dans son coin, ou appuyez sur **#** pour les étiquettes. **Ctrl + F** trouve une feuille par son titre et par ses étiquettes : `#nuit`, ou plusieurs à la fois. Celle-ci porte *nuit*, et la feuille de style ci-dessous l'atteint par `.sheet` :

```css
.sheet[data-tag=\"nuit\"] {
  background: #1b2238;
  color: #f1e6cd;
}
```

Les notes qui s'y trouvent sont `.sheet[data-tag=\"nuit\"] .note`. Les listes trouvent ces feuilles avec `is:sheet #nuit`, et ce qui s'y trouve avec `sheet:#nuit`.",
        sheet_ways: "## Désigner une feuille
Une feuille de style trouve une feuille par ses étiquettes, par son numéro — les points, de 1 à 6 — et par son dé, ainsi que les notes qui s'y trouvent :",
        talks: "# Présentations
**P** — ou *présenter* — fait du carnet une présentation : les outils et les fils s’effacent, et une vue suit l’autre. **→** ou **Espace** avance, **←** revient, **Échap** y met fin.

Avec une note en main, ses liens sont les vues, dans l’ordre où ils sont écrits : le titre d’une feuille montre la feuille entière, tout autre lien la note à laquelle il mène, et une liste donne une vue pour chacune de ses lignes. Sans note en main, les feuilles du dé se suivent, et après chaque feuille celles du dé qu’elle porte.

Cliquez dans cette note, puis sur *présenter* :",
        tables: "## Tableaux
Les lignes qui commencent par `|` sont les rangées d’un tableau, la première en est l’en-tête. Un clic sur une case de l’en-tête trie les rangées selon cette colonne. Une case qui dit `=sum`, `=avg`, `=count`, `=min` ou `=max` montre cela pour sa colonne. Les nombres sont lus comme ils sont écrits, `3,20` ou `3.20` ; ce qui est calculé s’écrit comme cette langue écrit les nombres.

| Chose | Prix |
|---|---|
| pain | 3,20 |
| fromage | 7,50 |
| vin | 12 |
| ensemble | =sum |",
        days: "## Jours
`@2030-01-05` dans une tâche dit quand elle est due. `{{agenda}}` énumère les tâches ouvertes qui ont un jour, jour après jour ; `{{sum: …}}` additionne le dernier nombre de chacune.

- [ ] payer le loyer 950 @2030-01-05
- [ ] appeler le plombier @2030-01-03

{{agenda}}

{{sum: is:todo sheet:here}}",
        templates: "## Modèles
Une note marquée `#template/day` est ce par quoi commence la note d’un jour : **aujourd’hui** (**T**) l’écrit dans la nouvelle note, `{{title}}` et `{{date}}` étant remplis. Écrite ainsi — hors d’un bloc de code :

```
# Plan du jour #template/day
- [ ] 
## Notes du {{title}}
```",
        cards: "## Cartes
Une ligne `question :: réponse` est une carte. **réviser** (**R**) interroge les cartes qui sont dues : **Entrée** montre la réponse, **1** à **4** disent comment cela s’est passé — encore, difficile, bien, facile — et la carte revient après un temps qui s’allonge à chaque bonne réponse.

Une carte peut s’étendre sur plusieurs lignes et contenir tout ce que contient une note — une image, un film, un son, une formule. Une ligne qui se termine par `::` a pour réponse les lignes qui la suivent, jusqu’à la prochaine ligne vide ; et autour d’une ligne qui n’est que `::`, les lignes du dessus posent la question et celles du dessous y répondent.

- kubushka :: un dé
- quine :: un programme qui s’écrit lui-même

les trois premiers nombres premiers ::
2
3
5",
        formulas: "## Formules et code
Entre des signes dollar se tient une formule, écrite à la manière de TeX : `$a^2 + b^2 = c^2$` dans une ligne, `$$…$$` sur une ligne à part. Un bloc de code qui nomme son langage est mis en couleurs.",
        finding: "## Retrouver
**chercher** (**F**), avant qu’on ait rien tapé, propose les notes épinglées (★) et celles où l’on est allé en dernier (↺) ; le bouton **★** épingle les notes sélectionnées. **↑ ↓** parcourent les résultats, **Entrée** ouvre celui qui est marqué. Laissez le pointeur sur un lien, et la note où il mène se montre à côté. Là où le nom de la note sélectionnée est dit sans lien, **[[ ]]** en fait un. Changez un titre, et les liens qui y mènent changent avec lui.",
        pen: "## Le stylo
Avec **dessiner**, un plumier tient six couleurs et trois pointes : le stylo, un large surligneur qui laisse voir le papier, et une gomme qui enlève les traits qu’elle touche. Tenez le stylo immobile un instant à la fin d’un trait, et un trait maladroit devient droit, un cercle maladroit rond, un cadre maladroit carré.",
        keeping: "## Conserver
Le bouton **⋯** tient ce qui sert moins souvent. **historique** (**Y**) énumère ce que le fichier contenait à chaque enregistrement ; un clic montre une version, **restaurer** la reprend — et **Ctrl + Z** annule cela. **fusionner une copie** accueille une copie de ce carnet modifiée ailleurs, note par note. **exporter ce dé** écrit le dé en vue comme un carnet à part. **imprimer l'exposé** (**Ctrl + P**) imprime une vue par page, et **enregistrer le son** garde ce qui est dit dans le microphone. **papier sombre** rend le papier sombre et l’encre claire, **papier clair** fait l’inverse ; sans cela, le papier suit le réglage de l’appareil. Là où le navigateur peut passer un fichier à une autre application — sur un téléphone surtout —, **partager** transmet le carnet, enregistré tel qu’il est.",
        again_note: "## Encore et encore
Un jour suivi de `+1w` revient, semaine après semaine ; `+3d`, `+2w`, `+1m` et `+1y` comptent en jours, semaines, mois et années. Cochez une telle tâche, et elle ne disparaît pas : son jour passe à la fois suivante, et la case est de nouveau ouverte.

- [ ] arroser les plantes @2026-01-05+1w
- [ ] relever le compteur @2026-01-01+1m",
        month: "## Le mois
`{{calendar}}` montre ce mois-ci : un jour où quelque chose est dû est marqué, aujourd’hui est en gras, et dessous figure, jour après jour, ce qui est dû. `{{calendar: +1}}` est le mois prochain, `{{calendar: 2030-01}}` un mois appelé par son nom. Un filtre le resserre comme dans toute liste, et `is:note` laisse entrer les notes qui portent un jour — un anniversaire `@1815-12-10+1y` revient chaque année.

{{calendar}}",
        charts: "## Graphiques
`{{chart}}` sous un tableau le dessine : la première colonne nomme les barres, et chaque colonne de nombres en est une série. `{{chart: line}}` trace des lignes à la place, et le nom d’une colonne — `{{chart: Pluie}}` — dessine cette colonne seule.

| Mois | Pluie | Soleil |
|---|---|---|
| mars | 41 | 120 |
| avril | 38 | 170 |
| mai | 55 | 210 |
| juin | 62 | 230 |

{{chart}}",
        matrices: "## Matrices et cas
Ce que TeX écrit entre `begin` et `end` fonctionne aussi : `pmatrix`, `bmatrix` et `vmatrix` rangent leurs éléments en lignes et en colonnes, `cases` distingue des cas, et `aligned` pose des lignes l’une sous l’autre, alignées là où se trouve le `&`. Cliquez dans cette note pour voir comment c’est écrit.",
        arrows: "## Des flèches qui tiennent
Tracez un trait d’une note à une autre et tenez le stylo immobile à son bout : il devient une flèche qui tient aux deux. Déplacez l’une des notes, et la flèche suit ; enlevez-en une, et la flèche part avec elle. Celle de cette feuille vient de la note sur le stylo.",
        lock_note: "## La serrure
**⋯ → fichier → verrouiller** demande un mot de passe, deux fois. Dès lors le fichier est écrit chiffré — les notes, leurs versions antérieures, les fichiers qu’elles portent — et demande le mot de passe à l’ouverture ; le brouillon que garde le navigateur est scellé lui aussi. Un mot de passe vide, deux fois, ôte la serrure. Personne d’autre ne garde le mot de passe : s’il est oublié, les notes sont perdues. Le programme et sa source restent lisibles — ils n’ont rien de secret.",
        markdown: "## Markdown, à l’aller et au retour
**⋯ → ajouter → importer du Markdown** prend des fichiers Markdown — ou un dossier entier, compressé en zip — et fait de chacun une note, sur un dé à eux. Les images choisies avec eux voyagent aussi, et les liens de fichier à fichier deviennent des liens de note à note. **exporter en Markdown** écrit les notes du dé en vue sous forme de tels fichiers, réunis en un seul, avec les fichiers qu’elles montrent. Les dessins restent là.",
        readers: "## Une copie pour lecteurs
**⋯ → fichier → copie pour lecteurs** écrit le dé en vue comme un carnet qu’on peut lire, tourner, fouiller et présenter, mais pas modifier. C’est une politesse, pas une serrure : qui ouvre le fichier dans un éditeur peut tout de même le modifier.",
        together: "## Deux ordinateurs
Un carnet rangé dans un dossier partagé ou sur un serveur peut être enregistré ailleurs pendant qu’il est ouvert ici. Il regarde son fichier de temps en temps et accueille ce que l’autre a enregistré, note par note — dès que la note en cours d’écriture est quittée. S’il n’y avait rien de non enregistré ici, le carnet est alors ce qu’est le fichier ; sinon, **enregistrer** écrit les deux ensemble. Le programme de Kubushka, sur ordinateur comme sur téléphone, peut enregistrer tout seul, un instant après que l’on cesse d’écrire, si on le règle ainsi : chacun des deux appareils suit alors l’autre de près. Et ce qui n’est pas encore enregistré ne se perd pas avec la fenêtre : le navigateur garde un brouillon, avec les fichiers ajoutés depuis.",
        day_form: "Un jour s’écrit l’année en tête — `@2030-01-05` — de la même façon dans toutes les langues ; une fois la note quittée, il est montré comme cette langue l’écrit, et on peut aussi le taper ainsi.",
        mod_intro: "## Modules et plugins
Un carnet peut emporter son propre programme : du JavaScript, écrit dans un bloc de code nommé `module` ou `plugin`. Un module fabrique ce qu’une note peut appeler — macros, widgets, filtres, tris, sommes. Un plugin peut en plus agir : des boutons sous **⋯**, des moments dont il est averti, des chemins pour sortir du carnet et pour y entrer.",
        mod_room: "## Une pièce fermée
Ces blocs tournent à l’écart de la page : sans réseau, sans fichiers, avec rien d’autre que ce qu’on leur tend. Ce qui arrive dans un carnet venu d’ailleurs ne tourne pas avant que vous le permettiez — **⋯**, **lancer les modules** ; ce que vous écrivez ici vous-même tourne aussitôt. `{{modules}}` énumère chaque bloc : ✓ il tourne, ◌ il attend, ⚠ il a échoué.",
        mod_macro: "## Macros
`kubushka.macro(name, fn)` : là où se trouve `{{name: …}}`, on voit ce que la fonction renvoie — du Markdown, sur une ligne à part ou au milieu d’une ligne.",
        mod_widget: "## Widgets
`kubushka.widget(name, draw, click)` dessine. `draw(args, g)` fixe une taille et peint avec `g.rect`, `g.line`, `g.circle`, `g.path` et `g.text`, dans l’encre de la feuille. Ce que `click(args, at)` renvoie est écrit dans la note à la place des anciens arguments — ainsi un widget garde ce qu’il montre, et **Ctrl+Z** l’annule. Cliquez sur la jauge.",
        mod_filter: "## Filtres et tris
`kubushka.filter(name, fn)` crée un mot pour les listes : `name:…` laisse passer ce à quoi la fonction dit oui. `kubushka.sorter(name, fn)` crée un ordre : `sort:name` range selon ce que la fonction renvoie. Toutes deux reçoivent une chose, avec `text`, `tags`, `kind` et `due`.",
        mod_calc: "## Des sommes à soi
`kubushka.calc(name, fn)` tire un nombre de ce qu’une liste trouve : la fonction reçoit le dernier nombre de chaque élément, et `{{name: …}}` montre ce qu’elle renvoie, écrit comme cette langue écrit les nombres.",
        mod_command: "## Commandes
`kubushka.command(label, fn)` pose un bouton sous **⋯** — seul un bloc nommé `plugin` en a le droit. La fonction reçoit la note que l’on a en main et peut la modifier avec `kubushka.change`, en écrire une autre avec `kubushka.add`, ou dire quelque chose avec `kubushka.say` ; **Ctrl+Z** l’annule. Un widget peut aussi être un bouton : celui-ci trie la liste au-dessous.",
        mod_hook: "## Moments
`kubushka.on(moment, fn)` permet à un plugin d’être averti de ce qui se passe : `open` quand le carnet est ouvert ; `leave` quand on quitte une note après y avoir écrit — ce que la fonction renvoie devient alors le texte de la note — ; `save` quand le carnet a été enregistré. Avec celui-ci : écrivez `@today` ou `@tomorrow` dans une tâche, puis quittez la note.",
        mod_export: "## Sorties
`kubushka.exporter(label, how, fn)` pose une sortie sous **⋯** : la fonction reçoit ce que trouve le filtre indiqué dans `how`, et ce qu’elle renvoie est enregistré dans un fichier. Celle-ci écrit les tâches ouvertes qui ont un jour sous forme de fichier de calendrier ; reprises dans un agenda, elles viennent avec un rappel.",
        mod_import: "## Entrées
`kubushka.importer(label, how, fn)` pose une entrée sous **⋯** : on choisit un fichier, la fonction reçoit son texte, et chaque texte qu’elle renvoie devient une note. Celle-ci fait un tableau d’un fichier de valeurs séparées par des virgules.",
        mod_iface: "## Interfaces
Ce qu’un bloc fabrique, un autre peut s’en servir : `kubushka.provide(name, what)` offre des fonctions sous un nom, `kubushka.use(name)` les prend, quel que soit l’ordre des blocs. Un module peut ainsi être l’outil des autres.",
        mod_api: "## Ce qu’un bloc peut demander
`kubushka.notes(filter)` et `kubushka.tasks(filter)` donnent ce qu’un filtre trouve, chaque élément avec `id`, `kind`, `text`, `tags`, `due` et `n`, son dernier nombre. `kubushka.today()`, `kubushka.lang` et `kubushka.night` disent où l’on en est ; `kubushka.number(n)` et `kubushka.date(day)` écrivent comme le fait cette langue. Un plugin peut en outre `kubushka.change(id, text)`, `kubushka.add(text)`, `kubushka.save(file, text)` et `kubushka.run(label)`. Une fonction qui ne revient pas est arrêtée.",
        mod_sort: "Trier la liste",
        mod_ics: "Tâches en calendrier",
        mod_csv: "Tableau depuis un fichier",
        mirror_note: "## Des mots pour tous les lecteurs
La feuille en vue existe aussi en texte simple, sous l'image : un lecteur d'écran lit les notes dans leur ordre, avec titres, listes, liens et cases à cocher ; la recherche du navigateur trouve ce qui est écrit, et sa traduction met la feuille dans une autre langue.",
        plain_note: "## Hors de vue
**⋯ → affichage → masquer les explications** range ce qui explique le carnet : ces premières notes, son code source, toute note portant `#workings` et tout ce qui se trouve sur une feuille étiquetée `workings`. Rien n'est perdu : tout reste dans le fichier, et ce qu'il contient de programme continue de tourner. Un dé qui ne contenait rien d'autre reste fermé entre-temps : on n'y entre pas, on n'y écrase rien. **⋯ → affichage → afficher les explications** le fait revenir, **?** aussi.",
        chance_note: "## Le hasard
**⋯ → aller à → lancer le dé** (X) tombe sur une note, où qu'elle soit. `{{roll: #tag}}` est un bouton pour l'une des choses que trouve un filtre, et `sort:random` met une liste dans un autre ordre chaque jour.

{{roll}}",
        board_note: "## Un tableau
`{{board: todo doing done}}` range en colonnes ce qui porte ces étiquettes. « et » déplacent une chose d'une colonne ; portée — par le pointeur, ou par un doigt qui s'y est posé — elle va dans n'importe quelle colonne. Son étiquette est réécrite là où elle se trouve.

- [ ] semer #todo
- [ ] arroser #doing
- [x] récolter #done

{{board: todo doing done sheet:here}}",
        film_note: "## Les versions comme un film
Pendant qu'on regarde une version antérieure (**⋯ → fichier → historique**), ‹ et › reculent et avancent d'une version, ▶ les montre l'une après l'autre, et dessous il y a une marque pour chacune : touchez-en une, ou glissez le long. La feuille reste où elle est : on voit une note telle qu'elle était alors, puis ensuite. **restaurer** reprend celle qui est montrée.",
        mod_block: "## Des blocs dessinés
`kubushka.block(name, draw, click)` donne un visage à un bloc clôturé : ce qui se trouve entre les clôtures est remis à `draw`, et ce que `click` renvoie y est écrit à la place. Celui-ci dessine des rangées de `#` et de `.` en carrés ; un clic en retourne un.",
        mod_leave: "## La permission, bloc par bloc
Un programme venu d'ailleurs attend. D'ici là, une note affiche *⋯ → lancer les modules* partout où elle fait appel à un tel bloc. **⋯ → lancer les modules** liste ce qui attend : toucher un bloc le montre, **lancer** laisse tourner celui-là, **tous** tous. Pour porter un module dans un autre carnet, choisissez sa note puis **⋯ → fichier → exporter en Markdown** ; là-bas, **⋯ → ajouter → importer du Markdown** le pose sur la feuille en vue, où il attend la permission.",
        meta_note: "## Ce qu’une feuille sait d’elle-même\nChaque feuille retient quand elle a été **créée** et quand elle a été **modifiée** pour la dernière fois — et par qui, dès que vous avez dit qui vous êtes. Cliquez sur les points dans le coin d’une feuille, ou appuyez sur **#** : sous ses étiquettes se trouve ce que l’on sait d’elle, et c’est là qu’est demandé **votre nom**. Le nom reste dans ce navigateur ; il va sur les feuilles que vous modifiez, et nulle part ailleurs.\n\nUne liste peut demander tout cela : `modified:today`, `modified:week`, `created:<2027-01-01`, `created:>=-30`, `creator:me`, `modifier:ada` — et `sort:modified` met en tête ce qui a été modifié en dernier. `{{sheet}}` dans une note le dit de la feuille où elle se trouve (un tiret tant que rien n’est connu) :\n\n{{sheet}}\n\nModifiées cette semaine :\n{{list: is:sheet modified:week sort:modified limit:5}}",
        sheet_tag: "nuit",
        links: "# Liens
`[[Nom]]` mène à la note dont le titre est *Nom*. S’il n’y en a pas encore, suivre le lien la commence. `[[Nom|d’autres mots]]` affiche d’autres mots, `#étiquette` abrège `[[étiquette]]`, et `((b7))` désigne un seul bloc — **réf** copie un tel pointeur. Pendant que vous écrivez un lien, les noms vers lesquels il pourrait mener sont proposés sous le curseur : **↑ ↓** choisissent, **Entrée** ou **Tab** en écrit un, un clic ou un toucher aussi ; **Échap** les renvoie.

Chaque lien est aussi un **fil**, tendu du mot à sa note — ou qui part vers elle, quand elle est hors de vue. Cliquez sur un fil pour le suivre ; **retour** vous ramène. Le carré au fil, dans le coin, masque tous les fils, puis les montre de nouveau ; sur un téléphone, il est sous **⋯ → affichage**.",
        backlinks: "## Rétroliens
Placez le curseur dans une note : les notes qui pointent *vers* elle s’affichent à son coin supérieur droit, chacune avec la ligne où se trouve son lien. Presque tout pointe vers [[Kubushka]].",
        transclusion: "## Transclusion
`![[Nom]]` montre la note elle-même, vivante :
![[Devise]]",
        motto_note: "# Devise
*Alea iacta est* — le sort en est jeté.",
        drawing: "# Dessiner
Choisissez **dessiner** : le pointeur est une plume. À la souris, les traits lents sont larges et les rapides fins ; un stylet trace aussi fort que vous appuyez.",
        sketches: "Lancez un lasso autour d’un peu d’encre et choisissez **nommer**. C’est désormais une note comme une autre : [[spirale]] y mène, et `![[spirale]]` la montre —
![[spirale]]",
        inklink: "Les dessins pointent aussi : sélectionnez-en un, **relier**, cliquez sur une note. La spirale mène à la [[Devise]].",
        dice: "# Des dés dans les dés
Chaque feuille a un dé sous son milieu. Il se montre quand on y entre.",
        zoom_in: "Zoomez — **Ctrl + molette**, ou un pincement — et vous y entrez directement. Il porte une note : [[Dedans]].",
        spin: "**Ctrl + glisser** tourne le dé qui se trouve sous le pointeur : celui où vous êtes, ou le petit au milieu, tant qu’il est visible. Ses faces se posent toujours à l’endroit.",
        zoom_out: "*Dézoomez*, et ce dé repose lui aussi sous une feuille.",
        levels: "## Niveaux
Le dé par lequel un carnet commence est le **niveau 0** : chaque pas vers l’intérieur compte un de plus, chaque pas vers l’extérieur un de moins. Le nombre figure dans un petit cadre, dans le coin de chaque feuille. Appuyez dessus pour voir les six feuilles de ce dé, le plan en **2D** et en **3D**, et les niveaux sur le chemin qui traverse cette feuille. Un dé se déplace dans le plan : son menu — **⋮**, ou en 3D le cercle au-dessus de lui — montre en images où il peut aller : au-dessus d’un autre, en dessous, sous une feuille, d’un niveau vers l’intérieur ou l’extérieur.

**3D** : glissez pour tourner, cliquez sur une feuille ou un fil pour y voler. Les étiquettes d’une feuille y sont écrites sur la feuille. **C** amène au milieu le dé sous le pointeur, et l’espace tourne alors autour de lui. Le cercle au-dessus d’un dé ouvre son menu : le renommer, le déplacer, le supprimer.",
        inside: "# Dedans
Vous êtes sur un dé posé sous une feuille du dé d’où vous venez. Sous ses six feuilles reposent aussi des dés.

[[Des dés dans les dés|Ressortir]] — ou continuer.",
        colophon: "# Colophon
Kubushka est un **quine**. Le fichier que vous avez ouvert contient un programme Rust compilé en WebAssembly, tout le code source de ce programme, et vos notes. **enregistrer** réécrit les trois ; une copie que personne n’a touchée s’enregistre identique à elle-même, octet pour octet.

Le code source n’est pas caché. Il est écrit en petits caractères sur les dés posés sous cette feuille : six dés sous un seul, un fichier par feuille. **Ctrl + molette** y entre, **Alt + molette** sert de loupe. Ou suivez :
",
        made: "## Comment c’est fait
`./build.sh` compile le crate en wasm et lance **weave**, un petit programme Rust qui relie wasm, code source et notes en une seule page. Ni crates ni frameworks : `std`, un canvas et de l’encre.",
    },
};
