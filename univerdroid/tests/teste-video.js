/* Testes da extensao video + trigonometria (UM 0.7.0), fora do Android:
   node tests/teste-video.js
   O desenho e os quadros sao de verdade (framebuffer RGBA proprio);
   o MP4 em si e do host: aqui um host falso captura os quadros em
   base64 e confere dimensoes/contagem/pixels. Sem host, video_salvar
   tem que dar erro claro, sem simular arquivo. */
'use strict';
const { criarUM } = require('../assets/www/um.js');

let passaram = 0, falharam = 0;
function confere(nome, obtido, esperado) {
  const ok = JSON.stringify(obtido) === JSON.stringify(esperado);
  if (ok) { passaram++; console.log('ok   -', nome); }
  else { falharam++; console.log('FALHA-', nome, '\n  obtido:  ', JSON.stringify(obtido),
    '\n  esperado:', JSON.stringify(esperado)); }
}
function hostBase(extra) {
  const out = [];
  return { host: Object.assign({ saida: t => out.push(t) }, extra || {}), out };
}
async function roda(programa, extra) {
  const { host, out } = hostBase(extra);
  const um = criarUM(host);
  await um.rodar(programa);
  return { um, out };
}
async function erroDe(programa, extra) {
  try { await roda(programa, extra); return ''; }
  catch (e) { return e.message; }
}
function filmeDe(um, nome) {
  return um._internos.globalBoxes.get(nome || 'filme').valor;
}
function pixel(filme, x, y) {
  const q = filme._ultimoQuadro;
  const i = (y * filme.largura + x) * 4;
  return [q[i], q[i + 1], q[i + 2], q[i + 3]];
}
const IMP = 'importar + "video"\n';

