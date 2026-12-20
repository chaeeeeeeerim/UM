# Dicionário da Universal Magical (.um) 📖🩷

Esse é o dicionário da UM. Ele explica **todas** as palavras da linguagem,
uma por uma, do jeito mais simples possível, com um exemplinho pra cada
coisa. Foi escrito pra quem nunca programou na vida — se você sabe ler
português, você sabe programar em UM. E ela também entende **inglês e
espanhol** (seção 15) — português é a língua principal, as outras são
apelidos das mesmas palavras.

A ideia da UM é ser **uma conversa com o programa**: você escreve frases
simples, ele obedece linha por linha, de cima pra baixo.

> **Como testar os exemplos:** abre o terminal, digita `um` e aperta Enter.
> Aí você conversa com a UM linha por linha. Ou salva num arquivo
> `programa.um` e roda com `um rodar programa.um`.

---

## 1. As primeiras palavras

### mostrar

Manda o programa mostrar alguma coisa na tela.

```um
mostrar ("Oi, mundo!")
```

Resposta: `Oi, mundo!`

O que vai entre parênteses é o que aparece. Texto vai entre aspas.

### Comentários: `#` e `--`

Comentário é um recado pra pessoa que lê o programa. O computador ignora.

```um
# isso aqui o computador ignora
-- isso tambem
mostrar ("oi") # comentario no fim da linha tambem pode
```

⚠️ Um cuidado: `-- mostrar (...)` **não** é comentário, é um comando com
setinha de enfeite (igual no primeiro programa da UM). Pra comentar um
mostrar, usa `# mostrar (...)`.

### Acentos são opcionais

Pode escrever `então` ou `entao`, `é` ou `eh`, `não` ou `nao`, `senão` ou
`senao`. A UM entende dos dois jeitos. Nos exemplos desse dicionário a
gente mistura de propósito, pra você ver que funciona.

---

## 2. Caixinhas (guardar coisas)

### a "nome" eh igual a (valor)

Cria uma **caixinha** com uma etiqueta (o nome, entre aspas) e guarda uma
coisa dentro dela (o valor, entre parênteses).

```um
a "brilho" eh igual a (7)
mostrar (brilho)
```

Resposta: `7`

Repara: pra **criar**, o nome vai entre aspas (`"brilho"`). Pra **usar** o
que tem dentro, vai sem aspas (`brilho`). É igual etiqueta vs. conteúdo.

Outros jeitos de escrever a mesma coisa:

```um
a "brilho" é igual a (7)
a "brilho" = 7
brilho = 7
```

### mudar

Troca o que tem dentro de uma caixinha que já existe. A caixinha continua
a mesma, só muda o conteúdo.

```um
a "brilho" eh igual a (7)
mostrar (brilho)
mudar "brilho" a "42"
mostrar (brilho)
```

Resposta: `7` e depois `42` (o computador lê em ordem!).

Também pode escrever `mudar "brilho" para (42)`. E repara: no
`mudar "brilho" a "42"`, o `"42"` entre aspas vira o **número** 42. Pra
mudar pra um texto, usa parênteses: `mudar "nome" para ("oi")`.

### Os tipos de coisa que cabem numa caixinha

| Tipo | Exemplo | O que é |
| --- | --- | --- |
| número | `a "idade" eh igual a (17)` | conta, idade, preço... pode ter vírgula: `(3,5)` |
| texto | `a "nome" eh igual a ("Andrew")` | palavras e frases, entre aspas |
| sim ou nao | `a "legal" eh igual a (sim)` | só tem dois valores: `sim` e `nao` (também vale `verdadeiro`/`falso`) |
| nada | `a "vazio" eh igual a (nada)` | a caixinha está vazia, sem nada dentro |
| lista | `a "frutas" eh igual a (["maca", "banana"])` | uma fila de coisas (seção 5) |
| mapa | `a "pessoa" eh igual a ({"nome": "Andrew"})` | coisas com nome dentro (seção 6) |
| fichinha | `a "chaerin" existe` | uma ficha com caixinhas ligadas (seção 4) |

