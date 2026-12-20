# agents.md — Regras de manutenção da University M+ (UM)

Este documento estabelece as regras obrigatórias para agentes de
inteligência artificial e demais contribuintes responsáveis pela manutenção
da University M+ (UM).

## Identidade e registro

1. O nome da linguagem é **University M+**. A sigla permanece **UM**, o
   comando permanece `um` e a extensão de arquivo permanece `.um`.
   Os ícones oficiais, definidos por Andrew em 20 de dezembro de 2026,
   encontram-se em `assets/icones/`: o minimalista
   (`um-minimalista.png` e a referência vetorial `um-minimalista.svg`,
   sinal de menor cinza sobre fundo branco, simples e fácil de
   replicar) e o maximalista (`um-maximalista.png`, letras UM em lilás
   com contorno roxo sobre fundo azul-marinho estrelado, para
   apresentação e divulgação, exibido no início do README). Não devem
   ser substituídos nem redesenhados sem solicitação expressa de
   Andrew.
2. A documentação, as mensagens do instalador, a ajuda da interface de
   linha de comando e as mensagens de erro devem ser redigidas em
   português formal, claro e profissional, sem gírias e sem emojis ou
   símbolos decorativos em qualquer arquivo do repositório.
3. A linguagem em si permanece acolhedora e informal: a sintaxe e os
   conceitos — caixinha, fichinha, magia, `mostrar`, `perguntar` e os
   demais termos estabelecidos — não devem ser alterados em razão do
   registro formal da documentação. Os exemplos de código podem manter
   textos amigáveis.

## Regras fundamentais

1. **O programa de referência de Andrew deve funcionar permanentemente,
   sem alteração de sintaxe, e produzir a saída `1000`:**

   ```um
   a "fofura" eh igual a (5)
   a "chaerin" existe
   adicionar a "fofura" a "chaerin"
   mudar "fofura" a "1000"
   -- mostrar (fofura) - de (chaerin)
   ```

   A semântica é a seguinte: `adicionar` vincula a caixinha à fichinha,
   utilizando a mesma célula, sem criar cópia. Consequentemente, uma
   alteração posterior por meio de `mudar` é visível através da fichinha.
   Os testes `exemplo_do_andrew_da_1000` e `adicionar_liga_nao_copia`
   protegem esse comportamento. Se um desses testes falhar, a alteração
   proposta está incorreta.

2. **Os demais programas de referência também devem ser preservados:**
   `a "brilho" eh igual a (7)`, `mostrar (brilho)`,
   `mudar "brilho" a "42"` e `mostrar (brilho)` produzem `7` e `42`, nessa
   ordem. As fichinhas vazias `legal` e `chata`, com
   `se "chata" então "legal" fim` e `mostrar (chata)`, produzem
   `chata { }`.

3. **O português é o idioma principal.** Sintaxe, mensagens de erro e
   documentação devem ser compreensíveis para pessoas sem experiência em
   programação. Toda mensagem de erro deve indicar o número da linha e,
   sempre que possível, apresentar orientação de correção. Inglês e
   espanhol são formas alternativas das palavras em português; as
   respostas e os erros permanecem em português. O exemplo de Andrew em
   inglês, `the "chaerin" is equal a (5)`, deve funcionar, assim como a
   forma `is equal to`.

4. **Nenhuma funcionalidade fictícia deve ser documentada ou incluída.**
   Somente funcionalidades implementadas e testadas podem ser descritas
   como disponíveis. Funcionalidades futuras devem constar exclusivamente
   no roteiro de desenvolvimento do README.

5. **Credenciais nunca devem constar no código-fonte.** Tokens do Discord,
   do Telegram e de qualquer outro serviço devem ser obtidos somente de
   variáveis de ambiente. Antes de qualquer publicação, deve ser realizada
   uma verificação de segredos em todo o repositório.

## Estrutura do projeto

- O núcleo está concentrado em `src/main.rs` (análise léxica, análise
  sintática, interpretador, utilidades incorporadas, JSON, interface de
  linha de comando e terminal interativo), sem crates externas. Essa
  decisão é deliberada, para manter a compilação leve no Termux. Nenhuma
  dependência deve ser adicionada sem justificativa relevante registrada
  neste documento.
- As bibliotecas da linguagem encontram-se em `bibliotecas/*.um` e devem
  ser escritas na própria UM sempre que possível. Toda biblioteca nova
  requer exemplo e registro no `dicionary.md`.
