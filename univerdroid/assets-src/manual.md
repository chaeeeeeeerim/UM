# Dicionário da University M+ (UM)

Este documento descreve **todas** as palavras da linguagem,
uma a uma, da forma mais acessível possível, com um exemplo para cada
elemento. Foi redigido para pessoas sem experiência prévia em programação — o conhecimento de português é suficiente para iniciar o uso da UM. A linguagem também reconhece **inglês e
espanhol** (seção 15) — o português é o idioma principal e os demais são
formas alternativas das mesmas palavras. A partir da versão 0.5.0, a UM
também entende **frases de conversa natural** (seção 17) e, com a
extensão UniSpeakEngine, **francês, alemão, italiano e holandês**
(seção 18). A partir da versão 0.6.0, com a extensão **multiUM**
(seção 19), a UM também valida variações de escrita e aceita truques
rápidos, como `"chae" eh (7)` seguido de `mostrar (chae)`, que produz
`7`. A partir da versão 0.6.0, com a extensão **multiUM**
(seção 19), a UM também valida variações de escrita e aceita truques
rápidos, como `"chae" eh (7)` seguido de `mostrar (chae)`, que produz
`7`.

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
`# mostrar (...)`. O marcador pode aparecer também no meio da linha,
antes de um novo comando: `mostrar (1) -- mostrar (2)` apresenta `1` e
depois `2`. Já `-- texto livre` no meio da linha é comentário até o fim
da linha, e dentro de parênteses o sinal `--` continua sendo conta:
`mostrar (10 - -2)` apresenta `12`.

### Vários comandos na mesma linha

Desde a versão 0.5.1, um programa pode conter vários comandos em uma
única linha, tanto em arquivo quanto no terminal interativo e no
Univerdroid. Os comandos são reconhecidos em sequência, e o ponto e
vírgula também pode ser utilizado como separador:

```um
a "fofura" eh igual a (5) a "chaerin" existe adicionar a "fofura" a "chaerin" mudar "fofura" a "1000" -- mostrar (fofura) - de (chaerin)
mostrar (1); mostrar (2); mostrar (3)
```

O primeiro programa, em uma única linha, produz a saída `1000`, como a
forma em várias linhas. Blocos também podem ser escritos em uma linha:
`se (sim) então mostrar (1) senão mostrar (2) fim`,
`magia dobro(x): devolver (x * 2) fim` e
`repetir (3) vezes: mostrar ("oi") fim`. Textos entre aspas nunca são
separados: `mostrar ("a; b")` apresenta o texto integralmente.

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

## 13. Importadores: bibliotecas e extensões

A UM importa em duas categorias:

- **Biblioteca** importa de forma normal: `importar "discord"`. As formas
  antigas `usar "discord"` (português e espanhol) e `use "discord"`
  (inglês) continuam equivalentes.
- **Extensão** importa com o sinal de mais: `importar + "estilo"`. As
  extensões oficiais são nativas do núcleo e suas magias só ficam
  disponíveis depois desse import; chamar uma magia de extensão sem
  importar produz erro com a orientação exata de importação. As
  extensões oficiais são `estilo`, `servidor`, `unispeak` (seção 18)
  e `multiUM` (seção 19).

Importar a mesma biblioteca ou extensão duas vezes não a recarrega. O
comando `um bibliotecas` lista as bibliotecas e extensões disponíveis, e
`um importar "discord"` / `um importar + "estilo"` instala e reconhece uma
biblioteca oficial ou confirma uma extensão oficial.

### Categorias de biblioteca: `importar "nome"`

Na importação de biblioteca, a UM procura nesta ordem:

1. **Arquivo local**: caminho direto (`importar "minhas-coisas/ajudante"`)
   ou `bibliotecas/<nome>.um` ao lado do programa, uma pasta acima, na
   pasta atual, nos diretórios da variável `UM_LIBS`, ao lado do
   executável, na pasta de bibliotecas da instalação
   (`~/.local/share/um/bibliotecas` ou `$PREFIX/share/um/bibliotecas` no
   Termux) e em `~/.um/bibliotecas` (ou `$UM_HOME/bibliotecas`).
2. **Biblioteca oficial embutida**: `discord`, `telegram` e `banco` vêm
   embutidas no executável. Se o arquivo não estiver em disco, a UM o
   instala e reconhece sozinha em `~/.um/bibliotecas/<nome>.um` (ou
   `$UM_HOME/bibliotecas`) e carrega de lá; se não puder gravar, carrega
   da fonte embutida mesmo assim. Portanto, `importar "discord"` funciona
   mesmo executando somente o binário, sem a pasta `bibliotecas/`.
3. **Biblioteca da internet**: `importar "https://exemplo.com/minha-lib.um"`
   baixa o arquivo com o `curl` do sistema, guarda em cache em
   `~/.um/bibliotecas/baixadas/` e, nas próximas execuções, utiliza o
   cache sem baixar novamente. Somente o endereço exatamente escrito no
   programa é acessado. A verificação com `um verificar` não acessa a
   rede nem requer token para biblioteca oficial, biblioteca de URL ou
   extensão oficial; biblioteca e extensão locais são verificadas de
   forma recursiva.

Se a biblioteca não for localizada, o erro lista as bibliotecas oficiais
e explica as categorias e onde colocar um arquivo próprio.

### importar "discord"

Envia e lê mensagens no Discord. O token do bot deve constar na variável
de ambiente `DISCORD_TOKEN` e **nunca** deve ser escrito no programa.

```um
importar "discord"
discord_enviar("123456789", "Oi, mundo! ")
a "mensagens" eh igual a (discord_ler("123456789", 5))
discord_apagar("123456789", "987654321")
```

O número corresponde ao identificador do canal. Atualmente estão
disponíveis o envio, a leitura das mensagens recentes e a exclusão, por
meio da API REST. O suporte em tempo real por gateway pertence ao
desenvolvimento futuro.

### importar "telegram"

```um
importar "telegram"
telegram_enviar("123456789", "Oi, mundo! ")
a "conversas" eh igual a (telegram_ler())
```

O token deve constar na variável de ambiente `TELEGRAM_TOKEN`, obtido por
meio do @BotFather.

### importar "banco"

Um banco de dados simples, persistido em arquivo JSON.

```um
importar "banco"
banco_guardar("meu-banco.json", "pontos", 1000)
mostrar (banco_pegar("meu-banco.json", "pontos")) -- 1000
banco_apagar("meu-banco.json", "pontos")
a "tudo" eh igual a (banco_carregar("meu-banco.json"))
banco_salvar("meu-banco.json", tudo)
```

### Criação de bibliotecas próprias

Crie o arquivo `bibliotecas/minhas-magias.um` contendo as magias desejadas
e utilize `importar "minhas-magias"` em qualquer programa. As magias
passam, então, a estar disponíveis na linguagem.

### Extensão oficial estilo: `importar + "estilo"`

A primeira extensão oficial mistura HTML e CSS na UM: com um único
programa `.um` é possível utilizar imagens, cores e montar páginas
gráficas completas, gerando um único arquivo `.html` com o CSS embutido
em `<style>`, sem criar arquivos `.css` e `.html` separados.