Pra saber o tipo de alguma coisa: `mostrar (tipo(5))` responde `numero`.

---

## 3. Contas e comparações

### Contas

```um
mostrar (2 + 3)    -- 5
mostrar (10 - 4)   -- 6
mostrar (3 * 4)    -- 12  (vezes)
mostrar (10 / 4)   -- 2.5 (dividido)
mostrar (10 % 3)   -- 1   (o resto da divisão)
mostrar ((2 + 3) * 4)  -- 20, parênteses primeiro, igual na escola
```

Texto também soma (cola um no outro) e multiplica (repete):

```um
mostrar ("Oi, " + "Andrew" + "!")   -- Oi, Andrew!
mostrar ("ha" * 3)                  -- hahaha
```

### Comparações (a resposta é sempre sim ou nao)

```um
mostrar (5 maior que 3)            -- sim
mostrar (5 menor que 3)            -- nao
mostrar (5 eh igual a 5)           -- sim
mostrar (5 diferente de 5)         -- nao
mostrar (5 maior ou igual a 5)     -- sim
mostrar (5 menor ou igual a 4)     -- nao
```

Também pode usar os símbolos: `==` (igual), `!=` (diferente), `>`, `<`,
`>=`, `<=`.

### e, ou, nao

```um
mostrar (sim e sim)    -- sim (precisa dos dois)
mostrar (sim e nao)    -- nao
mostrar (sim ou nao)   -- sim (basta um)
mostrar (nao sim)      -- nao (o contrário)
```

---

## 4. Fichinhas (a parte mais mágica) ✨

### a "nome" existe

Cria uma **fichinha**: uma ficha vazia, esperando caixinhas dentro dela.

```um
a "legal" existe
a "chata" existe
mostrar (chata)
```

Resposta: `chata { }` — a chata existe, mas está vazia.

### adicionar a "caixinha" a "fichinha"

Coloca uma caixinha **ligada** dentro da fichinha. Ligada quer dizer: não
é cópia! É a mesma caixinha. Se ela mudar depois, a fichinha enxerga o
valor novo.

```um
a "fofura" eh igual a (5)
a "chaerin" existe
adicionar a "fofura" a "chaerin"
mudar "fofura" a "1000"
-- mostrar (fofura) - de (chaerin)
```

Resposta: `1000` 🩷 (esse é o primeiro programa da UM!)

### (campo) - de (fichinha)

Pega uma caixinha de dentro da fichinha. Lê assim: "a fofura **de** a
chaerin".

```um
a "nome" eh igual a ("chaerin")
a "legal" existe
adicionar a "nome" a "legal"
mostrar ((nome) - de (legal))   -- chaerin
mostrar (legal)                 -- legal { nome: "chaerin" }
```

Também funciona com pontinho: `legal.nome`.

### mudar "campo" de "fichinha" para (valor)

Muda (ou cria) uma coisa dentro da fichinha direto:

```um
a "pessoa" existe
mudar "nome" de "pessoa" para ("Andrew")
mudar "idade" de "pessoa" para (17)
mostrar (pessoa)   -- pessoa { nome: "Andrew", idade: 17 }
```

---

## 5. Listas

Uma lista é uma fila de coisas, entre colchetes, separadas por vírgula.
Na UM a **primeira posição é 1**, igual contando nos dedos.

```um
a "frutas" eh igual a (["maca", "banana", "uva"])
mostrar (frutas)          -- ["maca", "banana", "uva"]
mostrar (frutas[1])       -- maca
mostrar (frutas[3])       -- uva
mostrar (tamanho(frutas)) -- 3
```

### adicionar (valor) em "lista"

```um
adicionar ("morango") em "frutas"
mostrar (frutas)   -- ["maca", "banana", "uva", "morango"]
```

(`colocar` é a mesma coisa que `adicionar`.)

Utilidades de lista: `primeiro(lista)`, `ultimo(lista)`,
`pegar(lista, posicao)`, `tirar_ultimo(lista)`, `ordenar(lista)`,
`inverter(lista)`, `somar(lista)` (soma os números),
`contem(lista, valor)`, `juntar(lista, separador)`.