- **Importadores por categorias.** Biblioteca importa de forma normal
  (`importar "discord"`; `usar`/`use` são formas antigas equivalentes),
  resolvida nesta ordem: arquivo local, biblioteca oficial embutida no
  executável (via `include_str!` de `bibliotecas/*.um`, instalada e
  reconhecida em `~/.um/bibliotecas` ou `$UM_HOME/bibliotecas`, com
  carregamento da fonte embutida se a gravação não for possível) e
  biblioteca da internet por URL, baixada com o `curl` do sistema somente
  do endereço exatamente escrito no programa e guardada em cache em
  `~/.um/bibliotecas/baixadas/`. Extensão importa com o sinal de mais
  (`importar + "estilo"`, `importar + "servidor"`,
  `importar + "unispeak"`, `importar + "multiUM"`,
  `importar + "video"`); as oficiais são
  nativas do núcleo e suas magias só destravam depois do import, com erro
  em português e orientação exata quando chamadas sem importar. Extensão
  própria é `extensoes/<nome>.um` escrita em UM. Importar duas vezes não
  recarrega. `um verificar` reconhece as duas formas sem executar e sem
  exigir rede nem token para biblioteca oficial, biblioteca de URL ou
  extensão oficial.
- **Conversa natural (v0.5.0).** Além das formas clássicas, o analisador
  reconhece frases como a pessoa falaria, nos três idiomas principais:
  `oi, cria uma caixinha chamada "brilho" com o valor 7`, `mostra o
  brilho`, `muda o brilho para 42`, `se o brilho for maior que 10,
  mostra "brilhou"`, `repete 3 vezes: mostra "oi"`, `pergunta "Qual é o
  seu nome?" e guarda em "nome"`, além de fichinha, lista, `para cada
  item da lista`, `guarda`, `aumenta`, `diminui`, `tira da lista`,
  `apaga`, saudações e gentilezas. As formas clássicas e o programa de
  referência não podem mudar de comportamento; toda frase nova exige
  testes nos três idiomas, registro nas seções 15 e 17 do
  `dicionary.md`, exemplo executável quando aplicável e inclusão na
  lista `frases_conversa` do `univerdroid.json`. Erros das formas de
  conversa são em português, com linha e orientação com exemplo.
- **UniSpeakEngine (v0.5.0).** A terceira extensão oficial,
  `importar + "unispeak"`, faz o programa entender palavras-chave de
  francês, alemão, italiano e holandês, incluindo as formas de
  conversa equivalentes, traduzindo por contexto para o português
  canônico antes da análise sintática. A linha de importação é
  reconhecida na língua do programa (`importer`, `importieren`,
  `importare`, `importeer + "unispeak"`); sem importar, palavra
  estrangeira continua sendo erro normal, sem ativação automática. O
  mapa vive em `unispeak.json`, na raiz do repositório, versionado e com
  o formato documentado no próprio arquivo; o executável o embute com
  `include_str!` e o analisa com o analisador JSON da própria UM, sem
  crates. Língua nova significa acrescentar uma entrada nesse arquivo,
  com testes de execução (a fofura traduzida respondendo `1000` quando
  viável), tabela no `dicionary.md` e atualização do manifesto. Nomes e
  textos entre aspas e comentários nunca são traduzidos; a língua
  predominante é detectada pela contagem de palavras-chave, o que
  resolve ambiguidades entre línguas como `si`; um programa tem uma
  língua predominante do mapa. `um unispeak arquivo.um` imprime o
  programa traduzido para o português canônico, sem executar.
