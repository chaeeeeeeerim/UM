/* Testes do Univerdroid fora do Android: node tests/teste.js */
'use strict';
const fs = require('fs');
const path = require('path');
const { criarUM, normalizarUnispeak, traduzirLinha, mapaUnispeakCompleto,
  VERSAO_UM, NUCLEO } = require('../assets/www/um.js');
const { converterPython } = require('../assets/www/py2um.js');

let passaram = 0, falharam = 0;
function confere(nome, obtido, esperado) {
  const ok = JSON.stringify(obtido) === JSON.stringify(esperado);
  if (ok) { passaram++; console.log('ok   -', nome); }
  else { falharam++; console.log('FALHA-', nome, '\n  obtido:  ', JSON.stringify(obtido),
    '\n  esperado:', JSON.stringify(esperado)); }
}
function hostBase(extra) {
  const out = [], arquivos = {};
  const host = Object.assign({
    saida: t => out.push(t),
    lerArquivo: n => (n in arquivos ? arquivos[n] : null),
    escreverArquivo: (n, c) => { arquivos[n] = c; },
    arquivoExiste: n => n in arquivos,
    apagarArquivo: n => { delete arquivos[n]; },
    listarPasta: () => Object.keys(arquivos),
    ambiente: () => null,
    lerBiblioteca: nome => {
      const p = path.join(__dirname, '..', 'assets-src', 'bibliotecas', nome + '.um');
      return fs.existsSync(p) ? fs.readFileSync(p, 'utf8') : null;
    },
    perguntar: async () => 'Andrew',
  }, extra || {});
  return { host, out, arquivos };
}
const exemplo = nome =>
  fs.readFileSync(path.join(__dirname, '..', 'assets-src', 'exemplos', nome + '.um'), 'utf8');

