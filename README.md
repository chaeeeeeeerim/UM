# Universal Magical (.um) 🩷✨

Uma linguagem de programação **simples, poderosa e universal** — tipo uma
conversa com o programa.

A UM nasceu dentro do diário **My Dear Diary**, pra ensinar programação pra
quem nunca programou. Agora ela vive aqui, aberta, pra qualquer pessoa
instalar no terminal ou no Termux e usar de verdade: fazer joguinhos,
guardar dados, conversar com a internet, mandar mensagem no Discord e no
Telegram, e o que mais a imaginação mandar.

```um
a "fofura" eh igual a (5)
a "chaerin" existe
adicionar a "fofura" a "chaerin"
mudar "fofura" a "1000"
-- mostrar (fofura) - de (chaerin)
```

Isso responde **1000** — porque `adicionar` **liga** a caixinha `fofura`
dentro da fichinha `chaerin` (não faz cópia), então quando a fofura muda, a
chaerin enxerga o valor novo. Esse é o primeiro programa da UM, e ele
funciona pra sempre: tem teste garantindo.

E a UM também entende **inglês e espanhol** — português é a língua
principal, as outras são apelidos das mesmas palavras, e dá pra misturar
tudo no mesmo programa:

```um
the "chaerin" is equal a (5)
la "chaerin" es igual a (5)
show (chaerin)
```

Nome entre aspas nunca é traduzido, e as respostas e erros continuam em
português. A tabelinha completa tá na seção 15 do
[dicionary.md](dicionary.md), e tem exemplo rodável:
`um rodar exemplos/multilingue.um`.

## Instalar no Termux (Android) 📱

Abre o Termux e cola um comando de cada vez:

```bash
pkg update
pkg install git curl
git clone https://github.com/chaeeeeeeerim/UM.git
cd UM
bash install.sh
um rodar exemplos/fofura.um
```

Se sair `1000`, deu certo! 🎉

**Não precisa instalar o Rust.** O instalador baixa o programa já pronto
(menos de 1 MB), confere a assinatura dele (sha256) e instala. Compilar
no celular pediria uns 132 MB de download e 621 MB de espaço pro Rust —
isso virou opcional: só compila quem quiser, com
`bash install.sh --compilar` (aí sim precisa do `pkg install rust`).

Depois disso, o comando `um` funciona de qualquer pasta:

```bash
um                      # conversa com a UM (terminal interativo)
um rodar programa.um    # roda um programa seu
um novo meu-jogo        # cria um programinha novo pra começar
um --ajuda              # mostra tudo que ela sabe fazer
```

## Instalar no Linux 💻

```bash
git clone https://github.com/chaeeeeeeerim/UM.git
cd UM
bash install.sh
um rodar exemplos/fofura.um
```

O instalador baixa o programa já pronto (x86_64 ou aarch64, menos de
1 MB, com assinatura sha256 conferida) e coloca o comando `um` em
`~/.local/bin` e as bibliotecas em `~/.local/share/um/bibliotecas`.
Não precisa do Rust. Quem preferir compilar do código-fonte usa
`bash install.sh --compilar` (aí precisa do Rust/cargo). Se o download
não der certo, o instalador avisa em português e tenta compilar.

## Instalar no Windows 🪟

Com o [Rust instalado](https://rustup.rs), no PowerShell:

```powershell
git clone https://github.com/chaeeeeeeerim/UM.git
cd UM
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

Fecha e abre o terminal, depois: `um rodar exemplos\fofura.um`

## Desinstalar

```bash
bash install.sh --desinstalar    # Termux e Linux
```

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Desinstalar
```

## Aprender a linguagem 🎀

O **[dicionary.md](dicionary.md)** explica **toda** a linguagem, palavra por
palavra, do jeito mais simples possível, com um exemplinho rodável pra cada
coisa. Foi escrito pra quem nunca programou na vida.

E tem exemplos prontos na pasta [`exemplos/`](exemplos/):

| Exemplo | O que faz |
| --- | --- |
| `fofura.um` | O primeiro programa da UM (responde 1000) |
| `conversa.um` | O programa pergunta seu nome e conversa |
| `listas.um` | Listas, contar, ordenar |
| `magia.um` | Magias (funções) e recursão: fatorial de 5 = 120 |
| `fichinha.um` | Fichinhas com caixinhas ligadas dentro |
| `banco-de-dados.um` | Guarda dados num arquivo JSON que fica pra depois |
| `jogo-do-numero.um` | Joguinho de adivinhar o número |
| `discord.um` | Manda mensagem no Discord (precisa do seu bot) |
| `multilingue.um` | O mesmo programa em português, inglês e espanhol (1000 nas três) |

## O que já funciona ✅

- **Caixinhas** (variáveis), **fichinhas** (objetos com caixinhas ligadas),
  textos, números, `sim`/`nao`, `nada`, **listas** e **mapas/JSON**
- Contas, comparações e lógica com palavras: `maior que`, `eh igual a`,
  `e`, `ou`, `nao`
- **Inglês e espanhol** como apelidos de todas as palavras (português é a
  língua principal): `the "x" is equal to (5)`, `la "x" es igual a (5)`,
  `if/else/end`, `si/si no/fin`, utilidades com apelidos (`size`, `tamaño`)
- Decisões (`se`/`senão se`/`senão`), repetições (`enquanto`, `repetir`,
  `para cada`), **magias** com ingredientes, `devolver` e recursão
- `tentar`/`pegar` pra lidar com erros, `perguntar` pra conversar
- Utilidades prontas: texto, matemática, sorteio, data/hora, arquivos,
  JSON, variáveis de ambiente
- **Bibliotecas** com `usar "nome"`: `discord`, `telegram` e `banco`
  (banco de dados em arquivo JSON) — e você pode criar as suas
- Terminal interativo com memória (`um` sozinho), `um verificar` pra
  conferir a escrita sem rodar, erros em português com linha e dica
- Núcleo em **Rust, zero dependências**, com programa pronto pra baixar
  (Termux/aarch64 e Linux/x86_64, menos de 1 MB): instalar **não**
  precisa compilar nem baixar o Rust (que no Termux ocuparia ~621 MB)

### Internet e Discord, com honestidade 🌐

A biblioteca padrão do Rust não tem TLS (a parte segura do HTTPS), então as
partes de internet da UM usam o **curl** do sistema por baixo dos panos.
No Termux é só `pkg install curl`; sem curl, a UM avisa com clareza e o
resto da linguagem continua funcionando.

A biblioteca `discord` manda mensagem, lê as últimas mensagens de um canal
e apaga mensagem, pela API REST do Discord. O token do bot fica na variável
de ambiente `DISCORD_TOKEN` — **nunca** escrito no programa.

## O que vem depois 🔮

- Discord em tempo real (gateway/websocket): bot online ouvindo e
  respondendo na hora
- Mais bibliotecas: e-mail, planilha, imagens...
- Um jeitinho de empacotar programa `.um` pra mandar pros amigos
- Editor com cores pra UM

Isso é roteiro, não promessa escondida: o que não está na lista "o que já
funciona" ainda não existe.

## Pra quem quer ajudar 🤖

O **[agents.md](agents.md)** tem as regras da casa pra agentes de IA (e
pessoas!) que forem mexer no código: nunca quebrar o exemplo da fofura,
atualizar o dicionary.md e os testes junto com cada mudança, nada de
função falsa.

Testes:

```bash
cargo test
```

## Licença

MIT — pode usar, copiar, mudar e compartilhar. Veja [LICENSE](LICENSE).

---

Feita com 🩷 pelo Andrew, com ajuda da Kaname.
