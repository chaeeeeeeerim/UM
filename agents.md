# agents.md — regras da casa da Universal Magical (.um) 🤖🩷

Instruções pra agentes de IA (e pessoas!) que forem manter ou melhorar a
Universal Magical. A UM é a linguagem do Andrew: simples, poderosa,
universal, tipo uma conversa com o programa. Ela nasceu dentro do diário
My Dear Diary e esta é a versão aberta, em Rust, pra terminal e Termux.

## Regras sagradas (nunca quebrar)

1. **O exemplo do Andrew funciona pra sempre, palavra por palavra, e
   responde `1000`:**

   ```um
   a "fofura" eh igual a (5)
   a "chaerin" existe
   adicionar a "fofura" a "chaerin"
   mudar "fofura" a "1000"
   -- mostrar (fofura) - de (chaerin)
   ```

   A semântica é: `adicionar` **liga** a caixinha dentro da fichinha
   (mesma célula, não cópia), então `mudar` depois é enxergado pela
   fichinha. Tem teste pra isso (`exemplo_do_andrew_da_1000` e
   `adicionar_liga_nao_copia`). Se um teste desses falhar, a mudança está
   errada — não o teste.

2. **A lição 1 também:** `a "brilho" eh igual a (7)` / `mostrar (brilho)` /
   `mudar "brilho" a "42"` / `mostrar (brilho)` responde `7` e depois `42`.
   E as fichinhas vazias: `a "legal" existe`, `a "chata" existe`,
   `se "chata" então "legal" fim`, `mostrar (chata)` responde `chata { }`.

3. **Português simples sempre.** Sintaxe, mensagens de erro, documentação
   e comentários em português que uma pessoa que nunca programou entende.
   Erro sempre com **número da linha** e, quando der, uma **dica** de como
   consertar. Nada de jargão sem explicar.

4. **Nada de função falsa.** Só documenta o que funciona de verdade e tem
   teste. O que não existe vai pro roteiro (roadmap) do README, dito com
   honestidade — nunca como se já existisse. Botão/biblioteca/comando que
   não faz nada de verdade não entra.

5. **Token nunca no código.** Discord, Telegram e qualquer serviço: token
   só por variável de ambiente (`ambiente("DISCORD_TOKEN")`). Antes de
   publicar, faz uma varredura de segredos no repositório inteiro.

## Como mexer

- O núcleo é **um arquivo só**: `src/main.rs` (lexer, parser,
  interpretador, utilidades prontas, JSON, CLI e REPL), **zero crates
  externas** — é de propósito, pra compilar leve no Termux. Não adiciona
  dependência sem um motivo muito bom e sem registrar aqui o porquê.
- Bibliotecas da linguagem ficam em `bibliotecas/*.um`, escritas **na
  própria UM** sempre que der (discord, telegram, banco). Biblioteca nova
  precisa de exemplo e de entrada no dicionary.md.
- Exemplos ficam em `exemplos/*.um`. Exemplo que roda tem que ser testado
  rodando; exemplo que precisa de token (discord) é conferido com
  `um verificar`, sem token de verdade nos testes.

## Toda mudança de sintaxe ou utilidade nova exige, junto:

1. Teste em `src/main.rs` (módulo `testes`) ou em `tests/integracao.rs`
   cobrindo o comportamento novo — incluindo o caso de erro, se tiver.
2. Entrada no **dicionary.md** (com esse nome mesmo, é o nome que o
   Andrew pediu), explicando do jeito mais simples possível, com
   exemplinho rodável. Toda palavra da linguagem tem que estar no
   dicionário; faltou palavra, é bug do dicionário.
3. README atualizado se mudar o que "já funciona" ou o roteiro.

## Comandos de trabalho

```bash
cargo test                 # todos os testes (unitários + integração)
cargo build --release      # binário em target/release/um
./target/release/um rodar exemplos/fofura.um     # tem que sair 1000
./target/release/um verificar exemplos/discord.um
bash -n install.sh         # confere a sintaxe do instalador
UM_PREFIX=/tmp/um-teste bash install.sh   # instalação de teste numa pasta
```

## Decisões de desenho (pra não desfazer sem querer)

- `-- mostrar (...)` é comando com setinha de enfeite; `-- texto livre` é
  comentário. Por isso comentário de exemplo nunca começa com
  `-- mostrar` (usa `# mostrar`).
- `"palavra"` entre aspas é **texto**, menos em contextos de conversa
  (condição do `se`/`enquanto`, lista do `para cada`/`adicionar em`,
  comando solto), onde pode ser nome de caixinha. Isso evita o bug de
  `banco_guardar(arquivo, "visitas", visitas)` usar o valor da caixinha
  como chave. Tem teste: `aspas_sao_texto_mas_no_se_sao_nome`.
- Lista conta a partir do **1**.
- `mudar "x" a "42"` vira o número 42; pra texto usa parênteses:
  `mudar "x" para ("oi")`.
- Internet usa o **curl do sistema** porque a std do Rust não tem TLS.
  Isso é documentado no README e a UM avisa com clareza se o curl faltar.
  Não fingir que é implementação própria.
- Discord hoje é só API REST (enviar/ler/apagar). Gateway/websocket em
  tempo real é roteiro, não está pronto — não documentar como pronto.

## Publicar

- Repositório: `chaeeeeeeerim/UM`, branch `main`.
- Antes de subir: `cargo test` verde, exemplos rodados, varredura de
  segredos limpa, nada de `target/`, binário ou arquivo gerado
  (`exemplo-banco.json` e afins) no commit.
- Depois de subir: ler o repositório de volta (lista de arquivos e último
  commit) pra confirmar que chegou.
- Mensagem de commit em português simples, dizendo o que mudou pra quem
  usa a linguagem.

## Tom

A UM é fofa e acolhedora, mas nunca boba: explica de verdade, sem
diminuir quem está aprendendo. Emoji com moderação (🩷 ✨), texto claro.
Quem usa a UM pode ser uma adolescente que nunca programou — e também
pode ser alguém fazendo um bot sério. Os dois têm que se sentir em casa.