```um
importar + "estilo"
a "pagina" eh igual a (pagina_nova("Minha página"))
pagina_cor(pagina, "fundo", "rosa_claro")
pagina_cor(pagina, "texto", "#5b2140")
a "titulo" eh igual a (elemento("titulo", "Oi!"))
estilo(titulo, "cor", "rosa_choque")
estilo(titulo, "tamanho", "42px")
estilo(titulo, "alinhamento", "centro")
pagina_adicionar(pagina, titulo)
a "foto" eh igual a (imagem("foto.png", "descrição da foto"))
estilo(foto, "largura", "240px")
estilo(foto, "cantos", "24px")
pagina_adicionar(pagina, foto)
a "caixa" eh igual a (elemento("caixa"))
estilo(caixa, "fundo", "branco")
estilo(caixa, "preenchimento", "16px")
adicionar_elemento(caixa, elemento("texto", "Dentro da caixa"))
pagina_adicionar(pagina, caixa)
pagina_salvar(pagina, "minha-pagina.html")
mostrar (pagina_html(pagina))
```

Um exemplo executável está disponível: `um rodar exemplos/pagina-estilo.um`
cria `minha-pagina.html` ao lado do programa.

| Magia | Descrição |
| --- | --- |
| `pagina_nova(titulo)` | cria uma página com o título informado |
| `pagina_cor(pagina, "fundo", cor)` | define a cor de fundo da página |
| `pagina_cor(pagina, "texto", cor)` | define a cor do texto da página |
| `elemento(tipo, texto)` | cria um elemento: `titulo`, `subtitulo`, `texto`, `caixa`, `botao`, `separador`, `lista` ou `item`; `elemento("ligacao", texto, endereco)` cria uma ligação |
| `imagem(endereco, descricao)` | cria uma imagem com endereço e descrição (texto alternativo) |
| `estilo(alvo, propriedade, valor)` | aplica estilo a um elemento ou à página |
| `pagina_adicionar(pagina, elemento)` | coloca o elemento na página |
| `adicionar_elemento(caixa, elemento)` | coloca o elemento dentro de uma caixa |
| `pagina_html(pagina)` | devolve o HTML completo, com CSS embutido |
| `pagina_salvar(pagina, "arquivo.html")` | grava o HTML completo e devolve `sim` |
| `cor(nome)` | devolve o código hexadecimal da cor nomeada, como `cor("rosa")` devolve `#ff8fab` |

Endereços de imagem e ligação aceitos: arquivo relativo (`"foto.png"`),
`https://`, `http://` e `data:image/`. Esquemas como `javascript:` são
recusados com erro. O texto e os atributos são escapados: escrever
`elemento("texto", "<b>oi</b>")` apresenta o texto literal, sem injeção
de HTML.

Propriedades de `estilo` em português: `cor`, `fundo`, `imagem_fundo`,
`tamanho`, `fonte`, `alinhamento`, `largura`, `altura`, `largura_maxima`,
`largura_minima`, `altura_maxima`, `altura_minima`, `margem`,
`preenchimento`, `cantos`, `borda`, `sombra`, `peso`, `posicao`,
`exibicao`, `espacamento_entre`, `espacamento_letras`, `altura_linha`,
`estilo_fonte`, `decoracao`, `opacidade`, `cursor`, `transbordo`,
`alinhar_itens`, `justificar`, `direcao` e `flexivel`. Uma propriedade
CSS real com hífen também passa diretamente, como
`estilo(titulo, "letter-spacing", "1px")`, para versatilidade. Valores
como `"centro"`, `"esquerda"`, `"direita"`, `"negrito"` e `"italico"` são
traduzidos para o CSS.

Cores nomeadas em português: `rosa`, `rosa_claro`, `rosa_choque`,
`vermelho`, `azul`, `azul_claro`, `verde`, `amarelo`, `roxo`, `laranja`,
`marrom`, `dourado`, `preto`, `branco`, `cinza` e `transparente`. O
código hexadecimal (`"#5b2140"`), `rgb(...)` e nomes de cor do próprio
CSS também são aceitos. O HTML gerado contém `<!DOCTYPE html>`,
`lang="pt-BR"`, `meta viewport`, título escapado, `<style>` com classes
geradas estáveis e legíveis (`.um-pagina`, `.um-elemento-1`, ...) e o
corpo da página.

### Extensão oficial servidor: `importar + "servidor"`

A segunda extensão oficial liga um servidor HTTP local real (localhost e
servidores locais), sem dependências externas. Os apelidos
`importar + "localhost"` e `importar + "servidor-local"` também são
aceitos.

```um
importar + "servidor"
servidor_ligar(8080, "Oi do localhost!")
```

O servidor imprime o endereço `http://localhost:8080/` e bloqueia o
programa até Ctrl+C. Por padrão, escuta somente em `127.0.0.1`
(localhost), ou seja, somente o próprio aparelho acessa.

| Magia | Descrição |
| --- | --- |
| `servidor_ligar(porta, conteudo)` | serve o conteúdo até Ctrl+C |
| `servidor_ligar(porta, conteudo, visitas)` | serve até atender o número de visitas informado e desliga sozinho |
| `servidor_ligar(porta, conteudo, visitas, endereco)` | o endereço `"0.0.0.0"` expõe o servidor na rede local; outros aparelhos da rede poderão acessar, portanto deve ser utilizado com cuidado |
| `servidor_pagina(porta, pagina[, visitas])` | atalho para servir uma página da extensão estilo |
| `servidor_arquivos(porta, pasta[, visitas])` | serve os arquivos estáticos locais da pasta, com `index.html` na raiz |
| `servidor_buscar("http://localhost:8080/caminho")` | busca em um servidor `http://` e devolve `{status, corpo}` |
| `localhost_buscar(porta, "/caminho")` | atalho de `servidor_buscar` para o localhost |

O conteúdo de `servidor_ligar` pode ser: texto (HTML se começar com `<`,
caso contrário texto simples), uma página da extensão estilo, ou um mapa
de rotas:

```um
importar + "servidor"
servidor_ligar(8080, {"/": "Página inicial", "/sobre": "<h1>Sobre</h1>"})
```

Rota desconhecida responde 404 em português. Os métodos `GET` e `HEAD`
são atendidos, com `Content-Type` e `Content-Length` corretos. Em
`servidor_arquivos`, os tipos comuns são reconhecidos (html, css, js,
png, jpg, svg, json, txt) e caminhos fora da pasta servida, como
`../segredo.txt`, são recusados. `servidor_buscar` atende `http://` por
TCP nativo; para `https://`, continuam valendo `buscar` e
`internet_requisicao`, que utilizam o `curl` do sistema.

Combinando as duas extensões, a página montada no estilo é servida no
localhost pelo mesmo programa; um exemplo executável está disponível em
`exemplos/servidor-local.um` (verifique com
`um verificar exemplos/servidor-local.um` ou execute e abra
`http://localhost:8080/` no navegador do mesmo aparelho).

### Criação de extensões próprias

Extensão própria é um arquivo `extensoes/<nome>.um`, escrito em UM,
procurado ao lado do programa, na pasta de extensões da instalação e em
`~/.um/extensoes` (ou `$UM_HOME/extensoes`):

```um
importar + "minha-extensao"
```