---

## 6. Mapas e JSON

Um mapa é igual uma fichinha, mas nasce já com as coisas dentro, escritas
entre chaves. É o mesmo formato do JSON, que a internet inteira usa.

```um
a "pessoa" eh igual a ({"nome": "Andrew", "idade": 17})
mostrar ((nome) - de (pessoa))   -- Andrew
mostrar (pessoa["idade"])        -- 17
mostrar (pessoa.idade)           -- 17
mostrar (chaves(pessoa))         -- ["nome", "idade"]
mostrar (valores(pessoa))        -- ["Andrew", 17]
```

### virar_json e virar_mapa

```um
a "texto_json" eh igual a (virar_json(pessoa))
mostrar (texto_json)   -- {"nome":"Andrew","idade":17}
a "de_volta" eh igual a (virar_mapa(texto_json))
mostrar ((idade) - de (de_volta))   -- 17
```

Pra colocar e tirar coisas de um mapa com nome variável:
`colocar_no_mapa(mapa, "chave", valor)` e `tirar_do_mapa(mapa, "chave")`.

---

## 7. Decisões: se / senão

### se ... então ... senão ... fim

O programa escolhe um caminho dependendo da resposta (sim ou nao).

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

Também pode escrever tudo numa linha: `se "chata" então "legal" fim` — aqui
`"chata"` entre aspas na condição é a fichinha chata (se ela existe, a
condição é sim).

---

## 8. Repetições

### enquanto

Repete enquanto a condição for sim. Cuidado: alguma coisa precisa mudar
dentro, senão nunca para!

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

Passa por cada item de uma lista, um por um:

```um
para cada "fruta" em (["maca", "banana"])
  mostrar ("- " + fruta)
fim
```

Também funciona com texto (letra por letra) e com mapa (chave por chave).

### parar e continuar

Dentro de uma repetição: `parar` sai dela na hora, `continuar` pula pra
próxima volta.

---

## 9. Magias (ensinar receitas pro programa) 🪄

Uma **magia** é uma receita: você ensina uma vez e usa quantas vezes
quiser. Os ingredientes vão entre parênteses, e `devolver` entrega o
resultado.

```um
magia dobrar("numero")
  devolver (numero * 2)
fim

mostrar (dobrar(21))   -- 42
```

Uma magia pode chamar ela mesma. Isso se chama **recursão** e serve pra
contas que se repetem diminuindo:

```um
magia fatorial("numero")
  se (numero menor ou igual a 1) então
    devolver (1)
  fim
  devolver (numero * fatorial(numero - 1))
fim

mostrar (fatorial(5))   -- 120
```

Magia sem `devolver` devolve `nada` (serve pra fazer coisas, tipo mostrar).

### transformar e filtrar

Aplica uma magia em cada item de uma lista. O nome da magia vai entre
aspas:

```um
mostrar (transformar([1, 2, 3], "dobrar"))   -- [2, 4, 6]
```

`filtrar(lista, "magia")` fica só com os itens onde a magia responde sim.

---

## 10. Conversar: perguntar

`perguntar` mostra uma pergunta e espera a pessoa responder no teclado.
A resposta vem como texto.

```um
a "nome" eh igual a (perguntar("Qual eh o seu nome?"))
mostrar ("Oi, " + nome + "! 🩷")
```

Se a resposta precisa ser número, converte: `numero(perguntar("Sua idade?"))`.

---

## 11. Quando dá erro: tentar / pegar

`tentar` faz uma coisa que pode dar errado. Se der, o `pegar` recebe a
mensagem do erro numa caixinha e o programa continua, sem quebrar.

```um
tentar
  mostrar (1 / 0)
pegar "erro"
  mostrar ("Ops, deu erro: " + erro)
fim
```

### dar erro

Você também pode dar erro de propósito (pra avisar que algo está errado):

```um
dar erro ("faltou o token!")
```

Sem `tentar` em volta, o programa para e mostra o erro com a linha e uma
dica. Erro na UM sempre diz **em que linha** foi e tenta dar uma **dica**
de como consertar.

