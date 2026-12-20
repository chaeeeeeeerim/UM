# Univerdroid

App Android da University M+ (UM), estilo Pydroid: editor, terminal,
arquivos `.um`, bibliotecas, manual completo e atualizações pelo GitHub.
Pacote `com.chaeeeeeeerim.univerdroid`, versão 1.2.0 (versionCode 4),
minSdk 26, target 34.
Sem serviços/fontes do Google, sem emoji de teclado na UI (ícones SVG
desenhados); launcher é o ícone maximalista oficial da UM.

A versão 1.0.1 (UM 0.5.1) corrige a execução de vários comandos em uma
única linha no terminal e no editor, incluindo o programa de referência
inteiro colado em uma linha e terminado em `-- mostrar (fofura) - de
(chaerin)`, que produz a saída `1000` sem erro, e aceita ponto e vírgula
como separador de comandos.

A versão 1.1.0 acrescenta a extensão oficial multiUM ao interpretador:
com `importar + "multiUM"` (aspas opcionais, caixa variada) o programa
aceita variações de escrita — saudações como `oie` e `eae`, gentilezas
como `por favor` e `valeu`, `e` e `é` como `eh`, `igual` e `igual a`,
acento faltando ou sobrando em palavra-chave, verbos como `mostre`,
`crie`, `troque`, `guarde`, `pergunte`, `repita` e `adicione`, e erro
leve de digitação em palavra-chave longa (`mostar`, `criia`, `perguta`)
— e truques rápidos como `"chae" eh (7)` seguido de `mostrar (chae)`,
que produz `7`, `mostra "oi" e mostra "tchau"` e expressão solta
mostrando o resultado. Nome e texto entre aspas nunca são corrigidos;
forma ambígua produz erro em português com as opções. Sem importar,
truque reconhecível produz erro ensinando a importar, sem executar.
As magias `multiUM_versao()` (devolve a versão da UM) e
`multiUM_normalizar(texto)` ficam disponíveis após o import, como no
núcleo Rust, e o exemplo `exemplos/multi-um.um` produz no aplicativo a
mesma saída documentada para o núcleo. Limites do aplicativo: `chae e
7` e `chae igual 7` sem aspas são ambíguos aqui (erro com opções; no
núcleo são atribuição) e comandos ligados com `and`/`y` ainda não são
separados.

A versão 1.2.0 (UM 0.7.0) acrescenta a extensão oficial `video` e as
utilidades `seno`, `cosseno`, `tangente` e `pi()` (radianos; aliases
`sin`/`cos`/`tan`/`coseno`). Com `importar + "video"` (aspas opcionais)
o programa desenha quadros num framebuffer RGBA próprio do interpretador
JS — `video_novo(largura, altura, fps)`, `video_fundo`, `video_ponto`,
`video_circulo`, `video_anel`, `video_linha`, `video_retangulo`,
`video_quadro`, `video_quadros` e `video_salvar(filme, "nome.mp4")`,
com cores nomeadas em português ou hexadecimal (`#rgb`, `#rrggbb`,
`#rrggbbaa`), largura/altura pares de 16 a 1280, fps de 1 a 60 e no
máximo 1800 quadros — e cada quadro vai em base64 pela ponte para o
Android, onde `MediaCodec` (AVC/H.264, formato de cor flexível ou
semiplanar conforme o aparelho, conversão RGBA para YUV420 pelos planos
do `Image` de entrada) e `MediaMuxer` geram o MP4 de verdade, salvo em
`programas/` com botões de abrir e compartilhar no terminal e na tela
Arquivos. Sem o host Android (Node ou navegador), desenho e contagem
funcionam, mas `video_salvar` dá erro claro dizendo que gerar MP4
precisa do Univerdroid no Android ou da UM no Termux com `ffmpeg` —
nenhum arquivo é simulado. A codificação no aparelho ainda não foi
confirmada em um telefone real; o que está provado aqui é a compilação
e os testes do desenho/quadros fora do Android.

## Estrutura

- `android/` — manifesto, mipmaps gerados de
  `um-repo/assets/icones/um-maximalista.png` e Java puro (sem AndroidX):
  `MainActivity` (WebView + ponte: arquivos, rede, servidor localhost real
  via `ServerSocket`, seletor de arquivos do sistema, tokens, download e
  instalação de APK) e `ApkProvider` (serve o APK baixado ao instalador).