(async () => {
  // exemplos do repo
  {
    const { host, out } = hostBase();
    await criarUM(host).rodar(exemplo('fofura'));
    confere('fofura = 1000 (vinculo, nao copia)', out, ['1000']);
  }
  {
    const { host, out } = hostBase();
    await criarUM(host).rodar(exemplo('magia'));
    confere('magia fatorial/recursao/transformar', out,
      ['120', 'Voce eh incrivel, Andrew! ', '[1, 2, 6]']);
  }
  {
    const { host, out } = hostBase();
    await criarUM(host).rodar(exemplo('listas'));
    confere('listas de 1', out[1], 'A primeira fruta eh: maca');
    confere('listas tamanho', out[2], 'Tem 4 frutas na lista');
  }
  {
    const { host, out } = hostBase();
    await criarUM(host).rodar(exemplo('fichinha'));
    confere('fichinha reflete mudanca', out[2], 'A fofura subiu pra 2000');
  }
  {
    const { host, out } = hostBase();
    await criarUM(host).rodar(exemplo('multilingue'));
    confere('multilingue PT/EN/ES = 1000', out.slice(0, 3), ['1000', '1000', '1000']);
  }
  {
    const { host, out } = hostBase();
    await criarUM(host).rodar(exemplo('conversa'));
    confere('perguntar', out[0], 'Oi, Andrew! Que bom te ver aqui.!');
  }
  {
    const { host, out, arquivos } = hostBase({ previaPagina: () => {} });
    await criarUM(host).rodar(exemplo('pagina-estilo'));
    const html = arquivos['minha-pagina.html'] || '';
    confere('estilo gera HTML completo',
      html.includes('<!DOCTYPE html>') && html.includes('#ffe3ec') &&
      html.includes('Minha página') && html.includes('Dentro da caixa'), true);
  }
  {
    let servidor = null;
    const { host, out } = hostBase({
      ligarServidor: (porta, rotas, visitas) => { servidor = { porta, rotas, visitas }; return true; }
    });
    await criarUM(host).rodar(exemplo('servidor-local'));
    confere('servidor_pagina liga na 8080 com HTML',
      servidor && servidor.porta === 8080 &&
      servidor.rotas['/'].corpo.includes('Oi do localhost!'), true);
  }
  {
    // banco persiste entre execucoes (mesmo host/arquivos)
    const { host, out } = hostBase();
    await criarUM(host).rodar(exemplo('banco-de-dados'));
    await criarUM(host).rodar(exemplo('banco-de-dados'));
    confere('banco local persiste', out[2], 'Esse programa ja rodou 2 vez(es).');
  }
  {
    // discord sem token: erro claro, sem rede
    const { host, out } = hostBase();
    let erro = '';
    try {
      await criarUM(host).rodar('importar "discord"\ndiscord_enviar("123", "oi")');
    } catch (e) { erro = e.message; }
    confere('discord sem token da erro claro', /Token do Discord/.test(erro), true);
  }
  {
    // magia de extensao sem importar: orientacao exata
    const { host } = hostBase();
    let erro = '';
    try { await criarUM(host).rodar('a "p" eh igual a (pagina_nova("x"))'); }
    catch (e) { erro = e.message; }
    confere('estilo sem importar orienta', /importar \+ "estilo"/.test(erro), true);
  }
  {
    // tentar/pegar + dar erro
    const { host, out } = hostBase();
    await criarUM(host).rodar(
      'tentar\n  mostrar (1 / 0)\npegar "erro"\n  mostrar ("peguei: " + erro)\nfim');
    confere('tentar/pegar', out.length === 1 && out[0].startsWith('peguei:'), true);
  }
  {
    // REPL com memoria
    const { host, out } = hostBase();
    const um = criarUM(host);
    await um.repl('a "brilho" eh igual a (7)');
    await um.repl('brilho + 1');
    await um.repl('caixinhas');
    confere('REPL memoria + expressao', out, ['=> 8', 'brilho = 7']);
  }
  // conversa natural (v0.5.0)
  {
    const { host, out } = hostBase();
    await criarUM(host).rodar([
      'oi',
      'cria uma caixinha chamada "brilho" com o valor 7',
      'mostra o brilho',
      'muda o brilho para 42',
      'mostra o brilho',
      'se o brilho for maior que 10, mostra "brilhou"',
      'repete 3 vezes: mostra "oi"',
      'pergunta "Qual o seu nome?" e guarda em "nome"',
      'mostra o nome',
    ].join('\n'));
    confere('conversa natural completa',
      [out[1], out[2], out[3], out[4], out[5], out[6], out[7]],
      ['7', '42', 'brilhou', 'oi', 'oi', 'oi', 'Andrew']);
  }
  // UniSpeak FR/DE/IT/NL
  const programasUni = {
    fr: 'importer + "unispeak"\nla "fofura" est égal à (5)\nla "chaerin" existe\n' +
        'ajouter la "fofura" à la "chaerin"\nchanger "fofura" à "1000"\n' +
        'afficher ((fofura) - de (chaerin))',
    de: 'importieren + "unispeak"\ndie "glanz" ist gleich (7)\n' +
        'wenn (glanz größer als 5) dann\n  zeigen ("gross")\nende',
    it: 'importare + "unispeak"\nla "tenerezza" è uguale a (5)\nla "chaerin" esiste\n' +
        'aggiungere la "tenerezza" a la "chaerin"\ncambiare "tenerezza" a "1000"\n' +
        'mostrare ((tenerezza) - di (chaerin))',
    nl: 'importeer + "unispeak"\nde "schattigheid" is gelijk aan (5)\nde "chaerin" bestaat\n' +
        'toevoegen de "schattigheid" aan de "chaerin"\nveranderen "schattigheid" aan "1000"\n' +
        'tonen ((schattigheid) - van (chaerin))',
  };
  for (const [lingua, programa] of Object.entries(programasUni)) {
    const { host, out } = hostBase();
    await criarUM(host).rodar(programa);
    confere('unispeak ' + lingua.toUpperCase(), out, [lingua === 'de' ? 'gross' : '1000']);
  }
  {
    // unispeak.json baixado: formatos tolerantes + sobrescreve embutido
    const baixado = { linguas: { fr: { afficher: 'mostrar', bonjour: 'mostrar' } } };
    confere('normalizarUnispeak tolerante',
      normalizarUnispeak(baixado), { fr: { afficher: 'mostrar', bonjour: 'mostrar' } });
    confere('normalizarUnispeak raiz direta',
      normalizarUnispeak({ de: { zeigen: 'mostrar' } }), { de: { zeigen: 'mostrar' } });
    const mapas = mapaUnispeakCompleto(baixado);
    confere('palavra nova do unispeak baixado traduz',
      traduzirLinha('bonjour ("oi")', mapas, 'fr'), 'mostrar ("oi")');
    confere('aspas nunca traduzidas',
      traduzirLinha('afficher ("afficher")', mapas, 'fr'), 'mostrar ("afficher")');
  }
  // manifesto de exemplo
  {
    const manifesto = JSON.parse(fs.readFileSync(
      path.join(__dirname, 'manifesto-exemplo.json'), 'utf8'));
    confere('manifesto de exemplo parseado',
      [manifesto.versao_um, manifesto.nucleo_minimo,
       manifesto.bibliotecas_oficiais.length, manifesto.unispeak.linguas.join(',')],
      ['0.6.0', '0.6.0', 3, 'fr,de,it,nl']);
  }
  // conversor Python
  {
    const py = [
      'import math', '',
      'def fatorial(n):',
      '    if n <= 1:',
      '        return 1',
      '    return n * fatorial(n - 1)', '',
      'def soma_lista(valores):',
      '    total = 0',
      '    for v in valores:',
      '        total += v',
      '    return total', '',
      'def conta_ate(n):',
      '    resultado = []',
      '    for i in range(n):',
      '        resultado.append(i * 2)',
      '    return resultado', '',
      'def classifica(x):',
      '    if x > 10:',
      '        return "grande"',
      '    elif x > 5:',
      '        return "medio"',
      '    else:',
      '        return "pequeno"', '',
      'def raiz_de(x):',
      '    return math.sqrt(x)', '',
      'def grita(texto):',
      '    return texto.upper() + "!"',
    ].join('\n');
    const r = converterPython(py, 'exemplo');
    confere('python: todas convertidas', r.relatorio.convertidas,
      ['fatorial', 'soma_lista', 'conta_ate', 'classifica', 'raiz_de', 'grita']);
    const { host, out } = hostBase({ lerBiblioteca: () => r.um });
    await criarUM(host).rodar(
      'importar "exemplo"\nmostrar (fatorial(5))\nmostrar (soma_lista([1, 2, 3, 4]))\n' +
      'mostrar (conta_ate(4))\nmostrar (classifica(7))\nmostrar (raiz_de(144))\n' +
      'mostrar (grita("oi"))');
    confere('python convertido e USADO via importar',
      out, ['120', '10', '[0, 2, 4, 6]', 'medio', '12', 'OI!']);
  }
  {
    const py = [
      'class Coisa:', '    pass', '',
      'def gerador():', '    yield 1', '',
      '@decorador', 'def enfeitada():', '    return 1', '',
      'def boa(x):', '    return x + 1',
    ].join('\n');
    const r = converterPython(py, 'dificil');
    confere('python nao conversivel reportado por funcao',
      r.relatorio.naoConvertidas.map(n => n.nome), ['Coisa', 'gerador', 'enfeitada']);
    confere('python conversivel no meio do dificil', r.relatorio.convertidas, ['boa']);
    const { host, out } = hostBase({ lerBiblioteca: () => r.um });
    await criarUM(host).rodar('importar "dificil"\nmostrar (boa(41))');
    confere('boa funciona mesmo com vizinhas nao convertidas', out, ['42']);
    let erro = '';
    try {
      await criarUM(hostBase({ lerBiblioteca: () => r.um }).host)
        .rodar('importar "dificil"\nmostrar (gerador())');
    } catch (e) { erro = e.message; }
    confere('nao convertida da erro explicando', /nao foi convertida/.test(erro), true);
  }

  // exemplos v0.5.0 do repo (conversa natural + UniSpeak FR/DE) no app,
  // com unispeak.json no formato real do repo (linguas/codigo/palavras/frases)
  {
    const uniRepo = { versao: '1.0.0', linguas: {
      frances: { codigo: 'fr', nome: 'Francês',
        palavras: { bonjour: 'oi', cree: 'cria', une: 'uma', boite: 'caixinha',
          appelee: 'chamada', avec: 'com', valeur: 'valor', fiche: 'fichinha',
          ajoute: 'adiciona', change: 'muda', pour: 'para', afficher: 'mostrar',
          si: 'se', est: 'eh', montre: 'mostra', repete: 'repete', fois: 'vezes' },
        frases: { 'plus grand que': 'maior que' } },
      alemao: { codigo: 'de', nome: 'Alemão',
        palavras: { hallo: 'oi', erstelle: 'cria', ein: 'um', eine: 'uma',
          genannt: 'chamada', mit: 'com', wert: 'valor', karte: 'fichinha',
          'kästchen': 'caixinha', die: 'a', der: 'o', dem: 'o', den: 'o', das: 'a',
          zu: 'para', hinzu: '',
          'füge': 'adiciona', 'ändere': 'muda', zeigen: 'mostrar', von: 'de',
          wenn: 'se', ist: 'eh', zeige: 'mostra', wiederhole: 'repete', mal: 'vezes' },
        frases: { 'größer als': 'maior que' } },
    } };
    for (const [nome, esperado] of [
      ['conversa-natural', ['7', 'brilhou', 'oi', 'oi', 'oi', 'Oi, Andrew',
        'maçã', 'banana', 'uva', '43']],
      ['unispeak-frances', ['1000', 'ca brille', 'salut', 'salut']],
      ['unispeak-alemao', ['1000', 'es leuchtet', 'hallo', 'hallo']],
    ]) {
      const { host, out } = hostBase({ unispeakBaixado: () => uniRepo });
      await criarUM(host).rodar(exemplo(nome));
      confere('exemplo do repo no app: ' + nome, out.slice(0, esperado.length), esperado);
    }
  }

  // varios comandos numa linha so (bug do Andrew no terminal: colar o
  // programa inteiro numa linha dava 'Nao entendi o fim da expressao')
  {
    const linha1 = 'a "fofura" eh igual a (5) a "chaerin" existe ' +
      'adicionar a "fofura" a "chaerin" mudar "fofura" a "1000"';
    const linha2 = linha1 + ' -- mostrar (fofura) - de (chaerin)';
    { // REPL: executa os 4 comandos e a memoria fica
      const { host, out } = hostBase();
      const um = criarUM(host);
      await um.repl(linha1);
      await um.repl('mostrar (fofura)');
      confere('uma linha so no REPL + memoria', out, ['1000']);
    }
    { // Editor (rodar): idem
      const { host, out } = hostBase();
      const um = criarUM(host);
      await um.rodar(linha1);
      await um.rodar('mostrar (fofura)');
      confere('uma linha so no rodar + memoria', out, ['1000']);
    }
    for (const [nome, via] of [['REPL', 'repl'], ['rodar', 'rodar']]) {
      const { host, out } = hostBase();
      await criarUM(host)[via](linha2);
      confere('uma linha so com -- mostrar (' + nome + ')', out, ['1000']);
    }
    const casos = [
      ['ponto e virgula separa',
        'mostrar (1); mostrar (2); mostrar (3)', ['1', '2', '3']],
      ['textos com ; e -- intactos',
        'mostrar ("a; b") mostrar ("-- mostrar")', ['a; b', '-- mostrar']],
      ['menos de numero negativo', 'mostrar (10 - -2)', ['12']],
      ['criar/mostrar/mudar/mostrar',
        'a "x" eh igual a (5) mostrar (x + 1) mudar "x" a "9" mostrar (x)',
        ['6', '9']],
      ['se (sim) entao/senao/fim numa linha',
        'se (sim) então mostrar (1) senão mostrar (2) fim', ['1']],
      ['se (nao) entao/senao/fim numa linha',
        'se (nao) então mostrar (1) senão mostrar (2) fim', ['2']],
      ['se "chata" então "legal" fim continua',
        'a "chata" existe a "legal" existe ' +
        'se "chata" então "legal" fim mostrar (chata)', ['chata { }']],
      ['magia numa linha',
        'magia dobro(x) devolver (x * 2) fim mostrar (dobro(21))', ['42']],
      ['magia com dois pontos numa linha',
        'magia dobro(x): devolver (x * 2) fim mostrar (dobro(21))', ['42']],
      ['repetir com dois pontos numa linha',
        'repetir (3) vezes: mostrar ("oi") fim', ['oi', 'oi', 'oi']],
      ['repetir sem dois pontos numa linha',
        'repetir (3) vezes mostrar ("oi") fim', ['oi', 'oi', 'oi']],
      ['enquanto (nao) numa linha',
        'enquanto (nao) mostrar (1) fim mostrar (2)', ['2']],
      ['tentar/pegar numa linha',
        'tentar mostrar (1 / 0) pegar "erro" mostrar ("peguei") fim',
        ['peguei']],
      ['para cada numa linha',
        'para cada "i" em [1, 2] mostrar (i) fim', ['1', '2']],
      ['conversa: cria + mostra numa linha',
        'cria uma caixinha chamada "brilho" com o valor 7 mostra o brilho',
        ['7']],
      ['conversa: se ... , mostra + mostra numa linha',
        'a "brilho" eh igual a (42) ' +
        'se o brilho for maior que 10, mostra "brilhou" mostra o brilho',
        ['brilhou', '42']],
      ['conversa: repete ...: mostra + mostra fora numa linha',
        'repete 3 vezes: mostra "oi" mostra "tchau"',
        ['oi', 'oi', 'oi', 'tchau']],
      ['conversa: pergunta e guarda + mostra numa linha',
        'pergunta "Qual o seu nome?" e guarda em "nome" mostra o nome',
        ['Andrew']],
      ['unispeak: bootstrap + comando na mesma linha',
        'importer + "unispeak" afficher ("oi")', ['oi']],
      ['unispeak: fofura francesa inteira apos bootstrap na mesma linha',
        'importer + "unispeak" la "fofura" est égal à (5) ' +
        'la "chaerin" existe ajouter la "fofura" à la "chaerin" ' +
        'changer "fofura" à "1000" afficher ((fofura) - de (chaerin))',
        ['1000']],
      ['unispeak: fofura francesa inteira apos bootstrap na linha anterior',
        'importer + "unispeak"\n' +
        'la "fofura" est égal à (5) la "chaerin" existe ' +
        'ajouter la "fofura" à la "chaerin" changer "fofura" à "1000" ' +
        'afficher ((fofura) - de (chaerin))', ['1000']],
      ['comentario -- no meio da linha',
        'mostrar (1) -- isto e comentario', ['1']],
      ['comentario # no meio da linha', 'mostrar (1) # comentario', ['1']],
      ['atribuicao solta numa linha',
        'x = 5 mostrar (x) x = x + 1 mostrar (x)', ['5', '6']],
      ['ingles inteiro numa linha',
        'the "cuteness" is equal a (5) the "chaerin_en" exists ' +
        'add the "cuteness" to the "chaerin_en" ' +
        'change "cuteness" to "1000" -- show (cuteness) - from (chaerin_en)',
        ['1000']],
    ];
    for (const [nome, programa, esperado] of casos) {
      const { host, out } = hostBase();
      await criarUM(host).rodar(programa);
      confere(nome, out, esperado);
    }
    { // importar + comando na mesma linha destrava a extensao
      const { host, out } = hostBase();
      await criarUM(host).rodar('importar + "estilo" a "p" eh igual a ' +
        '(pagina_nova("x")) mostrar (pagina_html(p))');
      confere('importar + "estilo" e uso na mesma linha',
        out.length === 1 && out[0].includes('<!DOCTYPE html>') &&
        out[0].includes('<title>x</title>'), true);
    }
  }

  // UM 0.7.0: versao/nucleo, trigonometria e extensao video (detalhes
  // em tests/teste-video.js)
  {
    confere('versao UM 0.7.0 / nucleo 7', [VERSAO_UM, NUCLEO], ['0.7.0', 7]);
    const { host, out } = hostBase();
    await criarUM(host).rodar(
      'mostrar (seno(pi() / 2))\nmostrar (cosseno(0))\n' +
      'importar + video\n' +
      'a "filme" eh igual a (video_novo(64, 64, 30))\n' +
      'video_fundo(filme, "#050510")\nvideo_quadro(filme)\n' +
      'mostrar (video_quadros(filme))');
    confere('seno/cosseno/pi e video sem aspas', out, ['1', '1', '1']);
    let erro = '';
    try {
      await criarUM(hostBase().host).rodar(
        'importar + "video"\na "f" eh igual a (video_novo(16, 16, 10))\n' +
        'video_quadro(f)\nvideo_salvar(f, "x.mp4")');
    } catch (e) { erro = e.message; }
    confere('video_salvar sem host nao simula MP4',
      /Univerdroid no Android/.test(erro) && /ffmpeg/.test(erro), true);
  }

  console.log('\n' + passaram + ' passaram, ' + falharam + ' falharam');
  process.exit(falharam ? 1 : 0);
})().catch(e => { console.error('ERRO GERAL', e); process.exit(1); });