O instalador cria a pasta de extensões da instalação e copia
`extensoes/*.um` quando existirem no repositório; as extensões oficiais
`estilo`, `servidor`, `unispeak` e `multiUM` são nativas do executável
e não requerem arquivo. A terceira extensão oficial, a UniSpeakEngine
(`importar + "unispeak"`), está descrita na seção 18, e a quarta, a
multiUM (`importar + "multiUM"`), na seção 19.

---

## 14. Comandos do terminal

| Comando | Descrição |
| --- | --- |
| `um` | terminal interativo com memória das caixinhas. Comandos internos: `ajuda`, `caixinhas`, `sair` |
| `um rodar programa.um` | roda um programa |
| `um programa.um` | forma abreviada do comando anterior |
| `um verificar programa.um` | verifica a sintaxe do programa e das bibliotecas e extensões importadas, sem executá-lo e sem rede nem token |
| `um novo nome` | cria um programa inicial denominado `nome.um` |
| `um importar "discord"` | instala e reconhece uma biblioteca oficial em `~/.um/bibliotecas` |
| `um importar + "estilo"` | confirma que a extensão oficial está disponível |
| `um importar + "unispeak"` | confirma que a UniSpeakEngine está disponível |
| `um unispeak programa.um` | imprime o programa traduzido para o português canônico, sem executar |
| `um importar + "multiUM"` | confirma que a multiUM está disponível |
| `um multiUM programa.um` | imprime o programa normalizado pela multiUM para a forma canônica, sem executar |
| `um importar + "multiUM"` | confirma que a multiUM está disponível |
| `um multiUM programa.um` | imprime o programa normalizado pela multiUM para a forma canônica, sem executar |
| `um bibliotecas` | lista bibliotecas oficiais e instaladas e extensões oficiais |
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
| `importar "discord"` (antigo: `usar "discord"`) | `import "discord"` (antigo: `use "discord"`) | `importar "discord"` (antigo: `usar "discord"`) |
| `importar + "estilo"` | `import + "style"` | `importar + "estilo"` |
| `importar + "servidor"` | `import + "server"` | `importar + "servidor"` |
| `pagina_nova` / `pagina_cor` / `pagina_adicionar` | `new_page` / `page_color` / `page_add` | `pagina_nueva` / `pagina_color` / `pagina_agregar` |
| `elemento` / `imagem` / `estilo` / `cor` | `element` / `image` / `style` / `color` | `elemento` / `imagen` / `estilo` / `color` |
| `adicionar_elemento` / `pagina_html` / `pagina_salvar` | `add_element` / `page_html` / `page_save` | `anadir_elemento` / `pagina_html` / `guardar_pagina` |
| `servidor_ligar` / `servidor_pagina` / `servidor_arquivos` | `server_start` / `server_page` / `server_files` | `servidor_iniciar` / `servidor_pagina` / `servidor_archivos` |
| `servidor_buscar` / `localhost_buscar` | `server_fetch` / `localhost_fetch` | `servidor_buscar` / `buscar_localhost` |
| `sim` / `nao` / `nada` | `yes` / `true`, `no` / `false`, `nothing` / `none` | `sí` / `verdadero`, `no` / `falso`, `nada` |
| `e` / `ou` / `nao` | `and` / `or` / `not` | `y` / `o` / `no` |
| `maior que` / `menor que` | `greater than` / `less than` | `mayor que` / `menor que` |
| `diferente de` | `different from` | `diferente de` |
| `parar` / `continuar` | `stop` / `break`, `continue` | `parar` / `continuar` |
| `dar erro (...)` | `throw (...)` | `dar error (...)` |
| `oi, cria uma caixinha chamada "x" com o valor 7` | `hello, create a box called "x" with value 7` | `hola, crea una cajita llamada "x" con el valor 7` |
| `cria uma fichinha chamada "x"` | `create a card called "x"` | `crea una ficha llamada "x"` |
| `cria uma lista chamada "x" com "a", "b"` | `create a list called "x" with "a", "b"` | `crea una lista llamada "x" con "a", "b"` |
| `mostra o brilho` | `show the shine` | `muestra el brillo` |
| `muda o brilho para 42` | `change the shine to 42` | `cambia el brillo a 42` |
| `se o brilho for maior que 10, mostra "brilhou"` | `if the shine is greater than 10, show "shone"` | `si el brillo es mayor que 10, muestra "brillo mucho"` |
| `repete 3 vezes: mostra "oi"` | `repeat 3 times: show "hi"` | `repite 3 veces: muestra "hola"` |
| `pergunta "..." e guarda em "nome"` | `ask "..." and save in "name"` | `pregunta "..." y guarda en "nombre"` |
| `guarda 42 em "brilho"` | `save 42 in "shine"` | `guarda 42 en "brillo"` |
| `para cada item da lista frutas: mostra o item` | `for each item in the list fruits: show the item` | `para cada item de la lista frutas: muestra el item` |
| `adiciona "uva" na lista "frutas"` | `add "grape" to the list "fruits"` | `agrega "uva" a la lista "frutas"` |
| `tira "uva" da lista "frutas"` | `remove "grape" from the list "fruits"` | `quita "uva" de la lista "frutas"` |
| `aumenta o brilho em 1` / `diminui o brilho em 1` | `increase the shine by 1` / `decrease the shine by 1` | `aumenta el brillo en 1` / `disminuye el brillo en 1` |
| `apaga a caixinha "brilho"` | `delete the box "shine"` | `borra la cajita "brillo"` |
| `obrigado` / `tchau` | `thanks` / `bye` | `gracias` / `adios` |
| `importar + "multiUM"` (ou `importar + multiUM`) | `import + "multiUM"` (ou `import + multiUM`) | `importar + "multiUM"` (ou `importar + multiUM`) |
| `multiUM_versao()` / `multiUM_normalizar(texto)` | `multiUM_versao()` / `multiUM_normalizar(text)` | `multiUM_versao()` / `multiUM_normalizar(texto)` |
| `importar + "multiUM"` (ou `importar + multiUM`) | `import + "multiUM"` (ou `import + multiUM`) | `importar + "multiUM"` (ou `importar + multiUM`) |
| `multiUM_versao()` / `multiUM_normalizar(texto)` | `multiUM_versao()` / `multiUM_normalizar(text)` | `multiUM_versao()` / `multiUM_normalizar(texto)` |

As utilidades incorporadas também possuem formas alternativas: `tamanho` = `size` = `tamaño`,
`maiusculo` = `uppercase`, `trocar` = `replace` = `reemplazar`,
`separar` = `split`, `juntar` = `join` = `unir`, `raiz` = `sqrt`,
`ordenar` = `sort`, `hoje` = `today` = `hoy`, `ler_arquivo` = `read_file`
= `leer_archivo`... bem como as magias das bibliotecas:
`discord_send` = `discord_enviar`, `database_get` = `banco_pegar`.

No terminal interativo: `ajuda` = `help` = `ayuda`,
`caixinhas` = `boxes` = `cajitas`, `sair` = `exit` = `salir`.
Na interface de linha de comando: `um run`, `um check`, `um new`, `um import` e
`um libraries` (e `um ejecutar`, `um comprobar`, `um nuevo`, `um importar` e
`um bibliotecas`) são equivalentes aos comandos em português.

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

