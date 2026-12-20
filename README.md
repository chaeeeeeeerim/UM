<p align="center">
  <img src="assets/icones/um-maximalista.png" alt="Ícone maximalista oficial da University M+ (UM)" width="220">
</p>

# University M+ (UM)

A University M+ (UM) é uma linguagem de programação simples, poderosa e
universal, com sintaxe conversacional. O português é a língua principal;
inglês e espanhol são reconhecidos como formas alternativas das mesmas
palavras-chave, e os três idiomas podem ser combinados em um mesmo
programa. A partir da versão 0.5.0, a UM também entende frases de
conversa natural e, com a extensão UniSpeakEngine, programas em
francês, alemão, italiano e holandês. A partir da versão 0.6.0, com a
extensão multiUM, a UM também valida variações de escrita e aceita
truques rápidos de atribuição. A partir da versão 0.7.0, com a
extensão video, a UM também desenha quadros e gera vídeos MP4.

A linguagem foi criada para ensinar programação a pessoas sem experiência
prévia e, ao mesmo tempo, permitir o desenvolvimento de programas reais:
jogos, persistência de dados, comunicação com serviços de internet e
integração com Discord e Telegram, entre outras aplicações.

```um
a "fofura" eh igual a (5)
a "chaerin" existe
adicionar a "fofura" a "chaerin"
mudar "fofura" a "1000"
-- mostrar (fofura) - de (chaerin)
```

O programa acima produz a saída `1000`. A operação `adicionar` vincula a
caixinha `fofura` à fichinha `chaerin`, sem criar uma cópia; portanto, a
alteração posterior do valor é visível por meio da fichinha. Este é o
primeiro programa da linguagem e seu comportamento é garantido por testes
automatizados.

Exemplo equivalente em inglês e espanhol:

```um
the "chaerin" is equal a (5)
la "chaerin" es igual a (5)
show (chaerin)
```

Nomes entre aspas nunca são traduzidos. As mensagens do interpretador e os
erros são apresentados em português. A relação completa das palavras-chave
nos três idiomas encontra-se na seção 15 do [dicionary.md](dicionary.md).
Um exemplo executável está disponível em `exemplos/multilingue.um`.

### Conversa natural e UniSpeakEngine (v0.5.0)

Além das formas clássicas, a UM entende frases como a pessoa falaria,
nos três idiomas principais:

```um
oi, cria uma caixinha chamada "brilho" com o valor 7
mostra o brilho
muda o brilho para 42
se o brilho for maior que 10, mostra "brilhou"
repete 3 vezes: mostra "oi"
pergunta "Qual é o seu nome?" e guarda em "nome"
mostra "Oi, " + nome
```

Exemplo executável: `um rodar exemplos/conversa-natural.um`. A relação
completa das frases está na seção 17 do [dicionary.md](dicionary.md).

Com a extensão UniSpeakEngine importada na primeira linha, o programa
pode ser escrito em francês, alemão, italiano ou holandês; a UM traduz
as palavras-chave por contexto para o português canônico, sem traduzir
nomes e textos entre aspas:

```um
importer + "unispeak"
bonjour, cree une boite appelee "fofura" avec la valeur 5
cree une fiche appelee "chaerin"
ajoute la "fofura" a la "chaerin"
change la "fofura" pour "1000"
-- afficher (fofura) - de (chaerin)
```

O programa acima, em francês, produz a saída `1000`, como o programa de
referência. Exemplos executáveis: `exemplos/unispeak-frances.um` e
`exemplos/unispeak-alemao.um`. O comando `um unispeak programa.um`
imprime o programa traduzido para o português canônico, sem executar.
O mapa de palavras e frases de cada língua está em
[`unispeak.json`](unispeak.json), na raiz do repositório; língua nova
significa acrescentar uma entrada nesse arquivo. Sem importar a
extensão, palavra estrangeira continua sendo erro normal. Detalhes na
seção 18 do [dicionary.md](dicionary.md).