- **multiUM (v0.6.0).** A quarta extensão oficial,
  `importar + "multiUM"` (aspas opcionais, caixa variada, também
  `import + multiUM` em inglês e espanhol), valida variações de
  escrita e libera truques rápidos, normalizando o programa para a
  forma canônica antes da análise sintática, como a UniSpeakEngine faz
  com outras línguas. Validações: saudações `oie`/`ola`/`olá`/`eae`/
  `ei`/`opa`, gentilezas `por favor`/`obrigado`/`obrigada`/`valeu`/
  `tchau`, `e` e `é` como `eh`, `igual`/`igual a`/`eh igual a`, acento
  faltando ou sobrando em palavra-chave, verbos `mostra`/`mostre`,
  `cria`/`crie`, `muda`/`mude`/`troca`/`troque`, `guarda`/`guarde`,
  `pergunta`/`pergunte`, `repete`/`repita`, `adiciona`/`adicione` e
  erro leve de digitação (distância de edição 1, palavra-chave de
  cinco letras ou mais, somente em posição de palavra-chave, como
  `mostar`, `criia`, `perguta`). Truques: `"chae" eh (7)`, `chae eh 7`,
  `chae = 7`, `"chae" = (7)`, `"chae" e (7)`, `"chae" é "madoka"`,
  `mostrar chae` sem parênteses, comandos ligados por `e`
  (`mostra "oi" e mostra "tchau"`) e expressão solta apresentando o
  resultado. A normalização atua somente fora de aspas: textos, nomes
  entre aspas e comentários nunca são alterados, e nome definido no
  programa ou na sessão nunca é corrigido. Forma ambígua produz erro
  em português, com linha e opções, sem adivinhar. Sem importar,
  truque reconhecível produz erro em português ensinando
  `importar + "multiUM"`, sem executar nada, nem as linhas anteriores;
  formas que já funcionavam sem a extensão não mudam. As magias
  `multiUM_versao()` (devolve a versão da UM) e
  `multiUM_normalizar(texto)` só existem depois do import, e
  `um multiUM programa.um` imprime a normalização sem executar.
  Núcleo Rust e interpretador JavaScript do Univerdroid devem manter
  paridade: o exemplo `exemplos/multi-um.um` produz a mesma saída nos
  dois, e toda forma nova da multiUM exige testes nas duas suítes
  (`cargo test`, `node univerdroid/tests/teste.js` e
  `node univerdroid/tests/teste-multi-um.js`), registro na seção 19 e
  na tabela da seção 15 do `dicionary.md` e atualização do manifesto
  (extensão listada e exemplo incluído). Diferenças conhecidas entre
  os interpretadores devem constar como limites honestos no
  dicionário, nunca como comportamento silencioso.
- **video (v0.7.0).** A quinta extensão oficial,
  `importar + "video"` (aspas opcionais, também `import + "video"`),
  desenha quadros e gera vídeo MP4 H.264: `video_novo(largura,
  altura, fps)`, `video_fundo`, `video_ponto`, `video_circulo`,
  `video_anel`, `video_linha`, `video_retangulo`, `video_quadro`,
  `video_quadros` e `video_salvar(filme, "nome.mp4")`, com cores
  nomeadas em português (as da extensão estilo) e hexadecimal com
  transparência (`#rrggbbaa`, mistura sobre o quadro). Limites
  obrigatórios, com erro em português: dimensões pares entre 16 e
  1280, fps de 1 a 60, no máximo 1800 quadros; desenho fora do quadro
  é cortado, sem erro. No núcleo Rust, as operações de desenho são
  guardadas por quadro e renderizadas em fluxo na hora de salvar
  (nunca guardar todos os quadros crus em memória), codificando com o
  `ffmpeg` do sistema por pipe rawvideo, como o `curl` para internet;
  sem `ffmpeg`, `video_salvar` informa a limitação e ensina
  `pkg install ffmpeg` no Termux, sem fingir que salvou e sem deixar
  arquivo parcial. No Univerdroid, os quadros são desenhados pelo
  interpretador JavaScript e codificados no aparelho com MediaCodec e
  MediaMuxer pela ponte Android, salvos na pasta do aplicativo com o
  caminho apresentado. Núcleo Rust e interpretador JavaScript devem
  manter paridade de API, limites e erros; o exemplo
  `exemplos/galaxia-colorida.um` (galáxia espiral determinística,
  720x720, 30 fps, 180 quadros) deve gerar o MP4 nos dois. As
  utilidades `seno`, `cosseno`, `tangente` e `pi()` (radianos; formas
  `sin`/`cos`/`tan`/`coseno`) nasceram com a extensão e constam na
  tabela de matemática e na seção 15 do `dicionary.md`; a extensão
  consta na seção 20. Toda magia nova de desenho exige testes nas
  duas suítes (`cargo test`, `node univerdroid/tests/teste.js`,
  `node univerdroid/tests/teste-video.js`), registro no dicionário e
  atualização do manifesto (extensão listada e exemplo incluído).
- **Vários comandos na mesma linha (v0.5.1).** O núcleo Rust e o
  interpretador JavaScript do Univerdroid aceitam vários comandos em uma
  única linha, em arquivo, no terminal interativo e no aplicativo, com
  ou sem ponto e vírgula como separador. O programa de referência inteiro
  em uma única linha, incluindo o marcador `-- mostrar` no meio da
  linha, produz `1000` sem erro nos dois interpretadores; os testes
  `andrew_tudo_numa_linha_so` (Rust) e os casos de linha única de
  `univerdroid/tests/teste.js` protegem esse comportamento. Textos entre
  aspas nunca são separados, e dentro de parênteses `--` continua sendo
  conta (`mostrar (10 - -2)` resulta em `12`). Alterações no analisador
  de qualquer um dos dois interpretadores exigem rodar as duas suítes.