---

## 12. Utilidades prontas (a biblioteca que já vem dentro)

### Texto

| Utilidade | Exemplo | Resposta |
| --- | --- | --- |
| `tamanho(texto)` | `tamanho("fofura")` | `6` |
| `maiusculo(texto)` | `maiusculo("oi")` | `OI` |
| `minusculo(texto)` | `minusculo("OI")` | `oi` |
| `trocar(texto, de, para)` | `trocar("gato preto", "preto", "rosa")` | `gato rosa` |
| `separar(texto, separador)` | `separar("a,b,c", ",")` | `["a", "b", "c"]` |
| `juntar(lista, separador)` | `juntar(["a", "b"], "-")` | `a-b` |
| `contem(texto, pedaco)` | `contem("universal magical", "magical")` | `sim` |
| `comeca(texto, comeco)` | `comeca("fofura", "fo")` | `sim` |
| `termina(texto, fim)` | `termina("fofura", "ra")` | `sim` |
| `pedaco(texto, inicio, fim)` | `pedaco("fofura", 1, 2)` | `fo` (posições contam do 1) |
| `aparar(texto)` | `aparar("  oi  ")` | `oi` (tira espaços das pontas) |
| `inverter(texto)` | `inverter("oi")` | `io` |

### Matemática

| Utilidade | Exemplo | Resposta |
| --- | --- | --- |
| `arredondar(numero, casas)` | `arredondar(3.14159, 2)` | `3.14` |
| `raiz(numero)` | `raiz(144)` | `12` |
| `potencia(base, expoente)` | `potencia(2, 10)` | `1024` |
| `absoluto(numero)` | `absoluto(-5)` | `5` |
| `piso(numero)` / `teto(numero)` | `piso(3.9)` / `teto(3.1)` | `3` / `4` |
| `menor(a, b, ...)` / `maior(a, b, ...)` | `maior(3, 9, 4)` | `9` |
| `inteiro(numero)` | `inteiro(3.9)` | `3` |
| `numero(texto)` | `numero("42")` | `42` |
| `texto(valor)` | `texto(42)` | `"42"` |

### Sorteio

| Utilidade | Exemplo |
| --- | --- |
| `sortear(menor, maior)` | `sortear(1, 6)` — um número de 1 a 6, igual um dado |
| `escolher(lista)` | `escolher(["maca", "banana"])` — sorteia um item |
| `embaralhar(lista)` | `embaralhar([1, 2, 3])` — mistura a lista |

### Data e hora

| Utilidade | Resposta (exemplo) |
| --- | --- |
| `agora()` | `2026-12-19 22:22:00` |
| `hoje()` | `2026-12-19` |
| `hora()` | `22:22:00` |

### Arquivos

| Utilidade | O que faz |
| --- | --- |
| `ler_arquivo("nome.txt")` | lê o arquivo inteiro como texto |
| `escrever_arquivo("nome.txt", texto)` | escreve (apaga o que tinha) |
| `acrescentar_arquivo("nome.txt", texto)` | escreve no fim, sem apagar |
| `arquivo_existe("nome.txt")` | sim ou nao |
| `apagar_arquivo("nome.txt")` | apaga o arquivo |
| `listar_pasta("pasta")` | lista os nomes dentro da pasta (sem nada = pasta atual) |

### Sistema

| Utilidade | O que faz |
| --- | --- |
| `ambiente("NOME")` | lê uma variável de ambiente (é assim que tokens entram, nunca escritos no programa!) |
| `argumentos()` | lista do que foi escrito depois do nome do programa: `um rodar prog.um oi tchau` → `["oi", "tchau"]` |
| `sistema()` | `"termux"`, `"linux"`, `"windows"`... |
| `esperar(segundos)` | o programa espera um pouquinho |
| `tipo(valor)` | `"numero"`, `"texto"`, `"lista"`, `"fichinha"`, `"mapa"`, `"sim ou nao"` ou `"nada"` |

### Internet 🌐

