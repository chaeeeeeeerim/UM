# Dicionário da University M+ (UM)

Este documento descreve **todas** as palavras da linguagem,
uma a uma, da forma mais acessível possível, com um exemplo para cada
elemento. Foi redigido para pessoas sem experiência prévia em programação — o conhecimento de português é suficiente para iniciar o uso da UM. A linguagem também reconhece **inglês e
espanhol** (seção 15) — o português é o idioma principal e os demais são
formas alternativas das mesmas palavras.

A proposta da UM é oferecer **uma conversa com o programa**: escrevem-se
frases simples, executadas linha por linha, de cima para baixo.

> **Como testar os exemplos:** abra o terminal, digite `um` e pressione Enter
> para utilizar o terminal interativo, linha por linha. Alternativamente,
> salve o código em um arquivo `programa.um` e execute
> `um rodar programa.um`.

---

## 1. As primeiras palavras

### mostrar

Instrui o programa a apresentar um valor na tela.

```um
mostrar ("Oi, mundo!")
```

Resposta: `Oi, mundo!`

O valor entre parênteses é apresentado na tela. Textos devem ser escritos entre aspas.

### Comentários: `#` e `--`

Um comentário é uma anotação destinada a quem lê o programa e é ignorado pelo interpretador.

```um
# isso aqui o computador ignora
-- isso tambem
mostrar ("oi") # comentario no fim da linha tambem pode
```

Observação: `-- mostrar (...)` **não** é um comentário, mas um comando precedido de marcador, como no
primeiro programa da UM. Para comentar um comando `mostrar`, utilize
`# mostrar (...)`.

### Acentos são opcionais

É possível escrever `então` ou `entao`, `é` ou `eh`, `não` ou `nao`, `senão` ou
`senao`. A UM reconhece ambas as formas. Os exemplos deste documento utilizam
ambas intencionalmente.

---

## 2. Caixinhas (armazenamento de valores)

### a "nome" eh igual a (valor)

Cria uma **caixinha** identificada por um nome entre aspas e armazena nela
um valor, escrito entre parênteses.

```um
a "brilho" eh igual a (7)
mostrar (brilho)
```

Resposta: `7`

Observe que, para **criar** a caixinha, o nome é escrito entre aspas
(`"brilho"`). Para **utilizar** o valor armazenado, o nome é escrito sem
aspas (`brilho`).

Formas alternativas equivalentes:

```um
a "brilho" é igual a (7)
a "brilho" = 7
brilho = 7
```

### mudar

Altera o valor armazenado em uma caixinha existente, preservando sua
identidade.

```um
a "brilho" eh igual a (7)
mostrar (brilho)
mudar "brilho" a "42"
mostrar (brilho)
```

Resposta: `7` e depois `42` (o interpretador executa as instruções em ordem).

Também é possível escrever `mudar "brilho" para (42)`. Observe que, em
`mudar "brilho" a "42"`, o `"42"` entre aspas vira o **número** 42. Para
atribuir um texto, utilizam-se parênteses: `mudar "nome" para ("oi")`.

### Tipos de valores armazenáveis em uma caixinha

| Tipo | Exemplo | O que é |
| --- | --- | --- |
| número | `a "idade" eh igual a (17)` | valores numéricos; admite vírgula decimal: `(3,5)` |
| texto | `a "nome" eh igual a ("Andrew")` | texto entre aspas |
| `sim` ou `nao` | `a "legal" eh igual a (sim)` | admite dois valores: `sim` e `nao` (também vale `verdadeiro`/`falso`) |
| nada | `a "vazio" eh igual a (nada)` | ausência de valor |
| lista | `a "frutas" eh igual a (["maca", "banana"])` | uma fila de elementos (seção 5) |
| mapa | `a "pessoa" eh igual a ({"nome": "Andrew"})` | elementos com nome dentro (seção 6) |
| fichinha | `a "chaerin" existe` | estrutura com caixinhas vinculadas (seção 4) |

Para determinar o tipo de um valor: `mostrar (tipo(5))` responde `numero`.

---

## 3. Contas e comparações

### Contas

```um
mostrar (2 + 3) -- 5
mostrar (10 - 4) -- 6
mostrar (3 * 4) -- 12 (vezes)
mostrar (10 / 4) -- 2.5 (dividido)
mostrar (10 % 3) -- 1 (o resto da divisão)
mostrar ((2 + 3) * 4) -- 20, parênteses primeiro, conforme a precedência usual
```

Textos também podem ser concatenados com soma e repetidos com multiplicação:

```um
mostrar ("Oi, " + "Andrew" + "!") -- Oi, Andrew!
mostrar ("ha" * 3) -- hahaha
```

### Comparações (a resposta é sempre `sim` ou `nao`)

```um
mostrar (5 maior que 3) -- sim
mostrar (5 menor que 3) -- nao
mostrar (5 eh igual a 5) -- sim
mostrar (5 diferente de 5) -- nao
mostrar (5 maior ou igual a 5) -- sim
mostrar (5 menor ou igual a 4) -- nao
```

Também pode usar os símbolos: `==` (igual), `!=` (diferente), `>`, `<`,
`>=`, `<=`.

### e, ou, nao

```um
mostrar (sim e sim) -- sim (requer ambos)
mostrar (sim e nao) -- nao
mostrar (`sim` ou `nao`) -- sim (basta um deles)
mostrar (nao sim) -- nao (negação)
```

---

## 4. Fichinhas

### a "nome" existe

Cria uma **fichinha**: uma estrutura inicialmente vazia, à qual caixinhas podem ser vinculadas.

```um
a "legal" existe
a "chata" existe
mostrar (chata)
```

Resposta: `chata { }` — a fichinha `chata` existe, mas está vazia.

### adicionar a "caixinha" a "fichinha"

Vincula uma caixinha à fichinha. O vínculo não cria uma cópia: trata-se
da mesma caixinha. Se o valor for alterado posteriormente, a fichinha
refletirá o novo valor.

```um
a "fofura" eh igual a (5)
a "chaerin" existe
adicionar a "fofura" a "chaerin"
mudar "fofura" a "1000"
-- mostrar (fofura) - de (chaerin)
```

Resposta: `1000` (este é o primeiro programa da UM)

### (campo) - de (fichinha)

Obtém uma caixinha vinculada à fichinha. A leitura correspondente é: "a fofura **de** chaerin".

```um
a "nome" eh igual a ("chaerin")
a "legal" existe
adicionar a "nome" a "legal"
mostrar ((nome) - de (legal)) -- chaerin
mostrar (legal) -- legal { nome: "chaerin" }
```

A notação com ponto também é aceita: `legal.nome`.

### mudar "campo" de "fichinha" para (valor)

Altera ou cria diretamente um elemento da fichinha:

```um
a "pessoa" existe
mudar "nome" de "pessoa" para ("Andrew")
mudar "idade" de "pessoa" para (17)
mostrar (pessoa) -- pessoa { nome: "Andrew", idade: 17 }
```

---

## 5. Listas

Uma lista é uma sequência de valores entre colchetes, separados por
vírgulas. Na UM, a **primeira posição é 1**.

```um
a "frutas" eh igual a (["maca", "banana", "uva"])
mostrar (frutas) -- ["maca", "banana", "uva"]
mostrar (frutas[1]) -- maca
mostrar (frutas[3]) -- uva
mostrar (tamanho(frutas)) -- 3
```

### adicionar (valor) em "lista"

```um
adicionar ("morango") em "frutas"
mostrar (frutas) -- ["maca", "banana", "uva", "morango"]
```

(`colocar` é a mesma elemento que `adicionar`.)

Utilidades de lista: `primeiro(lista)`, `ultimo(lista)`,
`pegar(lista, posicao)`, `tirar_ultimo(lista)`, `ordenar(lista)`,
`inverter(lista)`, `somar(lista)` (soma os valores numéricos),
`contem(lista, valor)`, `juntar(lista, separador)`.

---

## 6. Mapas e JSON

Um mapa é semelhante a uma fichinha, mas é criado já com seus elementos,
escritos entre chaves, no mesmo formato do JSON.

```um
a "pessoa" eh igual a ({"nome": "Andrew", "idade": 17})
mostrar ((nome) - de (pessoa)) -- Andrew
mostrar (pessoa["idade"]) -- 17
mostrar (pessoa.idade) -- 17
mostrar (chaves(pessoa)) -- ["nome", "idade"]
mostrar (valores(pessoa)) -- ["Andrew", 17]
```

### virar_json e virar_mapa

```um
a "texto_json" eh igual a (virar_json(pessoa))
mostrar (texto_json) -- {"nome":"Andrew","idade":17}
a "de_volta" eh igual a (virar_mapa(texto_json))
mostrar ((idade) - de (de_volta)) -- 17
```

Para inserir e remover elementos de um mapa com chave variável:
`colocar_no_mapa(mapa, "chave", valor)` e `tirar_do_mapa(mapa, "chave")`.