- **Univerdroid e manifesto.** O aplicativo Android Univerdroid baixa as
  novidades deste repositório e se adapta a elas. Para isso, a raiz do
  repositório mantém `univerdroid.json` (manifesto: versão da UM, versão
  mínima do aplicativo, núcleo mínimo com sua explicação, endereços da
  release e do `Univerdroid.apk`, manual, bibliotecas oficiais com
  SHA-256 real, extensões oficiais, exemplos, mapa da UniSpeakEngine,
  catálogo, conversor para Python e frases de conversa) e
  `catalogo.json` (bibliotecas instaláveis de repositórios, oficiais e
  de terceiros, somente entradas reais, com nome, autor, descrição,
  URL raw do `.um` e SHA-256 opcional). As URLs raw seguem
  `https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/<caminho>`.
  **Toda release exige atualizar conjuntamente** o manifesto e o
  catálogo: versões, endereços da release e do APK, lista de exemplos
  e todas as assinaturas SHA-256, conferidas contra os arquivos reais
  antes da publicação. O aplicativo puxa tudo do repositório; nenhum
  dado do manifesto pode ser fictício.
- A extensão oficial `estilo` mistura HTML e CSS na UM e gera um único
  `.html` com CSS embutido; texto e atributos são sempre escapados e
  endereços perigosos (`javascript:` e afins) são recusados. A extensão
  oficial `servidor` escuta somente em `127.0.0.1` (localhost) por
  padrão; a exposição na rede local (`0.0.0.0`) é explícita e documentada
  com o cuidado correspondente, e `servidor_arquivos` nunca serve
  arquivos fora da pasta informada.
- Os exemplos encontram-se em `exemplos/*.um`. Exemplos executáveis devem
  ser testados por execução. Exemplos que requerem credenciais, como o do
  Discord, devem ser verificados com `um verificar`, sem uso de
  credenciais reais nos testes.

## Requisitos para alterações de sintaxe ou de utilidades

Toda alteração dessa natureza exige, no mesmo conjunto de mudanças:

1. Teste no módulo `testes` de `src/main.rs` ou em
   `tests/integracao.rs`, incluindo o caso de erro quando aplicável.
   **Toda palavra nova da linguagem deve ser criada nos três idiomas:**
   português (principal), inglês e espanhol, com testes para os três e
   registro na tabela da seção 15 do `dicionary.md`. As formas alternativas
   são resolvidas pelo contexto no analisador sintático, nunca por tradução
   de texto: nomes entre aspas e conteúdo de textos nunca devem ser
   traduzidos. Caixinhas denominadas `"the"`, `"show"` ou `"si"` devem
   continuar funcionando. Devem ser observadas as ambiguidades conhecidas:
   `si`, `si no`, `o`, `y` e `no`. O francês, o alemão, o italiano e o
   holandês foram incorporados na v0.5.0 somente pela extensão
   UniSpeakEngine (ver abaixo), pois termos como `si`, `fin`, `non` e
   `a` gerariam ambiguidade com o português e o espanhol se fossem
   reconhecidos sempre.
2. Registro no **dicionary.md** (nome definido por Andrew), com explicação
   acessível a iniciantes, em registro formal, e exemplo executável. Toda
   palavra da linguagem deve constar no dicionário; uma omissão constitui
   defeito da documentação.
3. Atualização do README quando houver alteração nas funcionalidades
   disponíveis ou no roteiro de desenvolvimento.

## Comandos de trabalho

```bash
cargo test
cargo build --release
./target/release/um rodar exemplos/fofura.um
./target/release/um rodar exemplos/unispeak-frances.um
./target/release/um unispeak exemplos/unispeak-alemao.um
./target/release/um rodar exemplos/multi-um.um
./target/release/um multiUM exemplos/multi-um.um
./target/release/um rodar exemplos/galaxia-colorida.um
node univerdroid/tests/teste.js
node univerdroid/tests/teste-multi-um.js
node univerdroid/tests/teste-video.js
./target/release/um verificar exemplos/discord.um
bash -n install.sh
UM_PREFIX=/tmp/um-teste bash install.sh
```

A execução de `exemplos/fofura.um` deve produzir `1000`.

## Decisões de projeto