A UM usa o **curl** do sistema pra internet (no Termux: `pkg install curl`).
Sem curl, ela avisa com clareza.

| Utilidade | O que faz |
| --- | --- |
| `buscar(url)` | baixa o conteúdo de um endereço (GET) e devolve como texto |
| `enviar_json(url, mapa)` | manda um mapa em JSON (POST), devolve `{status, corpo}` |
| `internet_requisicao(metodo, url, corpo, cabecalhos)` | o jeito completo: método (`"GET"`, `"POST"`, `"DELETE"`...), endereço, corpo (texto, mapa ou `nada`) e cabeçalhos (mapa). Devolve `{status, corpo}` |

```um
a "resposta" eh igual a (buscar("https://exemplo.com"))
mostrar (tamanho(resposta))
```

---

## 13. Bibliotecas: usar

`usar "nome"` carrega um arquivo `bibliotecas/nome.um` e aprende as magias
dele. A UM procura nessa ordem: do lado do seu programa, uma pasta acima,
na pasta atual, nas pastas da variável `UM_LIBS`, do lado do executável e
na pasta de bibliotecas da instalação (`~/.local/share/um/bibliotecas` ou
`$PREFIX/share/um/bibliotecas` no Termux).

### usar "discord"

Manda e lê mensagens no Discord. O token do bot fica na variável de
ambiente `DISCORD_TOKEN` — **nunca** escrito no programa.

```um
usar "discord"
discord_enviar("123456789", "Oi, mundo! 🩷")
a "mensagens" eh igual a (discord_ler("123456789", 5))
discord_apagar("123456789", "987654321")
```

O número é o ID do canal. Hoje funciona enviar, ler as últimas mensagens e
apagar. Ficar online ouvindo em tempo real (gateway) ainda vem depois.

### usar "telegram"

```um
usar "telegram"
telegram_enviar("123456789", "Oi, mundo! 🩷")
a "conversas" eh igual a (telegram_ler())
```

Token na variável de ambiente `TELEGRAM_TOKEN` (vem do @BotFather).

### usar "banco"

Um banco de dados simples de verdade: um arquivo JSON que fica guardado.

```um
usar "banco"
banco_guardar("meu-banco.json", "pontos", 1000)
mostrar (banco_pegar("meu-banco.json", "pontos"))   -- 1000
banco_apagar("meu-banco.json", "pontos")
a "tudo" eh igual a (banco_carregar("meu-banco.json"))
banco_salvar("meu-banco.json", tudo)
```

### Criar sua própria biblioteca

Cria um arquivo `bibliotecas/minhas-magias.um` com suas magias dentro, e
em qualquer programa: `usar "minhas-magias"`. Pronto, suas magias viram
parte da linguagem. ✨

---

## 14. Comandos do terminal

| Comando | O que faz |
| --- | --- |
| `um` | conversa com a UM: ela lembra das suas caixinhas. Dentro da conversa: `ajuda`, `caixinhas`, `sair` |
| `um rodar programa.um` | roda um programa |
| `um programa.um` | o mesmo, mais curto |
| `um verificar programa.um` | só confere se está escrito certo (e as bibliotecas que ele usa), sem rodar |
| `um novo nome` | cria um `nome.um` prontinho pra começar |
| `um --ajuda` | ajuda |
| `um --versao` | versão |

Na conversa interativa, uma conta solta mostra a resposta:

```text
✦ a "brilho" eh igual a (7)
✦ brilho + 1
=> 8
✦ caixinhas
brilho = 7
✦ sair
```

---


## 15. Outras línguas: inglês e espanhol 🌎

A UM nasceu em português, e português continua sendo a língua principal
dela. Mas ela também entende **inglês** e **espanhol** — e pode **misturar
tudo no mesmo programa**, linha por linha. É tudo a mesma palavra, só muda
o apelido:

```um
the "chaerin" is equal a (5)
show (chaerin)
```

Resposta: `5`. (`is equal to` também vale — os dois jeitos funcionam.)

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

Tem um exemplo prontinho disso: `um rodar exemplos/multilingue.um`.

### A tabelinha das palavras