O francês, o alemão, o italiano e o holandês foram incorporados na
versão 0.5.0 pela extensão UniSpeakEngine (`importar + "unispeak"`),
descrita na seção 18. Como termos como `si`, `fin`, `non` e `a`
gerariam ambiguidade com o português e o espanhol, essas línguas só
são reconhecidas depois do import da extensão, com tradução por
contexto e detecção da língua predominante; sem importar, o
comportamento é exatamente o anterior.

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
8. Biblioteca importa normal (`importar "discord"`); extensão importa com
   mais (`importar + "estilo"`, `importar + "servidor"`,
   `importar + "unispeak"`, `importar + "multiUM"`) e suas magias só
   existem depois do import. O servidor escuta somente no localhost
   por padrão.
9. Frases de conversa (`cria uma caixinha chamada "brilho" com o valor
   7`, `mostra o brilho`, `se o brilho for maior que 10, mostra
   "brilhou"`) são formas equivalentes das formas clássicas, nos três
   idiomas principais (seção 17).
10. Outras línguas (francês, alemão, italiano e holandês) só são
    reconhecidas depois de `importar + "unispeak"`, com tradução por
    contexto a partir do mapa `unispeak.json`; nomes e textos entre
    aspas nunca são traduzidos (seção 18).
11. Variações de escrita e truques rápidos (`"chae" eh (7)`, `oie`,
    `mostar`, `mostra "oi" e mostra "tchau"`, expressão solta) só são
    reconhecidos depois de `importar + "multiUM"`; sem importar, o erro
    ensina a importar, sem executar nada. Nomes e textos entre aspas
    nunca são corrigidos (seção 19).
12. Deu erro? Lê a mensagem: ela diz a **linha** e dá uma **dica**. Erro
 não é vergonha, é o programa conversando com você.

---

## 17. Conversa natural: frases como a pessoa falaria

A partir da versão 0.5.0, além das formas clássicas das seções
anteriores, a UM entende frases de conversa, escritas como a pessoa
falaria com o programa. As formas clássicas continuam funcionando
exatamente como antes; as frases abaixo são formas equivalentes,
aceitas nos três idiomas principais (português, inglês e espanhol).

O programa completo de exemplo está em `exemplos/conversa-natural.um`:

```um
oi, cria uma caixinha chamada "brilho" com o valor 7
mostra o brilho
muda o brilho para 42
se o brilho for maior que 10, mostra "brilhou"
repete 3 vezes: mostra "oi"
pergunta "Qual é o seu nome?" e guarda em "nome"
mostra "Oi, " + nome
```

Executando e respondendo `Andrew`, as respostas são `7`, `brilhou`,
`oi`, `oi`, `oi` e `Oi, Andrew`.

### oi, por favor, obrigado, tchau

Saudação e gentileza no início da frase são aceitas: `oi,`, `olá,`,
`por favor,` e `me` antes de um comando (`me mostra o brilho`) não
alteram o comando. Sozinhas, respondem de forma acolhedora:

```um
oi
obrigado
tchau
```

Respostas: `Oi! Que bom te ver.`, `De nada!` e `Tchau! Ate logo.`.
Em inglês: `hello,`, `please,`, `thanks`, `bye`. Em espanhol:
`hola,`, `por favor,`, `gracias`, `adios`.

### cria uma caixinha chamada "nome" com o valor ...

Cria uma caixinha, uma fichinha ou uma lista, com o nome entre aspas
(o nome também pode ser escrito sem aspas):

```um
cria uma caixinha chamada "brilho" com o valor 7
cria uma fichinha chamada "chaerin"
cria uma lista chamada "frutas" com "maçã", "banana"
cria uma caixinha chamada "nome" com o valor "Andrew"
```

Sem a parte do valor, a caixinha começa com `nada` e a lista começa
vazia. A fichinha nasce vazia; as caixinhas entram depois com
`adicionar a "caixinha" a "fichinha"`, que continua vinculando, sem
copiar. Em inglês: `create a box called "shine" with value 7`,
`create a card called "chaerin"`, `create a list called "fruits"
with "apple", "banana"`. Em espanhol: `crea una cajita llamada
"brillo" con el valor 7`, `crea una ficha llamada "chaerin"`,
`crea una lista llamada "frutas" con "manzana", "banana"`.

Também é possível escrever diretamente:

```um
o brilho eh 42
mostra o brilho
```

Resposta: `42`. Em inglês: `the shine is 42`. Em espanhol:
`el brillo es 42`.

### mostra o brilho

`mostra` é a forma de conversa de `mostrar`, e o artigo (`o`, `a`,
`os`, `as`) antes do nome é opcional:

```um
cria uma caixinha chamada "brilho" com o valor 7
mostra o brilho
mostra "brilho vale " + texto(brilho)
diz o brilho
```

Respostas: `7`, `brilho vale 7` e `7`. Atenção: `mostra "brilho"`
apresenta o texto `brilho`; para apresentar o valor da caixinha, o
nome é escrito sem aspas, como nas formas clássicas. Em inglês:
`show the shine`. Em espanhol: `muestra el brillo`.

### muda o brilho para 42

`muda` é a forma de conversa de `mudar`, com artigo opcional:

```um
cria uma caixinha chamada "brilho" com o valor 7
muda o brilho para 42
mostra o brilho
aumenta o brilho em 1
diminui o brilho em 3
mostra o brilho
```

Respostas: `42` e `40`. `aumenta` soma e `diminui` subtrai o valor
informado. Em inglês: `change the shine to 42`, `increase the shine
by 1`, `decrease the shine by 3`. Em espanhol: `cambia el brillo a
42`, `aumenta el brillo en 1`, `disminuye el brillo en 3`.

### se o brilho for maior que 10, mostra "brilhou"

A decisão pode ser escrita em uma linha só, com vírgula ou
dois-pontos antes do comando, e a comparação pode usar `for`:
`for maior que`, `for menor que`, `for igual a`, `for diferente de`.
O `senão` também cabe na mesma linha:

```um
cria uma caixinha chamada "brilho" com o valor 42
se o brilho for maior que 10, mostra "brilhou"
se o brilho for menor que 10, mostra "pouco" senao mostra "muito"
```

Respostas: `brilhou` e `muito`. A forma clássica com `então`, bloco
em várias linhas e `fim` continua valendo, e um `fim` opcional depois
do corpo de uma linha é aceito. Em inglês: `if the shine is greater
than 10, show "shone"`. Em espanhol: `si el brillo es mayor que 10,
muestra "brillo mucho"`.

### repete 3 vezes: mostra "oi"

A repetição também cabe em uma linha, com dois-pontos ou vírgula.
`para`, sozinho, interrompe a repetição, como `parar`:

```um
repete 3 vezes: mostra "oi"
```

Resposta: `oi` três vezes. Em inglês: `repeat 3 times: show "hi"`.
Em espanhol: `repite 3 veces: muestra "hola"`. O mesmo vale para
`enquanto` e `para cada` com dois-pontos.

### pergunta "Qual é o seu nome?" e guarda em "nome"

Pergunta à pessoa usuária e guarda a resposta na caixinha indicada.
Sem a parte do `guarda`, a resposta fica na caixinha `resposta`:

```um
pergunta "Qual é o seu nome?" e guarda em "nome"
mostra "Oi, " + nome
pergunta "Tudo bem?"
mostra a resposta
```

Em inglês: `ask "What is your name?" and save in "name"`. Em
espanhol: `pregunta "¿Cómo te llamas?" y guarda en "nombre"` (os
sinais `¿` e `¡` são aceitos). A forma clássica
`a "nome" eh igual a (perguntar("Qual eh o seu nome?"))` continua
valendo, e `pergunta("...")` também funciona como função.

### guarda, adiciona na lista, tira da lista, apaga

```um
guarda 42 em "brilho"
cria uma lista chamada "frutas" com "maçã", "banana"
adiciona "uva" na lista "frutas"
para cada item da lista frutas: mostra o item
tira "uva" da lista "frutas"
apaga a caixinha "brilho"
```

Respostas do `para cada`: `maçã`, `banana` e `uva`, uma por linha.
`guarda` cria a caixinha se ela ainda não existir, ou altera o valor
se já existir. `tira` remove a primeira ocorrência do valor na lista.
`apaga` remove a caixinha; apagar uma caixinha inexistente produz
erro com linha e orientação. Em inglês: `save 42 in "shine"`,
`add "grape" to the list "fruits"`, `for each item in the list
fruits: show the item`, `remove "grape" from the list "fruits"`,
`delete the box "shine"`. Em espanhol: `guarda 42 en "brillo"`,
`para cada item de la lista frutas: muestra el item`,
`borra la cajita "brillo"`.

### Erros das formas de conversa

Os erros continuam em português, com o número da linha e orientação
de correção com um exemplo da frase esperada. Por exemplo,
`cria uma caixinha chamada` sem o nome informa que faltou o nome e
apresenta a frase completa como orientação. Com a extensão multiUM
importada (seção 19), variações dessas frases — `oie`, `mostre`,
`crie`, `troque`, erro leve de digitação como `mostar` — também são
validadas; sem importar, as formas de conversa desta seção continuam
valendo exatamente como descritas. Com a extensão multiUM
importada (seção 19), variações dessas frases — `oie`, `mostre`,
`crie`, `troque`, erro leve de digitação como `mostar` — também são
validadas; sem importar, as formas de conversa desta seção continuam
valendo exatamente como descritas.

---

## 18. UniSpeakEngine: outras línguas com `importar + "unispeak"`

A UniSpeakEngine é a terceira extensão oficial. Com ela importada na
primeira linha, o programa pode ser escrito em outra língua, e a UM
traduz as palavras-chave por contexto para o português canônico antes
de executar. O mapa atual cobre **francês, alemão, italiano e
holandês**, incluindo as formas de conversa equivalentes. Sem
importar a extensão, palavra estrangeira continua sendo erro normal;
a única exceção é a própria linha de importação, reconhecida na
língua do programa:

```um
importer + "unispeak"
importieren + "unispeak"
importare + "unispeak"
importeer + "unispeak"
importar + "unispeak"
```

### Francês: a fofura traduzida responde 1000

Exemplo executável em `exemplos/unispeak-frances.um`:

```um
importer + "unispeak"
bonjour, cree une boite appelee "fofura" avec la valeur 5
cree une fiche appelee "chaerin"
ajoute la "fofura" a la "chaerin"
change la "fofura" pour "1000"
-- afficher (fofura) - de (chaerin)
si la fofura est plus grand que 10, montre "ca brille"
repete 2 fois: montre "salut"
```

Respostas: `1000`, `ca brille`, `salut` e `salut`. Acentos são
opcionais também nessas línguas: `crée`, `boîte`, `appelée` e
`répète` são reconhecidos da mesma forma.

### Alemão: a fofura traduzida responde 1000

Exemplo executável em `exemplos/unispeak-alemao.um`:

```um
importieren + "unispeak"
hallo, erstelle ein Kästchen genannt "fofura" mit dem Wert 5
erstelle eine Karte genannt "chaerin"
füge die "fofura" zu der "chaerin" hinzu
ändere die "fofura" zu "1000"
-- zeigen (fofura) - von (chaerin)
wenn die fofura größer als 10 ist, zeige "es leuchtet"
wiederhole 2 mal: zeige "hallo"
```

Respostas: `1000`, `es leuchtet`, `hallo` e `hallo`. O verbo no fim
da frase alemã (`größer als 10 ist`) é compreendido. O `ß` é
reconhecido, e a forma sem trema também: `groesser` ou `grosser`.

### Italiano e holandês

Os mesmos programas também funcionam em italiano e holandês,
respondendo `1000`:

```um
importare + "unispeak"
ciao, crea una scatola chiamata "fofura" con il valore 5
crea una scheda chiamata "chaerin"
aggiungi la "fofura" alla "chaerin"
cambia la "fofura" a "1000"
-- mostrare (fofura) - di (chaerin)
```

```um
importeer + "unispeak"
hallo, maak een doosje genaamd "fofura" met de waarde 5
maak een kaart genaamd "chaerin"
voeg de "fofura" aan de "chaerin" toe
verander de "fofura" naar "1000"
-- tonen (fofura) - van (chaerin)
als de fofura groter dan 10 is, toon "het schijnt"
herhaal 2 keer: toon "hallo"
```

### Tabela das palavras principais

| Português (canônico) | Français | Deutsch | Italiano | Nederlands |
| --- | --- | --- | --- | --- |
| `importar + "unispeak"` | `importer + "unispeak"` | `importieren + "unispeak"` | `importare + "unispeak"` | `importeer + "unispeak"` |
| `oi` / `obrigado` / `tchau` | `bonjour` / `merci` / `au revoir` | `hallo` / `danke` / `auf wiedersehen` | `ciao` / `grazie` / `arrivederci` | `hallo` / `bedankt` / `tot ziens` |
| `cria uma caixinha chamada "x" com o valor 7` | `cree une boite appelee "x" avec la valeur 7` | `erstelle ein Kästchen genannt "x" mit dem Wert 7` | `crea una scatola chiamata "x" con il valore 7` | `maak een doosje genaamd "x" met de waarde 7` |
| `cria uma fichinha chamada "x"` | `cree une fiche appelee "x"` | `erstelle eine Karte genannt "x"` | `crea una scheda chiamata "x"` | `maak een kaart genaamd "x"` |
| `cria uma lista chamada "x" com ...` | `cree une liste appelee "x" avec ...` | `erstelle eine Liste genannt "x" mit ...` | `crea una lista chiamata "x" con ...` | `maak een lijst genaamd "x" met ...` |
| `mostra o brilho` | `montre le brilho` | `zeige die fofura` | `mostra il brilho` | `toon de glans` |
| `muda o brilho para 42` | `change le brilho pour 42` | `ändere die fofura zu 42` | `cambia il brilho a 42` | `verander de glans naar 42` |
| `se ... então ... senão ... fim` | `si ... alors ... sinon ... fin` | `wenn ... dann ... sonst ... ende` | `se ... allora ... altrimenti ... fine` | `als ... dan ... anders ... einde` |
| `maior que` / `menor que` | `plus grand que` / `plus petit que` | `größer als` / `kleiner als` | `maggiore di` / `minore di` | `groter dan` / `kleiner dan` |
| `eh igual a` | `est egal a` | `ist gleich` | `e uguale a` | `is gelijk aan` |
| `enquanto` | `tant que` | `während` | `mentre` | `terwijl` |
| `repete 3 vezes:` | `repete 3 fois:` | `wiederhole 3 mal:` | `ripeti 3 volte:` | `herhaal 3 keer:` |
| `para cada item da lista frutas:` | `pour chaque fruit dans la liste fruits:` | `für jede frucht in der Liste fruechte:` | `per ogni frutto nella lista frutta:` | `voor elke vrucht in de lijst vruchten:` |
| `pergunta "..." e guarda em "nome"` | `demande "..." et garde dans "nom"` | `frage "..." und speichere in "name"` | `chiedi "..." e salva in "nome"` | `vraag "..." en bewaar in "naam"` |
| `magia` / `devolver` | `magie` / `retourner` | `magie` / `zurückgeben` | `magia` / `restituisci` | `magie` / `geef terug` |
| `tentar` / `pegar` | `essayer` / `attraper` | `versuchen` / `fangen` | `prova` / `cattura` | `probeer` / `vang` |
| `parar` / `continuar` | `arreter` / `continuer` | `stoppen` / `weiter` | `ferma` / `continua` | `stop` / `ga door` |
| `adiciona` / `apaga` | `ajoute` / `supprime` | `füge ... hinzu` / `lösche` | `aggiungi` / `cancella` | `voeg ... toe` / `verwijder` |
| `sim` / `nao` / `nada` | `oui` / `non` / `rien` | `ja` / `nicht` / `nichts` | `si` / `non` / `niente` | `ja` / `niet` / `niets` |
| `e` / `ou` | `et` / `ou` | `und` / `oder` | `e` / `o` | `en` / `of` |

