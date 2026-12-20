<p align="center">
  <img src="assets/icones/um-maximalista.png" alt="Ícone maximalista oficial da University M+ (UM)" width="220">
</p>

# University M+ (UM)

A University M+ (UM) é uma linguagem de programação simples, poderosa e
universal, com sintaxe conversacional. O português é a língua principal;
inglês e espanhol são reconhecidos como formas alternativas das mesmas
palavras-chave, e os três idiomas podem ser combinados em um mesmo
programa.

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
(menos de 1 MB), verifica sua assinatura SHA-256 e o instala. A compilação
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
(x86_64 ou aarch64, menos de 1 MB, com verificação de assinatura SHA-256),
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
| `listas.um` | Operações com listas, contagem e ordenação |
| `magia.um` | Funções (magias) e recursão; fatorial de 5 resulta em 120 |
| `fichinha.um` | Fichinhas com caixinhas vinculadas |
| `banco-de-dados.um` | Persistência de dados em arquivo JSON |
| `jogo-do-numero.um` | Jogo de adivinhação de número |
| `discord.um` | Envio de mensagem ao Discord; requer um bot próprio |
| `multilingue.um` | O mesmo programa em português, inglês e espanhol |
| `pagina-estilo.um` | Página gráfica com a extensão estilo; gera um único HTML com CSS embutido |
| `servidor-local.um` | Página da extensão estilo servida no localhost pela extensão servidor |

## Funcionalidades disponíveis

- Caixinhas (variáveis), fichinhas (objetos com caixinhas vinculadas),
  textos, números, valores `sim`/`nao`, `nada`, listas e mapas/JSON.
- Operações aritméticas, comparações e lógica expressas por palavras,
  como `maior que`, `eh igual a`, `e`, `ou` e `nao`.
- Inglês e espanhol como formas alternativas de todas as palavras-chave,
  mantendo o português como idioma principal.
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
  único programa `.um`, gerando um único `.html` com CSS embutido) e
  `servidor` (servidor HTTP local em localhost, rotas, página do estilo,
  arquivos estáticos e cliente `servidor_buscar`), além de extensões
  próprias em `extensoes/<nome>.um`.
- Terminal interativo com memória, verificação sintática com
  `um verificar` e mensagens de erro em português, com indicação de linha
  e orientação de correção.
- Núcleo implementado em Rust, sem dependências externas, com executáveis
  prontos para Termux/aarch64 e Linux/x86_64.

### Importadores, estilo e servidor local

Biblioteca importa normal e extensão importa com o sinal de mais:

```um
importar "discord"
importar + "estilo"
importar + "servidor"
```

Com a extensão `estilo`, um único programa monta a página gráfica e gera
um único HTML com o CSS embutido, sem arquivos `.css` e `.html` separados
(`um rodar exemplos/pagina-estilo.um`). Com a extensão `servidor`, o
programa liga um servidor HTTP local em `http://localhost:8080/`, somente
no próprio aparelho por padrão, até Ctrl+C ou até o número de visitas
informado (`um rodar exemplos/servidor-local.um`). A lista completa de
bibliotecas e extensões é apresentada por `um bibliotecas`.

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