### multiUM: variações de escrita e truques rápidos (v0.6.0)

Com a quarta extensão oficial importada — `importar + "multiUM"` ou
`importar + multiUM`, em qualquer caixa, também `import + multiUM` —,
o programa pode ser escrito do jeito da pessoa: saudações como `oie`
e `eae`, gentilezas como `por favor`, `obrigada` e `valeu`, `e` e `é`
como `eh`, `igual` e `igual a`, acento faltando ou sobrando em
palavra-chave, verbos como `mostre`, `crie`, `mude`, `troque`,
`guarde`, `pergunte`, `repita` e `adicione`, e erro leve de digitação
em palavra-chave longa, como `mostar`, `criia` e `perguta`. Nome e
texto entre aspas nunca são corrigidos, e forma ambígua produz erro
em português com as opções, sem adivinhar.

Os truques rápidos permitem guardar e mostrar de forma curta:

```um
importar + "multiUM"
"chae" eh (7)
mostrar (chae)
mostra "oi" e mostra "tchau"
chae + 1
```

O programa acima produz `7`, `oi`, `tchau` e `8`. Também valem
`chae eh 7`, `chae = 7`, `"chae" = (7)`, `"chae" e (7)`,
`"nome" é "madoka"`, `mostrar chae` sem parênteses e expressão solta
apresentando o resultado. Exemplo executável:
`um rodar exemplos/multi-um.um`. As magias `multiUM_versao()` (devolve
`0.7.0`) e `multiUM_normalizar(texto)` ficam disponíveis depois do
import, e o comando `um multiUM programa.um` imprime o programa
normalizado para a forma canônica, sem executar. Sem importar a
extensão, truque reconhecível produz erro em português ensinando a
importar, sem executar nada. Detalhes e limites na seção 19 do
[dicionary.md](dicionary.md).

### video: desenhar quadros e gerar MP4 (v0.7.0)

Com a quinta extensão oficial importada — `importar + "video"` ou
`importar + video` —, o programa desenha quadros um a um e salva um
vídeo MP4 (H.264), sem sair da UM:

```um
importar + "video"

a "filme" eh igual a (video_novo(720, 720, 30))
repetir (180) vezes:
  video_fundo(filme, "#050510")
  video_circulo(filme, 360, 360, 40, "rosa")
  video_ponto(filme, 100, 120, "branco")
  video_quadro(filme)
fim
video_salvar(filme, "meu-video.mp4")
```

As magias são `video_novo`, `video_fundo`, `video_ponto`,
`video_circulo`, `video_anel`, `video_linha`, `video_retangulo`,
`video_quadro`, `video_quadros` e `video_salvar`, com cores nomeadas
em português e hexadecimal com transparência (`"#ff2e8880"`). O
exemplo completo é `exemplos/galaxia-colorida.um`: uma galáxia
espiral colorida girando, estrela por estrela, gerando
`galaxia-colorida.mp4` (720x720, 30 quadros por segundo, 6 segundos).
No Termux, a codificação utiliza o `ffmpeg` do sistema
(`pkg install ffmpeg`); sem ele, `video_salvar` informa a limitação
sem fingir que salvou. No Univerdroid, a codificação é feita no
próprio aparelho e o arquivo é salvo na pasta do aplicativo. Limites:
dimensões pares entre 16 e 1280, 1 a 60 quadros por segundo e no
máximo 1800 quadros. Detalhes na seção 20 do
[dicionary.md](dicionary.md). As utilidades `seno`, `cosseno`,
`tangente` e `pi()` (ângulo em radianos) acompanham a extensão para o
desenho com movimento circular.

> Nota histórica: a linguagem foi anteriormente denominada Universal
> Magical. O nome atual é University M+; a sigla UM, o comando `um` e a
> extensão `.um` foram mantidos.

## Instalação no Termux (Android)

Execute os comandos a seguir no Termux:

```bash
pkg update
pkg install git curl
git clone https://github.com/chaeeeeeeerim/UM.git
cd UM
bash install.sh
um rodar exemplos/fofura.um
```

A saída esperada é `1000`.

A instalação não requer o Rust. O instalador obtém o executável pronto
(cerca de 1 MB), verifica sua assinatura SHA-256 e o instala. A compilação
a partir do código-fonte é opcional e pode ser solicitada com
`bash install.sh --compilar`; nesse caso, é necessário instalar o Rust
previamente (`pkg install rust`), o que requer aproximadamente 132 MB de
download e 621 MB de espaço em disco no Termux.

Após a instalação, o comando `um` pode ser utilizado em qualquer diretório:

```bash
um                      # terminal interativo
um rodar programa.um    # executa um programa
um novo meu-jogo        # cria um programa inicial denominado meu-jogo.um
um importar "discord"   # instala e reconhece uma biblioteca oficial
um importar + "estilo"  # confirma uma extensão oficial
um importar + "unispeak" # confirma a UniSpeakEngine (outras línguas)
um unispeak programa.um # imprime o programa traduzido, sem executar
um importar + "multiUM" # confirma a multiUM (variações e truques)
um importar + "video"   # confirma a extensão de vídeo (MP4)
um multiUM programa.um  # imprime o programa normalizado, sem executar
um bibliotecas          # lista bibliotecas e extensões disponíveis
um --ajuda              # apresenta a ajuda
```

## Instalação no Linux

```bash
git clone https://github.com/chaeeeeeeerim/UM.git
cd UM
bash install.sh
um rodar exemplos/fofura.um
```

O instalador obtém o executável pronto para a arquitetura detectada
(x86_64 ou aarch64, cerca de 1 MB, com verificação de assinatura SHA-256),
instala o comando `um` em `~/.local/bin`, as bibliotecas em
`~/.local/share/um/bibliotecas` e a pasta de extensões em
`~/.local/share/um/extensoes`. O Rust não é necessário. Para compilar a
partir do código-fonte, utilize `bash install.sh --compilar` com o Rust
instalado. Se o download não for concluído, o instalador informa o ocorrido
e tenta o procedimento de compilação.

## Instalação no Windows