A relação completa e atualizada das palavras e frases de cada língua
está no arquivo `unispeak.json`, na raiz do repositório, que é o mapa
utilizado pelo executável.

### Regras da tradução por contexto

1. **Nomes e textos entre aspas nunca são traduzidos**, nem
   comentários. Uma caixinha chamada `"montre"` mantém esse nome, e
   `montre le montre` apresenta o valor dela.
2. **A língua predominante é detectada** pela contagem de
   palavras-chave do programa. É isso que resolve ambiguidades entre
   línguas: `si` no início do comando é o `se` francês; em italiano,
   `si` fora do início do comando é `sim`.
3. **Palavra depois de ponto** (campo de fichinha), **antes de `=`**
   (nome de caixinha) ou **depois de chamada** (`appelee`,
   `genannt`, `chiamata`, `genaamd`) é nome, e não palavra-chave.
4. **Artigos** (`le`, `die`, `il`, `de` e os demais) só são
   traduzidos quando acompanham um nome ou texto.
5. **Frases são reconhecidas antes das palavras isoladas**:
   `plus grand que`, `größer als`, `pour chaque`, `für jede` e as
   demais constam na parte de frases do mapa.
6. **Um programa, uma língua predominante.** Misturar duas línguas do
   mapa no mesmo programa não é garantido; português, inglês e
   espanhol continuam podendo ser combinados como antes, e as
   respostas e os erros permanecem em português.
7. Sem importar a extensão, o erro é o normal, com uma orientação
   adicional indicando como importar a UniSpeakEngine quando o
   programa parece estar em outra língua.

### O mapa `unispeak.json` e línguas novas

O mapa vive em `unispeak.json`, na raiz do repositório, versionado, e
o executável o embute na compilação. O formato está documentado no
próprio arquivo: cada língua tem `codigo`, `nome`, `palavras`
(palavra estrangeira, sem acentos e em minúsculas, para a palavra
canônica em português) e `frases` (sequência de palavras estrangeiras
para a sequência canônica). Valor vazio significa partícula sem
correspondente, removida na tradução, como o `hinzu` alemão e o `toe`
holandês. **Língua nova significa acrescentar uma entrada nesse
arquivo** e publicar; o aplicativo Univerdroid baixa a versão
publicada pelo manifesto `univerdroid.json`.

### Magias da extensão e tradução sem executar

Depois do import, três magias ficam disponíveis:

| Magia | Descrição |
| --- | --- |
| `unispeak_linguas()` | lista das línguas do mapa, como `fr - Francês (frances)` |
| `unispeak_versao()` | versão do mapa `unispeak.json` embutido |
| `unispeak_traduzir(texto)` | traduz um texto de programa para o português canônico, sem executar |

No terminal, `um unispeak programa.um` imprime o programa traduzido
para o português canônico, sem executar nada, preservando linhas,
textos, nomes entre aspas e comentários. É a forma de conferir a
tradução e de converter um programa de outra língua para português.

---

## 19. multiUM: variações de escrita e truques rápidos com `importar + "multiUM"`

A multiUM é a quarta extensão oficial, disponível a partir da versão
0.6.0. Com ela importada, a UM **valida variações de escrita** — a
pessoa escreve do seu jeito e o programa entende — e libera **truques
rápidos** de atribuição e de apresentação. Por dentro, o programa é
normalizado para a forma canônica da UM antes de executar, da mesma
maneira que a UniSpeakEngine traduz outras línguas. Sem importar a
extensão, o comportamento é exatamente o anterior, com uma única
exceção explicada no fim desta seção: truque reconhecível sem importar
produz erro ensinando a importar, sem executar nada.

A importação aceita aspas ou não, e qualquer caixa (maiúsculas e
minúsculas), em português, inglês e espanhol:

```um
importar + "multiUM"
importar + multiUM
import + multiUm
importar + MULTIUM
```

Importar duas vezes não recarrega nem produz erro. O exemplo completo
e executável está em `exemplos/multi-um.um`
(`um rodar exemplos/multi-um.um`):

```um
importar + "multiUM"
"chae" eh (7)
mostrar (chae)
oie
mostra "oi" e mostra "tchau"
"nome" é "madoka"
mostrar nome
"brilho" e (7)
mostar brilho
se brilho e 7 entao mostra "brilhou" senao mostra "apagado" fim
chae + 1
valeu
mostrar (multiUM_versao())
```

Respostas, nesta ordem: `7`, `Oi! Que bom te ver.`, `oi`, `tchau`,
`madoka`, `7`, `brilhou`, `8`, `De nada!` e `0.6.0`. O mesmo programa
produz a mesma saída no núcleo e no Univerdroid.

### Validações: a UM entende a variação

Com a extensão importada, as seguintes variações são validadas e
equivalem às formas canônicas:

| Variação aceita | Forma canônica |
| --- | --- |
| `oie`, `ola`, `olá`, `eae`, `ei`, `opa` | `oi` |
| `por favor` antes do comando, `obrigado`, `obrigada`, `valeu`, `tchau` | gentilezas da seção 17 |
| `e` e `é` no lugar de `eh` | `eh` |
| `igual`, `igual a` e `eh igual a` | `eh igual a` |
| acento faltando ou sobrando em palavra-chave (`entao`, `entãó`) | `então` |
| `mostra` e `mostre` | `mostrar` |
| `cria` e `crie` | criar caixinha, fichinha ou lista |
| `muda`, `mude`, `troca` e `troque` | `mudar` |
| `guarda` e `guarde` | guardar valor em caixinha |
| `pergunta` e `pergunte` | `perguntar` |
| `repete` e `repita` | `repetir` |
| `adiciona` e `adicione` | `adicionar` |
| erro leve de digitação em palavra-chave longa: `mostar`, `criia`, `perguta` | `mostrar`, `cria`, `pergunta` |