- `assets/www/` — a interface e o núcleo:
  - `um.js` — interpretador UM 0.7.0 reutilizável (Node e navegador):
    caixinhas/fichinhas ligadas, listas de 1, mapas/JSON, magias/recursão,
    tentar/pegar, perguntar, utilidades (incluindo
    `seno`/`cosseno`/`tangente`/`pi()` em radianos), `importar`
    bibliotecas, extensões `estilo`/`servidor`/`unispeak`/`multiUM`/
    `video`, conversa natural, EN/ES.
  - `py2um.js` — conversor Python→UM reutilizável (o coordenador pode
    copiar para o repo em `univerdroid/`).
  - `app.js`, `index.html`, `style.css` — telas: Editor (linhas + destaque),
    Terminal (REPL com memória, `perguntar`, prévia de página, parar
    servidor), Arquivos, Bibliotecas (catálogo, repositório, criar própria,
    Python/PyPI, tokens), Manual buscável, Mais/Atualizações.
  - `bundled.js` — gerado por `tools/gerar-bundled.py` de `assets-src/`
    (manual, 15 exemplos incluindo `multi-um`, bibliotecas
    banco/discord/telegram). O manual embutido é cópia do
    `dicionary.md` da raiz do repositório.
- `assets-src/` — cópias do repo UM usadas no embutido.
- `tests/teste.js` — `node tests/teste.js` (66 testes),
  `tests/teste-multi-um.js` — `node tests/teste-multi-um.js`
  (90 testes da extensão multiUM) e `tests/teste-video.js` —
  `node tests/teste-video.js` (75 testes da extensão video e da
  trigonometria, com host falso capturando os quadros).
- `build-apk.sh` — aapt2 → javac → d8 → zipalign → apksigner, reutilizando
  toolchain e `debug.keystore` de `~/workspace/kaname-apk-space/tools/`
  (nenhum keystore novo). Saída em `build/Univerdroid.apk` e cópia em
  `~/workspace/your_files/univerdroid/Univerdroid.apk`.

## Pasta no aparelho

`Android/data/com.chaeeeeeeerim.univerdroid/files/um/` com `programas/`,
`bibliotecas/`, `extensoes/`, `dados/` (banco/arquivos dos programas) e
`cache/` (manifesto, manual, catálogo, unispeak, metadados). Sem permissão
ampla de armazenamento; abrir/salvar fora dela é pelo seletor do sistema.

## Como se adapta às versões novas (e o limite honesto)

Ao abrir (sem travar offline) e pelo botão em Mais, baixa de
`https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/univerdroid.json`
e, a partir dele, manual, `unispeak.json`, catálogo, exemplos e
bibliotecas oficiais (com conferência de SHA-256 quando o catálogo traz).
Tudo isso é dado/código UM e passa a valer sem reinstalar: biblioteca nova
ou corrigida, palavra nova de língua, manual novo, exemplo novo. O
manifesto também aceita `palavras_extras: {palavra: canonico}` para
apelidos novos de sintaxe conhecidos pelo núcleo.

Limite: sintaxe nova da linguagem (construção que o núcleo JS não conhece)
não entra por download. Para isso o manifesto declara `nucleo_minimo`
(texto de versão, comparado com a versão da UM embutida, ou inteiro;
núcleo deste app = 7, UM 0.7.0) ou `versao_app_minima`; se for maior
que o app, aparece o botão "Baixar APK novo" (`url_apk`), que baixa e
abre o instalador. Assim, o aplicativo 1.2.0 com o manifesto da
v0.7.0 não pede APK novo, e um aplicativo anterior, de núcleo menor,
oferece o APK novo. Arquivos e bibliotecas do usuário ficam.

## Formato esperado do unispeak.json

```json
{
  "versao": "1.0.0",
  "linguas": {
    "fr": {"afficher": "mostrar", "si": "se", "alors": "então"},
    "de": {"zeigen": "mostrar"},
    "it": {"mostrare": "mostrar"},
    "nl": {"tonen": "mostrar"}
  }
}
```

O consumo é tolerante: também aceita `{fr: {...}}` na raiz, `mapas` no
lugar de `linguas` e `{fr: {palavras: {...}}}`. Valores são a palavra
canônica em português. O mapa baixado se funde sobre o embutido (FR/DE/
IT/NL de qualidade já vêm no app) e vence em conflito. Tradução só fora
de aspas, frases longas primeiro, sem cascata; a língua vem do verbo de
bootstrap (`importer`/`importieren`/`importare`/`importeer + "unispeak"`)
ou é detectada por linha quando o import é em português.

## Servidor e discord/telegram

`servidor_ligar`/`servidor_pagina`/`servidor_arquivos` ligam um servidor
HTTP real em `127.0.0.1` (ou endereço informado) e devolvem o controle ao
programa — diferente do CLI, que bloqueia até Ctrl+C. Desliga no botão
"Parar servidor" ou após o número de visitas informado. Discord/Telegram
fazem requisição real pela ponte Android (sem CORS), com token guardado
nas configurações do app, nunca no código; sem token, erro claro.