---

## 7. Decisões: se / senão

### se... então... senão... fim

O programa seleciona um caminho conforme o resultado da condição (`sim` ou `nao`).

```um
a "idade" eh igual a (17)
se (idade maior ou igual a 18) então
 mostrar ("adulto")
senão se (idade maior ou igual a 13) então
 mostrar ("adolescente")
senão
 mostrar ("crianca")
fim
```

Resposta: `adolescente`. Todo `se` termina com `fim`.

Também é possível escrever tudo numa linha: `se "chata" então "legal" fim` — nesse caso, `"chata"` entre aspas, na condição, refere-se à fichinha
`chata`; se ela existir, a condição é verdadeira.

---

## 8. Repetições

### enquanto

Repete o bloco enquanto a condição for verdadeira. É necessário que
algum valor seja alterado no interior do bloco; casnegação, a
repetição não terminará.

```um
a "contador" eh igual a (0)
enquanto (contador menor que 3)
 mudar "contador" para (contador + 1)
 mostrar (contador)
fim
```

Resposta: `1`, `2`, `3`.

### repetir (n) vezes

```um
repetir (3) vezes
 mostrar ("oi!")
fim
```

### para cada

Percorre cada item de uma lista, um a um:

```um
para cada "fruta" em (["maca", "banana"])
 mostrar ("- " + fruta)
fim
```

Também se aplica a textos, caractere por caractere, e a mapas, chave por chave.

### parar e continuar

No interior de uma repetição, `parar` encerra o bloco imediatamente e
`continuar` avança para a próxima iteração.

---

## 9. Magias (funções definidas pela pessoa usuária)

Uma **magia** é uma função definida uma única vez e reutilizável. Seus
parâmetros são escritos entre parênteses, e `devolver` retorna o
resultado.

```um
magia dobrar("numero")
 devolver (numero * 2)
fim

mostrar (dobrar(21)) -- 42
```

Uma magia pode chamar a si mesma. Esse recurso denomina-se **recursão** e
é adequado a cálculos repetitivos com redução progressiva:

```um
magia fatorial("numero")
 se (numero menor ou igual a 1) então
 devolver (1)
 fim
 devolver (numero * fatorial(numero - 1))
fim

mostrar (fatorial(5)) -- 120
```

Uma magia sem `devolver` retorna `nada` e é adequada a ações, como apresentar valores.

### transformar e filtrar

Aplica uma magia a cada item de uma lista. O nome da magia é escrito entre aspas:

```um
mostrar (transformar([1, 2, 3], "dobrar")) -- [2, 4, 6]
```

`filtrar(lista, "magia")` mantém somente os itens para os quais a magia retorna `sim`.

---

## 10. Entrada de dados: perguntar

`perguntar` apresenta uma pergunta e aguarda a resposta digitada. A
resposta é retornada como texto.

```um
a "nome" eh igual a (perguntar("Qual eh o seu nome?"))
mostrar ("Oi, " + nome + "! ")
```

Se a resposta deve ser tratada como número, converta-a: `numero(perguntar("Sua idade?"))`.

---

## 11. Tratamento de erros: tentar e pegar

`tentar` executa instruções que podem produzir erro. Nesse caso, `pegar`
recebe a mensagem de erro em uma caixinha e a execução prossegue.

```um
tentar
 mostrar (1 / 0)
pegar "erro"
 mostrar ("Ops, deu erro: " + erro)
fim
```

### Sinalização de erro

Também é possível sinalizar um erro intencionalmente, para indicar uma condição inválida:

```um
dar erro ("faltou o token!")
```

Sem um bloco `tentar`, o programa é interrompido e apresenta o erro com
a linha correspondente e uma orientação de correção. As mensagens de
erro da UM indicam a **linha** e, sempre que possível, uma **orientação**.

---

## 12. Utilidades incorporadas

### Texto

| Utilidade | Exemplo | Resposta |
| --- | --- | --- |
| `tamanho(texto)` | `tamanho("fofura")` | `6` |
| `maiusculo(texto)` | `maiusculo("oi")` | `OI` |
| `minusculo(texto)` | `minusculo("OI")` | `oi` |
| `trocar(texto, de, para)` | `trocar("gato preto", "preto", "rosa")` | `gato rosa` |
| `separar(texto, separador)` | `separar("a,b,c", ",")` | `["a", "b", "c"]` |
| `juntar(lista, separador)` | `juntar(["a", "b"], "-")` | `a-b` |
| `contem(texto, pedaco)` | `contem("university m+", "m+")` | `sim` |
| `comeca(texto, comeco)` | `comeca("fofura", "fo")` | `sim` |
| `termina(texto, fim)` | `termina("fofura", "ra")` | `sim` |
| `pedaco(texto, inicio, fim)` | `pedaco("fofura", 1, 2)` | `fo` (posições contam do 1) |
| `aparar(texto)` | `aparar(" oi ")` | `oi` (remove espaços das extremidades) |
| `inverter(texto)` | `inverter("oi")` | `io` |