| Português (principal) | English | Español |
| --- | --- | --- |
| `a "x" eh igual a (5)` | `the "x" is equal to (5)` | `la "x" es igual a (5)` |
| `a "x" existe` | `the "x" exists` | `la "x" existe` |
| `adicionar a "x" a "ficha"` | `add the "x" to the "ficha"` | `añadir la "x" a la "ficha"` |
| `mudar "x" a "9"` | `change "x" to "9"` | `cambiar "x" a "9"` |
| `mostrar (x)` | `show (x)` | `mostrar (x)` |
| `(campo) - de (ficha)` | `(campo) - from (ficha)` | `(campo) - de (ficha)` |
| `se ... então ... senão ... fim` | `if ... then ... else ... end` | `si ... entonces ... si no ... fin` |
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

As utilidades prontas também têm apelidos: `tamanho` = `size` = `tamaño`,
`maiusculo` = `uppercase`, `trocar` = `replace` = `reemplazar`,
`separar` = `split`, `juntar` = `join` = `unir`, `raiz` = `sqrt`,
`ordenar` = `sort`, `hoje` = `today` = `hoy`, `ler_arquivo` = `read_file`
= `leer_archivo`... e as magias das bibliotecas também:
`discord_send` = `discord_enviar`, `database_get` = `banco_pegar`.

Na conversa interativa: `ajuda` = `help` = `ayuda`,
`caixinhas` = `boxes` = `cajitas`, `sair` = `exit` = `salir`.
E no terminal: `um run`, `um check`, `um new` (e `um ejecutar`,
`um comprobar`, `um nuevo`) funcionam igual aos comandos em português.

### Regrinhas das outras línguas

1. **Nome entre aspas nunca é traduzido.** Uma caixinha chamada `"the"`,
   `"show"` ou `"si"` continua chamando exatamente isso:
   `a "the" eh igual a (7)` e `mostrar (the)` responde `7`. Texto entre
   aspas também fica do jeitinho que você escreveu.
2. **`si` sozinho é "sim"** em espanhol (`mostrar (si)` responde `sim`),
   mas no começo de um comando ele é o "se": `si (x es mayor que 5)
   entonces ... fin`. A UM decide pelo lugar da palavra na frase.
3. **`si no` é o "senão"** — mas `si no (condição) entonces` continua
   sendo "se não condição". A UM olha o que vem depois pra decidir.
4. **As respostas e os erros continuam em português**, porque português
   é a língua principal: `show (yes)` responde `sim`, e se der erro a
   mensagem vem em português com a linha e a dica, igual sempre.
5. Acentos continuam opcionais nas três línguas: `añadir` ou `anadir`,
   `sí` ou `si`, `tamaño` ou `tamano`.

Francês ainda não entrou: várias palavrinhas dele (`si`, `fin`, `non`,
`a`) iam confundir com português/espanhol. Quando entrar, entra sem
quebrar nada do que já funciona.

---

## 16. Regrinhas de ouro 🩷

1. **Nome entre aspas, valor entre parênteses** pra criar:
   `a "fofura" eh igual a (5)`.
2. Pra **usar** a caixinha, sem aspas: `mostrar (fofura)`.
3. `"palavra"` entre aspas é **texto** — menos na condição do `se`/`enquanto`
   e na lista do `para cada`/`adicionar em`, onde pode ser o **nome** da
   caixinha: `se "chata" então ... fim`.
4. Todo bloco (`se`, `enquanto`, `repetir`, `para cada`, `magia`,
   `tentar`) termina com **`fim`** (`end` e `fin` também valem).
5. Lista conta a partir do **1**.
6. `adicionar a "x" a "ficha"` **liga**, não copia.
7. Token e senha **nunca** vão escritos no programa: usa `ambiente("...")`.
8. Deu erro? Lê a mensagem: ela diz a **linha** e dá uma **dica**. Erro
   não é vergonha, é o programa conversando com você.

---

*Faltou alguma palavra nesse dicionário? Então é bug do dicionário —
toda palavra da UM tem que estar aqui. Veja o agents.md.*
