//! Portuguese.

use crate::i18n::{Help, Lang, Seed, Ui};

pub static LANG: Lang = Lang {
    code: "pt",
    name: "Português",
    rtl: false,
    ui: Ui {
        write: "escrever",
        draw: "desenhar",
        lasso: "laço",
        back: "voltar",
        find: "procurar",
        today: "hoje",
        overview: "mapa",
        home: "início",
        save: "salvar",
        attach: "anexar",
        present: "apresentar",
        help: "?",
        bold: "N",
        italic: "I",
        strike: "R",
        mark: "M",
        code: "código",
        extract: "extrair",
        connect: "conectar",
        bigger: "aumentar",
        smaller: "diminuir",
        name: "nomear",
        reference: "ref",
        delete: "apagar",
        copy: "copiar",
        cut: "cortar",
        send_to: "enviar para",
        sent_to: "enviado para {}",
        paste: "colar",
        linked_from: "links vindos de",
        in_other_books: "links vindos de outros cadernos",
        book_elsewhere: "links para outros cadernos levam até lá no lançador e no app",
        no_such_book: "esse caderno não está na pasta",
        find_prompt: "procurar",
        name_prompt: "nome",
        new_note: "nova nota “{}”",
        a_sketch: "um desenho",
        sketch_named: "desenho “{}”",
        language: "idioma",
        loading: "carregando…",
        unloadable: "não é possível mostrar",
        open_here: "clique para abrir aqui",
        open_tab: "clique para abrir numa nova aba",
        scripts_off: "scripts desligados: clique para executá-los",
        scripts_on: "scripts em execução: clique para interrompê-los",
        sheet_tags_prompt: "etiquetas desta folha",
        sheet_name_prompt: "título desta folha",
        die_name_prompt: "nome deste dado",
        connect_hint: "clique naquilo para onde isto deve apontar — Esc cancela",
        not_on_sheet: "isso ainda não está em nenhuma folha",
        no_such_name: "não há nada com esse nome",
        copied: "copiado",
        copied_ref: "{} copiado — cole em qualquer nota",
        nowhere_back: "não há para onde voltar",
        nothing_undo: "nada para desfazer",
        nothing_redo: "nada para refazer",
        note_exists: "já existe uma nota com esse nome",
        nothing_to_link: "não há nada ali para onde apontar",
        connected: "conectado",
        self_link: "nada pode apontar para si mesmo",
        saved: "salvo — o arquivo agora contém a si mesmo, e isto",
        not_saved: "não foi salvo",
        changed_elsewhere: "o arquivo mudou desde que foi aberto — escolha onde salvar isto",
        saved_elsewhere: "salvo em outro lugar — {}",
        draft: "retomado de onde parou — ainda não salvo no arquivo",
        attached: "{} agora viaja dentro do caderno",
        too_big: "{} é grande demais para viajar dentro do caderno",
        relinked: "links que seguem o novo nome: {}",
        mentioned_in: "mencionado em",
        review: "revisar",
        show_answer: "mostrar",
        again: "de novo",
        hard: "difícil",
        good: "bom",
        easy: "fácil",
        nothing_due: "nenhum cartão a revisar",
        record: "gravar",
        no_mic: "sem microfone para gravar",
        history: "histórico",
        restore: "restaurar",
        no_versions: "ainda não há versões anteriores: cada salvamento guarda uma",
        looking_back: "esta é uma versão anterior: restaure-a ou saia dela primeiro",
        merge: "fundir uma cópia",
        merged: "fundido: {}",
        not_a_notebook: "esse arquivo não é um caderno",
        export_die: "exportar este dado",
        the_die: "o dado",
        die_beneath: "o dado de baixo",
        die_above: "o dado de cima",
        level_n: "nível {}",
        die_to_level: "passar o dado para o nível {}",
        go: "ir para",
        add: "adicionar",
        view: "ver",
        file: "arquivo",
        plugins: "plugins",
        help_me: "ajuda",
        die_into: "para o dado sob esta folha",
        die_out: "para fora deste dado",
        new_die: "novo dado",
        move_to: "mover",
        above: "em cima",
        beneath: "em baixo",
        tree: "em árvore",
        rename: "mudar o nome",
        new_above: "novo dado em cima",
        new_beneath: "novo dado em baixo",
        new_on_sheet: "novo dado na folha {}",
        move_up: "para cima",
        move_down: "para baixo",
        move_to_sheet: "passar para a folha {}",
        delete_sure: "apagar mesmo, com tudo o que contém ({})",
        print: "imprimir a palestra",
        original: "como era no início",
        lock: "trancar",
        password: "senha",
        password_again: "mais uma vez",
        wrong_password: "senha errada",
        locked: "trancado — de agora em diante é salvo cifrado",
        unlocked: "a tranca foi tirada",
        no_lock: "aqui não há cifra: abra o caderno do disco, de localhost ou por https",
        import_md: "importar Markdown",
        export_md: "exportar como Markdown",
        imported: "{} notas importadas",
        reader_copy: "cópia para leitores",
        read_only: "uma cópia para leitores: fica como está",
        dark_paper: "papel escuro",
        light_paper: "papel claro",
        share: "compartilhar",
        run_modules: "executar os módulos",
        modules_wait: "{} trechos de programa esperam a sua permissão: ⋯",
        undo: "desfazer",
        redo: "refazer",
        sheet_n: "folha {}",
        run_all: "todos",
        run_one: "executar",
        roll: "lançar o dado",
        nothing_to_roll: "não há nada para sortear",
        earlier: "antes",
        later: "depois",
        play: "reproduzir",
        pause: "pausa",
        hide_workings: "ocultar as explicações",
        hide_threads: "ocultar os fios",
        show_threads: "mostrar os fios",
        whole_screen: "ecrã inteiro",
        whole_screen_off: "sair do ecrã inteiro",
        show_workings: "mostrar as explicações",
        created: "criada",
        modified: "alterada",
        your_name: "seu nome",
        aria: "Kubushka: um caderno sobre um dado",
        file_kind: "Caderno Kubushka",
    },
    help: Help {
        title: "Como funciona um caderno",
        idea: "A ideia",
        about: "Andar por aqui",
        writing: "Escrever",
        sheet: "Uma folha",
        sheet_is: "é uma página. Escreva e desenhe nela onde quiser.",
        die: "Um dado",
        die_is: "tem seis folhas, como uma pasta tem páginas.",
        under: "Um dado sob uma folha",
        under_is: "está sob o meio de cada uma: uma pasta dentro da pasta. Assim há sempre mais espaço.",
        beneath: "Um dado por baixo de outro",
        beneath_is: "é do mesmo tamanho e tem mais seis folhas.",
        level: "O número no canto",
        level_is: "é o nível: em quantos dados já entrou.",
        six: "outra folha deste dado",
        six_how: "carregue no número no canto da folha",
        next: "a folha ao lado",
        next_m: "Ctrl + seta, ou Ctrl + arrastar",
        next_t: "mova dois dedos juntos sobre o vidro",
        wheel_in: "Ctrl + roda, para a frente",
        into_t: "afaste dois dedos no meio da folha, até o dado encher a janela",
        wheel_out: "Ctrl + roda, para trás",
        out_t: "junte dois dedos sobre uma folha inteira",
        small: "letras miúdas",
        small_m: "Alt + roda aproxima-as, a roda sozinha desloca",
        small_t: "afaste dois dedos; um dedo desloca",
        new_note: "uma nota nova",
        new_m: "clique no papel livre e escreva",
        new_t: "toque no papel livre e escreva",
        new_a: "mantenha um dedo parado no papel livre",
        change: "mudar uma nota",
        change_m: "clique nela, ou no pequeno lápis ao lado",
        change_t: "toque nela, ou no pequeno lápis ao lado",
        change_a: "toque no pequeno lápis ao lado",
        shape: "título, lista, caixa, negrito",
        link: "um link para outra nota",
        link_how: "escreva [[ e escolha um nome",
        menu: "o que se pode fazer com uma nota",
        menu_m: "o botão direito do mouse sobre ela",
        menu_t: "mantenha um dedo sobre ela",
        moving: "mover uma nota, uma imagem, tinta",
        moving_m: "arraste",
        moving_t: "mantenha um dedo em cima, depois mova",
        several: "escolher várias",
        several_m: "arraste à volta delas no papel livre",
        several_t: "pegue no laço e desenhe à volta delas",
        undo_m: "Ctrl + Z, quantas vezes quiser",
        undo_t: "quantas vezes quiser",
        rest_m: "Deixe o ponteiro sobre um botão, e ele diz o que faz.",
        rest_t: "Mantenha um dedo sobre um botão, e ele diz o que faz.",
        more: "mais, nas primeiras notas",
        t_write: "clique no papel livre e escreva ali",
        t_draw: "o ponteiro é uma pena",
        t_lasso: "desenhe à volta de notas e tinta para as escolher juntas",
        t_back: "para onde estava antes",
        t_find: "notas e folhas, pelas palavras que têm",
        t_today: "a nota deste dia; começa se ainda não houver",
        t_home: "endireita a folha e mostra-a inteira",
        t_map: "todos os dados e as suas folhas de relance",
        t_present: "uma palestra: uma folha após a outra, sem as ferramentas",
        t_review: "pergunta os cartões do dia: linhas como pergunta :: resposta",
        t_attach: "põe uma imagem, um som, um filme ou um arquivo no caderno",
        t_save: "escreve tudo no arquivo do próprio caderno",
        t_help: "como funciona um caderno",
        t_level: "as seis folhas deste dado, e o caminho para as outras",
        t_threads: "as linhas que vão do link à nota",
        t_into: "o dado menor sob o meio desta folha, com seis folhas suas",
        t_out: "de volta à folha sob a qual está este dado",
        t_beneath: "um dado do tamanho deste, com mais seis folhas",
        t_above: "de volta acima, ao dado que está sobre este",
        t_roll: "vai a uma nota qualquer, ao acaso",
        t_room: "o mapa no espaço: gire-o e voe até uma folha",
        t_tree: "o mapa como lista de nomes, como pastas",
        t_record: "guarda como nota o que se diz ao microfone",
        t_import_md: "faz uma nota de cada arquivo Markdown",
        t_workings: "tira da vista as primeiras notas e o programa; nada se perde",
        t_share: "passa o caderno a outro aplicativo",
        t_history: "cada gravação fica guardada: veja uma anterior ou recupere-a",
        t_merge: "recolhe o que mudou noutra cópia deste caderno",
        t_lock: "cifra o arquivo e pede uma senha",
        t_export_md: "as notas deste dado como arquivos Markdown",
        t_reader_copy: "um caderno que se pode ler, mas não mudar",
        t_export_die: "este dado como um caderno próprio",
        t_print: "um slide por página",
        t_run_modules: "deixa correr os pequenos programas deste caderno",
        t_extract: "leva as palavras para uma nota só delas",
        t_connect: "depois clique naquilo a que isto deve levar",
        t_name: "um nome para este desenho, para os links o encontrarem",
        t_reference: "copia uma referência a este exato lugar",
        t_send_to: "leva-o para outra folha",
        t_plugins: "o que oferecem os pequenos programas deste caderno",
        t_die_menu: "mudar-lhe o nome, movê-lo, apagá-lo ou criar outro por perto",
    },
    seed: Seed {
        home: "Kubushka",
        motto: "Lema",
        spiral: "espiral",
        scale: 0.98,
        kubushka: "# Kubushka
*um caderno num dado*

Isto é uma folha de papel. **Clique num lugar livre e escreva** — no Android, mantenha ali um dedo. Com **desenhar** o ponteiro é uma pena, e **salvar** guarda tudo neste único arquivo.

**?** mostra como tudo se faz, com o mouse ou com os dedos. Num telemóvel está em **⋯**.",
        turning: "## Andar por aqui
- **Outra folha**: carregue no número no canto e escolha. Ou **Ctrl + seta**; ou mova dois dedos juntos.
- **Para o dado sob uma folha**: **Ctrl + roda**, ou **I**; ou afaste dois dedos no meio da folha.
- **Sair de novo**: ao contrário, ou **O**; ou junte dois dedos.
- **Um dado por baixo deste**, com mais seis folhas: **Page Down**, e **Page Up** para voltar.
- **As letras miúdas** aproximam-se com **Alt + roda**, ou com dois dedos. A roda sozinha, ou um dedo, desloca a vista.

Perdido? O **mapa** mostra tudo o que há, **voltar** leva aonde estava, **início** endireita a folha.",
        wells: "## Como é feito
- Uma **folha** é uma página, como esta.
- Um **dado** tem seis folhas, como uma pasta tem páginas.
- Sob o meio de cada folha há outro dado: uma pasta dentro da pasta. Assim há sempre mais espaço.
- O número no canto é o **nível**: em quantos dados já entrou. Este dado é o nível 0.",
        where_to: "## O que ver a seguir
- [[Escrever]]: notas, listas, escolher e mover
- [[Links]]: de nota em nota — e tabelas, cartões, gráficos
- [[Desenhar]]: a pena
- [[Dados dentro de dados]]: mais espaço, e os níveis
- [[Colofão]]: como tudo isto é feito; o arquivo traz o seu próprio código-fonte",
        writing: "# Escrever
Clique no papel em branco e escreva. Clique numa nota para alterá-la: enquanto o cursor está nela, a marcação fica à vista; ao sair, a marcação dá lugar à tipografia. O pequeno lápis ao lado de uma nota faz o mesmo — também onde um clique na própria nota seguiria um link ou marcaria uma caixa.

- `# Título` dá nome a uma nota
- `**negrito**` `*itálico*` `~~riscado~~` `==marcado==`
- [ ] uma tarefa: clique na caixinha
- [x] feita
  - **Tab** recua uma linha, e uma estrutura de tópicos vai crescendo

As letras ficam do tamanho que aparentavam quando a nota foi iniciada. Aproxime-se e a escrita sai miúda — na margem de uma palavra, se quiser.",
        selecting: "## Escolher e mover
- **Palavras**: arraste sobre elas. Um segundo clique apanha a palavra, um terceiro a nota inteira.
- **Uma nota**: o botão direito do mouse, ou um dedo que repousa nela.
- **Várias**: arraste à volta delas no papel vazio, ou pegue no **laço**.
- **Mover**: arraste uma nota, uma imagem, um desenho. Enquanto escreve numa nota, as duas pegas dos lados movem-na e acertam a sua largura.
- **Levar consigo**: **Ctrl + C** copia, **Ctrl + X** recorta, **Ctrl + V** pousa, também noutra folha. Palavras marcadas numa página web podem ser arrastadas para o papel.
- **Voltar atrás**: **Ctrl + Z**.

O que está escolhido tem uma fileira de ferramentas: **[[ ]]** faz das palavras um link, **conectar** pergunta aonde devem levar, **extrair** passa-as para uma nota própria, **enviar para** leva uma nota para outra folha.

No Android, mantenha um dedo no papel vazio e ali começa uma nota. Um toque numa nota escolhida, ou no seu lápis, escreve nela — no campo de texto do próprio telemóvel, com o menu do telemóvel. Um toque ao lado deixa a nota.",
        media_hint: "Imagens, som e filme também cabem no papel — veja [[Imagens, som, filme]], no dado que repousa sob esta folha.",
        styles: "## Estilos
Um bloco delimitado por três acentos graves, com `css`, é uma folha de estilo para o caderno inteiro. Ela chega às notas pelas etiquetas (`data-tag`), pelos títulos (`data-title`) ou a todas de uma vez (`.note`):

```css
[data-tag=\"Lema\"] {
  color: rgb(122, 35, 24);
  background: #f3dfbd;
  border-left: 4px solid #b5472f;
  border-radius: 4px;
  padding: 6px 10px;
}
```

Tudo o que o CSS diz sobre uma caixa é pintado: gradientes em camadas, bordas feitas de imagens, contornos, `::before` e `::after` — e uma `animation` anda. A escrita também obedece: a fonte, o tamanho, o espaço entre letras e linhas, as sombras, o lugar das linhas.

Tudo aquilo de que uma nota é feita é, para a folha de estilo, o elemento que uma página web teria ali: um título é `h1`, `h2`, um parágrafo `p`, uma entrada de uma lista `li`, uma citação `blockquote`, uma célula de uma tabela `th` ou `td`, as palavras em negrito e em itálico `b` e `i`, uma ligação `a`, uma imagem `img` com a sua legenda em `alt`. Assim, `h2 { color: red }` pinta os títulos escritos com `##`, `li:nth-child(odd)` é uma em cada duas entradas, e `[data-tag=\"x\"] img { border-radius: 12px }` arredonda as imagens das notas com a etiqueta *x*. São pintados a tinta, um fundo, uma borda, espaço por dentro, uma sombra, a opacidade e os filtros, o negrito e o itálico, as linhas por baixo das palavras e através delas. E cada peça tem o tamanho dito, com o espaço dito à sua volta: `font-size`, `margin`, `padding` e a espessura de uma borda fazem parte da composição da nota, e o que se segue desloca-se — `h2 { font-size: 30px; margin-top: 24px }`.

Uma etiqueta em si — uma palavra escrita com `#`, ou a etiqueta de uma folha ao lado das suas pintas — é `.tag`, e a etiqueta *x* é `.tag[data-name=\"x\"]`. São pintados a sua tinta, um fundo, uma borda, espaço por dentro e uma sombra, e ela é escrita em negrito ou em itálico:

```css
.tag[data-name=\"Lema\"] {
  color: #b5472f;
  font-weight: bold;
}
```",
        styled: "Esta nota leva a etiqueta #Lema — e é a folha de estilo ao lado que a pinta.",
        media: "## Imagens, som, filme
`![uma legenda](endereço)` sozinho numa linha mostra o que há no endereço: uma imagem, um filme, um som, um PDF, uma página da web. Valem endereços da web, e também arquivos que estejam ao lado deste. Ou solte um arquivo sobre o papel — **anexar** faz o mesmo — e ele passa a viajar dentro do caderno.

Um filme no YouTube ou no Vimeo: o endereço dele em `![](…)`, ou o `<iframe …>` que o site oferece para incorporação. E um bloco delimitado por três acentos graves, com `html`, é mostrado como uma página viva.

Os scripts de uma página assim ficam desligados até que se clique no cabeçalho dela. Puxe o cantinho de uma imagem, de um filme ou de uma página para mudar o tamanho; ele fica escrito na linha correspondente: `![uma legenda|300](endereço)`.
![Kubushka](kubushka.svg)",
        keys: "## Teclas
Quando nenhuma nota está em edição — **Esc** sai da nota — cada ferramenta tem a sua tecla: **W** escrever, **D** desenhar, **L** laço, **B** voltar, **F** procurar, **T** hoje, **H** início, **M** mapa, **P** apresentar, **A** anexar, **G** idioma, **#** as etiquetas da folha. **Alt + W**, **D** ou **L** troca de ferramenta mesmo no meio da escrita.

**Ctrl + F** procura: lista o que encontra e marca tudo na folha.",
        lists: "## Listas
`{{list: filtro}}` sozinho numa linha lista tudo o que o filtro deixa passar — uma linha para cada item, cada linha um link. Aqui estão as tarefas em aberto deste caderno:

{{list: is:todo}}

Um filtro é feito de `#etiqueta`, `[[Nome]]` (com link para lá), uma palavra ou `\"algumas palavras\"` (contém essas palavras), `sheet:here`, `die:here`, `sheet:#etiqueta`, e `is:note`, `is:task`, `is:todo`, `is:done`, `is:sheet`, `is:drawing`. Um espaço significa *e*, `|` significa *ou*, `-` significa *não*, parênteses agrupam, `limit:5` encurta a lista. Sem `is:`, uma lista contém notas — e as folhas que têm a etiqueta pedida, ou que foram começadas ou alteradas quando, ou por quem, ela pergunta.",
        sheets: "## Folhas
Uma folha tem título e etiquetas próprias: clique nas pintas do canto, ou pressione **#** para as etiquetas. **Ctrl + F** encontra uma folha pelo seu título e pelas suas etiquetas: `#noite`, ou várias de uma vez. Esta leva a etiqueta *noite*, e a folha de estilo abaixo chega até ela como `.sheet`:

```css
.sheet[data-tag=\"noite\"] {
  background: #1b2238;
  color: #f1e6cd;
}
```

As notas que estão nela são `.sheet[data-tag=\"noite\"] .note`. As listas encontram folhas assim com `is:sheet #noite`, e o que está nelas com `sheet:#noite`.",
        sheet_ways: "## Indicar uma folha
Uma folha de estilo encontra uma folha pelas etiquetas, pelo número — as pintas, de 1 a 6 — e pelo dado, e também as notas que estão nela:",
        talks: "# Apresentações
**P** — ou *apresentar* — faz do caderno uma apresentação: as ferramentas e os fios saem de cena, e um slide segue o outro. **→** ou **Espaço** avança, **←** volta, **Esc** encerra.

Com uma nota em mãos, os links dela são os slides, na ordem em que estão escritos: o título de uma folha mostra a folha inteira, qualquer outro link a nota a que ele leva, e uma lista dá um slide para cada uma de suas linhas. Sem nota em mãos, as folhas do dado se sucedem, e depois de cada folha as do dado que ela leva.

Clique nesta nota e depois em *apresentar*:",
        tables: "## Tabelas
As linhas que começam com `|` são as linhas de uma tabela; a primeira é o cabeçalho. Um clique numa célula do cabeçalho ordena as linhas por essa coluna. Uma célula que diz `=sum`, `=avg`, `=count`, `=min` ou `=max` mostra isso da sua coluna. Os números são lidos como estão escritos, `3,20` ou `3.20`; o que é calculado escreve-se como esta língua escreve os números.

| Coisa | Preço |
|---|---|
| pão | 3,20 |
| queijo | 7,50 |
| vinho | 12 |
| ao todo | =sum |",
        days: "## Dias
`@2030-01-05` numa tarefa diz quando ela vence. `{{agenda}}` lista as tarefas abertas que têm um dia, dia após dia; `{{sum: …}}` soma o último número de cada uma.

- [ ] pagar o aluguel 950 @2030-01-05
- [ ] ligar para o encanador @2030-01-03

{{agenda}}

{{sum: is:todo sheet:here}}",
        templates: "## Modelos
Uma nota marcada com `#template/day` é aquilo com que começa a nota de um dia: **hoje** (**T**) a escreve na nota nova, com `{{title}}` e `{{date}}` preenchidos. Escrita assim — fora de um bloco de código:

```
# Plano do dia #template/day
- [ ] 
## Notas de {{title}}
```",
        cards: "## Cartões
Uma linha `pergunta :: resposta` é um cartão. **revisar** (**R**) pergunta os cartões que estão na vez: **Enter** mostra a resposta, **1** a **4** dizem como foi — de novo, difícil, bom, fácil — e o cartão volta depois de um tempo que cresce a cada boa resposta.

Um cartão pode ocupar várias linhas e conter tudo o que uma nota contém — uma imagem, um filme, um som, uma fórmula. A uma linha que termina em `::` respondem as linhas seguintes, até à próxima linha vazia; e em volta de uma linha que é só `::`, as linhas de cima perguntam e as de baixo respondem.

- kubushka :: um dado
- quine :: um programa que escreve a si mesmo

os três primeiros números primos ::
2
3
5",
        formulas: "## Fórmulas e código
Entre cifrões fica uma fórmula, escrita como em TeX: `$a^2 + b^2 = c^2$` dentro de uma linha, `$$…$$` numa linha só sua. Um bloco de código que diz a sua linguagem é colorido.",
        finding: "## Reencontrar
**procurar** (**F**), antes de se digitar qualquer coisa, oferece as notas fixadas (★) e as últimas visitadas (↺); o botão **★** fixa as notas selecionadas. **↑ ↓** percorrem os resultados, **Enter** abre o que está marcado. Deixe o ponteiro sobre um link e a nota a que ele leva aparece ao lado. Onde o nome da nota selecionada é dito sem link, **[[ ]]** faz dele um. Mude um título e os links que levam a ele mudam junto.",
        pen: "## A caneta
Com **desenhar**, uma bandeja traz seis cores e três pontas: a caneta, um marcador largo que deixa ver o papel e uma borracha que tira as linhas em que toca. Segure a caneta parada por um instante no fim de uma linha, e uma linha torta fica reta, um círculo torto redondo, uma caixa torta quadrada.",
        keeping: "## Guardar
O botão **⋯** traz o que se usa menos. **histórico** (**Y**) lista o que o arquivo continha a cada salvamento; um clique mostra uma versão, **restaurar** a traz de volta — e **Ctrl + Z** desfaz isso. **fundir uma cópia** acolhe uma cópia deste caderno que foi alterada em outro lugar, nota por nota. **exportar este dado** escreve o dado à vista como um caderno próprio. **imprimir a palestra** (**Ctrl + P**) imprime um slide por página, e **gravar** guarda o que é dito ao microfone. **papel escuro** escurece o papel e clareia a tinta, **papel claro** desfaz isso; sem mexer, o papel segue o aparelho. Onde o navegador pode passar um arquivo a outro aplicativo — sobretudo num telefone —, **compartilhar** entrega o caderno, salvo como está.",
        again_note: "## De novo e de novo
Um dia seguido de `+1w` volta, semana após semana; `+3d`, `+2w`, `+1m` e `+1y` contam em dias, semanas, meses e anos. Marque uma tarefa assim e ela não some: o dia dela passa para a próxima vez, e a caixa fica aberta de novo.

- [ ] regar as plantas @2026-01-05+1w
- [ ] ler o medidor @2026-01-01+1m",
        month: "## O mês
`{{calendar}}` mostra este mês: o dia em que algo vence fica marcado, hoje aparece em negrito, e abaixo está, dia após dia, o que vence. `{{calendar: +1}}` é o mês que vem, `{{calendar: 2030-01}}` um mês pelo nome. Um filtro o restringe como em qualquer lista, e `is:note` deixa entrar as notas que trazem um dia — um aniversário `@1815-12-10+1y` volta todo ano.

{{calendar}}",
        charts: "## Gráficos
`{{chart}}` abaixo de uma tabela a desenha: a primeira coluna dá nome às barras, e cada coluna de números é uma série delas. `{{chart: line}}` traça linhas no lugar, e o nome de uma coluna — `{{chart: Chuva}}` — desenha só essa coluna.

| Mês | Chuva | Sol |
|---|---|---|
| março | 41 | 120 |
| abril | 38 | 170 |
| maio | 55 | 210 |
| junho | 62 | 230 |

{{chart}}",
        matrices: "## Matrizes e casos
O que o TeX escreve entre `begin` e `end` também funciona: `pmatrix`, `bmatrix` e `vmatrix` dispõem seus elementos em linhas e colunas, `cases` distingue casos, e `aligned` põe linhas uma embaixo da outra, alinhadas onde está o `&`. Clique nesta nota para ver como está escrito.",
        arrows: "## Setas que se seguram
Trace uma linha de uma nota a outra e segure a caneta parada no fim: ela vira uma seta que se segura nas duas. Mova qualquer uma das notas, e a seta vai junto; tire uma delas, e a seta vai embora com ela. A desta folha vem da nota sobre a caneta.",
        lock_note: "## A fechadura
**⋯ → arquivo → trancar** pede uma senha, duas vezes. Daí em diante o arquivo é escrito cifrado — as notas, suas versões anteriores, os arquivos que elas carregam — e pede a senha ao ser aberto; o rascunho que o navegador guarda também fica selado. Uma senha vazia, duas vezes, tira a fechadura. Ninguém mais guarda a senha: se for esquecida, as notas se perdem. O programa e seu código-fonte continuam legíveis — não são segredo.",
        markdown: "## Markdown, na ida e na volta
**⋯ → adicionar → importar Markdown** recebe arquivos Markdown — ou uma pasta inteira, compactada em zip — e faz de cada um uma nota, num dado só deles. As imagens escolhidas com eles vêm junto, e os links de arquivo para arquivo viram links de nota para nota. **exportar como Markdown** escreve as notas do dado à vista como arquivos assim, reunidos em um só, com os arquivos que elas mostram. Os desenhos ficam.",
        readers: "## Uma cópia para leitores
**⋯ → arquivo → cópia para leitores** escreve o dado à vista como um caderno que se pode ler, girar, pesquisar e apresentar, mas não alterar. É uma cortesia, não uma fechadura: quem abrir o arquivo num editor ainda pode alterá-lo.",
        together: "## Dois computadores
Um caderno guardado numa pasta compartilhada ou num servidor pode ser salvo em outro lugar enquanto está aberto aqui. De tempos em tempos ele olha o seu arquivo e acolhe o que o outro salvou, nota por nota — assim que se deixa a nota que está sendo escrita. Se aqui não havia nada por salvar, o caderno passa a ser o que o arquivo é; senão, **salvar** escreve os dois juntos. O programa próprio do Kubushka, no computador ou no telefone, pode salvar por si só um instante depois que se para de escrever, se for ajustado assim: então cada um dos dois aparelhos acompanha o outro de perto. E o que ainda não foi salvo não se perde com a janela: o navegador guarda um rascunho, com os arquivos acrescentados desde então.",
        day_form: "Um dia se escreve com o ano na frente — `@2030-01-05` — do mesmo jeito em todas as línguas; ao sair da nota ele aparece como esta língua o escreve, e também pode ser digitado assim.",
        mod_intro: "## Módulos e plugins
Um caderno pode levar um programa próprio: JavaScript, escrito num bloco de código chamado `module` ou `plugin`. Um módulo faz coisas que uma nota pode chamar — macros, widgets, filtros, ordenações, somas. Um plugin pode além disso agir: botões sob **⋯**, momentos de que é avisado, caminhos para sair do caderno e para entrar nele.",
        mod_room: "## Uma sala fechada
Estes blocos são executados à parte da página: sem rede, sem arquivos, sem nada além do que lhes é entregue. O que chega num caderno vindo de outro lugar não é executado antes de ser permitido — **⋯**, **executar os módulos**; o que se escreve aqui mesmo é executado logo. `{{modules}}` enumera cada bloco: ✓ em execução, ◌ à espera, ⚠ falhou.",
        mod_macro: "## Macros
`kubushka.macro(name, fn)`: onde está `{{name: …}}` mostra-se o que a função devolve — Markdown, numa linha própria ou no meio de uma.",
        mod_widget: "## Widgets
`kubushka.widget(name, draw, click)` desenha. `draw(args, g)` fixa um tamanho e pinta com `g.rect`, `g.line`, `g.circle`, `g.path` e `g.text`, na tinta da folha. O que `click(args, at)` devolve é escrito na nota no lugar dos argumentos antigos — assim um widget guarda o que mostra, e **Ctrl+Z** desfaz. Clique no medidor.",
        mod_filter: "## Filtros e ordenações
`kubushka.filter(name, fn)` cria uma palavra para as listas: `name:…` deixa passar aquilo a que a função diz sim. `kubushka.sorter(name, fn)` cria uma ordem: `sort:name` ordena pelo que a função devolve. Ambas recebem uma coisa, com `text`, `tags`, `kind` e `due`.",
        mod_calc: "## Somas próprias
`kubushka.calc(name, fn)` tira um número do que uma lista encontra: a função recebe o último número de cada item, e `{{name: …}}` mostra o que ela devolve, escrito como esta língua escreve os números.",
        mod_command: "## Comandos
`kubushka.command(label, fn)` põe um botão sob **⋯** — só um bloco chamado `plugin` pode fazê-lo. A função recebe a nota que se tem em mãos e pode alterá-la com `kubushka.change`, escrever outra com `kubushka.add` ou dizer algo com `kubushka.say`; **Ctrl+Z** desfaz. Um widget também pode ser um botão: este ordena a lista abaixo.",
        mod_hook: "## Momentos
`kubushka.on(moment, fn)` deixa um plugin saber o que acontece: `open` quando o caderno é aberto; `leave` quando se sai de uma nota depois de escrever nela — o que a função devolve passa a ser o texto da nota —; `save` quando o caderno foi salvo. Com este: escreva `@today` ou `@tomorrow` numa tarefa e saia da nota.",
        mod_export: "## Saídas
`kubushka.exporter(label, how, fn)` põe uma saída sob **⋯**: a função recebe o que o filtro indicado em `how` encontra, e o que ela devolve é salvo como arquivo. Esta escreve as tarefas abertas que têm dia como arquivo de calendário; levadas para um calendário, trazem um lembrete.",
        mod_import: "## Entradas
`kubushka.importer(label, how, fn)` põe uma entrada sob **⋯**: escolhe-se um arquivo, a função recebe o seu texto, e cada texto que ela devolve torna-se uma nota. Esta faz uma tabela de um arquivo de valores separados por vírgulas.",
        mod_iface: "## Interfaces
O que um bloco faz, outro pode usar: `kubushka.provide(name, what)` oferece funções sob um nome, `kubushka.use(name)` vai buscá-las, seja qual for a ordem dos blocos. Assim um módulo pode ser a ferramenta de outros.",
        mod_api: "## O que um bloco pode pedir
`kubushka.notes(filter)` e `kubushka.tasks(filter)` dão o que um filtro encontra, cada coisa com `id`, `kind`, `text`, `tags`, `due` e `n`, o seu último número. `kubushka.today()`, `kubushka.lang` e `kubushka.night` dizem como as coisas estão; `kubushka.number(n)` e `kubushka.date(day)` escrevem como esta língua o faz. Um plugin pode ainda `kubushka.change(id, text)`, `kubushka.add(text)`, `kubushka.save(file, text)` e `kubushka.run(label)`. Uma função que não volta é interrompida.",
        mod_sort: "Ordenar a lista",
        mod_ics: "Tarefas como calendário",
        mod_csv: "Tabela a partir de um arquivo",
        mirror_note: "## Palavras para cada leitor
A folha à vista existe também como texto simples, sob a imagem: um leitor de ecrã lê as notas pela sua ordem, com títulos, listas, ligações e caixas para assinalar; a pesquisa do navegador encontra o que está escrito, e a sua tradução põe a folha noutra língua.",
        plain_note: "## Fora da vista
**⋯ → ver → ocultar as explicações** arruma o modo como o caderno funciona: estas primeiras notas, o seu código-fonte, cada nota com a etiqueta `#workings` e tudo o que está numa folha etiquetada `workings`. Nada se perde: fica no ficheiro, e o que contém de programa continua a correr. Um dado que não continha mais nada fica fechado entretanto: não se entra, nada se sobrescreve. **⋯ → ver → mostrar as explicações** traz tudo de volta, e **?** também.",
        chance_note: "## O acaso
**⋯ → ir para → lançar o dado** (X) cai numa nota qualquer, esteja onde estiver. `{{roll: #tag}}` é um botão para uma das coisas que um filtro encontra, e `sort:random` põe uma lista noutra ordem todos os dias.

{{roll}}",
        board_note: "## Um quadro
`{{board: todo doing done}}` põe em colunas o que traz estas etiquetas. « e » movem uma coisa para a coluna ao lado; levada — pelo ponteiro, ou por um dedo que pousou nela — vai para qualquer coluna. A sua etiqueta é reescrita onde está.

- [ ] semear #todo
- [ ] regar #doing
- [x] colher #done

{{board: todo doing done sheet:here}}",
        film_note: "## As versões como um filme
Enquanto se olha uma versão anterior (**⋯ → arquivo → histórico**), ‹ e › recuam e avançam uma versão, ▶ mostra-as uma após outra, e por baixo há uma marca para cada uma: toque numa, ou deslize por elas. A folha fica onde está, e assim vê-se uma nota como era então, e depois. **restaurar** recupera a que está à vista.",
        mod_block: "## Blocos desenhados
`kubushka.block(name, draw, click)` dá um rosto a um bloco cercado: o que está entre as cercas é entregue a `draw`, e o que `click` devolve é escrito ali em seu lugar. Este desenha filas de `#` e `.` como quadrados; um clique vira um deles.",
        mod_leave: "## Licença, bloco a bloco
Programa que veio de outro lado espera. Até lá, uma nota mostra *⋯ → executar os módulos* onde quer que chame um bloco assim. **⋯ → executar os módulos** lista o que espera: tocar num bloco mostra-o, **executar** deixa correr esse, **todos** todos. Para levar um módulo para outro caderno, escolha a sua nota e **⋯ → arquivo → exportar como Markdown**; lá, **⋯ → adicionar → importar Markdown** pousa-o na folha à vista, onde espera licença.",
        meta_note: "## O que uma folha sabe de si mesma\nCada folha guarda quando foi **criada** e quando foi **alterada** pela última vez — e por quem, assim que você disser quem é. Clique nas pintas do canto de uma folha, ou pressione **#**: sob as etiquetas está o que se sabe dela, e ali se pergunta por **seu nome**. O nome fica neste navegador; vai para as folhas que você altera e para nenhum outro lugar.\n\nUma lista pode perguntar por tudo isso: `modified:today`, `modified:week`, `created:<2027-01-01`, `created:>=-30`, `creator:me`, `modifier:ada` — e `sort:modified` põe na frente o que foi alterado por último. `{{sheet}}` numa nota diz isso da folha em que ela está (um traço enquanto nada se sabe):\n\n{{sheet}}\n\nAlteradas nesta semana:\n{{list: is:sheet modified:week sort:modified limit:5}}",
        sheet_tag: "noite",
        links: "# Links
`[[Nome]]` leva à nota cujo título é *Nome*. Se ainda não houver nenhuma, seguir o link dá início a ela. `[[Nome|outras palavras]]` mostra outras palavras, `#etiqueta` é a forma curta de `[[etiqueta]]`, e `((b7))` aponta para um único bloco — **ref** copia um ponteiro desses. Enquanto você escreve um link, os nomes a que ele poderia levar são oferecidos sob o cursor: **↑ ↓** escolhem, **Enter** ou **Tab** escreve um deles, e um clique ou toque também; **Esc** os dispensa.

Todo link é também um **fio**, estendido da palavra até a nota — ou partindo na direção dela, quando a nota está fora de vista. Clique num fio para percorrê-lo; **voltar** traz de volta. O quadrado com um fio, no canto, oculta todos os fios e volta a mostrá-los; num telemóvel está em **⋯ → ver**.",
        backlinks: "## Links de retorno
Ponha o cursor numa nota: as notas que apontam *para* ela aparecem listadas no canto superior direito, cada uma com a linha em que está o link. [[Kubushka]] recebe links de quase toda parte.",
        transclusion: "## Transclusão
`![[Nome]]` mostra a própria nota, viva:
![[Lema]]",
        motto_note: "# Lema
*Alea iacta est* — os dados estão lançados.",
        drawing: "# Desenhar
Escolha **desenhar**: o ponteiro é uma caneta. Com o mouse, traços lentos saem largos e traços rápidos, finos; uma caneta digital desenha com a força com que é pressionada.",
        sketches: "Lance um laço em volta de um pouco de tinta e escolha **nomear**. Agora é uma nota como outra qualquer: [[espiral]] leva até ela, e `![[espiral]]` exibe o desenho —
![[espiral]]",
        inklink: "Desenhos também têm links: selecione um, **conectar**, clique numa nota. A espiral leva ao [[Lema]].",
        dice: "# Dados dentro de dados
Toda folha tem um dado sob o seu meio. Aparece quando se entra nele.",
        zoom_in: "Aproxime-se — **Ctrl + roda**, ou o gesto de pinça — para entrar direto nele. Ele leva uma nota: [[Dentro]].",
        spin: "**Ctrl + arrastar** gira o dado que estiver sob o ponteiro: aquele em que se está, ou o pequeno, no meio, enquanto se vê. As faces dele sempre param aprumadas.",
        zoom_out: "*Afaste-se*, e este dado também repousa sob uma folha.",
        levels: "## Níveis
O dado com que um caderno começa é o **nível 0**: cada passo para dentro conta um a mais, cada passo para fora um a menos. O número está numa pequena moldura no canto de cada folha. Prima-o para ver as seis folhas deste dado, o mapa em **2D** e **3D**, e os níveis no caminho que atravessa essa folha. Um dado move-se no mapa: o seu menu — **⋮**, ou em 3D o círculo por cima dele — mostra em imagens para onde pode ir: para cima de outro, para baixo dele, sob uma folha, um nível para dentro ou para fora.

**3D**: arraste para girar, clique numa folha ou num fio para voar até lá. Ali as etiquetas de uma folha aparecem escritas na própria folha. **C** traz para o meio o dado sob o ponteiro, e o espaço passa a girar à volta dele. O círculo por cima de um dado abre o seu menu: mudar-lhe o nome, movê-lo, apagá-lo.",
        inside: "# Dentro
Você está num dado que repousa sob uma folha do dado de onde veio. Sob as seis folhas dele também há dados.

[[Dados dentro de dados|Voltar para fora]] — ou seguir em frente.",
        colophon: "# Colofão
Kubushka é um **quine**. O arquivo que você abriu contém um programa em Rust compilado para WebAssembly, todo o código-fonte desse programa e as suas notas. **salvar** volta a escrever os três; uma cópia em que ninguém mexeu é salva idêntica a si mesma, byte por byte.

O código-fonte não está escondido. Está escrito em letras miúdas nos dados que repousam sob esta folha: seis dados sob um, um arquivo por folha. **Ctrl + roda** entra, **Alt + roda** é a lupa. Ou siga:
",
        made: "## Como é feito
`./build.sh` compila o crate para wasm e executa o **weave**, um pequeno programa em Rust que une wasm, código-fonte e notas numa única página. Sem crates, sem frameworks: `std`, um canvas e tinta.",
    },
};