### Matemática

| Utilidade | Exemplo | Resposta |
| --- | --- | --- |
| `arredondar(numero, casas)` | `arredondar(3.14159, 2)` | `3.14` |
| `raiz(numero)` | `raiz(144)` | `12` |
| `potencia(base, expoente)` | `potencia(2, 10)` | `1024` |
| `absoluto(numero)` | `absoluto(-5)` | `5` |
| `piso(numero)` / `teto(numero)` | `piso(3.9)` / `teto(3.1)` | `3` / `4` |
| `menor(a, b,...)` / `maior(a, b,...)` | `maior(3, 9, 4)` | `9` |
| `inteiro(numero)` | `inteiro(3.9)` | `3` |
| `numero(texto)` | `numero("42")` | `42` |
| `texto(valor)` | `texto(42)` | `"42"` |

### Sorteio

| Utilidade | Exemplo |
| --- | --- |
| `sortear(menor, maior)` | `sortear(1, 6)` — um número de 1 a 6, como em um dado |
| `escolher(lista)` | `escolher(["maca", "banana"])` — sorteia um item |
| `embaralhar(lista)` | `embaralhar([1, 2, 3])` — embaralha a lista |

### Data e hora

| Utilidade | Resposta (exemplo) |
| --- | --- |
| `agora()` | `2026-12-19 22:22:00` |
| `hoje()` | `2026-12-19` |
| `hora()` | `22:22:00` |

### Arquivos

| Utilidade | Descrição |
| --- | --- |
| `ler_arquivo("nome.txt")` | lê o arquivo integralmente como texto |
| `escrever_arquivo("nome.txt", texto)` | escreve, substituindo o conteúdo anterior |
| `acrescentar_arquivo("nome.txt", texto)` | acrescenta ao final, sem apagar o conteúdo |
| `arquivo_existe("nome.txt")` | `sim` ou `nao` |
| `apagar_arquivo("nome.txt")` | apaga o arquivo |
| `listar_pasta("pasta")` | lista os nomes contidos no diretório (sem argumento, o diretório atual) |

### Sistema

| Utilidade | Descrição |
| --- | --- |
| `ambiente("NOME")` | lê uma variável de ambiente (meio adequado para tokens, que nunca devem constar no programa) |
| `argumentos()` | lista dos argumentos escritos após o nome do programa: `um rodar prog.um oi tchau` → `["oi", "tchau"]` |
| `sistema()` | `"termux"`, `"linux"`, `"windows"`... |
| `esperar(segundos)` | o programa espera um pouco |
| `tipo(valor)` | `"numero"`, `"texto"`, `"lista"`, `"fichinha"`, `"mapa"`, `"`sim` ou `nao`"` ou `"nada"` |

### Internet

A UM utiliza o **curl** do sistema para acesso à internet (no Termux:
`pkg install curl`). Na ausência do curl, o interpretador informa a
limitação.

| Utilidade | Descrição |
| --- | --- |
| `buscar(url)` | obtém o conteúdo de um endereço (GET) e o retorna como texto |
| `enviar_json(url, mapa)` | envia um mapa em JSON (POST) e retorna `{status, corpo}` |
| `internet_requisicao(metodo, url, corpo, cabecalhos)` | a forma completa: método (`"GET"`, `"POST"`, `"DELETE"`), endereço, corpo (texto, mapa ou `nada`) e cabeçalhos (mapa); retorna `{status, corpo}` |

```um
a "resposta" eh igual a (buscar("https://exemplo.com"))
mostrar (tamanho(resposta))
```

---

## 13. Bibliotecas: usar

`usar "nome"` carrega o arquivo `bibliotecas/nome.um` e disponibiliza suas
magias. A ordem de busca é: diretório do programa, diretório superior,
diretório atual, diretórios da variável `UM_LIBS`, diretório do executável
e diretório de bibliotecas da instalação
(`~/.local/share/um/bibliotecas` ou `$PREFIX/share/um/bibliotecas` no
Termux).