Com o [Rust instalado](https://rustup.rs), execute no PowerShell:

```powershell
git clone https://github.com/chaeeeeeeerim/UM.git
cd UM
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

Em seguida, reinicie o terminal e execute
`um rodar exemplos\fofura.um`.

## Desinstalação

```bash
bash install.sh --desinstalar
```

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Desinstalar
```

## Documentação e exemplos

O documento [dicionary.md](dicionary.md) descreve integralmente a
linguagem, palavra por palavra, em linguagem acessível a iniciantes, com
exemplos executáveis para cada conceito.

Exemplos disponíveis no diretório [`exemplos/`](exemplos/):

| Exemplo | Descrição |
| --- | --- |
| `fofura.um` | Primeiro programa da linguagem; produz a saída 1000 |
| `conversa.um` | Solicita o nome da pessoa usuária e interage com ela |
| `conversa-natural.um` | Frases de conversa natural da v0.5.0: cria, mostra, muda, se em uma linha, repete, pergunta e guarda |
| `listas.um` | Operações com listas, contagem e ordenação |
| `magia.um` | Funções (magias) e recursão; fatorial de 5 resulta em 120 |
| `fichinha.um` | Fichinhas com caixinhas vinculadas |
| `banco-de-dados.um` | Persistência de dados em arquivo JSON |
| `jogo-do-numero.um` | Jogo de adivinhação de número |
| `discord.um` | Envio de mensagem ao Discord; requer um bot próprio |
| `multilingue.um` | O mesmo programa em português, inglês e espanhol |
| `pagina-estilo.um` | Página gráfica com a extensão estilo; gera um único HTML com CSS embutido |
| `servidor-local.um` | Página da extensão estilo servida no localhost pela extensão servidor |
| `unispeak-frances.um` | Programa em francês com a UniSpeakEngine; a fofura traduzida responde 1000 |
| `unispeak-alemao.um` | Programa em alemão com a UniSpeakEngine; a fofura traduzida responde 1000 |
| `multi-um.um` | Extensão multiUM da v0.6.0: truques rápidos, `oie`, comandos ligados com `e`, `mostar`, expressão solta e `multiUM_versao()` |
| `galaxia-colorida.um` | Extensão video da v0.7.0: galáxia espiral colorida girando, gerando `galaxia-colorida.mp4` (no Termux requer `ffmpeg`) |

## Funcionalidades disponíveis

- Caixinhas (variáveis), fichinhas (objetos com caixinhas vinculadas),
  textos, números, valores `sim`/`nao`, `nada`, listas e mapas/JSON.
- Operações aritméticas, comparações e lógica expressas por palavras,
  como `maior que`, `eh igual a`, `e`, `ou` e `nao`.
- Inglês e espanhol como formas alternativas de todas as palavras-chave,
  mantendo o português como idioma principal.
- Conversa natural (v0.5.0): `cria uma caixinha chamada "brilho" com o
  valor 7`, `mostra o brilho`, `muda o brilho para 42`, `se o brilho for
  maior que 10, mostra "brilhou"`, `repete 3 vezes: mostra "oi"`,
  `pergunta "Qual é o seu nome?" e guarda em "nome"`, além de fichinha,
  lista, `para cada item da lista`, `guarda`, `aumenta`, `diminui`,
  `tira da lista`, `apaga`, saudações e gentilezas, nos três idiomas
  principais, sem alterar as formas clássicas.
- UniSpeakEngine (v0.5.0): com `importar + "unispeak"` (ou
  `importer`/`importieren`/`importare`/`importeer + "unispeak"`), o
  programa entende francês, alemão, italiano e holandês, incluindo as
  formas de conversa, traduzindo por contexto a partir do mapa
  versionado `unispeak.json`; `um unispeak programa.um` imprime a
  tradução para o português canônico, sem executar.
- Estruturas de decisão (`se`, `senão se`, `senão`), repetição
  (`enquanto`, `repetir`, `para cada`), funções denominadas magias, com
  parâmetros, `devolver` e recursão.
- Tratamento de erros com `tentar` e `pegar`; entrada de dados com
  `perguntar`.
- Utilidades incorporadas para texto, matemática, sorteio, data e hora,
  arquivos, JSON e variáveis de ambiente.
- Importadores por categorias: biblioteca importa de forma normal
  (`importar "discord"`; forma antiga `usar "discord"`), a partir de
  arquivo local, de biblioteca oficial embutida no executável (`discord`,
  `telegram` e `banco`, instaladas e reconhecidas automaticamente em
  `~/.um/bibliotecas`) ou da internet
  (`importar "https://exemplo.com/minha-lib.um"`, com cache local).
- Extensões importadas com o sinal de mais (`importar + "nome"`), cujas
  magias só ficam disponíveis depois do import. As oficiais são `estilo`
  (HTML e CSS misturados na UM: imagens, cores e páginas gráficas em um
  único programa `.um`, gerando um único `.html` com CSS embutido),
  `servidor` (servidor HTTP local em localhost, rotas, página do estilo,
  arquivos estáticos e cliente `servidor_buscar`), `unispeak`
  (UniSpeakEngine: outras línguas traduzidas por contexto), `multiUM`
  (variações de escrita validadas e truques rápidos normalizados para
  a forma canônica) e `video` (desenho de quadros e geração de MP4),
  além de extensões próprias em
  `extensoes/<nome>.um`.
- Terminal interativo com memória, verificação sintática com
  `um verificar` e mensagens de erro em português, com indicação de linha
  e orientação de correção.
- multiUM (v0.6.0): com `importar + "multiUM"` (aspas opcionais,
  qualquer caixa, também `import + multiUM`), valida variações de
  escrita — `oie`/`ola`/`olá`/`eae`/`ei`/`opa`, `por favor`,
  `obrigado`/`obrigada`/`valeu`/`tchau`, `e` e `é` como `eh`, `igual`
  e `igual a`, acento faltando ou sobrando, `mostre`, `crie`, `mude`,
  `troque`, `guarde`, `pergunte`, `repita`, `adicione` e erro leve de
  digitação em palavra-chave longa (`mostar`, `criia`, `perguta`), sem
  corrigir nome nem texto entre aspas e sem adivinhar forma ambígua —
  e libera truques rápidos: `"chae" eh (7)` com `mostrar (chae)`
  produzindo `7`, `chae eh 7`, `chae = 7`, `"chae" = (7)`,
  `"chae" e (7)`, `"nome" é "madoka"`, `mostrar chae` sem parênteses,
  `mostra "oi" e mostra "tchau"` e expressão solta mostrando o
  resultado. Magias `multiUM_versao()` e `multiUM_normalizar(texto)`
  depois do import; `um multiUM programa.um` normaliza sem executar.
  Sem importar, truque reconhecível produz erro ensinando a importar,
  sem executar.
- video (v0.7.0): com `importar + "video"` (aspas opcionais), o
  programa desenha quadros com `video_fundo`, `video_ponto`,
  `video_circulo`, `video_anel`, `video_linha` e `video_retangulo`,
  fecha cada quadro com `video_quadro` e salva um MP4 H.264 com
  `video_salvar`. Cores nomeadas em português e hexadecimal com
  transparência. No Termux, a codificação usa o `ffmpeg` do sistema
  (`pkg install ffmpeg`); no Univerdroid, é feita no aparelho.
  Exemplo: `exemplos/galaxia-colorida.um`. As utilidades `seno`,
  `cosseno`, `tangente` e `pi()` acompanham a novidade.
- Vários comandos na mesma linha (v0.5.1), em arquivo, no terminal e no
  Univerdroid, com ou sem ponto e vírgula como separador. O programa de
  referência inteiro em uma única linha, terminando em
  `-- mostrar (fofura) - de (chaerin)`, produz a saída `1000`, como a
  forma em várias linhas; blocos como
  `se (sim) então mostrar (1) senão mostrar (2) fim` e
  `magia dobro(x): devolver (x * 2) fim` também são aceitos em uma linha.
- Núcleo implementado em Rust, sem dependências externas, com executáveis
  prontos para Termux/aarch64 e Linux/x86_64.

### Importadores, estilo, servidor local, UniSpeakEngine, multiUM e video

Biblioteca importa normal e extensão importa com o sinal de mais:

```um
importar "discord"
importar + "estilo"
importar + "servidor"
importar + "unispeak"
importar + "multiUM"
importar + "video"
```

Com a extensão `estilo`, um único programa monta a página gráfica e gera
um único HTML com o CSS embutido, sem arquivos `.css` e `.html` separados
(`um rodar exemplos/pagina-estilo.um`). Com a extensão `servidor`, o
programa liga um servidor HTTP local em `http://localhost:8080/`, somente
no próprio aparelho por padrão, até Ctrl+C ou até o número de visitas
informado (`um rodar exemplos/servidor-local.um`). Com a extensão
`unispeak`, o programa pode ser escrito em francês, alemão, italiano ou
holandês (`um rodar exemplos/unispeak-frances.um`), e
`um unispeak programa.um` mostra a tradução para o português canônico.
Com a extensão `multiUM`, variações de escrita são validadas e truques
rápidos são normalizados para a forma canônica
(`um rodar exemplos/multi-um.um`), e `um multiUM programa.um` mostra a
normalização sem executar. Com a extensão `video`, o programa desenha
quadros e gera um MP4 (`um rodar exemplos/galaxia-colorida.um`, com o
`ffmpeg` instalado no Termux). A lista completa de bibliotecas e
extensões é apresentada por `um bibliotecas`.

### Univerdroid: o aplicativo baixa as novidades do repositório

O Univerdroid é o aplicativo Android da UM. Para se manter atualizado e
se adaptar às novidades, o aplicativo baixa deste repositório:

- [`univerdroid.json`](univerdroid.json): o manifesto, com a versão
  atual da UM, a versão mínima do aplicativo, o núcleo mínimo exigido
  (versão mínima do interpretador que o aplicativo precisa embutir ou
  baixar), os endereços da release e do `Univerdroid.apk`, o manual
  (`dicionary.md`), as bibliotecas oficiais com suas assinaturas
  SHA-256, as extensões oficiais, os exemplos, o mapa da UniSpeakEngine,
  o catálogo, a descrição do conversor para Python e as frases de
  conversa que o aplicativo pode aprender;
- [`catalogo.json`](catalogo.json): o catálogo de bibliotecas
  instaláveis de repositórios, oficiais e de terceiros, cada uma com
  nome, autor, descrição, endereço raw do arquivo `.um` e assinatura
  SHA-256 opcional;
- [`unispeak.json`](unispeak.json): o mapa da UniSpeakEngine, por
  língua, da palavra estrangeira para a palavra canônica em português.

Os endereços raw seguem o formato
`https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/<caminho>`, e
as assinaturas SHA-256 do manifesto e do catálogo permitem conferir a
integridade de cada arquivo baixado antes de utilizá-lo.

### Internet e Discord

A biblioteca padrão do Rust não oferece suporte a TLS. Por essa razão, as
funcionalidades de internet da UM utilizam o programa `curl` do sistema.
No Termux, ele pode ser instalado com `pkg install curl`. Na ausência do
`curl`, o interpretador informa a limitação e as demais funcionalidades
permanecem disponíveis.

A biblioteca `discord` permite enviar mensagens, ler as mensagens recentes
de um canal e excluir mensagens por meio da API REST do Discord. O token
do bot deve ser fornecido pela variável de ambiente `DISCORD_TOKEN` e
nunca deve ser registrado no código-fonte.

## Desenvolvimento futuro

- Suporte ao Discord em tempo real, por meio do gateway (WebSocket).
- Bibliotecas e extensões adicionais, como correio eletrônico e planilhas.
- Mecanismo de empacotamento de programas `.um` para distribuição.
- Editor com realce de sintaxe para a linguagem.

Os itens acima constituem o roteiro de desenvolvimento e ainda não estão
disponíveis.

## Contribuição

O documento [agents.md](agents.md) estabelece as regras de manutenção do
projeto para agentes de inteligência artificial e demais contribuintes,
incluindo a preservação do programa de referência, a atualização conjunta
da documentação e dos testes e a proibição de funcionalidades não
implementadas.

Para executar os testes:

```bash
cargo test
```

## Identidade visual

A University M+ (UM) possui dois ícones oficiais, definidos por Andrew em
20 de dezembro de 2026, disponíveis no diretório `assets/icones/`:

| Ícone | Arquivo | Utilização |
| --- | --- | --- |
| Minimalista | `um-minimalista.png` e `um-minimalista.svg` | Forma simples e fácil de replicar: um sinal de menor cinza sobre fundo branco, para ícones pequenos, favicon e reproduções rápidas. A versão SVG é a referência vetorial. |
| Maximalista | `um-maximalista.png` | Forma apresentável: as letras UM em lilás com contorno roxo sobre fundo azul-marinho estrelado, atravessadas pelo sinal de menor, para capa, apresentações e divulgação. É o ícone exibido no início deste documento. |

## Licença

Este projeto é distribuído sob a licença MIT. Consulte o arquivo
[LICENSE](LICENSE).

---

University M+ (UM)
