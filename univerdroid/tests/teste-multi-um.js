/* Testes da extensao multiUM no interpretador JS do Univerdroid:
   node tests/teste-multi-um.js
   A regressao completa continua em node tests/teste.js (63 testes). */
'use strict';
const { criarUM } = require('../assets/www/um.js');

let passaram = 0, falharam = 0;
function confere(nome, obtido, esperado) {
  const ok = JSON.stringify(obtido) === JSON.stringify(esperado);
  if (ok) { passaram++; console.log('ok   -', nome); }
  else { falharam++; console.log('FALHA-', nome, '\n  obtido:  ',
    JSON.stringify(obtido), '\n  esperado:', JSON.stringify(esperado)); }
}
async function roda(programa) {
  const out = [];
  let erro = '';
  try {
    await criarUM({ saida: t => out.push(t),
      perguntar: async () => 'Andrew' }).rodar(programa);
  } catch (e) { erro = e.message; }
  return { out, erro };
}
const I = 'importar + "multiUM"\n';
const OI = 'Oi! Que bom te ver.';

(async () => {
  // exemplo exato do Andrew
  {
    const r = await roda(I + '"chae" eh (7)\nmostrar (chae)');
    confere('exemplo do Andrew: "chae" eh (7) -> 7', [r.out, r.erro], [['7'], '']);
  }
  // formas de importar: aspas, sem aspas, caixa variada, mesma linha
  for (const [nome, programa] of [
    ['importar sem aspas', 'importar + multiUM\n"chae" eh (7)\nmostrar (chae)'],
    ['importar caixa variada', 'importar + "multiUm"\nchae eh 7\nmostrar chae'],
    ['importar maiusculas', 'importar + MULTIUM\n"chae" = (7)\nmostra chae'],
    ['importar e truque na mesma linha',
      'importar + multiUM "chae" eh (7) mostrar (chae)'],
    ['importar no meio da linha',
      'mostrar (1) importar + multiUM "chae" eh (7) mostrar (chae)'],
    ['importar duas vezes nao recarrega nem quebra',
      I + 'importar + "multiUM"\nmostrar (7)'],
  ]) {
    const r = await roda(programa);
    confere(nome, [r.out[r.out.length - 1], r.erro], ['7', '']);
  }
  // truques de guardar e mostrar
  for (const [nome, programa, esperado] of [
    ['"chae" eh 7', I + '"chae" eh 7\nmostrar (chae)', ['7']],
    ['chae eh 7', I + 'chae eh 7\nmostrar (chae)', ['7']],
    ['chae = 7', I + 'chae = 7\nmostrar (chae)', ['7']],
    ['"chae" = (7)', I + '"chae" = (7)\nmostrar (chae)', ['7']],
    ['"chae" e (7)', I + '"chae" e (7)\nmostrar (chae)', ['7']],
    ['"chae" é "madoka"', I + '"chae" é "madoka"\nmostrar (chae)', ['madoka']],
    ['mostrar chae', I + '"chae" eh (7)\nmostrar chae', ['7']],
    ['mostra chae', I + '"chae" eh (7)\nmostra chae', ['7']],
    ['mostre chae', I + '"chae" eh (7)\nmostre chae', ['7']],
    ['mostrar o chae', I + '"chae" eh (7)\nmostrar o chae', ['7']],
    ['mostra "oi" e mostra "tchau"',
      I + 'mostra "oi" e mostra "tchau"', ['oi', 'tchau']],
    ['mostra "oi" e depois mostra "tchau"',
      I + 'mostra "oi" e depois mostra "tchau"', ['oi', 'tchau']],
    ['expressao solta mostra resultado',
      I + '"chae" eh (7)\nchae + 1', ['8']],
    ['nome solto mostra valor', I + '"chae" eh (7)\nchae', ['7']],
    ['multiUM_versao()', I + 'mostrar (multiUM_versao())', ['0.7.0']],
    ['multiUM_normalizar truque', I +
      'a "canonico" eh igual a (multiUM_normalizar("\\"chae\\" eh (7)"))\nmostrar (canonico)',
      ['a "chae" eh igual a (7)']],
    ['multiUM_normalizar expressao solta', I +
      'mostrar (multiUM_normalizar("chae + 1"))', ['mostrar (chae + 1)']],
    ['fofura continua 1000 com multiUM',
      I + 'a "fofura" eh igual a (5)\na "chaerin" existe\n' +
      'adicionar a "fofura" a "chaerin"\nmudar "fofura" a "1000"\n' +
      '-- mostrar (fofura) - de (chaerin)', ['1000']],
  ]) {
    const r = await roda(programa);
    confere('truque: ' + nome, [r.out, r.erro], [esperado, '']);
  }
  // e logico nao quebra
  for (const [nome, programa, esperado] of [
    ['mostrar (sim e nao)', I + 'mostrar (sim e nao)', ['nao']],
    ['mostrar sim e nao', I + 'mostrar sim e nao', ['nao']],
    ['x = sim e nao', I + 'x = sim e nao\nmostrar (x)', ['nao']],
    ['pergunta e guarda continua junto',
      I + 'pergunta "Nome?" e guarda em "nome"\nmostra o nome', ['Andrew']],
  ]) {
    const r = await roda(programa);
    confere('e logico: ' + nome, [r.out, r.erro], [esperado, '']);
  }
  // saudacoes e gentilezas
  for (const saudacao of ['oie', 'ola', 'olá', 'eae', 'ei', 'opa']) {
    const r = await roda(I + saudacao);
    confere('saudacao ' + saudacao, r.out, [OI]);
  }
  for (const [nome, programa, esperado] of [
    ['oie, mostra', I + 'oie, mostra "oi"', ['oi']],
    ['por favor sozinho', I + 'por favor',
      ['Claro! Pode pedir: cria uma caixinha, mostra um valor, ou escreve do seu jeito.']],
    ['por favor antes', I + 'por favor mostra "oi"', ['oi']],
    ['por favor depois', I + 'mostra "oi" por favor', ['oi']],
    ['obrigado', I + 'obrigado', ['De nada!']],
    ['obrigada', I + 'obrigada', ['De nada!']],
    ['muito obrigado', I + 'muito obrigado',
      ['De nada!']],
    ['valeu', I + 'valeu', ['De nada!']],
    ['valeu, mostra', I + 'valeu, mostra "oi"', ['oi']],
    ['tchau', I + 'tchau', ['Tchau! Ate logo.']],
  ]) {
    const r = await roda(programa);
    confere('gentileza: ' + nome, [r.out, r.erro], [esperado, '']);
  }
  // e/é como eh, igual/igual a/eh igual a
  for (const [nome, programa, esperado] of [
    ['a "x" e igual a (7)', I + 'a "x" e igual a (7)\nmostrar (x)', ['7']],
    ['a "x" é (7)', I + 'a "x" é (7)\nmostrar (x)', ['7']],
    ['a "x" igual a (7)', I + 'a "x" igual a (7)\nmostrar (x)', ['7']],
    ['a "x" igual (7)', I + 'a "x" igual (7)\nmostrar (x)', ['7']],
    ['se (x eh 7)', I + '"x" eh 7\nse (x eh 7) então\nmostrar ("sete")\nfim',
      ['sete']],
    ['mostrar (x igual 7)', I + '"x" eh 7\nmostrar (x igual 7)', ['sim']],
    ['mostrar (x eh igual 7)', I + '"x" eh 7\nmostrar (x eh igual 7)', ['sim']],
    ['mostrar (x é 7)', I + '"x" eh 7\nmostrar (x é 7)', ['sim']],
  ]) {
    const r = await roda(programa);
    confere('eh/igual: ' + nome, [r.out, r.erro], [esperado, '']);
  }
  // verbos variantes
  for (const [nome, programa, esperado] of [
    ['mostre', I + 'mostre "oi"', ['oi']],
    ['crie', I + 'crie uma caixinha chamada "x" com o valor 7\nmostra o x', ['7']],
    ['criar', I + 'criar uma caixinha chamada "x" com o valor 7\nmostra o x', ['7']],
    ['mude', I + '"x" eh 1\nmude o x para 9\nmostra o x', ['9']],
    ['troca', I + '"x" eh 1\ntroca o x para 9\nmostra o x', ['9']],
    ['troque', I + '"x" eh 1\ntroque o x para 9\nmostra o x', ['9']],
    ['guarde', I + 'guarde 7 em "x"\nmostra o x', ['7']],
    ['pergunte e guarde',
      I + 'pergunte "Nome?" e guarde em "nome"\nmostra o nome', ['Andrew']],
    ['pergunta guarda sem e',
      I + 'pergunta "Nome?" guarda em "nome"\nmostra o nome', ['Andrew']],
    ['repita', I + 'repita 2 vezes: mostra "oi"', ['oi', 'oi']],
    ['repete sem dois pontos', I + 'repete 2 vezes mostra "oi"', ['oi', 'oi']],
    ['adicione na lista',
      I + 'cria uma lista chamada "frutas" com "maca"\n' +
      'adicione "uva" na lista "frutas"\nmostrar (frutas)',
      ['["maca", "uva"]']],
  ]) {
    const r = await roda(programa);
    confere('verbo: ' + nome, [r.out, r.erro], [esperado, '']);
  }
  // acento faltando/sobrando e erro leve de digitacao
  for (const [nome, programa, esperado] of [
    ['móstrar', I + 'móstrar (1)', ['1']],
    ['caixínha chamáda valôr',
      I + 'cria uma caixínha chamáda "x" com o valôr 7\nmostra o x', ['7']],
    ['entao/senao sem acento',
      I + 'se (nao) entao\nmostrar (1)\nsenao\nmostrar (2)\nfim', ['2']],
    ['mostar', I + 'mostar (1)', ['1']],
    ['criia', I + 'criia uma caixinha chamada "x" com o valor 7\nmostra o x',
      ['7']],
    ['perguta', I + 'perguta "Nome?" e guarda em "nome"\nmostra o nome',
      ['Andrew']],
    ['texto entre aspas nunca corrigido', I + 'mostrar ("mostar")', ['mostar']],
    ['nome entre aspas nunca corrigido',
      I + '"criia" eh (4)\nmostrar (criia)', ['4']],
    ['caixinha com nome parecido nao e corrigida',
      I + 'a "mostar" eh igual a (3)\nmostrar (mostar)', ['3']],
  ]) {
    const r = await roda(programa);
    confere('escrita: ' + nome, [r.out, r.erro], [esperado, '']);
  }
  // ambiguo: erro em portugues com opcoes, sem executar o truque
  for (const [nome, programa] of [
    ['chae e 7', I + 'chae e 7'],
    ['chae igual 7', I + 'chae igual 7'],
  ]) {
    const r = await roda(programa);
    confere('ambiguo: ' + nome,
      [r.out, /Ficou ambíguo/.test(r.erro) && /Opções:/.test(r.erro)],
      [[], true]);
  }
  // sem importar: comportamento atual e truque ensina a importar
  for (const [nome, programa, esperado] of [
    ['obrigado continua funcionando', 'obrigado',
      ['De nada!']],
    ['mostrar x continua funcionando',
      'a "x" eh igual a (7)\nmostrar x', ['7']],
    ['chae = 7 continua funcionando', 'chae = 7\nmostrar (chae)', ['7']],
    ['expressao solta continua silenciosa no rodar',
      'a "x" eh igual a (7)\nx + 1', []],
  ]) {
    const r = await roda(programa);
    confere('sem importar, atual: ' + nome, [r.out, r.erro], [esperado, '']);
  }
  for (const [nome, programa] of [
    ['"chae" eh (7)', '"chae" eh (7)\nmostrar (chae)'],
    ['chae eh 7', 'chae eh 7'],
    ['mostra e mostra', 'mostra "oi" e mostra "tchau"'],
    ['oie', 'oie'],
    ['mostar', 'mostar (1)'],
    ['mostre', 'mostre "oi"'],
    ['multiUM_versao()', 'mostrar (multiUM_versao())'],
    ['comparacao eh curto', 'mostrar (1 eh 1)'],
    ['truque depois de comando nao executa nada',
      'mostrar (1)\n"chae" eh (7)'],
  ]) {
    const r = await roda(programa);
    confere('sem importar, ensina: ' + nome,
      [r.out, /importar \+ "multiUM"/.test(r.erro)], [[], true]);
  }
  // terminal (REPL): import fica, truque e expressao com =>
  {
    const out = [];
    const um = criarUM({ saida: t => out.push(t) });
    await um.repl('importar + multiUM');
    await um.repl('"chae" eh (7)');
    await um.repl('mostrar (chae)');
    await um.repl('chae + 1');
    confere('REPL com multiUM', out, ['7', '=> 8']);
  }

  console.log('\n' + passaram + ' passaram, ' + falharam + ' falharam');
  process.exit(falharam ? 1 : 0);
})().catch(e => { console.error('ERRO GERAL', e); process.exit(1); });