### usar "discord"

Envia e lê mensagens no Discord. O token do bot deve constar na variável
de ambiente `DISCORD_TOKEN` e **nunca** deve ser escrito no programa.

```um
usar "discord"
discord_enviar("123456789", "Oi, mundo! ")
a "mensagens" eh igual a (discord_ler("123456789", 5))
discord_apagar("123456789", "987654321")
```

O número corresponde ao identificador do canal. Atualmente estão
disponíveis o envio, a leitura das mensagens recentes e a exclusão. O
suporte em tempo real por gateway pertence ao desenvolvimento futuro.

### usar "telegram"

```um
usar "telegram"
telegram_enviar("123456789", "Oi, mundo! ")
a "conversas" eh igual a (telegram_ler())
```

O token deve constar na variável de ambiente `TELEGRAM_TOKEN`, obtido por meio do @BotFather.

### usar "banco"

Um banco de dados simples, persistido em arquivo JSON.

```um
usar "banco"
banco_guardar("meu-banco.json", "pontos", 1000)
mostrar (banco_pegar("meu-banco.json", "pontos")) -- 1000
banco_apagar("meu-banco.json", "pontos")
a "tudo" eh igual a (banco_carregar("meu-banco.json"))
banco_salvar("meu-banco.json", tudo)
```

### Criação de bibliotecas próprias

Crie o arquivo `bibliotecas/minhas-magias.um` contendo as magias desejadas
e utilize `usar "minhas-magias"` em qualquer programa. As magias passam,
então, a estar disponíveis na linguagem.

---

## 14. Comandos do terminal

| Comando | Descrição |
| --- | --- |
| `um` | terminal interativo com memória das caixinhas. Comandos internos: `ajuda`, `caixinhas`, `sair` |
| `um rodar programa.um` | roda um programa |
| `um programa.um` | forma abreviada do comando anterior |
| `um verificar programa.um` | verifica a sintaxe do programa e das bibliotecas utilizadas, sem executá-lo |
| `um novo nome` | cria um programa inicial denominado `nome.um` |
| `um --ajuda` | apresenta a ajuda |
| `um --versao` | apresenta a versão |

No terminal interativo, uma expressão isolada apresenta seu resultado:

```text
 a "brilho" eh igual a (7)
> brilho + 1
=> 8
> caixinhas
brilho = 7
> sair
```

---


## 15. Outras línguas: inglês e espanhol

A UM foi criada em português, que permanece como idioma principal. A
linguagem também reconhece **inglês** e **espanhol**, e os três idiomas
podem ser combinados em um mesmo programa, linha por linha. Trata-se das
mesmas palavras, em formas alternativas:

```um
the "chaerin" is equal a (5)
show (chaerin)
```

Resposta: `5`. (A forma `is equal to` também é aceita.)

O primeiro programa da UM nas três línguas, todos respondendo **1000**:

```um
a "fofura" eh igual a (5)
a "chaerin" existe
adicionar a "fofura" a "chaerin"
mudar "fofura" a "1000"
-- mostrar (fofura) - de (chaerin)

the "cuteness" is equal to (5)
the "chaerin_en" exists
add the "cuteness" to the "chaerin_en"
change "cuteness" to "1000"
-- show (cuteness) - from (chaerin_en)

la "ternura" es igual a (5)
la "chaerin_es" existe
añadir la "ternura" a la "chaerin_es"
cambiar "ternura" a "1000"
-- mostrar (ternura) - de (chaerin_es)
```

Um exemplo executável está disponível: `um rodar exemplos/multilingue.um`.

### Tabela de correspondência das palavras