- `-- mostrar (...)` é um comando; `-- texto livre` é um comentário. Por
  essa razão, comentários de exemplo não devem começar com `-- mostrar`;
  deve-se utilizar `# mostrar`.
- `"palavra"` entre aspas representa texto, exceto em contextos
  conversacionais específicos (condição de `se`/`enquanto`, lista de
  `para cada`/`adicionar em` e comando isolado), nos quais pode representar
  o nome de uma caixinha. O teste
  `aspas_sao_texto_mas_no_se_sao_nome` protege essa distinção.
- As listas são indexadas a partir de **1**.
- `mudar "x" a "42"` produz o número 42. Para atribuir texto, deve-se
  utilizar parênteses: `mudar "x" para ("oi")`.
- O acesso à internet utiliza o `curl` do sistema, pois a biblioteca
  padrão do Rust não oferece TLS. Essa limitação é documentada e o
  interpretador deve informá-la com clareza quando o `curl` estiver
  ausente.
- O servidor local bloqueia o programa até Ctrl+C ou até o número de
  visitas informado; é esse limite que permite testes e usos curtos.
- A integração com o Discord utiliza atualmente somente a API REST
  (envio, leitura e exclusão de mensagens). O suporte em tempo real por
  gateway/WebSocket pertence ao roteiro de desenvolvimento e não deve ser
  documentado como disponível.

## Publicação

- Repositório: `chaeeeeeeerim/UM`, branch `main`.
- Antes da publicação: testes aprovados, exemplos executados, verificação
  de segredos concluída e ausência de `target/`, executáveis ou arquivos
  gerados no conjunto de alterações.
- Após a publicação: o repositório deve ser lido novamente (lista de
  arquivos e commit mais recente) para confirmação.
- As mensagens de commit devem ser redigidas em português formal e
  descrever a alteração sob a perspectiva de quem utiliza a linguagem.

## Releases e instalação leve

- **A instalação no Termux não deve exigir o Rust.** No Termux, o Rust
  requer aproximadamente 132 MB de download e 621 MB de espaço em disco,
  indisponível no aparelho de Andrew. O procedimento padrão do
  `install.sh` obtém o executável pronto da release do GitHub, verifica o
  SHA-256 incorporado ao script e realiza a instalação. A compilação é
  restrita à opção `--compilar` ou à alternativa em caso de falha do
  download, sempre com aviso formal em português. O Rust nunca deve ser
  instalado automaticamente sem solicitação expressa.
- Os executáveis de release são estáticos (musl):
  `aarch64-unknown-linux-musl` para Termux/Android
  (`um-vX.Y.Z-termux-aarch64`) e `x86_64-unknown-linux-musl` para Linux
  (`um-vX.Y.Z-linux-x86_64`), cada um acompanhado de seu arquivo
  `.sha256`. Por serem estáticos, não possuem interpretador ELF nem
  dependências dinâmicas.
- Procedimento de compilação dos executáveis de release:
  `rustup target add aarch64-unknown-linux-musl x86_64-unknown-linux-musl`
  e `RUSTFLAGS="-C linker=rust-lld" cargo build --release --target <alvo>`.
  A verificação deve incluir `file`/`readelf` (arquitetura, vinculação
  estática e ausência de interpretador) e, quando possível, execução sob
  `qemu-aarch64`, incluindo `--versao` e `exemplos/fofura.um` com saída
  `1000`.
- **Toda nova release exige atualização conjunta** de `VERSAO` e dos dois
  valores SHA-256 incorporados ao `install.sh`, dos comandos no README,
  do manifesto `univerdroid.json` e do `catalogo.json` (versões,
  endereços da release e do `Univerdroid.apk`, exemplos e assinaturas
  SHA-256 conferidas contra os arquivos reais) e dos arquivos da
  release no GitHub, incluindo o `Univerdroid.apk` como asset. Após a publicação, o arquivo deve ser
  baixado novamente e seu SHA-256 conferido, pois o `install.sh` depende
  dessa URL.
- Nunca se deve afirmar que um executável funciona no aparelho de Andrew
  sem a confirmação dele. A verificação por emulação, arquitetura e
  assinatura é o que pode ser confirmado neste ambiente; o aparelho é a
  prova final.

## Registro e apresentação

A documentação do repositório é formal e não contém emojis. A linguagem,
por sua vez, permanece acolhedora e informal em sua sintaxe e em seus
conceitos, sem prejuízo da precisão das explicações. O público inclui
tanto pessoas que nunca programaram quanto pessoas que desenvolvem
programas de uso real; ambos devem ser atendidos com clareza e respeito.
