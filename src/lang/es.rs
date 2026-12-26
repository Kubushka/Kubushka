//! Español.

use crate::i18n::{Help, Lang, Seed, Ui};

pub static LANG: Lang = Lang {
    code: "es",
    name: "Español",
    rtl: false,
    ui: Ui {
        write: "escribir",
        draw: "dibujar",
        lasso: "lazo",
        back: "atrás",
        find: "buscar",
        today: "hoy",
        overview: "mapa",
        home: "encuadrar",
        save: "guardar",
        attach: "adjuntar",
        present: "presentar",
        help: "?",
        bold: "N",
        italic: "K",
        strike: "T",
        mark: "R",
        code: "código",
        extract: "extraer",
        connect: "conectar",
        bigger: "agrandar",
        smaller: "reducir",
        name: "nombrar",
        reference: "ref",
        delete: "borrar",
        copy: "copiar",
        cut: "cortar",
        send_to: "enviar a",
        sent_to: "enviado a {}",
        paste: "pegar",
        linked_from: "enlazado desde",
        in_other_books: "enlazado desde otros cuadernos",
        book_elsewhere: "los enlaces a otros cuadernos llevan allí en el lanzador y en la app",
        no_such_book: "ese cuaderno no está en la carpeta",
        find_prompt: "buscar",
        name_prompt: "nombre",
        new_note: "nueva nota «{}»",
        a_sketch: "un dibujo",
        sketch_named: "dibujo «{}»",
        language: "idioma",
        loading: "cargando…",
        unloadable: "no se puede mostrar",
        open_here: "haz clic para abrirlo aquí",
        open_tab: "haz clic para abrirlo en una pestaña nueva",
        scripts_off: "scripts desactivados: haz clic para ejecutarlos",
        scripts_on: "scripts en ejecución: haz clic para detenerlos",
        sheet_tags_prompt: "etiquetas de esta hoja",
        sheet_name_prompt: "título de esta hoja",
        die_name_prompt: "nombre de este dado",
        connect_hint: "haz clic en aquello a lo que esto debe enlazar — Esc cancela",
        not_on_sheet: "eso aún no está en ninguna hoja",
        no_such_name: "no hay nada con ese nombre",
        copied: "copiado",
        copied_ref: "{} copiado — pégalo en cualquier nota",
        nowhere_back: "no hay adónde volver",
        nothing_undo: "nada que deshacer",
        nothing_redo: "nada que rehacer",
        note_exists: "ya hay una nota con ese nombre",
        nothing_to_link: "ahí no hay nada a lo que enlazar",
        connected: "conectado",
        self_link: "nada puede enlazarse a sí mismo",
        saved: "guardado — el archivo ahora se contiene a sí mismo, y esto",
        not_saved: "no se guardó",
        changed_elsewhere: "el archivo ha cambiado desde que se abrió — elige dónde guardar esto",
        saved_elsewhere: "guardado en otro lugar — {}",
        draft: "retomado donde lo dejaste — aún sin guardar en el archivo",
        attached: "{} viaja ahora dentro del cuaderno",
        too_big: "{} es demasiado grande para viajar dentro del cuaderno",
        relinked: "enlaces que siguen el nuevo nombre: {}",
        mentioned_in: "mencionado en",
        review: "repasar",
        show_answer: "mostrar",
        again: "otra vez",
        hard: "difícil",
        good: "bien",
        easy: "fácil",
        nothing_due: "no hay tarjetas pendientes",
        record: "grabar",
        no_mic: "no hay micrófono para grabar",
        history: "historial",
        restore: "restaurar",
        no_versions: "aún no hay versiones anteriores: cada guardado conserva una",
        looking_back: "esta es una versión anterior: restáurala o sal de ella primero",
        merge: "fusionar una copia",
        merged: "fusionado: {}",
        not_a_notebook: "ese archivo no es un cuaderno",
        export_die: "exportar este dado",
        the_die: "el dado",
        die_beneath: "el dado de abajo",
        die_above: "el dado de arriba",
        level_n: "nivel {}",
        die_to_level: "pasar el dado al nivel {}",
        go: "ir a",
        add: "añadir",
        view: "vista",
        file: "archivo",
        plugins: "plugins",
        help_me: "ayuda",
        die_into: "al dado bajo esta hoja",
        die_out: "fuera de este dado",
        new_die: "nuevo dado",
        move_to: "mover",
        above: "encima",
        beneath: "debajo",
        tree: "como árbol",
        rename: "cambiar el nombre",
        new_above: "nuevo dado encima",
        new_beneath: "nuevo dado debajo",
        new_on_sheet: "nuevo dado en la hoja {}",
        move_up: "subir",
        move_down: "bajar",
        move_to_sheet: "pasar a la hoja {}",
        delete_sure: "borrar de verdad, con todo lo que contiene ({})",
        print: "imprimir la charla",
        original: "como era al principio",
        lock: "cerrar con llave",
        password: "contraseña",
        password_again: "otra vez",
        wrong_password: "contraseña incorrecta",
        locked: "cerrado con llave — desde ahora se guarda cifrado",
        unlocked: "la llave está quitada",
        no_lock: "aquí no hay cifrado: abre el cuaderno desde el disco, desde localhost o por https",
        import_md: "importar Markdown",
        export_md: "exportar como Markdown",
        imported: "{} notas importadas",
        reader_copy: "copia para lectores",
        read_only: "una copia para lectores: se queda como está",
        dark_paper: "papel oscuro",
        light_paper: "papel claro",
        share: "compartir",
        run_modules: "ejecutar los módulos",
        modules_wait: "{} fragmentos de programa esperan tu permiso: ⋯",
        undo: "deshacer",
        redo: "rehacer",
        sheet_n: "hoja {}",
        run_all: "todos",
        run_one: "ejecutar",
        roll: "tirar el dado",
        nothing_to_roll: "no hay nada que sortear",
        earlier: "antes",
        later: "después",
        play: "reproducir",
        pause: "pausa",
        hide_workings: "ocultar las explicaciones",
        hide_threads: "ocultar los hilos",
        show_threads: "mostrar los hilos",
        whole_screen: "pantalla completa",
        whole_screen_off: "salir de pantalla completa",
        show_workings: "mostrar las explicaciones",
        created: "creada",
        modified: "modificada",
        your_name: "tu nombre",
        aria: "Kubushka: un cuaderno sobre un dado",
        file_kind: "Cuaderno Kubushka",
    },
    help: Help {
        title: "Cómo funciona un cuaderno",
        idea: "La idea",
        about: "Moverse",
        writing: "Escribir",
        sheet: "Una hoja",
        sheet_is: "es una página. Escribe y dibuja donde quieras.",
        die: "Un dado",
        die_is: "lleva seis hojas, como una carpeta lleva páginas.",
        under: "Un dado bajo una hoja",
        under_is: "está bajo el centro de cada una: una carpeta dentro de la carpeta. Así siempre hay más sitio.",
        beneath: "Un dado debajo de otro",
        beneath_is: "es igual de grande y lleva seis hojas más.",
        level: "El número de la esquina",
        level_is: "es el nivel: cuántos dados has entrado.",
        six: "otra hoja de este dado",
        six_how: "pulsa el número en la esquina de la hoja",
        next: "la hoja de al lado",
        next_m: "Ctrl + flecha, o Ctrl + arrastrar",
        next_t: "mueve dos dedos juntos sobre el cristal",
        wheel_in: "Ctrl + rueda, hacia delante",
        into_t: "separa dos dedos en el centro de la hoja, hasta que el dado llene la ventana",
        wheel_out: "Ctrl + rueda, hacia atrás",
        out_t: "junta dos dedos sobre una hoja entera",
        small: "letra pequeña",
        small_m: "Alt + rueda la acerca, la rueda sola desplaza",
        small_t: "separa dos dedos; un dedo desplaza",
        new_note: "una nota nueva",
        new_m: "haz clic en papel libre y escribe",
        new_t: "toca el papel libre y escribe",
        new_a: "deja un dedo quieto sobre el papel libre",
        change: "cambiar una nota",
        change_m: "haz clic en ella, o en el lápiz pequeño de al lado",
        change_t: "tócala, o toca el lápiz pequeño de al lado",
        change_a: "toca el lápiz pequeño de al lado",
        shape: "título, lista, casilla, negrita",
        link: "un enlace a otra nota",
        link_how: "escribe [[ y elige un nombre",
        menu: "qué se puede hacer con una nota",
        menu_m: "el botón derecho del ratón sobre ella",
        menu_t: "deja un dedo sobre ella",
        moving: "mover una nota, una imagen, tinta",
        moving_m: "arrástrala",
        moving_t: "deja un dedo sobre ella y luego muévelo",
        several: "elegir varias",
        several_m: "rodéalas arrastrando sobre papel libre",
        several_t: "toma el lazo y rodéalas",
        undo_m: "Ctrl + Z, tantas veces como quieras",
        undo_t: "tantas veces como quieras",
        rest_m: "Deja el puntero sobre un botón y te dirá qué hace.",
        rest_t: "Deja un dedo sobre un botón y te dirá qué hace.",
        more: "más, en las primeras notas",
        t_write: "haz clic en papel libre y escribe ahí",
        t_draw: "el puntero es una pluma",
        t_lasso: "rodea notas y tinta para elegirlas juntas",
        t_back: "a donde estabas antes",
        t_find: "notas y hojas, por las palabras que llevan",
        t_today: "la nota de este día; si no la hay, empieza",
        t_home: "endereza la hoja y la muestra entera",
        t_map: "todos los dados y sus hojas de un vistazo",
        t_present: "una charla: una hoja tras otra, sin las herramientas",
        t_review: "pregunta las tarjetas que tocan: líneas como pregunta :: respuesta",
        t_attach: "mete una imagen, un sonido, una película o un archivo en el cuaderno",
        t_save: "escribe todo en el archivo del cuaderno",
        t_help: "cómo funciona un cuaderno",
        t_level: "las seis hojas de este dado, y el camino a las demás",
        t_threads: "las líneas que van del enlace a la nota",
        t_into: "el dado más pequeño bajo el centro de esta hoja, con seis hojas propias",
        t_out: "de vuelta a la hoja bajo la que está este dado",
        t_beneath: "un dado igual de grande que este, con seis hojas más",
        t_above: "de vuelta arriba, al dado que está sobre este",
        t_roll: "va a una nota cualquiera, al azar",
        t_room: "el mapa en el espacio: gíralo y vuela a una hoja",
        t_tree: "el mapa como lista de nombres, como carpetas",
        t_record: "guarda como nota lo que se dice al micrófono",
        t_import_md: "hace una nota de cada archivo Markdown",
        t_workings: "quita de la vista las primeras notas y el programa; nada se pierde",
        t_share: "pasa el cuaderno a otra aplicación",
        t_history: "cada guardado se conserva: mira uno anterior o recupéralo",
        t_merge: "recoge lo que se cambió en otra copia de este cuaderno",
        t_lock: "cifra el archivo y pide una contraseña",
        t_export_md: "las notas de este dado como archivos Markdown",
        t_reader_copy: "un cuaderno que se puede leer, pero no cambiar",
        t_export_die: "este dado como cuaderno propio",
        t_print: "una diapositiva por página",
        t_run_modules: "deja correr los pequeños programas de este cuaderno",
        t_extract: "lleva las palabras a una nota propia",
        t_connect: "luego haz clic en aquello a lo que debe llevar",
        t_name: "un nombre para este dibujo, para que los enlaces lo encuentren",
        t_reference: "copia una referencia a este mismo lugar",
        t_send_to: "lo lleva a otra hoja",
        t_plugins: "lo que ofrecen los pequeños programas de este cuaderno",
        t_die_menu: "cambiarle el nombre, moverlo, borrarlo o crear otro cerca",
    },
    seed: Seed {
        home: "Kubushka",
        motto: "Lema",
        spiral: "espiral",
        scale: 0.93,
        kubushka: "# Kubushka
*un cuaderno en un dado*

Esto es una hoja de papel. **Haz clic en un sitio libre y escribe** — en Android, deja un dedo ahí. Con **dibujar** el puntero es una pluma, y **guardar** lo guarda todo en este único archivo.

**?** muestra cómo se hace todo, con el ratón o con los dedos. En un móvil está bajo **⋯**.",
        turning: "## Moverse
- **Otra hoja**: pulsa el número de la esquina y elige. O **Ctrl + flecha**; o mueve dos dedos juntos.
- **Al dado bajo una hoja**: **Ctrl + rueda**, o **I**; o separa dos dedos en el centro de la hoja.
- **Salir de nuevo**: al revés, u **O**; o junta dos dedos.
- **Un dado debajo de este**, con seis hojas más: **Av Pág**, y con **Re Pág** se vuelve.
- **La letra pequeña** se acerca con **Alt + rueda**, o con dos dedos. La rueda sola, o un dedo, desplaza la vista.

¿Perdido? El **mapa** muestra todo lo que hay, **atrás** lleva a donde estabas, **encuadrar** endereza la hoja.",
        wells: "## Cómo está hecho
- Una **hoja** es una página, como esta.
- Un **dado** lleva seis hojas, como una carpeta lleva páginas.
- Bajo el centro de cada hoja hay otro dado: una carpeta dentro de la carpeta. Así siempre hay más sitio.
- El número de la esquina es el **nivel**: cuántos dados has entrado. Este dado es el nivel 0.",
        where_to: "## Qué mirar después
- [[Escribir]]: notas, listas, elegir y mover
- [[Enlaces]]: de nota en nota — y tablas, tarjetas, gráficos
- [[Dibujar]]: la pluma
- [[Dados dentro de dados]]: más sitio, y los niveles
- [[Colofón]]: cómo está hecho todo esto; el archivo lleva su propio código fuente",
        writing: "# Escribir
Haz clic en papel vacío y escribe. Haz clic en una nota para cambiarla: mientras el cursor está en ella se ve el marcado; al salir se convierte en tipografía. El pequeño lápiz junto a una nota hace lo mismo — también allí donde un clic en la propia nota seguiría un enlace o marcaría una casilla.

- `# Título` da nombre a una nota
- `**negrita**` `*cursiva*` `~~tachado~~` `==resaltado==`
- [ ] una tarea: haz clic en la casilla
- [x] hecha
  - **Tab** sangra una línea, y crece un esquema

Las letras tienen el tamaño con que se veían cuando empezaste la nota. Acércate y escribirás pequeño — en el margen de una palabra, si quieres.",
        selecting: "## Elegir y mover
- **Palabras**: arrastra sobre ellas. Un segundo clic toma la palabra, un tercero toda la nota.
- **Una nota**: el botón derecho del ratón, o un dedo que descansa sobre ella.
- **Varias**: rodéalas arrastrando sobre papel vacío, o toma el **lazo**.
- **Mover**: arrastra una nota, una imagen, un dibujo. Mientras escribes en una nota, los dos tiradores de sus lados la mueven y fijan su ancho.
- **Llevarse**: **Ctrl + C** copia, **Ctrl + X** corta, **Ctrl + V** suelta, también en otra hoja. Las palabras marcadas en una página web se pueden arrastrar al papel.
- **Deshacer**: **Ctrl + Z**.

Lo elegido tiene una fila de herramientas: **[[ ]]** hace de las palabras un enlace, **conectar** pregunta a dónde deben llevar, **extraer** las pasa a una nota propia, **enviar a** lleva una nota a otra hoja.

En Android, deja un dedo sobre papel vacío y ahí empieza una nota. Un toque en una nota elegida, o en su lápiz, escribe en ella — en el campo de texto del teléfono, con el menú del teléfono. Un toque al lado la deja.",
        media_hint: "También se pueden poner en el papel imágenes, sonido y vídeo — mira [[Imágenes, sonido, cine]], en el dado que descansa bajo esta hoja.",
        styles: "## Estilos
Un bloque entre tres acentos graves con `css` es una hoja de estilo para todo el cuaderno. Alcanza las notas por sus etiquetas (`data-tag`), sus títulos (`data-title`) o todas a la vez (`.note`):

```css
[data-tag=\"Lema\"] {
  color: rgb(122, 35, 24);
  background: #f3dfbd;
  border-left: 4px solid #b5472f;
  border-radius: 4px;
  padding: 6px 10px;
}
```

Todo lo que CSS dice de una caja se pinta: degradados en capas, bordes hechos de imágenes, contornos, `::before` y `::after` — y una `animation` se mueve. La escritura también obedece: su fuente, su tamaño, el espacio entre letras y líneas, las sombras, dónde quedan las líneas.

Todo aquello de lo que está hecha una nota es, para la hoja de estilo, el elemento que una página web tendría allí: un título es `h1`, `h2`, un párrafo `p`, una entrada de una lista `li`, una cita `blockquote`, una celda de una tabla `th` o `td`, las palabras en negrita y en cursiva `b` e `i`, un enlace `a`, una imagen `img` con su leyenda en `alt`. Así, `h2 { color: red }` colorea los títulos escritos con `##`, `li:nth-child(odd)` es una de cada dos entradas, y `[data-tag=\"x\"] img { border-radius: 12px }` redondea las imágenes de las notas con la etiqueta *x*. Se pintan la tinta, un fondo, un borde, espacio por dentro, una sombra, la opacidad y los filtros, la negrita y la cursiva, las líneas bajo las palabras y a través de ellas. Y cada pieza tiene el tamaño dicho, con el espacio dicho a su alrededor: `font-size`, `margin`, `padding` y el grosor de un borde forman parte de cómo se compone la nota, y lo que sigue se desplaza: `h2 { font-size: 30px; margin-top: 24px }`.

Una etiqueta misma — una palabra escrita con `#`, o la etiqueta de una hoja junto a sus puntos — es `.tag`, y la etiqueta *x* es `.tag[data-name=\"x\"]`. Se pintan su tinta, un fondo, un borde, espacio por dentro y una sombra, y se escribe en negrita o en cursiva:

```css
.tag[data-name=\"Lema\"] {
  color: #b5472f;
  font-weight: bold;
}
```",
        styled: "Esta nota lleva la etiqueta #Lema, y la hoja de estilo de al lado la colorea.",
        media: "## Imágenes, sonido, cine
`![un pie de foto](dirección)` en una línea propia muestra lo que hay en la dirección: una imagen, un vídeo, un sonido, un PDF, una página web. Sirven las direcciones de la web y también los archivos que estén junto a este. O suelta un archivo sobre el papel — **adjuntar** hace lo mismo — y viajará dentro del cuaderno.

Un vídeo de YouTube o Vimeo: su dirección en `![](…)`, o el `<iframe …>` que el sitio ofrece para insertarlo. Y un bloque entre tres acentos graves con `html` se muestra como una página viva.

Los scripts de una página así quedan desactivados hasta que haces clic en su cabecera. Tira de la pequeña esquina de una imagen, una película o una página para cambiar su tamaño; queda escrito en su línea: `![un pie|300](dirección)`.
![Kubushka](kubushka.svg)",
        keys: "## Teclas
Mientras no se escribe en ninguna nota — **Esc** sale de ella — cada herramienta tiene su tecla: **W** escribir, **D** dibujar, **L** lazo, **B** atrás, **F** buscar, **T** hoy, **H** encuadrar, **M** mapa, **P** presentar, **A** adjuntar, **G** idioma, **#** las etiquetas de la hoja. **Alt + W**, **D** o **L** cambia de herramienta incluso mientras escribes.

**Ctrl + F** busca: enumera lo que encuentra y lo marca en la hoja.",
        lists: "## Listas
`{{list: filtro}}` en una línea propia enumera todo lo que el filtro deja pasar — una línea por cosa, cada línea un enlace. Estas son las tareas pendientes de este cuaderno:

{{list: is:todo}}

Un filtro se compone de `#etiqueta`, `[[Nombre]]` (enlaza allí), una palabra o `\"varias palabras\"` (las contiene), `sheet:here`, `die:here`, `sheet:#etiqueta`, y `is:note`, `is:task`, `is:todo`, `is:done`, `is:sheet`, `is:drawing`. Un espacio significa *y*, `|` significa *o*, `-` significa *no*, los paréntesis agrupan, `limit:5` acorta la lista. Sin `is:`, una lista contiene notas — y las hojas que llevan la etiqueta pedida, o que se empezaron o cambiaron cuando, o por quien, ella pregunta.",
        sheets: "## Hojas
Una hoja tiene título y etiquetas propias: haz clic en los puntos de su esquina, o pulsa **#** para las etiquetas. **Ctrl + F** encuentra una hoja por su título y por sus etiquetas: `#noche`, o varias a la vez. Esta lleva *noche*, y la hoja de estilo de abajo la alcanza como `.sheet`:

```css
.sheet[data-tag=\"noche\"] {
  background: #1b2238;
  color: #f1e6cd;
}
```

Las notas que hay en ella son `.sheet[data-tag=\"noche\"] .note`. Las listas encuentran estas hojas con `is:sheet #noche`, y lo que hay en ellas con `sheet:#noche`.",
        sheet_ways: "## Señalar una hoja
Una hoja de estilo encuentra una hoja por sus etiquetas, por su número — los puntos, del 1 al 6 — y por su dado, y también las notas que hay en ella:",
        talks: "# Presentaciones
**P** — o *presentar* — convierte el cuaderno en una presentación: las herramientas y los hilos se apartan, y una diapositiva sigue a la otra. **→** o **Espacio** avanza, **←** retrocede, **Esc** la termina.

Con una nota en la mano, sus enlaces son las diapositivas, en el orden en que están escritos: el título de una hoja muestra la hoja entera, cualquier otro enlace la nota a la que lleva, y una lista da una diapositiva por cada una de sus líneas. Sin nota en la mano, las hojas del dado se suceden una tras otra, y tras cada hoja las del dado que lleva encima.

Haz clic en esta nota y luego en *presentar*:",
        tables: "## Tablas
Las líneas que empiezan con `|` son las filas de una tabla; la primera es su cabecera. Un clic en una celda de la cabecera ordena las filas por esa columna. Una celda que dice `=sum`, `=avg`, `=count`, `=min` o `=max` muestra eso de su columna. Los números se leen como están escritos, `3,20` o `3.20`; lo que se calcula se escribe como esta lengua escribe los números.

| Cosa | Precio |
|---|---|
| pan | 3,20 |
| queso | 7,50 |
| vino | 12 |
| en total | =sum |",
        days: "## Días
`@2030-01-05` en una tarea dice cuándo vence. `{{agenda}}` enumera las tareas abiertas que tienen día, día por día; `{{sum: …}}` suma el último número de cada una.

- [ ] pagar el alquiler 950 @2030-01-05
- [ ] llamar al fontanero @2030-01-03

{{agenda}}

{{sum: is:todo sheet:here}}",
        templates: "## Plantillas
Una nota etiquetada `#template/day` es aquello con lo que empieza la nota de un día: **hoy** (**T**) la escribe en la nota nueva, con `{{title}}` y `{{date}}` ya rellenados. Escrita así — fuera de un bloque de código:

```
# Plan del día #template/day
- [ ] 
## Notas del {{title}}
```",
        cards: "## Tarjetas
Una línea `pregunta :: respuesta` es una tarjeta. **repasar** (**R**) pregunta las tarjetas que tocan: **Intro** muestra la respuesta, **1** a **4** dicen cómo fue — otra vez, difícil, bien, fácil — y la tarjeta vuelve tras un tiempo que crece con cada buena respuesta.

Una tarjeta puede ocupar varias líneas y contener todo lo que contiene una nota — una imagen, un vídeo, un sonido, una fórmula. A una línea que termina en `::` le responden las líneas que siguen, hasta la próxima línea vacía; y alrededor de una línea que es solo `::`, las líneas de arriba preguntan y las de abajo responden.

- kubushka :: un dado
- quine :: un programa que se escribe a sí mismo

los tres primeros números primos ::
2
3
5",
        formulas: "## Fórmulas y código
Entre signos de dólar va una fórmula, escrita como en TeX: `$a^2 + b^2 = c^2$` dentro de una línea, `$$…$$` en una línea propia. Un bloque de código que nombra su lenguaje se colorea.",
        finding: "## Reencontrar
**buscar** (**F**), antes de que se escriba nada, ofrece las notas fijadas (★) y las últimas visitadas (↺); el botón **★** fija las notas seleccionadas. **↑ ↓** recorren los resultados, **Intro** abre el marcado. Deja el puntero sobre un enlace y la nota a la que lleva se muestra al lado. Donde el nombre de la nota seleccionada se dice sin enlace, **[[ ]]** lo convierte en uno. Cambia un título y los enlaces que llevan a él cambian con él.",
        pen: "## La pluma
Con **dibujar**, una bandeja ofrece seis colores y tres puntas: la pluma, un marcador ancho que deja ver el papel y una goma que quita las líneas que toca. Mantén la pluma quieta un instante al final de una línea, y una línea torpe se vuelve recta, un círculo torpe redondo, un recuadro torpe cuadrado.",
        keeping: "## Conservar
El botón **⋯** guarda lo que se usa menos. **historial** (**Y**) enumera lo que el archivo contenía en cada guardado; un clic muestra una versión, **restaurar** la recupera — y **Ctrl + Z** lo deshace. **fusionar una copia** incorpora una copia de este cuaderno que se cambió en otro lugar, nota por nota. **exportar este dado** escribe el dado a la vista como un cuaderno propio. **imprimir la charla** (**Ctrl + P**) imprime una diapositiva por página, y **grabar** conserva lo que se dice al micrófono. **papel oscuro** vuelve oscuro el papel y clara la tinta, **papel claro** lo deshace; si no se toca, el papel sigue al dispositivo. Donde el navegador puede pasar un archivo a otra aplicación —sobre todo en un teléfono—, **compartir** entrega el cuaderno, guardado tal como está.",
        again_note: "## Una y otra vez
Un día seguido de `+1w` vuelve, semana tras semana; `+3d`, `+2w`, `+1m` y `+1y` cuentan en días, semanas, meses y años. Marca una tarea así y no desaparece: su día pasa a la próxima vez, y la casilla vuelve a estar abierta.

- [ ] regar las plantas @2026-01-05+1w
- [ ] leer el contador @2026-01-01+1m",
        month: "## El mes
`{{calendar}}` muestra este mes: el día en que algo vence está marcado, hoy va en negrita, y debajo figura, día por día, lo que vence. `{{calendar: +1}}` es el mes que viene, `{{calendar: 2030-01}}` un mes por su nombre. Un filtro lo acota como en cualquier lista, y `is:note` deja entrar las notas que llevan un día — un cumpleaños `@1815-12-10+1y` vuelve cada año.

{{calendar}}",
        charts: "## Gráficos
`{{chart}}` debajo de una tabla la dibuja: la primera columna da nombre a las barras, y cada columna de números es una serie de ellas. `{{chart: line}}` traza líneas en su lugar, y el nombre de una columna — `{{chart: Lluvia}}` — dibuja solo esa columna.

| Mes | Lluvia | Sol |
|---|---|---|
| marzo | 41 | 120 |
| abril | 38 | 170 |
| mayo | 55 | 210 |
| junio | 62 | 230 |

{{chart}}",
        matrices: "## Matrices y casos
Lo que TeX escribe entre `begin` y `end` también funciona: `pmatrix`, `bmatrix` y `vmatrix` disponen sus elementos en filas y columnas, `cases` distingue casos, y `aligned` pone líneas una debajo de otra, alineadas donde está el `&`. Haz clic en esta nota para ver cómo está escrito.",
        arrows: "## Flechas que se agarran
Traza una línea de una nota a otra y mantén la pluma quieta al final: se convierte en una flecha que se agarra a las dos. Mueve cualquiera de las notas, y la flecha la sigue; quita una, y la flecha se va con ella. La de esta hoja viene de la nota sobre la pluma.",
        lock_note: "## La cerradura
**⋯ → archivo → cerrar con llave** pide una contraseña, dos veces. Desde entonces el archivo se escribe cifrado — las notas, sus versiones anteriores, los archivos que llevan — y pide la contraseña al abrirse; el borrador que guarda el navegador también queda sellado. Una contraseña vacía, dos veces, quita la cerradura. Nadie más guarda la contraseña: si se olvida, las notas se pierden. El programa y su código fuente siguen siendo legibles — no son ningún secreto.",
        markdown: "## Markdown, de ida y vuelta
**⋯ → añadir → importar Markdown** toma archivos Markdown — o una carpeta entera, comprimida en zip — y hace de cada uno una nota, en un dado propio. Las imágenes elegidas con ellos viajan también, y los enlaces de archivo a archivo se vuelven enlaces de nota a nota. **exportar como Markdown** escribe las notas del dado a la vista como archivos así, reunidos en uno solo, con los archivos que muestran. Los dibujos se quedan.",
        readers: "## Una copia para lectores
**⋯ → archivo → copia para lectores** escribe el dado a la vista como un cuaderno que se puede leer, girar, consultar y presentar, pero no cambiar. Es una cortesía, no una cerradura: quien abra el archivo en un editor aún puede cambiarlo.",
        together: "## Dos ordenadores
Un cuaderno guardado en una carpeta compartida o en un servidor puede guardarse en otro lugar mientras está abierto aquí. De vez en cuando mira su archivo e incorpora lo que el otro guardó, nota por nota — en cuanto se deja la nota que se está escribiendo. Si aquí no había nada sin guardar, el cuaderno es entonces lo que es el archivo; si no, **guardar** escribe las dos cosas juntas. El programa propio de Kubushka, en el ordenador o en el teléfono, puede guardar por sí solo un momento después de que se deja de escribir, si se le indica: entonces cada uno de los dos dispositivos sigue de cerca al otro. Y lo que aún no se ha guardado no se pierde con la ventana: el navegador conserva un borrador, con los archivos añadidos desde entonces.",
        day_form: "Un día se escribe con el año delante — `@2030-01-05` — igual en todos los idiomas; al salir de la nota se muestra como lo escribe este idioma, y también puede teclearse así.",
        mod_intro: "## Módulos y plugins
Un cuaderno puede llevar su propio programa: JavaScript, escrito en un bloque de código llamado `module` o `plugin`. Un módulo hace cosas que una nota puede llamar: macros, widgets, filtros, órdenes, sumas. Un plugin además puede actuar: botones bajo **⋯**, momentos de los que se le avisa, caminos para salir del cuaderno y para entrar en él.",
        mod_room: "## Un cuarto cerrado
Estos bloques se ejecutan apartados de la página: sin red, sin archivos, sin nada más que lo que se les entrega. Lo que llega en un cuaderno de otra parte no se ejecuta hasta que lo permitas — **⋯**, **ejecutar los módulos**; lo que escribes aquí tú mismo se ejecuta enseguida. `{{modules}}` enumera cada bloque: ✓ se ejecuta, ◌ espera, ⚠ ha fallado.",
        mod_macro: "## Macros
`kubushka.macro(name, fn)`: donde está `{{name: …}}` se muestra lo que la función devuelve — Markdown, en una línea propia o en medio de una.",
        mod_widget: "## Widgets
`kubushka.widget(name, draw, click)` dibuja. `draw(args, g)` fija un tamaño y pinta con `g.rect`, `g.line`, `g.circle`, `g.path` y `g.text`, en la tinta de la hoja. Lo que `click(args, at)` devuelve se escribe en la nota en lugar de los argumentos anteriores — así un widget conserva lo que muestra, y **Ctrl+Z** lo deshace. Haz clic en el medidor.",
        mod_filter: "## Filtros y órdenes
`kubushka.filter(name, fn)` crea una palabra para las listas: `name:…` deja pasar aquello a lo que la función dice que sí. `kubushka.sorter(name, fn)` crea un orden: `sort:name` ordena según lo que la función devuelve. Ambas reciben una cosa, con `text`, `tags`, `kind` y `due`.",
        mod_calc: "## Sumas propias
`kubushka.calc(name, fn)` saca un número de lo que una lista encuentra: la función recibe el último número de cada elemento, y `{{name: …}}` muestra lo que devuelve, escrito como esta lengua escribe los números.",
        mod_command: "## Comandos
`kubushka.command(label, fn)` pone un botón bajo **⋯** — solo puede hacerlo un bloque llamado `plugin`. La función recibe la nota que se tiene entre manos y puede cambiarla con `kubushka.change`, escribir otra con `kubushka.add` o decir algo con `kubushka.say`; **Ctrl+Z** lo deshace. Un widget también puede ser un botón: este ordena la lista de abajo.",
        mod_hook: "## Momentos
`kubushka.on(moment, fn)` permite que un plugin se entere de lo que pasa: `open` cuando se abre el cuaderno; `leave` cuando se deja una nota después de escribir en ella — lo que la función devuelve pasa a ser el texto de la nota —; `save` cuando el cuaderno se ha guardado. Con este: escribe `@today` o `@tomorrow` en una tarea y deja la nota.",
        mod_export: "## Salidas
`kubushka.exporter(label, how, fn)` pone una salida bajo **⋯**: la función recibe lo que encuentra el filtro indicado en `how`, y lo que devuelve se guarda como archivo. Esta escribe las tareas abiertas que tienen día como archivo de calendario; llevadas a un calendario, traen un recordatorio.",
        mod_import: "## Entradas
`kubushka.importer(label, how, fn)` pone una entrada bajo **⋯**: se elige un archivo, la función recibe su texto, y cada texto que devuelve se convierte en una nota. Esta hace una tabla de un archivo de valores separados por comas.",
        mod_iface: "## Interfaces
Lo que hace un bloque puede usarlo otro: `kubushka.provide(name, what)` ofrece funciones bajo un nombre, `kubushka.use(name)` las toma, sea cual sea el orden de los bloques. Así un módulo puede ser la herramienta de otros.",
        mod_api: "## Lo que un bloque puede pedir
`kubushka.notes(filter)` y `kubushka.tasks(filter)` dan lo que un filtro encuentra, cada cosa con `id`, `kind`, `text`, `tags`, `due` y `n`, su último número. `kubushka.today()`, `kubushka.lang` y `kubushka.night` dicen cómo están las cosas; `kubushka.number(n)` y `kubushka.date(day)` escriben como lo hace esta lengua. Un plugin puede además `kubushka.change(id, text)`, `kubushka.add(text)`, `kubushka.save(file, text)` y `kubushka.run(label)`. Una función que no vuelve se detiene.",
        mod_sort: "Ordenar la lista",
        mod_ics: "Tareas como calendario",
        mod_csv: "Tabla desde un archivo",
        mirror_note: "## Palabras para cada lector
La hoja a la vista está también como texto llano, bajo la imagen: un lector de pantalla lee las notas en su orden, con títulos, listas, enlaces y casillas para marcar; la búsqueda del navegador encuentra lo escrito, y su traducción pone la hoja en otra lengua.",
        plain_note: "## Fuera de la vista
**⋯ → vista → ocultar las explicaciones** guarda cómo funciona el cuaderno: estas primeras notas, su código fuente, toda nota con la etiqueta `#workings` y todo lo que hay en una hoja etiquetada `workings`. Nada se pierde: sigue en el archivo, y lo que contiene de programa sigue funcionando. Un dado que no contenía otra cosa queda cerrado mientras tanto: no se entra, nada se sobrescribe. **⋯ → vista → mostrar las explicaciones** lo trae de vuelta, y también **?**.",
        chance_note: "## El azar
**⋯ → ir a → tirar el dado** (X) cae en alguna nota, esté donde esté. `{{roll: #tag}}` es un botón para una de las cosas que encuentra un filtro, y `sort:random` pone una lista en otro orden cada día.

{{roll}}",
        board_note: "## Un tablero
`{{board: todo doing done}}` pone en columnas lo que lleva estas etiquetas. « y » mueven una cosa a la columna de al lado; llevada — con el puntero, o con un dedo que se ha posado en ella — va a cualquier columna. Su etiqueta se reescribe allí donde está.

- [ ] sembrar #todo
- [ ] regar #doing
- [x] cosechar #done

{{board: todo doing done sheet:here}}",
        film_note: "## Las versiones como película
Mientras se mira una versión anterior (**⋯ → archivo → historial**), ‹ y › retroceden y avanzan una versión, ▶ las muestra una tras otra, y debajo hay una marca por cada una: toca una, o recórrelas. La hoja se queda donde está, así se ve una nota como era entonces, y después. **restaurar** recupera la que se muestra.",
        mod_block: "## Bloques que se dibujan
`kubushka.block(name, draw, click)` da un rostro a un bloque cercado: lo que hay entre las cercas se entrega a `draw`, y lo que devuelve `click` se escribe allí en su lugar. Este dibuja filas de `#` y `.` como cuadrados; un clic da la vuelta a uno.",
        mod_leave: "## Permiso, bloque a bloque
El programa que vino de otra parte espera. Hasta entonces, una nota muestra *⋯ → ejecutar los módulos* allí donde llama a un bloque así. **⋯ → ejecutar los módulos** lista lo que espera: tocar un bloque lo muestra, **ejecutar** deja correr ese, **todos** todos. Para llevar un módulo a otro cuaderno, elige su nota y **⋯ → archivo → exportar como Markdown**; allí, **⋯ → añadir → importar Markdown** lo pone en la hoja a la vista, donde espera permiso.",
        meta_note: "## Lo que una hoja sabe de sí misma\nCada hoja guarda cuándo fue **creada** y cuándo fue **modificada** por última vez — y por quién, en cuanto hayas dicho quién eres. Haz clic en los puntos de la esquina de una hoja o pulsa **#**: bajo sus etiquetas está lo que se sabe de ella, y allí se pregunta por **tu nombre**. El nombre se queda en este navegador; va a las hojas que cambias y a ningún otro sitio.\n\nUna lista puede preguntar por todo ello: `modified:today`, `modified:week`, `created:<2027-01-01`, `created:>=-30`, `creator:me`, `modifier:ada` — y `sort:modified` pone primero lo último que se cambió. `{{sheet}}` en una nota lo dice de la hoja en la que está (una raya mientras no se sepa nada):\n\n{{sheet}}\n\nModificadas esta semana:\n{{list: is:sheet modified:week sort:modified limit:5}}",
        sheet_tag: "noche",
        links: "# Enlaces
`[[Nombre]]` lleva a la nota cuyo título es *Nombre*. Si aún no existe, seguir el enlace la empieza. `[[Nombre|otras palabras]]` muestra otras palabras, `#etiqueta` abrevia `[[etiqueta]]`, y `((b7))` señala un único bloque — **ref** copia un puntero así. Mientras escribes un enlace, bajo el cursor se ofrecen los nombres a los que podría llevar: **↑ ↓** eligen, **Intro** o **Tab** escribe uno, y también un clic o un toque; **Esc** los despide.

Cada enlace es también un **hilo**, tendido de la palabra a su nota — o que parte hacia ella, cuando la nota no está a la vista. Haz clic en un hilo para recorrerlo; **atrás** te devuelve. El cuadrado con un hilo, en la esquina, oculta todos los hilos y los vuelve a mostrar; en un móvil está bajo **⋯ → vista**.",
        backlinks: "## Retroenlaces
Pon el cursor en una nota: las notas que enlazan *hacia* ella aparecen en su esquina superior derecha, cada una con la línea donde está su enlace. Casi todo enlaza a [[Kubushka]].",
        transclusion: "## Transclusión
`![[Nombre]]` muestra la nota misma, viva:
![[Lema]]",
        motto_note: "# Lema
*Alea iacta est* — la suerte está echada.",
        drawing: "# Dibujar
Elige **dibujar**: el puntero es una pluma. Con el ratón, los trazos lentos salen anchos y los rápidos finos; un lápiz óptico dibuja tan fuerte como aprietes.",
        sketches: "Lanza un lazo alrededor de algo de tinta y elige **nombrar**. Ahora es una nota como cualquier otra: [[espiral]] lleva a ella, y `![[espiral]]` la muestra —
![[espiral]]",
        inklink: "Los dibujos también enlazan: selecciona uno, **conectar**, haz clic en una nota. La espiral lleva al [[Lema]].",
        dice: "# Dados dentro de dados
Cada hoja tiene un dado bajo su centro. Se deja ver al entrar en él.",
        zoom_in: "Acércate — **Ctrl + rueda**, o un pellizco — y entras directamente en él. Lleva una nota: [[Dentro]].",
        spin: "**Ctrl + arrastrar** gira el dado que esté bajo el puntero: aquel en el que estás, o el pequeño del centro mientras se ve. Sus caras siempre quedan derechas.",
        zoom_out: "*Aléjate*, y este dado también descansa bajo una hoja.",
        levels: "## Niveles
El dado con el que empieza un cuaderno es el **nivel 0**: cada paso hacia dentro cuenta uno más, cada paso hacia fuera uno menos. El número está en un pequeño marco en la esquina de cada hoja. Púlsalo para ver las seis hojas de este dado, el mapa en **2D** y **3D**, y los niveles en el camino que atraviesa esa hoja. Un dado se mueve en el mapa: su menú — **⋮**, o en 3D el círculo que tiene encima — muestra en imágenes adónde puede ir: encima de otro, debajo, bajo una hoja, un nivel hacia dentro o hacia fuera.

**3D**: arrastra para girar, haz clic en una hoja o en un hilo para volar hasta allí. Allí las etiquetas de una hoja están escritas sobre la hoja. **C** trae al centro el dado bajo el puntero, y el espacio gira entonces a su alrededor. El círculo sobre un dado abre su menú: cambiarle el nombre, moverlo, borrarlo.",
        inside: "# Dentro
Estás en un dado que descansa bajo una hoja del dado del que vienes. Bajo sus seis hojas también hay dados.

[[Dados dentro de dados|Volver a salir]] — o seguir adelante.",
        colophon: "# Colofón
Kubushka es un **quine**. El archivo que abriste contiene un programa en Rust compilado a WebAssembly, todo el código fuente de ese programa, y tus notas. **guardar** vuelve a escribir los tres; una copia que nadie ha tocado se guarda idéntica a sí misma, byte por byte.

El código fuente no está escondido. Está escrito en letra pequeña en los dados que descansan bajo esta hoja: seis dados bajo uno, un archivo por hoja. **Ctrl + rueda** entra, **Alt + rueda** es la lupa. O sigue:
",
        made: "## Cómo está hecho
`./build.sh` compila el crate a wasm y ejecuta **weave**, un pequeño programa en Rust que une wasm, código fuente y notas en una sola página. Sin crates ni frameworks: `std`, un canvas y tinta.",
    },
};