```um
importar + multiUM
oie
por favor, mostre "oi"
obrigada
criia uma caixinha chamada "brilho" com o valor 7
mostar brilho
se brilho igual 7 entao mostra "igual" fim
tchau
```

Respostas: `Oi! Que bom te ver.`, `oi`, `De nada!`, `7`, `igual` e
`Tchau! Ate logo.`.

A correção de digitação tem limites claros, para nunca adivinhar
errado: vale somente para palavra-chave longa (cinco letras ou mais),
com distância de edição de uma letra, e somente em posição de
palavra-chave. Nome de caixinha, fichinha ou magia e texto entre aspas
**nunca** são corrigidos: uma caixinha chamada `"mostar"` continua
sendo `mostar`, e `mostrar ("mostar")` apresenta o texto `mostar`.
Quando a palavra escrita pode ser duas palavras-chave diferentes, a
multiUM não adivinha: produz erro em português, com a linha e as
opções, como em `sentao`, que pode ser `então` ou `senão`.

### Truques rápidos de guardar e mostrar

Guardar um valor em uma caixinha pode ser escrito de forma curta, com
ou sem aspas no nome, com ou sem parênteses no valor:

```um
importar + "multiUM"
"chae" eh (7)
mostrar (chae)
chae eh 8
mostrar chae
chae = 9
mostrar chae
"chae" = (10)
mostrar (chae)
"chae" e (11)
mostrar chae
"chae" é "madoka"
mostrar chae
```

Respostas: `7`, `8`, `9`, `10`, `11` e `madoka`. Todas essas formas
criam ou alteram a caixinha `chae`, como
`a "chae" eh igual a (7)` faria. Também valem `"chae" igual a 7` e
`"nome" igual "madoka"`.

Apresentar também pode ser curto: `mostrar chae`, `mostra chae` e
`mostre chae` apresentam o valor sem parênteses, e comandos podem ser
ligados com `e` na mesma linha:

```um
importar + "multiUM"
mostra "oi" e mostra "tchau"
```

Respostas: `oi` e `tchau`. No núcleo, os comandos também podem ser
ligados com `and` (inglês) e `y` (espanhol), como em
`show "hi" and show "bye"`; no Univerdroid, essa ligação com `and` e
`y` ainda não é separada e produz erro.

Uma expressão solta em uma linha apresenta o resultado, sem precisar
de `mostrar`:

```um
importar + "multiUM"
"chae" eh (7)
chae + 1
```

Resposta: `8`.

### Magias da extensão e normalização sem executar

Depois do import, duas magias ficam disponíveis:

| Magia | Descrição |
| --- | --- |
| `multiUM_versao()` | versão da extensão multiUM, `0.6.0` nesta versão da UM |
| `multiUM_normalizar(texto)` | o programa do texto na forma canônica da UM, sem executar |

```um
importar + "multiUM"
mostrar (multiUM_versao())
a "canonico" eh igual a (multiUM_normalizar("\"chae\" eh (7)"))
mostrar (canonico)
mostrar (multiUM_normalizar("chae + 1"))
```

Respostas: `0.6.0`, `a "chae" eh igual a (7)` e `mostrar (chae + 1)`.
As formas com sublinhado, `multi_um_versao()` e
`multi_um_normalizar(texto)`, também são aceitas no núcleo.

No terminal, `um multiUM programa.um` imprime o programa inteiro
normalizado para a forma canônica, sem executar nada (a caixa do
comando não importa: `um multiUm` e `um MULTIUM` também funcionam).
É a forma de conferir o que a multiUM entendeu e de converter um
programa de truques para a forma clássica. O comando
`um importar + "multiUM"` confirma que a extensão está disponível, e
`um bibliotecas` a lista entre as extensões oficiais.

### Sem importar: erro que ensina, sem executar

Sem a extensão importada, um truque reconhecível — como
`"chae" eh (7)`, `chae eh 7`, `mostra "oi" e mostra "tchau"`, `oie`,
`mostar (1)` ou `multiUM_versao()` — não executa nada, nem mesmo as
linhas anteriores do programa. O erro, em português e com o número da
linha, explica que a forma é um truque da multiUM e orienta a importar
a extensão no início do programa: `importar + "multiUM"`. As formas
que já funcionavam sem a extensão continuam funcionando sem ela, como
`chae = 7`, `mostrar chae`, `o brilho eh 42`, `oi`, `obrigado` e as
frases de conversa da seção 17.

### Limites honestos da multiUM

- Comandos ligados por `e` dentro do corpo de uma linha só de `se`,
  `enquanto`, `repete` ou `para cada` ainda não são separados no
  núcleo: `repete 2 vezes: mostra "oi" e mostra "tchau"` produz erro
  orientando a escrever o bloco em várias linhas, com os comandos
  ligados dentro dele e `fim` no fim. No Univerdroid, essa forma é
  separada de maneira parcial e o resultado pode diferir; a forma em
  várias linhas é a recomendada nos dois.
- A correção de digitação vale somente com distância de uma letra, em
  palavra-chave de cinco letras ou mais e em posição de
  palavra-chave. Erro maior continua sendo erro normal, com linha e
  orientação.
- No Univerdroid, `chae e 7` e `chae igual 7` sem aspas são formas
  ambíguas — guardar um valor ou comparar — e produzem erro em
  português com as opções; no núcleo, são atribuição. A forma com
  aspas, `"chae" e (7)`, e a forma `chae eh 7` funcionam nos dois.
- Textos entre aspas, nomes entre aspas e comentários nunca são
  alterados pela normalização, em nenhum dos dois interpretadores.

---

## 19. multiUM: variações de escrita e truques rápidos com `importar + "multiUM"`

A multiUM é a quarta extensão oficial, disponível a partir da versão
0.6.0. Com ela importada, a UM **valida variações de escrita** — a
pessoa escreve do seu jeito e o programa entende — e libera **truques
rápidos** de atribuição e de apresentação. Por dentro, o programa é
normalizado para a forma canônica da UM antes de executar, da mesma
maneira que a UniSpeakEngine traduz outras línguas. Sem importar a
extensão, o comportamento é exatamente o anterior, com uma única
exceção explicada no fim desta seção: truque reconhecível sem importar
produz erro ensinando a importar, sem executar nada.

A importação aceita aspas ou não, e qualquer caixa (maiúsculas e
minúsculas), em português, inglês e espanhol:

```um
importar + "multiUM"
importar + multiUM
import + multiUm
importar + MULTIUM
```

Importar duas vezes não recarrega nem produz erro. O exemplo completo
e executável está em `exemplos/multi-um.um`
(`um rodar exemplos/multi-um.um`):

```um
importar + "multiUM"
"chae" eh (7)
mostrar (chae)
oie
mostra "oi" e mostra "tchau"
"nome" é "madoka"
mostrar nome
"brilho" e (7)
mostar brilho
se brilho e 7 entao mostra "brilhou" senao mostra "apagado" fim
chae + 1
valeu
mostrar (multiUM_versao())
```