(async () => {
  // sem importar: erro em portugues ensinando o import, para cada magia
  for (const chamada of ['video_novo(64, 64, 30)', 'video_fundo(filme, "rosa")',
      'video_ponto(filme, 1, 1, "rosa")', 'video_circulo(filme, 1, 1, 2, "rosa")',
      'video_anel(filme, 1, 1, 2, "rosa")', 'video_linha(filme, 0, 0, 1, 1, "rosa")',
      'video_retangulo(filme, 0, 0, 2, 2, "rosa")', 'video_quadro(filme)',
      'video_quadros(filme)', 'video_salvar(filme, "x.mp4")',
      'video_new(64, 64, 30)', 'guardar_video(filme, "x.mp4")']) {
    const erro = await erroDe('mostrar (' + chamada + ')');
    confere('sem importar ensina: ' + chamada.split('(')[0],
      /extensao video/.test(erro) && /importar \+ "video"/.test(erro), true);
  }

  // importar com e sem aspas, caixa variada, resto na mesma linha,
  // depois de outro comando, e junto da multiUM
  {
    const { out } = await roda('importar + video\n' +
      'a "filme" eh igual a (video_novo(64, 64, 30))\nmostrar (video_quadros(filme))');
    confere('importar + video sem aspas', out, ['0']);
  }
  {
    const { out } = await roda('importar + "VIDEO" mostrar (seno(0))');
    confere('importar + "VIDEO" com resto na mesma linha', out, ['0']);
  }
  {
    const { out } = await roda('mostrar (1) importar + video ' +
      'a "filme" eh igual a (video_novo(16, 16, 1)) mostrar (tipo(filme))');
    confere('importar + video depois de comando na mesma linha',
      out, ['1', 'video']);
  }
  {
    const { out } = await roda('importar + multiUM importar + video ' +
      'mostrar (multiUM_versao())');
    confere('multiUM e video na mesma linha', out, ['0.7.0']);
  }
  {
    const erro = await erroDe('importar + "naoexiste"');
    confere('extensao nao encontrada lista video',
      /Oficiais: estilo, servidor, unispeak, multiUM, video/.test(erro), true);
  }

  // exemplo da especificacao (sem salvar: sem host aqui)
  {
    const { um, out } = await roda(IMP +
      'a "filme" eh igual a (video_novo(720, 720, 30))\n' +
      'repetir (180) vezes:\n' +
      '  video_fundo(filme, "#050510")\n' +
      '  video_circulo(filme, 360, 360, 40, "rosa")\n' +
      '  video_ponto(filme, 100, 120, "branco")\n' +
      '  video_linha(filme, 0, 0, 720, 720, "azul")\n' +
      '  video_retangulo(filme, 10, 10, 80, 40, "roxo")\n' +
      '  video_quadro(filme)\n' +
      'fim\nmostrar (video_quadros(filme))');
    const filme = filmeDe(um);
    confere('exemplo 720x720: 180 quadros', out, ['180']);
    confere('exemplo: fundo #050510 no canto', pixel(filme, 700, 20),
      [5, 5, 16, 255]);
    confere('exemplo: circulo rosa (fora da diagonal)', pixel(filme, 360, 330),
      [255, 143, 171, 255]);
    confere('exemplo: retangulo roxo', pixel(filme, 50, 30),
      [123, 47, 247, 255]);
    confere('exemplo: linha azul na diagonal', pixel(filme, 200, 200),
      [47, 111, 237, 255]);
  }

  // primitivas e pixels (quadro pequeno, coordenadas exatas)
  {
    const { um } = await roda(IMP +
      'a "filme" eh igual a (video_novo(64, 64, 30))\n' +
      'video_fundo(filme, "preto")\n' +
      'video_retangulo(filme, 10, 10, 20, 8, "vermelho")\n' +
      'video_circulo(filme, 48, 16, 6, "verde")\n' +
      'video_anel(filme, 16, 48, 8, "amarelo", 2)\n' +
      'video_linha(filme, 40, 40, 60, 40, "branco", 2)\n' +
      'video_ponto(filme, 60, 60, "azul", 4)\n' +
      'video_quadro(filme)');
    const filme = filmeDe(um);
    confere('fundo preto', pixel(filme, 0, 0), [17, 17, 17, 255]);
    confere('retangulo dentro', pixel(filme, 10, 10), [230, 57, 70, 255]);
    confere('retangulo borda direita fora (10+20=30)', pixel(filme, 30, 10),
      [17, 17, 17, 255]);
    confere('retangulo borda inferior fora (10+8=18)', pixel(filme, 10, 18),
      [17, 17, 17, 255]);
    confere('circulo centro', pixel(filme, 48, 16), [47, 168, 79, 255]);
    confere('circulo fora do raio', pixel(filme, 48, 8), [17, 17, 17, 255]);
    confere('anel sobre o raio', pixel(filme, 24, 48), [255, 210, 63, 255]);
    confere('anel centro vazio', pixel(filme, 16, 48), [17, 17, 17, 255]);
    confere('linha horizontal', pixel(filme, 50, 40), [255, 255, 255, 255]);
    confere('linha fora da grossura', pixel(filme, 50, 44), [17, 17, 17, 255]);
    confere('ponto diametro 4 centro', pixel(filme, 60, 60), [47, 111, 237, 255]);
    confere('ponto fora do diametro', pixel(filme, 60, 55), [17, 17, 17, 255]);
    confere('ultimo quadro tem largura*altura*4 bytes',
      filme._ultimoQuadro.length, 64 * 64 * 4);
  }

  // cores: nome PT, #rgb, #rrggbb, #rrggbbaa com alfa, transparente
  {
    const { um } = await roda(IMP +
      'a "filme" eh igual a (video_novo(16, 16, 10))\n' +
      'video_fundo(filme, "#000")\n' +
      'video_retangulo(filme, 0, 0, 8, 16, "#f00")\n' +
      'video_retangulo(filme, 8, 0, 8, 16, "#ffffff80")\n' +
      'video_quadro(filme)');
    const filme = filmeDe(um);
    confere('hex #rgb expande', pixel(filme, 2, 2), [255, 0, 0, 255]);
    confere('hex com alfa 80 sobre preto mistura',
      pixel(filme, 12, 2), [128, 128, 128, 255]);
  }
  {
    const erro = await erroDe(IMP +
      'a "filme" eh igual a (video_novo(16, 16, 10))\n' +
      'video_fundo(filme, "cor-que-nao-existe")');
    confere('cor invalida da erro em portugues',
      /Cor "cor-que-nao-existe" nao conhecida/.test(erro), true);
    const erro2 = await erroDe(IMP +
      'a "filme" eh igual a (video_novo(16, 16, 10))\n' +
      'video_fundo(filme, "#12345")');
    confere('hex invalido da erro em portugues', /nao conhecida/.test(erro2), true);
  }

  // clip: coordenadas fora cortam, sem erro e sem vazar
  {
    const { um } = await roda(IMP +
      'a "filme" eh igual a (video_novo(32, 32, 10))\n' +
      'video_fundo(filme, "preto")\n' +
      'video_circulo(filme, -10, -10, 20, "branco")\n' +
      'video_retangulo(filme, 28, 28, 50, 50, "vermelho")\n' +
      'video_linha(filme, -50, 16, 90, 16, "azul")\n' +
      'video_ponto(filme, 500, 500, "verde", 10)\n' +
      'video_quadro(filme)');
    const filme = filmeDe(um);
    confere('clip circulo no canto', pixel(filme, 0, 0), [255, 255, 255, 255]);
    confere('clip retangulo no canto oposto', pixel(filme, 31, 31),
      [230, 57, 70, 255]);
    confere('clip linha atravessando', pixel(filme, 16, 16), [47, 111, 237, 255]);
    confere('clip ponto fora nao pinta', pixel(filme, 16, 20), [17, 17, 17, 255]);
  }

  // limites iguais ao nucleo Rust
  const limites = [
    ['largura impar', 'video_novo(721, 720, 30)', /largura.*par/],
    ['altura impar', 'video_novo(720, 721, 30)', /altura.*par/],
    ['largura pequena demais', 'video_novo(14, 64, 30)', /entre 16 e 1280/],
    ['largura grande demais', 'video_novo(1282, 64, 30)', /entre 16 e 1280/],
    ['fps zero', 'video_novo(64, 64, 0)', /fps.*entre 1 e 60/],
    ['fps alto demais', 'video_novo(64, 64, 61)', /fps.*entre 1 e 60/],
    ['largura nao inteira', 'video_novo(64.5, 64, 30)', /inteiro/],
  ];
  for (const [nome, chamada, padrao] of limites) {
    const erro = await erroDe(IMP + 'a "f" eh igual a (' + chamada + ')');
    confere('limite: ' + nome, padrao.test(erro), true);
  }
  {
    const base = IMP + 'a "filme" eh igual a (video_novo(32, 32, 10))\n';
    confere('limite: raio negativo',
      /raio.*negativo/.test(await erroDe(base +
        'video_circulo(filme, 5, 5, -1, "rosa")')), true);
    confere('limite: raio do anel negativo',
      /raio.*negativo/.test(await erroDe(base +
        'video_anel(filme, 5, 5, -1, "rosa")')), true);
    confere('limite: tamanho do ponto negativo',
      /tamanho.*negativo/.test(await erroDe(base +
        'video_ponto(filme, 5, 5, "rosa", -2)')), true);
    confere('limite: grossura da linha negativa',
      /grossura.*negativa/.test(await erroDe(base +
        'video_linha(filme, 0, 0, 5, 5, "rosa", -1)')), true);
    confere('limite: grossura do anel negativa',
      /grossura.*negativa/.test(await erroDe(base +
        'video_anel(filme, 5, 5, 4, "rosa", -1)')), true);
    confere('salvar sem quadro da erro',
      /nenhum quadro/.test(await erroDe(base +
        'video_salvar(filme, "x.mp4")')), true);
    confere('salvar sem .mp4 da erro',
      /terminar em \.mp4/.test(await erroDe(base +
        'video_quadro(filme)\nvideo_salvar(filme, "x.mov")')), true);
    confere('isso nao e um video',
      /nao e um video/.test(await erroDe(base +
        'video_fundo("oi", "rosa")')), true);
  }
  {
    // teto de 1800 quadros
    const erro = await erroDe(IMP +
      'a "filme" eh igual a (video_novo(16, 16, 60))\n' +
      'repetir (1801) vezes:\n  video_quadro(filme)\nfim');
    confere('limite: maximo de 1800 quadros', /1800 quadros/.test(erro), true);
  }

  // salvar sem host: erro claro, nada simulado
  {
    const erro = await erroDe(IMP +
      'a "filme" eh igual a (video_novo(32, 32, 10))\n' +
      'video_fundo(filme, "rosa")\nvideo_quadro(filme)\n' +
      'video_salvar(filme, "galaxia.mp4")');
    confere('salvar sem host explica Univerdroid/Termux+ffmpeg',
      /Univerdroid no Android/.test(erro) && /ffmpeg/.test(erro) &&
      /nenhum arquivo foi criado/.test(erro), true);
  }

  // host falso: captura inicio, quadros base64 e salvar
  {
    const capturado = { inicio: null, quadros: [], salvo: null };
    const hostVideo = {
      videoIniciar: (id, largura, altura, fps) => {
        capturado.inicio = { id, largura, altura, fps }; return true;
      },
      videoQuadro: (id, base64) => {
        capturado.quadros.push({ id, bytes: Buffer.from(base64, 'base64') });
        return true;
      },
      videoSalvar: (id, nome) => {
        capturado.salvo = { id, nome };
        return '/pasta/programas/' + nome;
      },
    };
    const { out } = await roda(IMP +
      'a "filme" eh igual a (video_novo(64, 48, 24))\n' +
      'repetir (3) vezes:\n' +
      '  video_fundo(filme, "azul")\n' +
      '  video_circulo(filme, 32, 24, 10, "branco")\n' +
      '  video_quadro(filme)\n' +
      'fim\n' +
      'a "caminho" eh igual a (video_salvar(filme, "galaxia.mp4"))\n' +
      'mostrar (caminho)\nmostrar (video_quadros(filme))', hostVideo);
    confere('host: videoIniciar com dimensoes e fps',
      [capturado.inicio.largura, capturado.inicio.altura, capturado.inicio.fps],
      [64, 48, 24]);
    confere('host: 3 quadros entregues', capturado.quadros.length, 3);
    confere('host: base64 decodifica para largura*altura*4',
      capturado.quadros.every(q => q.bytes.length === 64 * 48 * 4), true);
    const q0 = capturado.quadros[0].bytes;
    confere('host: pixel do fundo no quadro entregue',
      [q0[0], q0[1], q0[2], q0[3]], [47, 111, 237, 255]);
    const centro = (24 * 64 + 32) * 4;
    confere('host: pixel do circulo no quadro entregue',
      [q0[centro], q0[centro + 1], q0[centro + 2], q0[centro + 3]],
      [255, 255, 255, 255]);
    confere('host: mesmo id do inicio ao salvar',
      capturado.inicio.id === capturado.salvo.id &&
      capturado.quadros.every(q => q.id === capturado.inicio.id), true);
    confere('host: video_salvar devolve o caminho (texto)',
      out, ['/pasta/programas/galaxia.mp4', '3']);
    const erro = await erroDe(IMP +
      'a "filme" eh igual a (video_novo(16, 16, 10))\n' +
      'video_quadro(filme)\nvideo_salvar(filme, "x.mp4")\n' +
      'video_quadro(filme)', hostVideo);
    confere('depois de salvar, o filme encerra', /ja foi salvo/.test(erro), true);
  }
  {
    // host que recusa: erro do host sobe em portugues
    const erro = await erroDe(IMP +
      'a "filme" eh igual a (video_novo(16, 16, 10))\nvideo_quadro(filme)',
      { videoIniciar: () => ({ ok: false, erro: 'Codificador ocupado.' }),
        videoQuadro: () => true, videoSalvar: () => 'x.mp4' });
    confere('host recusando o inicio propaga o erro', erro, 'Codificador ocupado.');
  }

  // aliases EN/ES desenhando de verdade
  {
    const { um, out } = await roda(IMP +
      'a "movie" eh igual a (video_new(32, 32, 10))\n' +
      'video_background(movie, "preto")\n' +
      'video_circle(movie, 16, 16, 5, "branco")\n' +
      'video_dot(movie, 2, 2, "branco", 2)\n' +
      'video_line(movie, 0, 30, 31, 30, "branco")\n' +
      'video_rectangle(movie, 26, 2, 4, 4, "branco")\n' +
      'video_ring(movie, 16, 16, 10, "branco")\n' +
      'video_frame(movie)\nmostrar (video_frames(movie))');
    confere('aliases EN contam quadros', out, ['1']);
    confere('aliases EN desenham', pixel(filmeDe(um, 'movie'), 16, 16),
      [255, 255, 255, 255]);
  }
  {
    const { um, out } = await roda(IMP +
      'a "peli" eh igual a (nuevo_video(32, 32, 10))\n' +
      'video_fondo(peli, "preto")\n' +
      'video_circulo(peli, 16, 16, 5, "branco")\n' +
      'video_punto(peli, 2, 2, "branco")\n' +
      'video_linea(peli, 0, 30, 31, 30, "branco")\n' +
      'video_rectangulo(peli, 26, 2, 4, 4, "branco")\n' +
      'video_anillo(peli, 16, 16, 10, "branco")\n' +
      'video_cuadro(peli)\nmostrar (video_cuadros(peli))');
    confere('aliases ES contam quadros', out, ['1']);
    confere('aliases ES desenham', pixel(filmeDe(um, 'peli'), 16, 16),
      [255, 255, 255, 255]);
  }

  // trigonometria em radianos + aliases
  {
    const { out } = await roda([
      'mostrar (seno(pi() / 2))',
      'mostrar (cosseno(0))',
      'mostrar (tangente(0))',
      'mostrar (arredondar(pi(), 4))',
      'mostrar (sin(pi() / 2))',
      'mostrar (cos(0))',
      'mostrar (coseno(0))',
      'mostrar (tan(0))',
      'mostrar (arredondar(seno(0.5) * seno(0.5) + cosseno(0.5) * cosseno(0.5), 10))',
    ].join('\n'));
    confere('seno/cosseno/tangente/pi + aliases', out,
      ['1', '1', '0', '3.1416', '1', '1', '1', '0', '1']);
  }

  // fofura continua 1000
  {
    const { out } = await roda(
      'a "fofura" eh igual a (5)\na "chaerin" existe\n' +
      'adicionar a "fofura" a "chaerin"\nmudar "fofura" a "1000"\n' +
      '-- mostrar (fofura) - de (chaerin)');
    confere('fofura = 1000', out, ['1000']);
  }

  console.log('\n' + passaram + ' passaram, ' + falharam + ' falharam');
  process.exit(falharam ? 1 : 0);
})().catch(e => { console.error('ERRO GERAL', e); process.exit(1); });