| Português (principal) | English | Español |
| --- | --- | --- |
| `a "x" eh igual a (5)` | `the "x" is equal to (5)` | `la "x" es igual a (5)` |
| `a "x" existe` | `the "x" exists` | `la "x" existe` |
| `adicionar a "x" a "ficha"` | `add the "x" to the "ficha"` | `añadir la "x" a la "ficha"` |
| `mudar "x" a "9"` | `change "x" to "9"` | `cambiar "x" a "9"` |
| `mostrar (x)` | `show (x)` | `mostrar (x)` |
| `(campo) - de (ficha)` | `(campo) - from (ficha)` | `(campo) - de (ficha)` |
| `se... então... senão... fim` | `if... then... else... end` | `si... entonces... si no... fin` |
| `senão se` | `else if` | `si no si` (ou `sino`) |
| `enquanto` | `while` | `mientras` |
| `repetir (3) vezes` | `repeat (3) times` | `repetir (3) veces` |
| `para cada "i" em "lista"` | `for each "i" in "lista"` | `para cada "i" en "lista"` |
| `magia` / `devolver` | `magic` / `return` | `magia` / `devolver` |
| `tentar` / `pegar` | `try` / `catch` | `intentar` / `atrapar` (ou `capturar`) |
| `perguntar(...)` | `ask(...)` | `preguntar(...)` |
| `usar "discord"` | `use "discord"` | `usar "discord"` |
| `sim` / `nao` / `nada` | `yes` / `true`, `no` / `false`, `nothing` / `none` | `sí` / `verdadero`, `no` / `falso`, `nada` |
| `e` / `ou` / `nao` | `and` / `or` / `not` | `y` / `o` / `no` |
| `maior que` / `menor que` | `greater than` / `less than` | `mayor que` / `menor que` |
| `diferente de` | `different from` | `diferente de` |
| `parar` / `continuar` | `stop` / `break`, `continue` | `parar` / `continuar` |
| `dar erro (...)` | `throw (...)` | `dar error (...)` |

As utilidades incorporadas também possuem formas alternativas: `tamanho` = `size` = `tamaño`,
`maiusculo` = `uppercase`, `trocar` = `replace` = `reemplazar`,
`separar` = `split`, `juntar` = `join` = `unir`, `raiz` = `sqrt`,
`ordenar` = `sort`, `hoje` = `today` = `hoy`, `ler_arquivo` = `read_file`
= `leer_archivo`... bem como as magias das bibliotecas:
`discord_send` = `discord_enviar`, `database_get` = `banco_pegar`.

No terminal interativo: `ajuda` = `help` = `ayuda`,
`caixinhas` = `boxes` = `cajitas`, `sair` = `exit` = `salir`.
Na interface de linha de comando: `um run`, `um check`, `um new` (e `um ejecutar`,
`um comprobar`, `um nuevo`) são equivalentes aos comandos em português.

### Regras dos demais idiomas

1. **Nome entre aspas nunca é traduzido.** Uma caixinha chamada `"the"`,
 `"show"` ou `"si"` mantém exatamente esse nome:
 `a "the" eh igual a (7)` e `mostrar (the)` responde `7`. Texto entre
 aspas também fica do maneira que você escreveu.
2. **`si` sozinho é "sim"** em espanhol (`mostrar (si)` responde `sim`),
 mas no começo de um comando ele é o "se": `si (x es mayor que 5)
 entonces... fin`. A UM decide conforme a posição da palavra na instrução.
3. **`si no` é o "senão"** — mas `si no (condição) entonces` continua
 sendo "se não condição". A UM considera o elemento seguinte para decidir.
4. **As respostas e os erros continuam em português**, porque português
 é a língua principal: `show (yes)` responde `sim`, e se der erro a
 mensagem é apresentada em português, com a linha e a orientação de correção.
5. Acentos continuam opcionais nas três línguas: `añadir` ou `anadir`,
 `sí` ou `si`, `tamaño` ou `tamano`.

O francês ainda não foi incorporado, pois termos como `si`, `fin`, `non`
e `a` gerariam ambiguidade com o português e o espanhol. Sua eventual
incorporação deverá preservar a compatibilidade existente.

---

## 16. Regras fundamentais

1. **Nome entre aspas, valor entre parênteses** para a criação:
 `a "fofura" eh igual a (5)`.
2. Para **utilizar** a caixinha, o nome é escrito sem aspas: `mostrar (fofura)`.
3. `"palavra"` entre aspas é **texto** — exceto na condição de `se`/`enquanto`
 e na lista do `para cada`/`adicionar em`, nas quais pode representar o **nome** da
 caixinha: `se "chata" então... fim`.
4. Todo bloco (`se`, `enquanto`, `repetir`, `para cada`, `magia`,
 `tentar`) termina com **`fim`** (`end` e `fin` também valem).
5. Lista conta a partir do **1**.
6. `adicionar a "x" a "ficha"` **liga**, não copia.
7. Tokens e senhas **nunca** devem ser escritos no programa; utilize `ambiente("...")`.
8. Deu erro? Lê a mensagem: ela diz a **linha** e dá uma **dica**. Erro
 não é vergonha, é o programa conversando com você.

---

*A ausência de qualquer palavra neste dicionário constitui defeito da
documentação: todas as palavras da UM devem constar aqui. Consulte o
agents.md.*