Respostas, nesta ordem: `7`, `Oi! Que bom te ver.`, `oi`, `tchau`,
`madoka`, `7`, `brilhou`, `8`, `De nada!` e `0.6.0`. O mesmo programa
produz a mesma saída no núcleo e no Univerdroid.

### Validações: a UM entende a variação

Com a extensão importada, as seguintes variações são validadas e
equivalem às formas canônicas:

| Variação aceita | Forma canônica |
| --- | --- |
| `oie`, `ola`, `olá`, `eae`, `ei`, `opa` | `oi` |
| `por favor` antes do comando, `obrigado`, `obrigada`, `valeu`, `tchau` | gentilezas da seção 17 |
| `e` e `é` no lugar de `eh` | `eh` |
| `igual`, `igual a` e `eh igual a` | `eh igual a` |
| acento faltando ou sobrando em palavra-chave (`entao`, `entãó`) | `então` |
| `mostra` e `mostre` | `mostrar` |
| `cria` e `crie` | criar caixinha, fichinha ou lista |
| `muda`, `mude`, `troca` e `troque` | `mudar` |
| `guarda` e `guarde` | guardar valor em caixinha |
| `pergunta` e `pergunte` | `perguntar` |
| `repete` e `repita` | `repetir` |
| `adiciona` e `adicione` | `adicionar` |
| erro leve de digitação em palavra-chave longa: `mostar`, `criia`, `perguta` | `mostrar`, `cria`, `pergunta` |

```um
importar + multiUM
oie
por favor, mostre "oi"
obrigada
criia uma caixinha chamada "brilho" com o valor 7
mostar brilho
se brilho igual 7 entao mostra "igual" fim
tchau
```

Respostas: `Oi! Que bom te ver.`, `oi`, `De nada!`, `7`, `igual` e
`Tchau! Ate logo.`.

A correção de digitação tem limites claros, para nunca adivinhar
errado: vale somente para palavra-chave longa (cinco letras ou mais),
com distância de edição de uma letra, e somente em posição de
palavra-chave. Nome de caixinha, fichinha ou magia e texto entre aspas
**nunca** são corrigidos: uma caixinha chamada `"mostar"` continua
sendo `mostar`, e `mostrar ("mostar")` apresenta o texto `mostar`.
Quando a palavra escrita pode ser duas palavras-chave diferentes, a
multiUM não adivinha: produz erro em português, com a linha e as
opções, como em `sentao`, que pode ser `então` ou `senão`.

### Truques rápidos de guardar e mostrar

Guardar um valor em uma caixinha pode ser escrito de forma curta, com
ou sem aspas no nome, com ou sem parênteses no valor:

```um
importar + "multiUM"
"chae" eh (7)
mostrar (chae)
chae eh 8
mostrar chae
chae = 9
mostrar chae
"chae" = (10)
mostrar (chae)
"chae" e (11)
mostrar chae
"chae" é "madoka"
mostrar chae
```

Respostas: `7`, `8`, `9`, `10`, `11` e `madoka`. Todas essas formas
criam ou alteram a caixinha `chae`, como
`a "chae" eh igual a (7)` faria. Também valem `"chae" igual a 7` e
`"nome" igual "madoka"`.

Apresentar também pode ser curto: `mostrar chae`, `mostra chae` e
`mostre chae` apresentam o valor sem parênteses, e comandos podem ser
ligados com `e` na mesma linha:

```um
importar + "multiUM"
mostra "oi" e mostra "tchau"
```

Respostas: `oi` e `tchau`. No núcleo, os comandos também podem ser
ligados com `and` (inglês) e `y` (espanhol), como em
`show "hi" and show "bye"`; no Univerdroid, essa ligação com `and` e
`y` ainda não é separada e produz erro.

Uma expressão solta em uma linha apresenta o resultado, sem precisar
de `mostrar`:

```um
importar + "multiUM"
"chae" eh (7)
chae + 1
```

Resposta: `8`.

### Magias da extensão e normalização sem executar

Depois do import, duas magias ficam disponíveis:

| Magia | Descrição |
| --- | --- |
| `multiUM_versao()` | versão da extensão multiUM, `0.6.0` nesta versão da UM |
| `multiUM_normalizar(texto)` | o programa do texto na forma canônica da UM, sem executar |

```um
importar + "multiUM"
mostrar (multiUM_versao())
a "canonico" eh igual a (multiUM_normalizar("\"chae\" eh (7)"))
mostrar (canonico)
mostrar (multiUM_normalizar("chae + 1"))
```

Respostas: `0.6.0`, `a "chae" eh igual a (7)` e `mostrar (chae + 1)`.
As formas com sublinhado, `multi_um_versao()` e
`multi_um_normalizar(texto)`, também são aceitas no núcleo.

No terminal, `um multiUM programa.um` imprime o programa inteiro
normalizado para a forma canônica, sem executar nada (a caixa do
comando não importa: `um multiUm` e `um MULTIUM` também funcionam).
É a forma de conferir o que a multiUM entendeu e de converter um
programa de truques para a forma clássica. O comando
`um importar + "multiUM"` confirma que a extensão está disponível, e
`um bibliotecas` a lista entre as extensões oficiais.

### Sem importar: erro que ensina, sem executar

Sem a extensão importada, um truque reconhecível — como
`"chae" eh (7)`, `chae eh 7`, `mostra "oi" e mostra "tchau"`, `oie`,
`mostar (1)` ou `multiUM_versao()` — não executa nada, nem mesmo as
linhas anteriores do programa. O erro, em português e com o número da
linha, explica que a forma é um truque da multiUM e orienta a importar
a extensão no início do programa: `importar + "multiUM"`. As formas
que já funcionavam sem a extensão continuam funcionando sem ela, como
`chae = 7`, `mostrar chae`, `o brilho eh 42`, `oi`, `obrigado` e as
frases de conversa da seção 17.

### Limites honestos da multiUM

- Comandos ligados por `e` dentro do corpo de uma linha só de `se`,
  `enquanto`, `repete` ou `para cada` ainda não são separados no
  núcleo: `repete 2 vezes: mostra "oi" e mostra "tchau"` produz erro
  orientando a escrever o bloco em várias linhas, com os comandos
  ligados dentro dele e `fim` no fim. No Univerdroid, essa forma é
  separada de maneira parcial e o resultado pode diferir; a forma em
  várias linhas é a recomendada nos dois.
- A correção de digitação vale somente com distância de uma letra, em
  palavra-chave de cinco letras ou mais e em posição de
  palavra-chave. Erro maior continua sendo erro normal, com linha e
  orientação.
- No Univerdroid, `chae e 7` e `chae igual 7` sem aspas são formas
  ambíguas — guardar um valor ou comparar — e produzem erro em
  português com as opções; no núcleo, são atribuição. A forma com
  aspas, `"chae" e (7)`, e a forma `chae eh 7` funcionam nos dois.
- Textos entre aspas, nomes entre aspas e comentários nunca são
  alterados pela normalização, em nenhum dos dois interpretadores.

---

*A ausência de qualquer palavra neste dicionário constitui defeito da
documentação: todas as palavras da UM devem constar aqui. Consulte o
agents.md.*
