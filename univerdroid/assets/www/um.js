/* Univerdroid — interpretador da University M+ (UM) em JavaScript.
   Nucleo compativel com UM 0.7.0: caixinhas/fichinhas ligadas, listas de 1,
   mapas/JSON, magias/recursao, tentar/pegar, perguntar, utilidades
   (incluindo seno/cosseno/tangente/pi), importar bibliotecas, extensoes
   estilo/servidor/unispeak/multiUM/video, conversa natural e aliases
   EN/ES (+ FR/DE/IT/NL via UniSpeakEngine). A extensao video desenha
   quadros RGBA de verdade num framebuffer proprio (sem canvas); gerar
   o MP4 H.264 e trabalho do host (Univerdroid no Android).
   A extensao multiUM (importar + "multiUM", com ou sem aspas) valida
   variacoes de escrita e libera truques rapidos, como "chae" eh (7).
   Reutilizavel fora do Android: const {criarUM} = require('./um.js') */
(function (global) {
'use strict';
const VERSAO_UM = '0.7.0';
const NUCLEO = 7; // nucleo_minimo inteiro do manifesto (0.7.x -> 7)
const MULTIUM_VERSAO = '0.7.0'; // versao da extensao multiUM (a da UM)

function semAcento(s){return String(s).normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();}
class ErroUM extends Error{constructor(msg,linha){super(msg);this.linha=linha;}}
class Devolver{constructor(v){this.v=v;}}
class Parar{} class Continuar{}

/* ---------------- UniSpeakEngine: mapas embutidos FR/DE/IT/NL -------- */
const UNISPEAK_EMBUTIDO = {
 fr:{'afficher':'mostrar','montrer':'mostrar','si':'se','alors':'então','sinon':'senão','fin':'fim',
  'tant que':'enquanto','répéter':'repetir','repeter':'repetir','fois':'vezes','pour chaque':'para cada',
  'dans':'em','magie':'magia','retourner':'devolver','essayer':'tentar','attraper':'pegar',
  'demander':'perguntar','importer':'importar','ajouter':'adicionar','changer':'mudar','existe':'existe',
  'est égal à':'eh igual a','est egale a':'eh igual a','égal à':'eh igual a','plus grand que':'maior que',
  'plus petit que':'menor que','différent de':'diferente de','et':'e','ou':'ou','non':'nao','oui':'sim',
  'vrai':'sim','faux':'nao','rien':'nada','arrêter':'parar','continuer':'continuar','la':'a','le':'a','à':'a',
  'de':'de','créer':'criar','une':'uma','boîte':'caixinha','boite':'caixinha','appelée':'chamada','avec la valeur':'com o valor',
  'plus grand ou égal à':'maior ou igual a','plus petit ou égal à':'menor ou igual a'},
 de:{'zeigen':'mostrar','wenn':'se','dann':'então','sonst':'senão','ende':'fim','während':'enquanto',
  'wiederholen':'repetir','mal':'vezes','für jedes':'para cada','für jede':'para cada','in':'em',
  'zauber':'magia','magie':'magia','zurückgeben':'devolver','versuchen':'tentar','fangen':'pegar',
  'fragen':'perguntar','importieren':'importar','hinzufügen':'adicionar','ändern':'mudar','existiert':'existe',
  'ist gleich':'eh igual a','größer als':'maior que','kleiner als':'menor que','verschieden von':'diferente de',
  'und':'e','oder':'ou','nicht':'nao','ja':'sim','nein':'nao','nichts':'nada','stopp':'parar','weiter':'continuar',
  'von':'de','die':'a','der':'a','das':'a','zu':'a','größer oder gleich':'maior ou igual a','kleiner oder gleich':'menor ou igual a'},
 it:{'mostrare':'mostrar','se':'se','allora':'então','altrimenti':'senão','fine':'fim','mentre':'enquanto',
  'ripetere':'repetir','volte':'vezes','per ogni':'para cada','in':'em','magia':'magia','restituire':'devolver',
  'provare':'tentar','catturare':'pegar','chiedere':'perguntar','importare':'importar','aggiungere':'adicionar',
  'cambiare':'mudar','esiste':'existe','è uguale a':'eh igual a','e uguale a':'eh igual a','uguale a':'eh igual a',
  'maggiore di':'maior que','minore di':'menor que','diverso da':'diferente de','e':'e','o':'ou','non':'nao',
  'sì':'sim','si':'sim','niente':'nada','fermare':'parar','continuare':'continuar','di':'de','la':'a','il':'a','a':'a',
  'maggiore o uguale a':'maior ou igual a','minore o uguale a':'menor ou igual a'},
 nl:{'tonen':'mostrar','laten zien':'mostrar','als':'se','dan':'então','anders':'senão','einde':'fim',
  'terwijl':'enquanto','herhalen':'repetir','keer':'vezes','voor elke':'para cada','voor elk':'para cada','in':'em',
  'magie':'magia','teruggeven':'devolver','proberen':'tentar','vangen':'pegar','vragen':'perguntar',
  'importeren':'importar','toevoegen':'adicionar','veranderen':'mudar','bestaat':'existe',
  'is gelijk aan':'eh igual a','groter dan':'maior que','kleiner dan':'menor que','verschillend van':'diferente de',
  'en':'e','of':'ou','niet':'nao','ja':'sim','nee':'nao','niets':'nada','stoppen':'parar','doorgaan':'continuar',
  'van':'de','de':'a','het':'a','aan':'a','groter of gelijk aan':'maior ou igual a','kleiner of gelijk aan':'menor ou igual a'}
};
/* Aceita formatos tolerantes do unispeak.json baixado:
   {linguas:{fr:{palavra:canonico}}}, {mapas:{...}}, {fr:{...}},
   {linguas:{fr:{palavras:{...}}}} — valores sempre texto. */
function normalizarUnispeak(json){
  const saida={};
  if(!json||typeof json!=='object')return saida;
  const raiz=json.linguas||json.mapas||json.languages||json;
  for(const lang of Object.keys(raiz)){
    let mapa=raiz[lang];
    if(!mapa||typeof mapa!=='object')continue;
    const codigo=(typeof mapa.codigo==='string'?mapa.codigo:semAcento(lang)).slice(0,2);
    const junto={};
    for(const parte of [mapa.frases,mapa.palavras,mapa.words,mapa])
      if(parte&&typeof parte==='object')
        for(const k of Object.keys(parte)) if(typeof parte[k]==='string') junto[k]=parte[k];
    saida[codigo]=junto;
  }
  return saida;
}
function mapaUnispeakCompleto(baixado){
  const extra=normalizarUnispeak(baixado); const junto={};
  for(const lang of new Set([...Object.keys(UNISPEAK_EMBUTIDO),...Object.keys(extra)]))
    junto[lang]=Object.assign({},UNISPEAK_EMBUTIDO[lang]||{},extra[lang]||{});
  return junto;
}
/* Traduz palavras fora de aspas. Frases longas primeiro. */
function detectarLingua(linha,mapas){
  const palavras=linha.replace(/"[^"]*"|'[^']*'/g,' ').split(/[^\p{L}]+/u).filter(Boolean).map(semAcento);
  let melhor=null,melhorPontos=0;
  for(const lang of Object.keys(mapas)){
    let pontos=0;
    for(const k of Object.keys(mapas[lang])){
      const alvo=semAcento(k).split(/\s+/);
      for(let i=0;i+alvo.length<=palavras.length;i++)
        if(alvo.every((w,j)=>palavras[i+j]===w))pontos+=alvo.length*2;
    }
    if(pontos>melhorPontos){melhorPontos=pontos;melhor=lang;}
  }
  return melhorPontos>0?melhor:null;
}
function traduzirLinha(linha,mapas,lingua){
  if(!lingua)lingua=detectarLingua(linha,mapas);
  if(lingua&&mapas[lingua])mapas={[lingua]:mapas[lingua]};
  // separa trechos entre aspas
  const partes=[]; let atual='',aspas=null;
  for(let i=0;i<linha.length;i++){const c=linha[i];
    if(aspas){atual+=c; if(c===aspas&&linha[i-1]!=='\\'){partes.push({t:atual,aspas:true});atual='';aspas=null;}}
    else if(c==='"'||c==="'"){if(atual)partes.push({t:atual}); atual=c; aspas=c;}
    else atual+=c;}
  if(atual)partes.push({t:atual,aspas:!!aspas});
  // tabela achatada ordenada por tamanho
  const tabela=[];
  for(const lang of Object.keys(mapas)) for(const k of Object.keys(mapas[lang]))
    tabela.push([semAcento(k),mapas[lang][k]]);
  tabela.sort((a,b)=>b[0].length-a[0].length);
  const substituicoes=[];
  return partes.map(p=>{
    if(p.aspas)return p.t;
    let texto=' '+p.t+' ';
    for(const [de,para] of tabela){
      // casa sem acento preservando o resto: compara palavra a palavra
      const palavras=texto.split(/(\s+)/);
      const alvo=de.split(/\s+/);
      for(let i=0;i<palavras.length;i++){
        if(/^\s+$/.test(palavras[i])||!palavras[i])continue;
        // tenta casar sequencia de palavras (separadas por um espaco simples no split)
        let ok=true,idx=i,conta=0;
        while(conta<alvo.length){
          if(idx>=palavras.length){ok=false;break;}
          if(/^\s+$/.test(palavras[idx])){idx++;continue;}
          const limpa=palavras[idx].replace(/^[(]+|[),]+$/g,'');
          if(semAcento(limpa)!==alvo[conta]){ok=false;break;}
          conta++; idx++;
        }
        if(ok&&conta===alvo.length){
          const primeira=palavras[i];
          const prefixo=(primeira.match(/^[(]+/)||[''])[0];
          const ultima=palavras[idx-1];
          const sufixo=(ultima.match(/[),]+$/)||[''])[0];
          substituicoes.push(para);
          palavras.splice(i,idx-i,prefixo+'\u0001'+(substituicoes.length-1)+'\u0002'+sufixo);
        }
      }
      texto=palavras.join('');
    }
    return texto.slice(1,-1).replace(/\u0001(\d+)\u0002/g,(m,n)=>substituicoes[Number(n)]);
  }).join('');
}

/* ---------------- valores ---------------- */
function ehFicha(v){return v&&typeof v==='object'&&v.__ficha;}
function ehMapa(v){return v&&typeof v==='object'&&v.__mapa;}
function novoMapa(obj){const m={__mapa:true,entradas:new Map()};if(obj)for(const k of Object.keys(obj))m.entradas.set(k,obj[k]);return m;}
function paraJS(v){
  if(ehMapa(v)){const o={};for(const[k,val]of v.entradas)o[k]=paraJS(val);return o;}
  if(ehFicha(v)){const o={};for(const[k,b]of v.campos)o[k]=paraJS(b.valor);return o;}
  if(Array.isArray(v))return v.map(paraJS);
  return v===undefined?null:v;
}
function deJS(v){
  if(Array.isArray(v))return v.map(deJS);
  if(v&&typeof v==='object'){const m=novoMapa();for(const k of Object.keys(v))m.entradas.set(k,deJS(v[k]));return m;}
  return v===undefined?null:v;
}
function mostrarValor(v){
  if(v===null||v===undefined)return'nada';
  if(v===true)return'sim'; if(v===false)return'nao';
  if(typeof v==='number')return Number.isInteger(v)?String(v):String(Math.round(v*1e10)/1e10);
  if(typeof v==='string')return v;
  if(Array.isArray(v))return'['+v.map(x=>typeof x==='string'?'"'+x+'"':mostrarValor(x)).join(', ')+']';
  if(ehFicha(v)){const ps=[...v.campos].map(([k,b])=>k+': '+(typeof b.valor==='string'?'"'+b.valor+'"':mostrarValor(b.valor)));
    return v.nome+' { '+ps.join(', ')+(ps.length?' ':'')+'}';}
  if(ehMapa(v)){const ps=[...v.entradas].map(([k,val])=>k+': '+(typeof val==='string'?'"'+val+'"':mostrarValor(val)));
    return'{ '+ps.join(', ')+(ps.length?' ':'')+'}';}
  if(v&&v.__video)return'video '+v.largura+'x'+v.altura+', '+v.fps+' fps, '+
    v.quadros+(v.quadros===1?' quadro':' quadros');
  if(v&&v.__pagina)return'pagina "'+v.titulo+'"';
  if(v&&v.__elemento)return'elemento '+v.tipo;
  return String(v);
}
function verdade(v){return !(v===false||v===null||v===undefined||v===0||v==='');}
function iguais(a,b){
  if(Array.isArray(a)&&Array.isArray(b))return a.length===b.length&&a.every((x,i)=>iguais(x,b[i]));
  if(ehMapa(a)&&ehMapa(b))return JSON.stringify(paraJS(a))===JSON.stringify(paraJS(b));
  return a===b;
}

/* ---------------- tokenizador de expressao ---------------- */
function tokenizar(s,linha){
  const toks=[];let i=0;
  while(i<s.length){const c=s[i];
    if(/\s/.test(c)){i++;continue;}
    if(c==='"'||c==="'"){let j=i+1,out='';while(j<s.length&&s[j]!==c){if(s[j]==='\\'&&j+1<s.length){const n=s[j+1];out+=n==='n'?'\n':n==='t'?'\t':n;j+=2;}else out+=s[j++];}
      if(j>=s.length)throw new ErroUM('Texto sem fechar as aspas. Dica: feche com '+c,linha);
      toks.push({t:'texto',v:out});i=j+1;continue;}
    if(/[0-9]/.test(c)){let j=i;while(j<s.length&&/[0-9.]/.test(s[j]))j++;toks.push({t:'numero',v:parseFloat(s.slice(i,j))});i=j;continue;}
    if(/[\p{L}_]/u.test(c)){let j=i;while(j<s.length&&/[\p{L}\p{N}_]/u.test(s[j]))j++;toks.push({t:'nome',v:s.slice(i,j)});i=j;continue;}
    const dois=s.slice(i,i+2);
    if(['==','!=','>=','<='].includes(dois)){toks.push({t:'op',v:dois});i+=2;continue;}
    if('+-*/%()[]{},:.<>=!'.includes(c)){toks.push({t:'op',v:c});i++;continue;}
    throw new ErroUM('Caractere estranho: "'+c+'"',linha);
  }
  toks.push({t:'fim'});return toks;
}
const FRASES_COMP=[
 [['maior','ou','igual','a'],'>='],[['menor','ou','igual','a'],'<='],
 [['greater','or','equal','to'],'>='],[['less','or','equal','to'],'<='],
 [['mayor','o','igual','a'],'>='],[['menor','o','igual','a'],'<='],
 [['eh','igual','a'],'=='],[['e','igual','a'],'=='],[['igual','a'],'=='],
 [['is','equal','to'],'=='],[['is','equal','a'],'=='],[['equal','to'],'=='],
 [['es','igual','a'],'=='],[['maior','que'],'>'],[['menor','que'],'<'],
 [['greater','than'],'>'],[['less','than'],'<'],[['mayor','que'],'>'],[['menor','que'],'<'],
 [['is','greater','than'],'>'],[['is','less','than'],'<'],[['es','mayor','que'],'>'],[['es','menor','que'],'<'],
 [['is','greater','or','equal','to'],'>='],[['is','less','or','equal','to'],'<='],
 [['diferente','de'],'!='],[['different','from'],'!='],[['diferente','a'],'!='],
 [['maior','ou','igual'],'>='],[['menor','ou','igual'],'<=']
];
// somente com a extensao multiUM importada
const FRASES_COMP_MULTI=[
 [['eh','maior','que'],'>'],[['eh','menor','que'],'<'],
 [['eh','diferente','de'],'!='],[['eh','igual'],'=='],
 [['eh'],'=='],[['igual'],'==']
];
class ParserExpr{
  constructor(s,linha,multiUM){this.toks=tokenizar(s,linha);this.i=0;this.linha=linha;
    this.multiUM=!!multiUM;}
  peek(k){return this.toks[this.i+(k||0)]||{t:'fim'};}
  next(){return this.toks[this.i++];}
  erro(m){throw new ErroUM(m,this.linha);}
  nomeEh(palavras){ // palavras sem acento, a partir do cursor
    for(let k=0;k<palavras.length;k++){const t=this.peek(k);
      if(t.t!=='nome'||semAcento(t.v)!==palavras[k])return false;}return true;}
  parse(){const e=this.ou();if(this.peek().t!=='fim')this.erro('Nao entendi o fim da expressao perto de "'+(this.peek().v||'')+'".');return e;}
  ou(){let e=this.e();while(this.nomeEh(['ou'])||this.nomeEh(['or'])||this.nomeEh(['o'])&&false){this.next();e={k:'ou',a:e,b:this.e()};}return e;}
  e(){let e=this.comp();while(this.nomeEh(['e'])||this.nomeEh(['and'])||this.nomeEh(['y'])){this.next();e={k:'e',a:e,b:this.comp()};}return e;}
  comp(){let e=this.soma();
    for(;;){let op=null;
      // multiUM: "eh"/"igual" sozinhos tambem comparam (o "e" logico
      // continua logico dentro da expressao, sem ambiguidade)
      if(this.multiUM&&this.peek().t==='nome'&&this.peek().v==='é'){op='==';this.i++;}
      if(this.multiUM&&!op)for(const[frase,o]of FRASES_COMP_MULTI)
        if(this.nomeEh(frase)){op=o;this.i+=frase.length;break;}
      if(!op)for(const[frase,o]of FRASES_COMP)if(this.nomeEh(frase)){op=o;this.i+=frase.length;break;}
      if(!op&&this.peek().t==='op'&&['==','!=','>=','<=','>','<'].includes(this.peek().v))op=this.next().v;
      if(!op)return e;
      e={k:'comp',op,a:e,b:this.soma()};}
  }
  soma(){let e=this.prod();while(this.peek().t==='op'&&(this.peek().v==='+'||this.peek().v==='-')){
      // "(campo) - de (ficha)" ja tratado no primario; aqui '-' e conta
      const op=this.next().v;e={k:'bin',op,a:e,b:this.prod()};}return e;}
  prod(){let e=this.unario();while(this.peek().t==='op'&&['*','/','%'].includes(this.peek().v)){
      const op=this.next().v;e={k:'bin',op,a:e,b:this.unario()};}return e;}
  unario(){
    if(this.peek().t==='op'&&this.peek().v==='-'){this.next();return{k:'neg',a:this.unario()};}
    if(this.nomeEh(['nao'])||this.nomeEh(['not'])||this.nomeEh(['no'])){
      // "nao" sozinho (fim, fecha parentese, e/ou...) e o valor falso;
      // com algo depois, e negacao: nao (x), nao sim
      const depois=this.peek(1);
      const sozinho=depois.t==='fim'||
        (depois.t==='op'&&[')',']','}',',',':'].includes(depois.v))||
        (depois.t==='nome'&&['e','ou','and','or','y'].includes(semAcento(depois.v)));
      if(!sozinho){this.next();return{k:'nao',a:this.unario()};}
    }
    return this.posfixo();
  }
  posfixo(){let e=this.primario();
    for(;;){
      if(this.peek().t==='op'&&this.peek().v==='['){this.next();const idx=this.ou();
        if(!(this.peek().t==='op'&&this.peek().v===']'))this.erro('Faltou fechar o colchete ].');this.next();
        e={k:'indice',a:e,b:idx};continue;}
      if(this.peek().t==='op'&&this.peek().v==='.'){this.next();const n=this.next();
        if(n.t!=='nome')this.erro('Depois do ponto vem o nome do campo.');e={k:'campo',a:e,nome:n.v};continue;}
      break;}
    return e;
  }
  primario(){
    const t=this.next();
    if(t.t==='numero')return{k:'lit',v:t.v};
    if(t.t==='texto')return{k:'lit',v:t.v};
    if(t.t==='op'&&t.v==='('){
      // (campo) - de (ficha)
      if(this.peek().t==='nome'&&this.peek(1).t==='op'&&this.peek(1).v===')'&&
         this.peek(2).t==='op'&&this.peek(2).v==='-'&&this.peek(3).t==='nome'&&
         ['de','from'].includes(semAcento(this.peek(3).v))){
        const campo=this.next().v;this.next();this.next();this.next();
        return{k:'campo',a:this.unario(),nome:campo};
      }
      const e=this.ou();
      // virgula decimal: (3,5)
      if(e.k==='lit'&&typeof e.v==='number'&&this.peek().t==='op'&&this.peek().v===','&&
         this.peek(1).t==='numero'&&this.peek(2).t==='op'&&this.peek(2).v===')'){
        this.next();const dec=this.next().v;this.next();
        return{k:'lit',v:parseFloat(String(e.v)+'.'+String(dec).padStart(1,'0'))};
      }
      if(!(this.peek().t==='op'&&this.peek().v===')'))this.erro('Faltou fechar o parentese ).');
      this.next();return e;
    }
    if(t.t==='op'&&t.v==='['){const itens=[];
      if(!(this.peek().t==='op'&&this.peek().v===']')){itens.push(this.ou());
        while(this.peek().t==='op'&&this.peek().v===','){this.next();itens.push(this.ou());}}
      if(!(this.peek().t==='op'&&this.peek().v===']'))this.erro('Faltou fechar a lista ].');
      this.next();return{k:'lista',itens};}
    if(t.t==='op'&&t.v==='{'){const pares=[];
      if(!(this.peek().t==='op'&&this.peek().v==='}')){
        for(;;){const chave=this.next();
          if(chave.t!=='texto'&&chave.t!=='nome')this.erro('No mapa, a chave vai entre aspas: {"nome": valor}');
          if(!(this.peek().t==='op'&&this.peek().v===':'))this.erro('No mapa faltou os dois pontos: {"nome": valor}');
          this.next();pares.push([chave.v,this.ou()]);
          if(this.peek().t==='op'&&this.peek().v===','){this.next();continue;}break;}}
      if(!(this.peek().t==='op'&&this.peek().v==='}'))this.erro('Faltou fechar o mapa }.');
      this.next();return{k:'mapa',pares};}
    if(t.t==='nome'){
      const n=semAcento(t.v);
      if(['sim','verdadeiro','yes','true','si'].includes(n))return{k:'lit',v:true};
      if(['nao','falso','no','false'].includes(n))return{k:'lit',v:false};
      if(['nada','nothing','none','ninguno'].includes(n))return{k:'lit',v:null};
      if(this.peek().t==='op'&&this.peek().v==='('){this.next();const args=[];
        if(!(this.peek().t==='op'&&this.peek().v===')')){args.push(this.ou());
          while(this.peek().t==='op'&&this.peek().v===','){this.next();args.push(this.ou());}}
        if(!(this.peek().t==='op'&&this.peek().v===')'))this.erro('Faltou fechar o parentese da chamada '+t.v+'(...).');
        this.next();return{k:'chamada',nome:t.v,args};}
      return{k:'var',nome:t.v};
    }
    this.erro('Expressao incompleta ou estranha perto de "'+(t.v||'fim')+'".');
  }
}
const CACHE_EXPR=new Map();
function parseExpr(s,linha,multiUM){
  const chave=(multiUM?'m:':'n:')+s;
  let arvore=CACHE_EXPR.get(chave);
  if(!arvore){
    arvore=new ParserExpr(s,linha,multiUM).parse();
    if(CACHE_EXPR.size>=5000)CACHE_EXPR.clear();
    CACHE_EXPR.set(chave,arvore);
  }
  return arvore;
}

/* ---------------- conversa natural -> UM classica ---------------- */
function conversaParaUM(linha){
  const t=linha.trim();
  let m;
  // saudacao/pedido antes do comando: "oi, cria...", "por favor, mostra..."
  m=t.match(/^(?:oi|ola|olá|ei|opa|por\s+favor|me)\s*,\s*(.+)$/i);
  if(m)return conversaParaUM(m[1]);
  if(/^(oi|ola|olá|ei|opa)[!.]*$/i.test(t))
    return ['mostrar ("Oi! Que bom te ver.")'];
  if(/^(obrigado|obrigada|valeu)[!.]*$/i.test(t))
    return ['mostrar ("De nada!")'];
  if(/^(tchau|adeus)[!.]*$/i.test(t))
    return ['mostrar ("Tchau! Ate logo.")'];
  m=t.match(/^cria(?:r)?\s+(?:uma?\s+)?caixinha\s+(?:chamad[ao]\s+)?"([^"]+)"\s+(?:com\s+o\s+valor|com\s+a\s+valor|valendo|com|de|igual\s+a)\s+(.+)$/i);
  if(m)return['a "'+m[1]+'" eh igual a ('+m[2].replace(/[.]$/,'')+')'];
  m=t.match(/^cria(?:r)?\s+(?:uma?\s+)?fichinha\s+(?:chamad[ao]\s+)?"([^"]+)"/i);
  if(m)return['a "'+m[1]+'" existe'];
  m=t.match(/^cria(?:r)?\s+(?:uma?\s+)?lista\s+(?:chamad[ao]\s+)?"([^"]+)"\s+com\s+(.+)$/i);
  if(m)return['a "'+m[1]+'" eh igual a (['+m[2].replace(/[.]$/,'')+'])'];
  m=t.match(/^cria(?:r)?\s+(?:uma?\s+)?lista\s+(?:chamad[ao]\s+)?"([^"]+)"\s*[!.]?$/i);
  if(m)return['a "'+m[1]+'" eh igual a ([])'];
  m=t.match(/^adiciona\s+(.+?)\s+na\s+lista\s+"([^"]+)"/i);
  if(m)return['adicionar ('+m[1]+') em "'+m[2]+'"'];
  m=t.match(/^para\s+cada\s+"?([\p{L}_][\p{L}\p{N}_]*)"?\s+da\s+lista\s+"?([\p{L}_][\p{L}\p{N}_]*)"?\s*:\s*(.+)$/iu);
  if(m)return['para cada "'+m[1]+'" em "'+m[2]+'"'].concat(conversaParaUM(m[3])).concat(['fim']);
  m=t.match(/^(aumenta|diminui)\s+(?:o\s+|a\s+)?"?([\p{L}_][\p{L}\p{N}_]*)"?\s+em\s+(.+)$/iu);
  if(m)return['mudar "'+m[2]+'" para ('+m[2]+(m[1].toLowerCase()==='aumenta'?' + ':' - ')+m[3].replace(/[.]$/,'')+')'];
  m=t.match(/^guarda\s+(.+?)\s+em\s+"([^"]+)"/i);
  if(m)return['a "'+m[2]+'" eh igual a ('+m[1]+')'];
  m=t.match(/^apaga\s+(?:a\s+caixinha\s+|o\s+|a\s+)?"([^"]+)"/i);
  if(m)return['a "'+m[1]+'" eh igual a (nada)'];
  m=t.match(/^pergunta\s+"([^"]+)"\s+e\s+guarda\s+(?:em|na\s+caixinha|no)\s+"([^"]+)"/i);
  if(m)return['a "'+m[2]+'" eh igual a (perguntar("'+m[1]+'"))'];
  m=t.match(/^repete\s+(\d+)\s+(?:vezes|fois|mal|volte|keer)\s*:\s*(.+)$/i);
  if(m)return['repetir ('+m[1]+') vezes'].concat(conversaParaUM(m[2])).concat(['fim']);
  m=t.match(/^repete\s+(\d+)\s+(?:vezes|fois|mal|volte|keer)\s*$/i);
  if(m)return['repetir ('+m[1]+') vezes'];
  m=t.match(/^se\s+(.+?),\s*(mostra|mostrar)\s+(.+)$/i);
  if(m){let cond=m[1].trim();
    cond=cond.replace(/^(o|a)\s+/i,'').replace(/\s+for\s+/i,' ')
      .replace(/\s+(?:eh|é|e)\s+(maior|menor|igual|diferente)\b/i,' $1').replace(/\s+(?:eh|é|e)$/i,'');
    return['se ('+cond+') então'].concat(conversaParaUM('mostra '+m[3])).concat(['fim']);}
  m=t.match(/^muda\s+(?:o\s+|a\s+)?"?([\p{L}_][\p{L}\p{N}_]*)"?\s+para\s+(.+)$/iu);
  if(m)return['mudar "'+m[1]+'" para ('+m[2].replace(/[.]$/,'')+')'];
  m=t.match(/^mostra\s+(?:o\s+|a\s+)?([\p{L}_][\p{L}\p{N}_]*)\s*[!.]?$/iu);
  if(m)return['mostrar ('+m[1]+')'];
  m=t.match(/^mostra\s+(".*")\s*[!.]?$/i);
  if(m)return['mostrar ('+m[1]+')'];
  m=t.match(/^mostra\s+(.+)$/i);
  if(m&&!/^\(/.test(m[1]))return['mostrar ('+m[1].replace(/[.]$/,'')+')'];
  m=t.match(/^quanto\s+(?:é|eh|e)\s+(.+?)\??$/i);
  if(m)return['mostrar ('+m[1]+')'];
  m=t.match(/^adiciona\s+(?:a\s+caixinha\s+|a\s+)?"([^"]+)"\s+(?:na|à|a|para\s+o|para\s+a)\s+(?:fichinha\s+|a\s+)?"([^"]+)"/i);
  if(m)return['adicionar a "'+m[1]+'" a "'+m[2]+'"'];
  return[linha];
}

/* ---------------- varios comandos numa linha so ----------------
   Divide uma linha fisica em comandos, consciente de aspas e da
   profundidade de ()/[]/{}: corta antes de um inicio de comando
   conhecido (classico, conversa, EN/ES; UniSpeak ja traduzido antes)
   somente quando o trecho anterior esta "completo" (nao termina em
   operador, virgula, entao de conversa, e/ou, eh igual a etc.).
   ';' em profundidade 0 separa; '-- mostrar' abre comando novo;
   '-- texto' e '#' comentam ate o fim da linha. Assim colar o
   programa inteiro numa linha so funciona igual a linha a linha. */
const INICIOS_COMANDO=[
  [/^(senão|senao|else|sino|si\s+no)\s+(se|if|si)\b/i,'senaoSe'],
  [/^(para\s+cada|for\s+each)\b/i,'paraCada'],
  [/^(dar\s+erro|dar\s+error|throw)\b/i,'darErro'],
  [/^(a|the|la|o)\s+"[^"]+"\s+(eh\s+igual\s+a|é\s+igual\s+a|is\s+equal\s+(to|a)|es\s+igual\s+a|existe|exists|=)/i,'criar'],
  [/^(mostrar|show)\b/i,'mostrar'],
  [/^(importar|import|usar|use)\s*\+\s*"?multium"?\b/i,'importarMulti'],
  [/^(importar|import|usar|use)\s*\+\s*"?v[ií]deo"?\b/i,'importarVideo'],
  [/^(importar|import|usar|use|importer|importieren|importare|importeer)\s*\+?\s*"/i,'importar'],
  [/^(mudar|change|cambiar)\s+"/i,'mudar'],
  [/^(adicionar|add|añadir|anadir|colocar)\b/i,'adicionar'],
  [/^(se|if|si)\b/i,'se'],
  [/^(senão|senao|else|sino|sinon)\b/i,'senao'],
  [/^(fim|end|fin)\b/i,'fim'],
  [/^(enquanto|while|mientras)\b/i,'enquanto'],
  [/^(repetir|repeat)\b/i,'repetir'],
  [/^(magia|magic)\s+[\p{L}_][\p{L}\p{N}_]*\s*\(/iu,'magia'],
  [/^(tentar|try|intentar)\b/i,'tentar'],
  [/^(pegar|catch|atrapar|capturar)\s+"/i,'pegar'],
  [/^(devolver|return)\b/i,'devolver'],
  [/^(parar|stop|break)\b/i,'parar'],
  [/^(continuar|continue)\b/i,'continuar'],
  // conversa natural
  [/^(cria|criar)\s+(uma?\s+)?(caixinha|fichinha|lista)\b/i,'cria'],
  [/^mostra\b/i,'mostra'],
  [/^muda\b/i,'muda'],
  [/^pergunta\s+"/i,'pergunta'],
  [/^repete\s+\d/i,'repete'],
  [/^guarda\b/i,'guarda'],
  [/^apaga\b/i,'apaga'],
  [/^adiciona\b/i,'adiciona'],
  [/^(aumenta|diminui)\b/i,'aumenta'],
  [/^quanto\s+(é|eh|e)\b/i,'quanto'],
  [/^(oi|olá|ola|ei|opa|obrigado|obrigada|valeu|tchau|adeus)\b/i,'saudacao'],
  // atribuicao solta e chamada de magia solta (a (5), para (5) nao sao
  // chamada: sao o fim de eh igual a / mudar para)
  [/^[\p{L}_][\p{L}\p{N}_]*\s*=(?!=)/iu,'atribuir'],
  [/^(?!(?:a|o|e|ou|de|em|para|com|que|is|es|eh|é|igual|maior|menor|diferente|vezes|valor|lista|caixinha|fichinha|chamada|existe|entao|então|senao|senão|the|la|el|uma|um|una|se|if|si)\s*\()[\p{L}_][\p{L}\p{N}_]*\s*\(/iu,'chamada'],
];
// inicios que so existem com a extensao multiUM importada
const INICIOS_MULTI=[
  [/^(mostre|crie|mude|troque|guarde|pergunte|repita|adicione)\b/i,'multiVerbo'],
  [/^troca\s+(o\s+|a\s+|")/i,'multiVerbo'],
  [/^(oie|eae)\b/i,'multiSaudacao'],
  [/^por\s+favor\b/i,'multiGentileza'],
  [/^"[^"]+"\s+(?:(?:eh|e|igual)\b|é(?=[\s(=])|=)/i,'multiTruque'],
  [/^(a|o)\s+"[^"]+"\s+(?:(?:eh|e|igual)\b|é(?=[\s(=]))/i,'multiTruque'],
  [/^(?!(?:se|enquanto|mostrar|mostra|sim|nao|nada|e|ou|eh|é|igual|maior|menor|diferente|entao|então|senao|senão|fim|vezes|para|com|de|em|que|chamada|valor|lista|caixinha|fichinha)\b)[\p{L}_][\p{L}\p{N}_]*\s+(?:(?:eh|igual\s+a)\b|é(?=[\s(]))/iu,'multiTruque'],
];
function inicioDeComando(resto,multiUM,conhecidos){
  if(multiUM){
    for(const[re,kind]of INICIOS_MULTI)if(re.test(resto))return kind;
    // verbo com erro leve de digitacao (mostar, criia, perguta)
    const m=resto.match(/^([\p{L}_][\p{L}\p{N}_]*)\b/u);
    if(m&&!(conhecidos&&conhecidos.has(m[1]))){
      const fam=familiaDoErroLeve(m[1]);
      if(typeof fam==='string'&&['mostrar','cria','muda','guarda','pergunta','repete','adiciona']
        .includes(fam))return 'multiTypo';
    }
  }
  for(const[re,kind]of INICIOS_COMANDO)if(re.test(resto))return kind;
  return null;
}
// cabecalho classico terminado em ':' espera o corpo como comando
// seguinte; conversa (repete..., para cada ... da lista ...:) nao,
// porque o corpo faz parte da frase e o conversaParaUM gera o fim.
function cabecalhoClassico(t){
  if(/^(repetir|repeat|magia|magic|se|if|si|enquanto|while|mientras|tentar|try|intentar|pegar|catch|atrapar|capturar|senão|senao|else|sino)\b/i.test(t))return true;
  if(/^(para\s+cada|for\s+each)\b/i.test(t)&&!/\bda\s+lista\b/i.test(t))return true;
  return false;
}
const PALAVRAS_INCOMPLETAS=new Set(['e','ou','and','or','y','a','o','de','em','para',
  'com','por','que','eh','is','es','igual','equal','maior','menor','diferente','for',
  'greater','less','different','than','to','from','in','en','con','chamada','chamado',
  'llamada','llamado','valor','value','da','do','na','no','ao','the','la','el','uma','um','una',
  'muito','depois']);
const VERBOS_ESPERANDO=new Set(['mostrar','show','mostra','mudar','change','cambiar',
  'muda','adicionar','add','colocar','adiciona','importar','import','usar','use','cria',
  'criar','pergunta','repete','repetir','repeat','enquanto','while','mientras','se','if',
  'si','magia','magic','pegar','catch','guarda','apaga','aumenta','diminui','quanto','para','dar',
  'mostre','crie','mude','troca','troque','guarde','pergunte','repita','adicione']);
function trechoCompleto(seg,proximo){
  const t=seg.trim();
  if(!t)return false;
  // se "chata" então "legal" fim: o fim fica junto (forma de uma linha)
  if(proximo==='fim'&&/^(se|if|si)\b/i.test(t)&&
     /\b(então|entao|then|entonces)\b/i.test(t))return false;
  // multiUM: "por favor" acompanha o comando; "pergunta ... guarda em"
  // sem o "e" tambem fica junto
  if(proximo==='multiGentileza'||/^por\s+favor$/i.test(t))return false;
  if((proximo==='guarda'||proximo==='multiVerbo')&&
     /^(pergunta|pergunte)\s+"/i.test(t))return false;
  // devolver/dar erro esperam o valor: nao cortar numa chamada solta
  if((proximo==='chamada'||proximo==='atribuir')&&
     /^(devolver|return|dar\s+erro|dar\s+error|throw)$/i.test(t))return false;
  if(/:$/.test(t))return cabecalhoClassico(t);
  if(/[+\-*\/%=<>,.(\[{]$/.test(t))return false;
  if(/[\p{L}_]$/u.test(t)){
    const palavras=t.match(/[\p{L}_][\p{L}\p{N}_]*/gu)||[];
    const ultima=palavras.length?semAcento(palavras[palavras.length-1]):'';
    // se (sim) então | senão se ... então: o corpo e o comando seguinte
    if(['entao','then','entonces'].includes(ultima))
      return /^(se|if|si|senão|senao|else|sino)\b/i.test(t);
    // repetir (3) vezes mostrar... corta; repete 3 vezes mostra...
    // (conversa, sem dois pontos) fica junto
    if(['vezes','times','veces'].includes(ultima))return !/^(repete|repita)\b/i.test(t);
    if(PALAVRAS_INCOMPLETAS.has(ultima))return false;
    if(palavras.length===1&&VERBOS_ESPERANDO.has(ultima))return false;
  }
  return true;
}
function dividirLinha(linha,multiUM,conhecidos){
  const segmentos=[];let atual='',aspas=null,prof=0;
  const fechar=()=>{const t=atual.trim();if(t)segmentos.push(t);atual='';};
  for(let i=0;i<linha.length;i++){
    const c=linha[i];
    if(aspas){atual+=c;if(c===aspas&&linha[i-1]!=='\\')aspas=null;continue;}
    if(c==='"'||c==="'"){aspas=c;atual+=c;continue;}
    if('([{'.includes(c)){prof++;atual+=c;continue;}
    if(')]}'.includes(c)){prof=Math.max(0,prof-1);atual+=c;continue;}
    if(prof===0){
      if(c==='#'){fechar();return segmentos;} // comentario ate o fim
      if(c===';'){fechar();continue;}
      if(c==='-'&&linha[i+1]==='-'){
        const prev=i>0?linha[i-1]:'';
        // so e marcador/comentario no comeco, depois de espaco ou
        // depois de comando fechado; 10--2 continua sendo conta
        if(!atual.trim()||/\s/.test(prev)||')]}"\''.includes(prev)){
          if(/^\s*(mostrar|show)\b/i.test(linha.slice(i+2))){
            if(atual.trim()&&trechoCompleto(atual,'mostrar'))fechar();
            if(!atual.trim()){atual='--';i++;continue;}
          }else{fechar();return segmentos;} // -- texto: comentario
        }
      }
      if(/[\p{L}_]/u.test(c)&&atual.trim()){
        const prev=i>0?linha[i-1]:'';
        if(!/[\p{L}\p{N}_]/u.test(prev)&&prev!=='.'){
          const kind=inicioDeComando(linha.slice(i),multiUM,conhecidos);
          // senão se / else if / si no si: o se fica com o senão
          if(kind&&trechoCompleto(atual,kind)&&
             !(kind==='se'&&/^(senão|senao|else|sino|si\s+no)$/i.test(atual.trim())))fechar();
        }
      }
    }
    atual+=c;
  }
  fechar();
  return segmentos;
}

/* ---------------- multiUM (extensao) ----------------
   Com importar + "multiUM" (aspas opcionais, caixa variada), o
   programa aceita variacoes de escrita e truques rapidos:
   saudacoes (oie, eae), gentilezas (por favor, valeu), "e"/"é" como
   "eh", igual/igual a, acento faltando ou sobrando em palavra-chave,
   verbos (mostre, crie, troque, guarde, pergunte, repita, adicione),
   erro leve de digitacao em palavra-chave longa (mostar, criia,
   perguta) e truques como "chae" eh (7), chae eh 7, mostrar chae,
   mostra "oi" e mostra "tchau" e expressao solta mostrando o valor.
   Nome e texto entre aspas nunca sao corrigidos; nome conhecido
   (caixinha/magia existente) tambem nao. Forma ambigua da erro em
   portugues com as opcoes. Sem importar, truque reconhecivel da
   erro ensinando a importar, sem executar nada do programa. */
const MULTI_FAMILIAS=[
  ['mostrar',['mostrar','mostra','mostre']],
  ['cria',['cria','crie','criar']],
  ['muda',['muda','mude','mudar','troca','troque']],
  ['guarda',['guarda','guarde']],
  ['pergunta',['pergunta','pergunte']],
  ['repete',['repete','repita','repetir']],
  ['adiciona',['adiciona','adicione','adicionar']],
  ['caixinha',['caixinha']],['fichinha',['fichinha']],
  ['chamada',['chamada','chamado']],['lista',['lista']],
  ['vezes',['vezes']],['valor',['valor']],['existe',['existe']],
  ['enquanto',['enquanto']],['devolver',['devolver']],
  ['tentar',['tentar']],['pegar',['pegar']],['importar',['importar']],
  ['magia',['magia']],['continuar',['continuar']],['parar',['parar']],
  ['igual',['igual']],['maior',['maior']],['menor',['menor']],
  ['diferente',['diferente']],['obrigado',['obrigado','obrigada']],
  ['então',['entao']],['senão',['senao']],
];
const MULTI_FORMAS={}; // forma sem acento -> familia
for(const[fam,formas]of MULTI_FAMILIAS)for(const f of formas)MULTI_FORMAS[f]=fam;
// acento faltando/sobrando: forma sem acento -> forma canonica
const MULTI_ACENTO={mostrar:'mostrar',mostra:'mostra',mostre:'mostre',
  cria:'cria',crie:'crie',criar:'criar',caixinha:'caixinha',
  fichinha:'fichinha',chamada:'chamada',chamado:'chamado',lista:'lista',
  valor:'valor',vezes:'vezes',muda:'muda',mude:'mude',mudar:'mudar',
  troca:'troca',troque:'troque',guarda:'guarda',guarde:'guarde',
  pergunta:'pergunta',pergunte:'pergunte',repete:'repete',repita:'repita',
  repetir:'repetir',adiciona:'adiciona',adicione:'adicione',
  adicionar:'adicionar',enquanto:'enquanto',devolver:'devolver',
  tentar:'tentar',pegar:'pegar',importar:'importar',existe:'existe',
  magia:'magia',continuar:'continuar',parar:'parar',igual:'igual',
  maior:'maior',menor:'menor',diferente:'diferente',obrigado:'obrigado',
  obrigada:'obrigada',entao:'então',senao:'senão',se:'se',fim:'fim',a:'a'};
// verbos variantes -> forma da conversa natural
const MULTI_VERBOS={mostre:'mostra',crie:'cria',mude:'muda',troca:'muda',
  troque:'muda',guarde:'guarda',pergunte:'pergunta',repita:'repete',
  adicione:'adiciona'};
const MULTI_ESTRUTURAIS=new Set(['caixinha','fichinha','chamada','lista',
  'vezes','valor','existe','enquanto','devolver','tentar','importar',
  'magia','continuar','diferente','igual','maior','menor','obrigado',
  'pegar','parar','então','senão']);
const MULTI_RESERVADAS=new Set(['se','enquanto','mostrar','mostra','mostre',
  'cria','crie','criar','muda','mude','mudar','troca','troque','guarda',
  'guarde','pergunta','pergunte','repete','repita','repetir','adiciona',
  'adicione','adicionar','sim','nao','nada','e','ou','a','o','de','em',
  'para','com','que','eh','igual','maior','menor','diferente','magia',
  'fim','senao','senão','entao','então','importar','devolver','tentar',
  'pegar','parar','continuar','existe','oi','oie','eae','ola','olá','ei',
  'opa','obrigado','obrigada','valeu','tchau','adeus']);
// distancia de edicao 1 (troca de letras vizinhas tambem conta)
function distanciaLeve(a,b){
  if(a===b)return false;
  const la=a.length,lb=b.length;
  if(Math.abs(la-lb)>1)return false;
  if(la===lb){
    const dif=[];
    for(let i=0;i<la;i++)if(a[i]!==b[i])dif.push(i);
    if(dif.length===1)return true;
    return dif.length===2&&dif[1]===dif[0]+1&&
      a[dif[0]]===b[dif[1]]&&a[dif[1]]===b[dif[0]];
  }
  const curto=la<lb?a:b,longo=la<lb?b:a;
  let i=0,j=0,pulou=false;
  while(i<curto.length&&j<longo.length){
    if(curto[i]===longo[j]){i++;j++;}
    else if(!pulou){pulou=true;j++;}
    else return false;
  }
  return true;
}
// familia da palavra-chave a distancia 1; lista se ambigua; null se nao
function familiaDoErroLeve(palavra){
  const base=semAcento(palavra);
  if(base.length<5||MULTI_FORMAS[base])return null;
  const achadas=[];
  for(const[fam,formas]of MULTI_FAMILIAS)
    if(formas.some(f=>distanciaLeve(base,f)))achadas.push(fam);
  if(!achadas.length)return null;
  return achadas.length===1?achadas[0]:achadas;
}
function foraDeAspas(seg){
  return seg.replace(/"[^"]*"|'[^']*'/g,m=>' '.repeat(m.length));
}
// corrige acento e erro leve so fora de aspas e fora de parenteses
function corrigirPalavrasMulti(seg,conhecidos,numero){
  let saida='',aspas=null,prof=0,primeiro=true;
  for(let i=0;i<seg.length;){
    const c=seg[i];
    if(aspas){saida+=c;if(c===aspas&&seg[i-1]!=='\\')aspas=null;i++;continue;}
    if(c==='"'||c==="'"){aspas=c;saida+=c;i++;continue;}
    if('([{'.includes(c))prof++;
    if(')]}'.includes(c))prof=Math.max(0,prof-1);
    if(prof===0&&/[\p{L}_]/u.test(c)){
      let j=i;while(j<seg.length&&/[\p{L}\p{N}_]/u.test(seg[j]))j++;
      const palavra=seg.slice(i,j),base=semAcento(palavra);
      const depois=seg.slice(j).replace(/^\s+/,'');
      let troca=null;
      if(!(conhecidos&&conhecidos.has(palavra))){
        if(MULTI_ACENTO[base]&&palavra.toLowerCase()!==MULTI_ACENTO[base])
          troca=MULTI_ACENTO[base];
        else if(!MULTI_FORMAS[base]&&base.length>=5&&(primeiro||depois[0]!=='(')){
          const fam=familiaDoErroLeve(palavra);
          const exprSolta=primeiro&&/^[+\-*\/%=<>.[]/.test(depois);
          if(fam&&!exprSolta&&(primeiro||
             (Array.isArray(fam)?fam:[fam]).every(f=>MULTI_ESTRUTURAIS.has(f)))){
            if(Array.isArray(fam))
              throw new ErroUM('Ficou ambíguo: "'+palavra+'" pode ser '+
                fam.map(f=>'"'+f+'"').join(' ou ')+
                '. Opções: escreva a palavra inteira do jeito que você quis dizer.',numero);
            troca=fam;
          }
        }
      }
      saida+=troca||palavra;primeiro=false;i=j;continue;
    }
    saida+=c;i++;
  }
  return saida;
}
const RE_COMANDO_MULTI=/^(mostrar|mostra|mostre|cria|crie|criar|muda|mude|troca|troque|mudar|adiciona|adicione|adicionar|pergunta|pergunte|repete|repita|guarda|guarde|aumenta|diminui|apaga|importar|oie|eae|oi|ola|olá|ei|opa|obrigado|obrigada|valeu|tchau)\b/i;
// "mostra \"oi\" e mostra \"tchau\"" vira dois comandos; o "e" logico
// dentro de expressao (mostrar (sim e nao), x = sim e nao) nao separa
function dividirComandoE(seg){
  let aspas=null,prof=0;
  for(let i=0;i<seg.length;i++){
    const c=seg[i];
    if(aspas){if(c===aspas&&seg[i-1]!=='\\')aspas=null;continue;}
    if(c==='"'||c==="'"){aspas=c;continue;}
    if('([{'.includes(c)){prof++;continue;}
    if(')]}'.includes(c)){prof=Math.max(0,prof-1);continue;}
    if(prof!==0||(c!=='e'&&c!=='E'))continue;
    if(!/\s/.test(seg[i-1]||'')||!/\s/.test(seg[i+1]||''))continue;
    const lhs=seg.slice(0,i).trim();
    const rhs=seg.slice(i+1).trim().replace(/^depois\s+/i,'');
    if(/^(pergunta|pergunte|se|enquanto)\b/i.test(lhs))continue;
    if(/:$/.test(lhs)||/^repete\s+\d+\s+vezes$/i.test(lhs))continue;
    const lhsComando=RE_COMANDO_MULTI.test(lhs)||/^por\s+favor\b/i.test(lhs)||
      /^"[^"]+"/.test(lhs)||/^a\s+"/i.test(lhs)||
      /^[\p{L}_][\p{L}\p{N}_]*\s*(=|eh\b|é\b)/iu.test(lhs);
    const rhsComando=RE_COMANDO_MULTI.test(rhs)||
      /^"[^"]+"\s+(?:(?:eh|e|igual)\b|é(?=[\s(=])|=)/i.test(rhs)||
      /^[\p{L}_][\p{L}\p{N}_]*\s+(eh|é)\s+\S/iu.test(rhs);
    if(lhsComando&&rhsComando)return[lhs].concat(dividirComandoE(rhs));
  }
  return[seg];
}
function normalizarMulti(seg,numero,conhecidos){
  let t=seg.trim(),m;
  // saudacao/gentileza sozinha ou antes do comando
  if(/^(oie|eae|oi|ola|olá|ei|opa)[!.]*$/i.test(t)&&
     !(conhecidos&&conhecidos.has(t.replace(/[!.]+$/,''))))return 'oi';
  if(/^por\s+favor[!.]*$/i.test(t))
    return 'mostrar ("Claro! Pode pedir: cria uma caixinha, mostra um valor, ou escreve do seu jeito.")';
  if(/^(muito\s+)?(obrigado|obrigada)[!.]*$/i.test(t))return 'obrigado';
  m=t.match(/^(oie|eae|oi|ola|olá|ei|opa|por\s+favor|obrigado|obrigada|valeu)\s*,\s*(.+)$/i);
  if(m)return normalizarMulti(m[2],numero,conhecidos);
  m=t.match(/^por\s+favor\s+(.+)$/i);
  if(m)return normalizarMulti(m[1],numero,conhecidos);
  m=t.match(/^(.+?)\s+por\s+favor[!.]?$/i);
  if(m)return normalizarMulti(m[1],numero,conhecidos);
  t=corrigirPalavrasMulti(t,conhecidos,numero);
  // ambiguo: "chae e 7" / "chae igual 7" (guardar ou comparar?)
  m=t.match(/^([\p{L}_][\p{L}\p{N}_]*)\s+(e|igual)\s+(.+)$/iu);
  if(m&&!MULTI_RESERVADAS.has(semAcento(m[1]))&&
     !(conhecidos&&conhecidos.has(m[1])&&
       /^([\p{L}_][\p{L}\p{N}_]*|sim|nao|não)$/iu.test(m[3].trim())))
    throw new ErroUM('Ficou ambíguo: "'+t+'" pode guardar um valor em "'+m[1]+
      '" ou ser uma comparação. Opções: escreva '+m[1]+' eh '+m[3].trim()+
      ' para guardar, ou mostrar ('+t+') para comparar.',numero);
  // truques de guardar: "chae" eh (7), "chae" e (7), chae eh 7, igual a...
  const semPonto=s=>s.trim().replace(/\.$/,'');
  const valorCanonico=v=>{const x=semPonto(v);
    if(x.startsWith('(')&&x.endsWith(')')){let prof=0,externo=true;
      for(let i=0;i<x.length;i++){if(x[i]==='(')prof++;
        else if(x[i]===')'){prof--;if(prof===0&&i<x.length-1)externo=false;}}
      if(externo&&prof===0)return x.slice(1,-1).trim();}
    return x;};
  m=t.match(/^(?:(a|o)\s+)?"([^"]+)"\s+(?:(eh\s+igual\s+a|é\s+igual\s+a|e\s+igual\s+a|eh\s+igual|igual\s+a|igual|eh|e)\b|é(?=[\s(=])|=)\s*(.+)$/i);
  if(m)return 'a "'+m[2]+'" eh igual a ('+valorCanonico(m[4])+')';
  m=t.match(/^"([^"]+)"\s+existe\s*[!.]?$/i);
  if(m)return 'a "'+m[1]+'" existe';
  m=t.match(/^([\p{L}_][\p{L}\p{N}_]*)\s+(eh\s+igual\s+a|é\s+igual\s+a|e\s+igual\s+a|eh\s+igual|igual\s+a|eh|é)\s+(.+)$/iu);
  if(m&&!MULTI_RESERVADAS.has(semAcento(m[1])))
    return 'a "'+m[1]+'" eh igual a ('+valorCanonico(m[3])+')';
  if(/^([\p{L}_][\p{L}\p{N}_]*|"[^"]+")\s+(eh|é)\s*$/iu.test(t))
    throw new ErroUM('Faltou o valor depois do "eh". Opções: escreva '+
      t.replace(/\s+(eh|é)\s*$/i,'')+' eh 7, ou outro valor no lugar do 7.',numero);
  // pergunta com guarda, com ou sem "e"
  m=t.match(/^(?:pergunta|pergunte)\s+"([^"]+)"\s+(?:e\s+)?(?:guarda|guarde)\s+(?:em|na\s+caixinha|na|no)\s+"([^"]+)"\s*[!.]?$/i);
  if(m)return 'pergunta "'+m[1]+'" e guarda em "'+m[2]+'"';
  m=t.match(/^(?:pergunta|pergunte)\s+"([^"]+)"\s*[!.]?$/i);
  if(m)return 'perguntar("'+m[1]+'")';
  // repete sem dois pontos, com o comando na mesma frase
  m=t.match(/^(?:repete|repita)\s+(\d+)\s+vezes\s+(?!:)(.+)$/i);
  if(m)return 'repete '+m[1]+' vezes: '+m[2];
  // mostrar o nome / mostre o nome / mostre nome
  m=t.match(/^(?:mostrar|mostra|mostre)\s+(?:o|a)\s+([\p{L}_][\p{L}\p{N}_]*)\s*[!.]?$/iu);
  if(m)return 'mostrar ('+m[1]+')';
  m=t.match(/^mostre\s+([\p{L}_][\p{L}\p{N}_]*)\s*[!.]?$/iu);
  if(m)return 'mostrar ('+m[1]+')';
  // verbos variantes na forma da conversa natural
  m=t.match(/^([\p{L}_][\p{L}\p{N}_]*)\b/u);
  if(m&&MULTI_VERBOS[semAcento(m[1])])
    t=MULTI_VERBOS[semAcento(m[1])]+t.slice(m[1].length);
  // se ..., mostre ... (a conversa conhece mostra/mostrar)
  t=t.replace(/,\s*mostre\b/i,', mostra');
  return t;
}
// multiUM_normalizar(texto): o programa na forma canonica, sem executar
function normalizarProgramaMulti(texto){
  const conhecidos=nomesConhecidos(texto,[]);
  return String(texto).replace(/\r\n?/g,'\n').split('\n').map((linha,idx)=>{
    const t=linha.trim();
    if(!t||/^#/.test(t))return linha;
    if(/^(importar|import|usar|use)\s*\+\s*"?multium"?\s*;?$/i.test(t))
      return 'importar + "multiUM"';
    return dividirComandoE(t).map(parte=>{
      let n=normalizarMulti(parte,idx+1,conhecidos);
      if(/^(valeu|obrigada)[!.]*$/i.test(n))n='obrigado';
      if(/^[\p{L}_][\p{L}\p{N}_]*\s*[+\-*/%<>]/u.test(n)||
         /^\d+\s*[+\-*/%]/.test(n))n='mostrar ('+n+')';
      return n;
    }).join(' ; ');
  }).join('\n');
}
// truque da multiUM reconhecivel sem importar (null = comportamento atual)
function detectarTruqueMulti(seg,conhecidos){
  const t=seg.trim(),semAspas=foraDeAspas(t);
  if(/\bmulti_?um_(versao|normalizar)\s*\(/i.test(semAspas))return 'a magia multiUM_'+RegExp.$1+'()';
  let m=t.match(/^(oie|eae)\b/i);
  if(m&&!(conhecidos&&conhecidos.has(m[1].toLowerCase())&&
     /^(oie|eae)[!.]*$/i.test(t)))return 'a saudação "'+m[1].toLowerCase()+'"';
  if(/^muito\s+(obrigado|obrigada)\b/i.test(t))return '"muito obrigado" na frase';
  if(/^por\s+favor(?!\s*,)/i.test(t)||/\spor\s+favor[!.]?$/i.test(t))
    return '"por favor" na frase';
  m=t.match(/^(mostre|crie|mude|troque|guarde|pergunte|repita|adicione)\b/i);
  if(m)return 'o verbo "'+m[1].toLowerCase()+'"';
  if(/^troca\s+(o\s+|a\s+|")/i.test(t)&&/\spara\s/i.test(semAspas))
    return 'o verbo "troca"';
  if(/^"[^"]+"\s+(?:(?:eh|e|igual)\b|é(?=[\s(=])|=)/i.test(t))return 'o truque de guardar com aspas';
  m=t.match(/^([\p{L}_][\p{L}\p{N}_]*)\s+(eh|é|igual\s+a)\s+\S/iu);
  if(m&&!MULTI_RESERVADAS.has(semAcento(m[1])))
    return 'o truque de guardar sem "a ... eh igual a"';
  if(/^(a|o)\s+"[^"]+"\s+(?:(?:eh|e|igual)\b|é(?=[\s(=]))/i.test(t)&&
     !/^(a|o)\s+"[^"]+"\s+(eh\s+igual\s+a|é\s+igual\s+a)\b/i.test(t))
    return '"eh"/"igual" curto na criação da caixinha';
  if(dividirComandoE(t).length>1)return 'comandos ligados com "e"';
  if(/^(?:repete|repita)\s+\d+\s+vezes\s+(?!:)\S/i.test(t))
    return '"repete ... vezes" com o comando na mesma frase';
  if(/^(?:pergunta|pergunte)\s+"[^"]+"\s+(?:guarda|guarde)\b/i.test(t))
    return '"pergunta ... guarda em" sem o "e"';
  // comparacao com eh/igual sozinhos (igual a, e igual a e
  // "eh maior/menor/diferente/igual" da conversa ja funcionam)
  if(/\beh\b(?!\s+(?:igual|maior|menor|diferente)\b)(?!\s*[,\)])(?!\s*$)/i.test(semAspas)||
     /\bigual\b(?!\s+a\b)/i.test(semAspas))
    return '"eh"/"igual" curto na comparação';
  if(/(^|\s)é(?=\s|\()/i.test(semAspas)&&
     !/é\s+(?:igual|maior|menor|diferente)\b/i.test(semAspas))
    return '"é" curto na comparação';
  // acento sobrando em palavra-chave (móstrar, caixínha, chamáda)
  for(const palavra of semAspas.match(/[\p{L}_][\p{L}\p{N}_]*/gu)||[]){
    const base=semAcento(palavra);
    if(/[^\x00-\x7F]/.test(palavra)&&MULTI_ACENTO[base]&&
       palavra.toLowerCase()!==MULTI_ACENTO[base]&&
       !(conhecidos&&conhecidos.has(palavra)))
      return 'a palavra-chave "'+palavra+'" com acento diferente';
  }
  // erro leve de digitacao em palavra-chave longa (mostar, criia)
  m=t.match(/^([\p{L}_][\p{L}\p{N}_]*)\b/u);
  if(m&&!(conhecidos&&conhecidos.has(m[1]))&&familiaDoErroLeve(m[1]))
    return 'a palavra "'+m[1]+'", parecida com uma palavra-chave';
  return null;
}
function erroTruqueMulti(descricao,numero){
  return new ErroUM('Isso parece um truque da extensão multiUM: '+descricao+
    '. Dica: escreva importar + "multiUM" no começo do programa para '+
    'liberar variações de escrita e truques rápidos.',numero);
}
// nomes que nunca sao corrigidos: caixinhas/magias existentes e os
// definidos no proprio programa (entre aspas ou nao)
function nomesConhecidos(fonte,extras){
  const nomes=new Set(extras||[]);
  const texto=String(fonte);
  for(const re of [/\ba\s+"([^"]+)"/gi,/\bchamad[ao]\s+"([^"]+)"/gi,
      /\bguarda\s+em\s+"([^"]+)"/gi,/\bpara\s+cada\s+"([^"]+)"/gi,
      /\bmagia\s+([\p{L}_][\p{L}\p{N}_]*)/giu,
      /^([\p{L}_][\p{L}\p{N}_]*)\s*=(?!=)/gimu])
    for(const m of texto.matchAll(re))nomes.add(m[1]);
  return nomes;
}

/* ---------------- estilo (extensao) ---------------- */
const CORES={rosa:'#ff8fab',rosa_claro:'#ffe3ec',rosa_choque:'#ff2e88',vermelho:'#e63946',azul:'#2f6fed',
 azul_claro:'#a8d8ff',verde:'#2fa84f',amarelo:'#ffd23f',roxo:'#7b2ff7',laranja:'#ff8c42',marrom:'#8b5a2b',
 dourado:'#d4af37',preto:'#111111',branco:'#ffffff',cinza:'#8a8a8a',transparente:'transparent'};
const PROPS={cor:'color',fundo:'background',imagem_fundo:'background-image',tamanho:'font-size',fonte:'font-family',
 alinhamento:'text-align',largura:'width',altura:'height',largura_maxima:'max-width',largura_minima:'min-width',
 altura_maxima:'max-height',altura_minima:'min-height',margem:'margin',preenchimento:'padding',cantos:'border-radius',
 borda:'border',sombra:'box-shadow',peso:'font-weight',posicao:'position',exibicao:'display',
 espacamento_entre:'gap',espacamento_letras:'letter-spacing',altura_linha:'line-height',estilo_fonte:'font-style',
 decoracao:'text-decoration',opacidade:'opacity',cursor:'cursor',transbordo:'overflow',alinhar_itens:'align-items',
 justificar:'justify-content',direcao:'flex-direction',flexivel:'flex'};
const VALORES={centro:'center',esquerda:'left',direita:'right',negrito:'bold',italico:'italic',normal:'normal'};
function escaparHtml(s){return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');}
function corCSS(v){const n=semAcento(String(v)).replace(/\s+/g,'_');return CORES[n]||String(v);}
function paginaParaHtml(pag){
  let n=0;const regras=['body{margin:0;font-family:system-ui,sans-serif;background:'+(pag.fundo||'#ffffff')+';color:'+(pag.texto||'#111111')+'}',
    '.um-pagina{max-width:720px;margin:0 auto;padding:24px 16px}'];
  function render(el){
    n++;const cls='um-elemento-'+n;
    const st=Object.entries(el.estilos||{}).map(([k,v])=>k+':'+v).join(';');
    if(st)regras.push('.'+cls+'{'+st+'}');
    const filhos=(el.filhos||[]).map(render).join('\n');
    const txt=escaparHtml(el.texto||'');
    switch(el.tipo){
      case 'titulo':return '<h1 class="'+cls+'">'+txt+'</h1>';
      case 'subtitulo':return '<h2 class="'+cls+'">'+txt+'</h2>';
      case 'texto':return '<p class="'+cls+'">'+txt+'</p>';
      case 'botao':return '<button class="'+cls+'">'+txt+'</button>';
      case 'caixa':return '<div class="'+cls+'">'+(txt?'<p>'+txt+'</p>':'')+filhos+'</div>';
      case 'imagem':return '<img class="'+cls+'" src="'+escaparHtml(el.endereco)+'" alt="'+escaparHtml(el.texto||'')+'">';
      case 'ligacao':return '<a class="'+cls+'" href="'+escaparHtml(el.endereco)+'">'+txt+'</a>';
      case 'separador':return '<hr class="'+cls+'">';
      case 'lista':return '<ul class="'+cls+'">'+filhos+'</ul>';
      case 'item':return '<li class="'+cls+'">'+txt+filhos+'</li>';
      default:return '<div class="'+cls+'">'+txt+filhos+'</div>';
    }
  }
  const corpo=pag.elementos.map(render).join('\n');
  const extra=Object.entries(pag.estilos||{}).map(([k,v])=>k+':'+v).join(';');
  if(extra)regras.push('.um-pagina{'+extra+'}');
  return '<!DOCTYPE html>\n<html lang="pt-BR">\n<head>\n<meta charset="utf-8">\n'+
   '<meta name="viewport" content="width=device-width, initial-scale=1">\n<title>'+escaparHtml(pag.titulo)+'</title>\n'+
   '<style>\n'+regras.join('\n')+'\n</style>\n</head>\n<body>\n<main class="um-pagina">\n'+corpo+'\n</main>\n</body>\n</html>\n';
}


/* ---------------- video (extensao) ----------------
   Desenho de verdade num framebuffer RGBA proprio (Uint8ClampedArray),
   sem depender de canvas: fundo, ponto (circulo), circulo, anel, linha,
   retangulo, com alfa (source-over) e corte nas bordas (clip). Cada
   video_quadro entrega os pixels ao host (base64), que codifica o MP4
   H.264 (MediaCodec no Android). Sem host de video, video_salvar da
   erro claro: desenho e contagem funcionam, MP4 nao e simulado. */
const VIDEO_LADO_MIN=16, VIDEO_LADO_MAX=1280, VIDEO_FPS_MAX=60,
      VIDEO_QUADROS_MAX=1800;
function corVideo(v,linha){
  const texto=String(v===undefined||v===null?'':v).trim();
  const nome=semAcento(texto).replace(/\s+/g,'_');
  if(nome==='transparente')return[0,0,0,0];
  const hex=CORES[nome]||texto;
  let m=hex.match(/^#([0-9a-fA-F]{3})$/);
  if(m)return[...m[1]].map(c=>parseInt(c+c,16)).concat(255);
  m=hex.match(/^#([0-9a-fA-F]{6})([0-9a-fA-F]{2})?$/);
  if(m)return[parseInt(m[1].slice(0,2),16),parseInt(m[1].slice(2,4),16),
    parseInt(m[1].slice(4,6),16),m[2]?parseInt(m[2],16):255];
  throw new ErroUM('Cor "'+texto+'" nao conhecida. Dica: use um nome como '+
    '"rosa", "azul", "branco" ou um codigo hexadecimal como "#050510" '+
    '(#rgb, #rrggbb ou #rrggbbaa, com alfa).',linha);
}
function numeroVideo(v,nome,linha){
  const n=typeof v==='number'?v:parseFloat(String(v).replace(',','.'));
  if(!Number.isFinite(n))
    throw new ErroUM('O '+nome+' do video precisa ser um numero; recebi "'+
      mostrarValor(v)+'".',linha);
  return n;
}
function inteiroVideo(v,nome,linha){
  const n=numeroVideo(v,nome,linha);
  if(!Number.isInteger(n))
    throw new ErroUM('O '+nome+' do video precisa ser um numero inteiro; '+
      'recebi '+mostrarValor(v)+'.',linha);
  return n;
}
function filmeVideo(v,linha){
  if(!v||typeof v!=='object'||!v.__video)
    throw new ErroUM('Isso nao e um video. Dica: crie com '+
      'a "filme" eh igual a (video_novo(720, 720, 30)) e passe o filme '+
      'como primeiro argumento das magias video_*.',linha);
  if(v._salvo)
    throw new ErroUM('Este video ja foi salvo e esta encerrado. Dica: crie '+
      'outro com video_novo(...) para desenhar de novo.',linha);
  return v;
}
function pintarPixel(filme,x,y,cor){
  if(x<0||y<0||x>=filme.largura||y>=filme.altura)return; // clip
  const i=(y*filme.largura+x)*4, px=filme._pixels;
  const alfa=cor[3]/255;
  if(alfa>=1){px[i]=cor[0];px[i+1]=cor[1];px[i+2]=cor[2];px[i+3]=255;return;}
  if(alfa<=0)return;
  const alfaFundo=px[i+3]/255, alfaSaida=alfa+alfaFundo*(1-alfa);
  for(let c=0;c<3;c++)
    px[i+c]=(cor[c]*alfa+px[i+c]*alfaFundo*(1-alfa))/alfaSaida;
  px[i+3]=Math.round(alfaSaida*255);
}
// pinta a caixa [x0..x1]x[y0..y1] (ja cortada) onde dentro(px,py) vale,
// com px/py no centro do pixel
function pintarArea(filme,x0,y0,x1,y1,cor,dentro){
  x0=Math.max(0,Math.floor(x0)); y0=Math.max(0,Math.floor(y0));
  x1=Math.min(filme.largura-1,Math.ceil(x1));
  y1=Math.min(filme.altura-1,Math.ceil(y1));
  const px=filme._pixels, opaco=cor[3]>=255;
  if(cor[3]<=0)return;
  const alfa=cor[3]/255, resto=1-alfa;
  const cr=cor[0]*alfa, cg=cor[1]*alfa, cb=cor[2]*alfa;
  for(let y=y0;y<=y1;y++)for(let x=x0;x<=x1;x++){
    if(!dentro(x+0.5,y+0.5))continue;
    const i=(y*filme.largura+x)*4;
    if(opaco){px[i]=cor[0];px[i+1]=cor[1];px[i+2]=cor[2];px[i+3]=255;}
    else if(px[i+3]===255){ // fundo opaco: mistura simples, alfa fica 255
      px[i]=cr+px[i]*resto;px[i+1]=cg+px[i+1]*resto;px[i+2]=cb+px[i+2]*resto;
    }else pintarPixel(filme,x,y,cor);
  }
}
function base64DeBytes(bytes){
  if(typeof Buffer!=='undefined')
    return Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength)
      .toString('base64');
  let binario='';
  const PASSO=0x8000;
  for(let i=0;i<bytes.length;i+=PASSO)
    binario+=String.fromCharCode.apply(null,bytes.subarray(i,i+PASSO));
  return btoa(binario);
}

/* ---------------- interpretador ---------------- */
function criarUM(host){
  host=host||{};
  const saida=host.saida||function(t){console.log(t);};
  const globalBoxes=new Map(); // nome -> {valor}
  const magias=new Map();
  const importadas=new Set();
  let extensoes=new Set();
  let unispeakAtivo=false;
  let multiUMAtivo=false;
  let linguaUnispeak=null;
  let contadorVideo=0;
  const mapasUni=()=>mapaUnispeakCompleto(host.unispeakBaixado?host.unispeakBaixado():null);

  function caixa(escopos,nome){
    for(let i=escopos.length-1;i>=0;i--)if(escopos[i].has(nome))return escopos[i].get(nome);
    return globalBoxes.get(nome)||null;
  }
  function definir(escopos,nome,valor){
    const atual=escopos[escopos.length-1];
    if(atual&&atual!==globalBoxes){atual.set(nome,{valor});}
    else{const b=globalBoxes.get(nome);if(b)b.valor=valor;else globalBoxes.set(nome,{valor});}
  }

  async function avaliar(no,escopos,linha){
    switch(no.k){
      case 'lit':return no.v;
      case 'lista':{const r=[];for(const i of no.itens)r.push(await avaliar(i,escopos,linha));return r;}
      case 'mapa':{const m=novoMapa();for(const[k,v]of no.pares)m.entradas.set(k,await avaliar(v,escopos,linha));return m;}
      case 'var':{const b=caixa(escopos,no.nome);
        if(!b)throw new ErroUM('A caixinha "'+no.nome+'" ainda nao existe. Dica: crie com a "'+no.nome+'" eh igual a (valor).',linha);
        return b.valor;}
      case 'neg':return -(await avaliar(no.a,escopos,linha));
      case 'nao':return !verdade(await avaliar(no.a,escopos,linha));
      case 'e':return verdade(await avaliar(no.a,escopos,linha))&&verdade(await avaliar(no.b,escopos,linha));
      case 'ou':return verdade(await avaliar(no.a,escopos,linha))||verdade(await avaliar(no.b,escopos,linha));
      case 'comp':{const a=await avaliar(no.a,escopos,linha),b=await avaliar(no.b,escopos,linha);
        switch(no.op){case '==':return iguais(a,b);case '!=':return !iguais(a,b);
          case '>':return a>b;case '<':return a<b;case '>=':return a>=b;case '<=':return a<=b;}}
      case 'bin':{const a=await avaliar(no.a,escopos,linha),b=await avaliar(no.b,escopos,linha);
        switch(no.op){
          case '+':if(typeof a==='string'||typeof b==='string')return mostrarValor(a)+mostrarValor(b);
                   if(Array.isArray(a)&&Array.isArray(b))return a.concat(b);return a+b;
          case '-':return a-b;
          case '*':if(typeof a==='string'&&typeof b==='number')return a.repeat(Math.max(0,Math.floor(b)));
                   if(typeof b==='string'&&typeof a==='number')return b.repeat(Math.max(0,Math.floor(a)));return a*b;
          case '/':if(b===0)throw new ErroUM('Divisao por zero nao da. Dica: confira o segundo numero.',linha);return a/b;
          case '%':if(b===0)throw new ErroUM('Resto de divisao por zero nao da.',linha);return a%b;
        }}
      case 'indice':{const a=await avaliar(no.a,escopos,linha),idx=await avaliar(no.b,escopos,linha);
        if(Array.isArray(a)){const v=a[idx-1];return v===undefined?null:v;}
        if(typeof a==='string'){const v=a[idx-1];return v===undefined?null:v;}
        if(ehMapa(a)){const v=a.entradas.get(String(idx));return v===undefined?null:v;}
        if(ehFicha(a)){const bx=a.campos.get(String(idx));return bx?bx.valor:null;}
        throw new ErroUM('Isso nao e lista nem mapa, nao da pra pegar posicao.',linha);}
      case 'campo':{const a=await avaliar(no.a,escopos,linha);
        if(ehFicha(a)){const bx=a.campos.get(no.nome);return bx?bx.valor:null;}
        if(ehMapa(a)){const v=a.entradas.get(no.nome);return v===undefined?null:v;}
        if(a&&typeof a==='object'&&no.nome in a)return a[no.nome];
        return null;}
      case 'chamada':{checarExtensao(no.nome,linha);
        const args=[];for(const x of no.args)args.push(await avaliar(x,escopos,linha));
        return chamar(no.nome,args,escopos,linha);}
    }
    throw new ErroUM('Expressao nao entendida.',linha);
  }

  const ALIASES={size:'tamanho',uppercase:'maiusculo',lowercase:'minusculo',replace:'trocar',reemplazar:'trocar',
    split:'separar',join:'juntar',unir:'juntar',sqrt:'raiz',sort:'ordenar',today:'hoje',hoy:'hoje',
    read_file:'ler_arquivo',leer_archivo:'ler_arquivo',write_file:'escrever_arquivo',ask:'perguntar',
    preguntar:'perguntar',show:'mostrar',length:'tamanho',tamano:'tamanho',round:'arredondar',
    random:'sortear',now:'agora',time:'hora',type:'tipo',keys:'chaves',values:'valores',
    discord_send:'discord_enviar',database_get:'banco_pegar',database_set:'banco_guardar',
    new_page:'pagina_nova',page_color:'pagina_cor',page_add:'pagina_adicionar',element:'elemento',
    image:'imagem',style:'estilo',color:'cor',add_element:'adicionar_elemento',page_html:'pagina_html',
    page_save:'pagina_salvar',server_start:'servidor_ligar',server_page:'servidor_pagina',
    server_files:'servidor_arquivos',server_fetch:'servidor_buscar',localhost_fetch:'localhost_buscar',
    pagina_nueva:'pagina_nova',pagina_color:'pagina_cor',pagina_agregar:'pagina_adicionar',
    imagen:'imagem',anadir_elemento:'adicionar_elemento',guardar_pagina:'pagina_salvar',
    servidor_iniciar:'servidor_ligar',servidor_archivos:'servidor_arquivos',buscar_localhost:'localhost_buscar',
    sin:'seno',cos:'cosseno',coseno:'cosseno',tan:'tangente',
    video_new:'video_novo',nuevo_video:'video_novo',
    video_background:'video_fundo',video_fondo:'video_fundo',
    video_dot:'video_ponto',video_punto:'video_ponto',
    video_circle:'video_circulo',
    video_ring:'video_anel',video_anillo:'video_anel',
    video_line:'video_linha',video_linea:'video_linha',
    video_rectangle:'video_retangulo',video_rectangulo:'video_retangulo',
    video_frame:'video_quadro',video_cuadro:'video_quadro',
    video_frames:'video_quadros',video_cuadros:'video_quadros',
    video_save:'video_salvar',guardar_video:'video_salvar'};
  const MAGIAS_ESTILO=['pagina_nova','pagina_cor','elemento','imagem','estilo','pagina_adicionar',
    'adicionar_elemento','pagina_html','pagina_salvar','cor'];
  const MAGIAS_SERVIDOR=['servidor_ligar','servidor_pagina','servidor_arquivos','servidor_buscar','localhost_buscar'];
  const MAGIAS_VIDEO=['video_novo','video_fundo','video_ponto','video_circulo',
    'video_anel','video_linha','video_retangulo','video_quadro',
    'video_quadros','video_salvar'];

  function checarExtensao(nomeBruto,linha){
    if(magias.has(nomeBruto))return;
    let nome=semAcento(nomeBruto);
    if(ALIASES[nome])nome=ALIASES[nome];
    if(magias.has(nome))return;
    if(MAGIAS_ESTILO.includes(nome)&&!extensoes.has('estilo'))
      throw new ErroUM('A magia "'+nome+'" e da extensao estilo. Dica: escreva importar + "estilo" no comeco do programa.',linha);
    if(MAGIAS_SERVIDOR.includes(nome)&&!extensoes.has('servidor'))
      throw new ErroUM('A magia "'+nome+'" e da extensao servidor. Dica: escreva importar + "servidor" no comeco do programa.',linha);
    if(MAGIAS_VIDEO.includes(nome)&&!extensoes.has('video'))
      throw new ErroUM('A magia "'+nome+'" e da extensao video. Dica: escreva importar + "video" no comeco do programa.',linha);
  }
  async function chamar(nomeBruto,args,escopos,linha){
    let nome=semAcento(nomeBruto);
    if(ALIASES[nome])nome=ALIASES[nome];
    if(magias.has(nomeBruto)||magias.has(nome)){
      const mg=magias.get(nomeBruto)||magias.get(nome);
      const local=new Map();
      mg.params.forEach((p,i)=>local.set(p,{valor:args[i]===undefined?null:args[i]}));
      try{await executarBloco(mg.corpo,[globalBoxes,local]);}
      catch(e){if(e instanceof Devolver)return e.v;throw e;}
      return null;
    }
    checarExtensao(nomeBruto,linha);
    if(nome==='multi_um_versao')nome='multium_versao';
    if(nome==='multi_um_normalizar')nome='multium_normalizar';
    if((nome==='multium_versao'||nome==='multium_normalizar')&&
       !extensoes.has('multium'))
      throw erroTruqueMulti('a magia '+
        (nome==='multium_versao'?'multiUM_versao()':'multiUM_normalizar(texto)'),linha);
    const a=args;
    const num=v=>typeof v==='number'?v:parseFloat(String(v).replace(',','.'));
    switch(nome){
      case 'multium_versao':return MULTIUM_VERSAO;
      case 'multium_normalizar':
        return normalizarProgramaMulti(a[0]===undefined?'':String(a[0]));
      case 'mostrar':saida(mostrarValor(a[0]));return null;
      case 'perguntar':if(!host.perguntar)throw new ErroUM('perguntar nao esta disponivel aqui.',linha);
        return await host.perguntar(String(a[0]===undefined?'':a[0]));
      case 'texto':return mostrarValor(a[0]);
      case 'numero':{const n=parseFloat(String(a[0]).replace(',','.'));return isNaN(n)?null:n;}
      case 'inteiro':return Math.trunc(num(a[0]));
      case 'tamanho':return (a[0]&&a[0].length!==undefined)?a[0].length:(ehMapa(a[0])?a[0].entradas.size:0);
      case 'maiusculo':return String(a[0]).toUpperCase();
      case 'minusculo':return String(a[0]).toLowerCase();
      case 'trocar':return String(a[0]).split(String(a[1])).join(String(a[2]));
      case 'separar':return String(a[0]).split(a[1]===undefined?' ':String(a[1]));
      case 'juntar':return (a[0]||[]).map(mostrarValor).join(a[1]===undefined?'':String(a[1]));
      case 'contem':if(Array.isArray(a[0]))return a[0].some(x=>iguais(x,a[1]));return String(a[0]).includes(String(a[1]));
      case 'comeca':return String(a[0]).startsWith(String(a[1]));
      case 'termina':return String(a[0]).endsWith(String(a[1]));
      case 'pedaco':return String(a[0]).slice((a[1]||1)-1,a[2]===undefined?undefined:a[2]);
      case 'aparar':return String(a[0]).trim();
      case 'inverter':return Array.isArray(a[0])?[...a[0]].reverse():String(a[0]).split('').reverse().join('');
      case 'arredondar':{const c=a[1]||0;return Math.round(num(a[0])*10**c)/10**c;}
      case 'raiz':return Math.sqrt(num(a[0]));
      case 'seno':return Math.sin(num(a[0]));
      case 'cosseno':return Math.cos(num(a[0]));
      case 'tangente':return Math.tan(num(a[0]));
      case 'pi':return Math.PI;
      case 'potencia':return Math.pow(num(a[0]),num(a[1]));
      case 'absoluto':return Math.abs(num(a[0]));
      case 'piso':return Math.floor(num(a[0]));
      case 'teto':return Math.ceil(num(a[0]));
      case 'menor':return Math.min(...a.map(num));
      case 'maior':return Math.max(...a.map(num));
      case 'sortear':return Math.floor(Math.random()*((a[1]||6)-(a[0]||1)+1))+(a[0]||1);
      case 'escolher':return a[0][Math.floor(Math.random()*a[0].length)];
      case 'embaralhar':{const r=[...(a[0]||[])];for(let i=r.length-1;i>0;i--){const j=Math.floor(Math.random()*(i+1));[r[i],r[j]]=[r[j],r[i]];}return r;}
      case 'agora':{const d=new Date();return d.toISOString().slice(0,10)+' '+d.toTimeString().slice(0,8);}
      case 'hoje':return new Date().toISOString().slice(0,10);
      case 'hora':return new Date().toTimeString().slice(0,8);
      case 'tipo':return a[0]===null||a[0]===undefined?'nada':typeof a[0]==='boolean'?'sim ou nao':
        typeof a[0]==='number'?'numero':typeof a[0]==='string'?'texto':Array.isArray(a[0])?'lista':
        ehFicha(a[0])?'fichinha':(a[0]&&a[0].__video)?'video':'mapa';
      case 'primeiro':return a[0]&&a[0].length?a[0][0]:null;
      case 'ultimo':return a[0]&&a[0].length?a[0][a[0].length-1]:null;
      case 'pegar':return a[0]&&a[0][a[1]-1]!==undefined?a[0][a[1]-1]:null;
      case 'tirar_ultimo':return Array.isArray(a[0])?(a[0].pop()??null):null;
      case 'ordenar':return [...(a[0]||[])].sort((x,y)=>typeof x==='number'&&typeof y==='number'?x-y:String(x).localeCompare(String(y)));
      case 'somar':return (a[0]||[]).reduce((s,x)=>s+(typeof x==='number'?x:0),0);
      case 'chaves':return ehMapa(a[0])?[...a[0].entradas.keys()]:ehFicha(a[0])?[...a[0].campos.keys()]:[];
      case 'valores':return ehMapa(a[0])?[...a[0].entradas.values()]:ehFicha(a[0])?[...a[0].campos.values()].map(b=>b.valor):[];
      case 'colocar_no_mapa':if(ehMapa(a[0]))a[0].entradas.set(String(a[1]),a[2]);return a[2];
      case 'tirar_do_mapa':if(ehMapa(a[0]))a[0].entradas.delete(String(a[1]));return true;
      case 'virar_json':return JSON.stringify(paraJS(a[0]));
      case 'virar_mapa':try{return deJS(JSON.parse(String(a[0])));}catch(e){throw new ErroUM('Isso nao e JSON valido: '+e.message,linha);}
      case 'transformar':{const r=[];for(const x of a[0]||[])r.push(await chamar(String(a[1]),[x],escopos,linha));return r;}
      case 'filtrar':{const r=[];for(const x of a[0]||[])if(verdade(await chamar(String(a[1]),[x],escopos,linha)))r.push(x);return r;}
      case 'ler_arquivo':{const c=host.lerArquivo?host.lerArquivo(String(a[0])):null;
        if(c===null||c===undefined)throw new ErroUM('Arquivo nao encontrado: '+a[0],linha);return c;}
      case 'escrever_arquivo':if(host.escreverArquivo)host.escreverArquivo(String(a[0]),String(a[1]));return true;
      case 'acrescentar_arquivo':if(host.acrescentarArquivo)host.acrescentarArquivo(String(a[0]),String(a[1]));
        else if(host.escreverArquivo)host.escreverArquivo(String(a[0]),((host.lerArquivo&&host.lerArquivo(String(a[0])))||'')+String(a[1]));return true;
      case 'arquivo_existe':return host.arquivoExiste?!!host.arquivoExiste(String(a[0])):false;
      case 'apagar_arquivo':if(host.apagarArquivo)host.apagarArquivo(String(a[0]));return true;
      case 'listar_pasta':return host.listarPasta?host.listarPasta(a[0]?String(a[0]):''):[] ;
      case 'ambiente':return host.ambiente?host.ambiente(String(a[0])):null;
      case 'argumentos':return host.argumentos||[];
      case 'sistema':return host.sistema||'univerdroid';
      case 'esperar':await new Promise(r=>setTimeout(r,Math.min(30,Math.max(0,num(a[0])||0))*1000));return null;
      case 'buscar':{const r=await requisicao('GET',String(a[0]),null,{},linha);return r.corpo;}
      case 'enviar_json':{const r=await requisicao('POST',String(a[0]),a[1],{'Content-Type':'application/json'},linha);
        return novoMapa({status:r.status,corpo:r.corpo});}
      case 'internet_requisicao':{const cab=ehMapa(a[3])?paraJS(a[3]):{};
        const r=await requisicao(String(a[0]),String(a[1]),a[2],cab,linha);
        return novoMapa({status:r.status,corpo:r.corpo});}
      /* estilo */
      case 'pagina_nova':return{__pagina:true,titulo:String(a[0]||'Pagina'),elementos:[],estilos:{},fundo:null,texto:null};
      case 'pagina_cor':if(semAcento(String(a[1]))==='fundo')a[0].fundo=corCSS(a[2]);
        else if(semAcento(String(a[1]))==='texto')a[0].texto=corCSS(a[2]);return a[0];
      case 'elemento':{const tipo=semAcento(String(a[0]));
        if(tipo==='ligacao'){const end=String(a[2]||'');conferirEndereco(end,linha);
          return{__elemento:true,tipo,texto:String(a[1]||''),endereco:end,estilos:{},filhos:[]};}
        return{__elemento:true,tipo,texto:a[1]===undefined?'':String(a[1]),estilos:{},filhos:[]};}
      case 'imagem':conferirEndereco(String(a[0]),linha);
        return{__elemento:true,tipo:'imagem',endereco:String(a[0]),texto:String(a[1]||''),estilos:{},filhos:[]};
      case 'estilo':{const propBruta=String(a[1]);const prop=PROPS[semAcento(propBruta)]||propBruta;
        let val=String(a[2]);const vn=semAcento(val).replace(/\s+/g,'_');
        if(CORES[vn])val=CORES[vn];else if(VALORES[vn])val=VALORES[vn];
        if(a[0]&&(a[0].__elemento||a[0].__pagina))a[0].estilos[prop]=val;return a[0];}
      case 'pagina_adicionar':a[0].elementos.push(a[1]);return a[0];
      case 'adicionar_elemento':a[0].filhos.push(a[1]);return a[0];
      case 'pagina_html':return paginaParaHtml(a[0]);
      case 'pagina_salvar':{const html=paginaParaHtml(a[0]);
        if(host.escreverArquivo)host.escreverArquivo(String(a[1]),html);
        if(host.previaPagina)host.previaPagina(html,String(a[1]));
        return true;}
      case 'cor':return corCSS(a[0]);
      /* servidor */
      case 'servidor_ligar':return ligarServidor(a[0],a[1],a[2],a[3],linha);
      case 'servidor_pagina':return ligarServidor(a[0],a[1],a[2],null,linha);
      case 'servidor_arquivos':if(!host.servidorArquivos)throw new ErroUM('servidor_arquivos nao esta disponivel aqui.',linha);
        saida('Servidor de arquivos ligado em http://localhost:'+a[0]+'/ (pare no botao Parar servidor)');
        return host.servidorArquivos(a[0],String(a[1]||''),a[2]||0);
      case 'servidor_buscar':{const r=await requisicao('GET',String(a[0]),null,{},linha);
        return novoMapa({status:r.status,corpo:r.corpo});}
      case 'localhost_buscar':{const r=await requisicao('GET','http://127.0.0.1:'+a[0]+(a[1]||'/'),null,{},linha);
        return novoMapa({status:r.status,corpo:r.corpo});}
      /* video */
      case 'video_novo':{
        const largura=inteiroVideo(a[0],'largura',linha);
        const altura=inteiroVideo(a[1],'altura',linha);
        const fps=inteiroVideo(a[2],'fps (quadros por segundo)',linha);
        for(const[lado,nomeLado]of[[largura,'largura'],[altura,'altura']]){
          if(lado<VIDEO_LADO_MIN||lado>VIDEO_LADO_MAX)
            throw new ErroUM('A '+nomeLado+' do video precisa ficar entre '+
              VIDEO_LADO_MIN+' e '+VIDEO_LADO_MAX+' pixels; recebi '+lado+'.',linha);
          if(lado%2!==0)
            throw new ErroUM('A '+nomeLado+' do video precisa ser par (o MP4 '+
              'trabalha com blocos de 2 pixels); recebi '+lado+
              '. Dica: use '+(lado+1)+' ou '+(lado-1)+'.',linha);
        }
        if(fps<1||fps>VIDEO_FPS_MAX)
          throw new ErroUM('O fps do video precisa ficar entre 1 e '+
            VIDEO_FPS_MAX+'; recebi '+fps+'.',linha);
        const pixels=new Uint8ClampedArray(largura*altura*4);
        for(let i=3;i<pixels.length;i+=4)pixels[i]=255; // comeca preto opaco
        return{__video:true,id:'video-'+(++contadorVideo),largura,altura,fps,
          quadros:0,_pixels:pixels,_ultimoQuadro:null,
          _hostIniciado:false,_salvo:false};}
      case 'video_fundo':{const filme=filmeVideo(a[0],linha);
        const cor=corVideo(a[1],linha), px=filme._pixels;
        if(cor[3]>=255){ // caminho rapido: preenche dobrando a copia
          px[0]=cor[0];px[1]=cor[1];px[2]=cor[2];px[3]=255;
          let feito=4;
          while(feito<px.length){
            const copia=Math.min(feito,px.length-feito);
            px.copyWithin(feito,0,copia);feito+=copia;
          }
        }else if(cor[3]>0)
          for(let y=0;y<filme.altura;y++)for(let x=0;x<filme.largura;x++)
            pintarPixel(filme,x,y,cor);
        return filme;}
      case 'video_ponto':{const filme=filmeVideo(a[0],linha);
        const x=numeroVideo(a[1],'x',linha), y=numeroVideo(a[2],'y',linha);
        const cor=corVideo(a[3],linha);
        const tamanho=a[4]===undefined?2:numeroVideo(a[4],'tamanho',linha);
        if(tamanho<0)throw new ErroUM('O tamanho do ponto nao pode ser '+
          'negativo; recebi '+mostrarValor(a[4])+'.',linha);
        const r=tamanho/2, r2=r*r;
        pintarArea(filme,x-r-1,y-r-1,x+r+1,y+r+1,cor,
          (px,py)=>(px-x)*(px-x)+(py-y)*(py-y)<=r2);
        return filme;}
      case 'video_circulo':{const filme=filmeVideo(a[0],linha);
        const x=numeroVideo(a[1],'x',linha), y=numeroVideo(a[2],'y',linha);
        const raio=numeroVideo(a[3],'raio',linha);
        if(raio<0)throw new ErroUM('O raio do circulo nao pode ser '+
          'negativo; recebi '+mostrarValor(a[3])+'.',linha);
        const cor=corVideo(a[4],linha);
        const raio2=raio*raio;
        pintarArea(filme,x-raio-1,y-raio-1,x+raio+1,y+raio+1,cor,
          (px,py)=>(px-x)*(px-x)+(py-y)*(py-y)<=raio2);
        return filme;}
      case 'video_anel':{const filme=filmeVideo(a[0],linha);
        const x=numeroVideo(a[1],'x',linha), y=numeroVideo(a[2],'y',linha);
        const raio=numeroVideo(a[3],'raio',linha);
        if(raio<0)throw new ErroUM('O raio do anel nao pode ser '+
          'negativo; recebi '+mostrarValor(a[3])+'.',linha);
        const cor=corVideo(a[4],linha);
        const grossura=a[5]===undefined?2:numeroVideo(a[5],'grossura',linha);
        if(grossura<0)throw new ErroUM('A grossura do anel nao pode ser '+
          'negativa; recebi '+mostrarValor(a[5])+'.',linha);
        const alcance=raio+grossura/2;
        pintarArea(filme,x-alcance-1,y-alcance-1,x+alcance+1,y+alcance+1,cor,
          (px,py)=>Math.abs(Math.hypot(px-x,py-y)-raio)<=grossura/2);
        return filme;}
      case 'video_linha':{const filme=filmeVideo(a[0],linha);
        const x1=numeroVideo(a[1],'x1',linha), y1=numeroVideo(a[2],'y1',linha);
        const x2=numeroVideo(a[3],'x2',linha), y2=numeroVideo(a[4],'y2',linha);
        const cor=corVideo(a[5],linha);
        const grossura=a[6]===undefined?2:numeroVideo(a[6],'grossura',linha);
        if(grossura<0)throw new ErroUM('A grossura da linha nao pode ser '+
          'negativa; recebi '+mostrarValor(a[6])+'.',linha);
        const r=grossura/2, r2=r*r;
        if(cor[3]<255){ // alfa: distancia exata, sem carimbo repetido
          const margem=r+1;
          pintarArea(filme,Math.min(x1,x2)-margem,Math.min(y1,y2)-margem,
            Math.max(x1,x2)+margem,Math.max(y1,y2)+margem,cor,(px,py)=>{
              const dx=x2-x1,dy=y2-y1,comp2=dx*dx+dy*dy;
              let t=comp2?((px-x1)*dx+(py-y1)*dy)/comp2:0;
              t=Math.max(0,Math.min(1,t));
              return Math.hypot(px-(x1+t*dx),py-(y1+t*dy))<=r;});
          return filme;
        }
        // carimbos de disco ao longo do segmento (rapido mesmo na
        // diagonal do quadro inteiro, sem varrer a caixa toda)
        const comprimento=Math.hypot(x2-x1,y2-y1);
        const passo=Math.max(0.25,Math.min(1,r||0.25));
        const carimbos=Math.max(1,Math.ceil(comprimento/passo));
        for(let i=0;i<=carimbos;i++){
          const cx=x1+(x2-x1)*i/carimbos, cy=y1+(y2-y1)*i/carimbos;
          pintarArea(filme,cx-r-1,cy-r-1,cx+r+1,cy+r+1,cor,
            (px,py)=>(px-cx)*(px-cx)+(py-cy)*(py-cy)<=r2);
        }
        return filme;}
      case 'video_retangulo':{const filme=filmeVideo(a[0],linha);
        const x=numeroVideo(a[1],'x',linha), y=numeroVideo(a[2],'y',linha);
        const largura=numeroVideo(a[3],'largura',linha);
        const altura=numeroVideo(a[4],'altura',linha);
        if(largura<0||altura<0)throw new ErroUM('A largura e a altura do '+
          'retangulo nao podem ser negativas; recebi '+mostrarValor(a[3])+
          ' e '+mostrarValor(a[4])+'.',linha);
        const cor=corVideo(a[5],linha);
        pintarArea(filme,x,y,x+largura,y+altura,cor,
          (px,py)=>px>=x&&px<x+largura&&py>=y&&py<y+altura);
        return filme;}
      case 'video_quadro':{const filme=filmeVideo(a[0],linha);
        if(filme.quadros>=VIDEO_QUADROS_MAX)
          throw new ErroUM('Este video ja tem '+VIDEO_QUADROS_MAX+' quadros, '+
            'o maximo. Dica: salve com video_salvar(filme, "nome.mp4") e '+
            'comece outro video se precisar de mais.',linha);
        filme._ultimoQuadro=filme._pixels.slice();
        if(host.videoQuadro){
          if(!filme._hostIniciado){
            if(host.videoIniciar){
              const r=await host.videoIniciar(filme.id,filme.largura,
                filme.altura,filme.fps);
              conferirHostVideo(r,'comecar a codificar o video',linha);
            }
            filme._hostIniciado=true;
          }
          const r=await host.videoQuadro(filme.id,
            base64DeBytes(filme._ultimoQuadro));
          conferirHostVideo(r,'codificar o quadro '+(filme.quadros+1),linha);
        }
        filme.quadros++;
        return filme.quadros;}
      case 'video_quadros':{const filme=a[0];
        if(!filme||typeof filme!=='object'||!filme.__video)
          throw new ErroUM('Isso nao e um video. Dica: crie com '+
            'video_novo(720, 720, 30).',linha);
        return filme.quadros;}
      case 'video_salvar':{const filme=filmeVideo(a[0],linha);
        const nome=String(a[1]===undefined?'':a[1]).trim();
        if(!/\.mp4$/i.test(nome)||nome.replace(/\.mp4$/i,'').trim()==='')
          throw new ErroUM('O nome do video precisa terminar em .mp4, por '+
            'exemplo video_salvar(filme, "galaxia.mp4"); recebi "'+nome+'".',linha);
        if(filme.quadros===0)
          throw new ErroUM('Este video ainda nao tem nenhum quadro. Dica: '+
            'desenhe e feche cada quadro com video_quadro(filme) antes de '+
            'salvar.',linha);
        if(!host.videoQuadro||!host.videoSalvar)
          throw new ErroUM('Aqui nao da pra gerar o MP4 de verdade: gerar '+
            'video precisa do Univerdroid no Android ou da UM no Termux '+
            'com o ffmpeg instalado. O desenho e os '+filme.quadros+
            ' quadro(s) foram feitos, mas nenhum arquivo foi criado.',linha);
        let r;
        try{r=await host.videoSalvar(filme.id,nome);}
        catch(e){throw new ErroUM(e.message,linha);}
        if(r===null||r===undefined||r===false||(r&&r.ok===false))
          throw new ErroUM((r&&r.erro)||'Nao consegui salvar o video "'+
            nome+'".',linha);
        filme._salvo=true;
        return typeof r==='string'?r:String(r.caminho||nome);}
    }
    throw new ErroUM('Nao conheco a magia "'+nomeBruto+'". Dica: confira o nome no Manual, ou importe a biblioteca dela com importar "nome".',linha);
  }
  function conferirHostVideo(r,oQue,linha){
    if(r===false||(r&&r.ok===false))
      throw new ErroUM((r&&r.erro)||('Nao consegui '+oQue+'.'),linha);
  }
  function conferirEndereco(end,linha){
    if(/^\s*javascript:/i.test(end))throw new ErroUM('Endereco javascript: nao e aceito por seguranca.',linha);
  }
  async function requisicao(metodo,url,corpo,cabecalhos,linha){
    if(!host.requisicao)throw new ErroUM('Internet nao esta disponivel aqui.',linha);
    const corpoTexto=corpo===null||corpo===undefined?null:
      (typeof corpo==='string'?corpo:JSON.stringify(paraJS(corpo)));
    const r=await host.requisicao(metodo,url,corpoTexto,cabecalhos||{});
    return{status:r.status,corpo:r.corpo};
  }
  function ligarServidor(porta,conteudo,visitas,endereco,linha){
    if(!host.ligarServidor)throw new ErroUM('O servidor nao esta disponivel aqui.',linha);
    let rotas;
    if(conteudo&&conteudo.__pagina)rotas={'/':{tipo:'text/html; charset=utf-8',corpo:paginaParaHtml(conteudo)}};
    else if(ehMapa(conteudo)){rotas={};for(const[k,v]of conteudo.entradas){
      const c=v&&v.__pagina?paginaParaHtml(v):String(v);
      rotas[k]={tipo:c.trim().startsWith('<')?'text/html; charset=utf-8':'text/plain; charset=utf-8',corpo:c};}}
    else{const c=String(conteudo===undefined?'':conteudo);
      rotas={'/':{tipo:c.trim().startsWith('<')?'text/html; charset=utf-8':'text/plain; charset=utf-8',corpo:c}};}
    const ok=host.ligarServidor(Number(porta)||8080,rotas,Number(visitas)||0,endereco?String(endereco):'127.0.0.1');
    if(ok===false)throw new ErroUM('Nao consegui ligar o servidor na porta '+porta+'. Talvez ela ja esteja em uso.',linha);
    saida('Servidor ligado em http://localhost:'+(Number(porta)||8080)+'/ — abra no navegador do aparelho. Para desligar, toque em Parar servidor.');
    return true;
  }

  /* -------- preparo das linhas: unispeak + multiUM + conversa -------- */
  // importar + "multiUM" e importar + multiUM, caixa variada; pode vir
  // com o resto do programa na mesma linha
  const RE_IMPORT_MULTI=/^\s*;?\s*(?:importar|import|usar|use)\s*\+\s*(?:"multium"|'multium'|multium)(?=\s|;|$)/i;
  // importar + "video" e importar + video, caixa variada; idem multiUM
  const RE_IMPORT_VIDEO=/^\s*;?\s*(?:importar|import|usar|use)\s*\+\s*(?:"v[ií]deo"|'v[ií]deo'|v[ií]deo)(?=\s|;|$)/i;
  function preparar(fonte){
    let linhas=String(fonte).replace(/\r\n?/g,'\n').split('\n');
    // bootstrap pode vir com o resto do programa na mesma linha:
    // importer + "unispeak" afficher ("oi")
    const bootstrap=/^\s*;?\s*(importar|import|importer|importieren|importare|importeer|usar|use)\s*\+\s*"unispeak"(?=\s|;|$)/i;
    let ativo=unispeakAtivo; let linguaUni=linguaUnispeak; const mapas=mapasUni(); const saidaLinhas=[];
    let ativoMulti=multiUMAtivo;
    const conhecidos=nomesConhecidos(fonte,
      [...globalBoxes.keys(),...magias.keys()]);
    const empurrar=(texto,numero)=>saidaLinhas.push(
      {texto,numero,multiUM:ativoMulti});
    linhas.forEach((linhaBruta,idx)=>{
      const numero=idx+1;
      let linha=linhaBruta;
      const mb=linha.match(bootstrap);
      if(mb){ativo=true;unispeakAtivo=true;
        linguaUni={importer:'fr',importieren:'de',importare:'it',importeer:'nl'}[mb[1].toLowerCase()]||linguaUni;
        linguaUnispeak=linguaUni;
        empurrar('importar + "unispeak"',numero);
        linha=linha.slice(mb[0].length).replace(/^\s*;\s*/,'');
        if(!linha.trim())return;}
      for(;;){
        const mm=linha.match(RE_IMPORT_MULTI);
        if(mm){ativoMulti=true;multiUMAtivo=true;
          empurrar('importar + "multiUM"',numero);
          linha=linha.slice(mm[0].length).replace(/^\s*;\s*/,'');
          if(!linha.trim())return;
          continue;}
        const mv=linha.match(RE_IMPORT_VIDEO);
        if(mv){empurrar('importar + "video"',numero);
          linha=linha.slice(mv[0].length).replace(/^\s*;\s*/,'');
          if(!linha.trim())return;
          continue;}
        break;
      }
      if(ativo&&linha.trim()&&!/^\s*#/.test(linha))linha=traduzirLinha(linha,mapas,linguaUni);
      const extras=host.palavrasExtras?host.palavrasExtras():null;
      if(extras&&Object.keys(extras).length&&linha.trim()&&!/^\s*(--|#)/.test(linha))
        linha=traduzirLinha(linha,{pt:extras},'pt');
      // varios comandos numa linha so viram linhas separadas aqui,
      // cada um ainda passando pela conversa natural; com a multiUM,
      // cada comando e normalizado antes (variacoes e truques), e
      // sem ela um truque reconhecivel da erro ensinando a importar
      // antes de qualquer linha executar
      const fila=dividirLinha(linha,ativoMulti,conhecidos);
      while(fila.length){
        const seg=fila.shift();
        const mi=seg.match(RE_IMPORT_MULTI);
        if(mi){ativoMulti=true;multiUMAtivo=true;
          empurrar('importar + "multiUM"',numero);
          const resto=seg.slice(mi[0].length).replace(/^\s*;\s*/,'');
          if(resto.trim())fila.unshift(...dividirLinha(resto,true,conhecidos));
          continue;}
        const mv=seg.match(RE_IMPORT_VIDEO);
        if(mv){empurrar('importar + "video"',numero);
          const resto=seg.slice(mv[0].length).replace(/^\s*;\s*/,'');
          if(resto.trim())
            fila.unshift(...dividirLinha(resto,ativoMulti,conhecidos));
          continue;}
        if(!ativoMulti){
          const truque=detectarTruqueMulti(seg,conhecidos);
          if(truque)throw erroTruqueMulti(truque,numero);
          for(const conv of conversaParaUM(seg))empurrar(conv,numero);
        }else{
          for(const parte of dividirComandoE(seg)){
            const normal=normalizarMulti(parte,numero,conhecidos);
            for(const conv of conversaParaUM(normal))empurrar(conv,numero);
          }
        }
      }
    });
    return saidaLinhas;
  }

  async function importar(nome,extensao,linha){
    const chave=(extensao?'+':'')+nome;
    if(importadas.has(chave))return;
    if(extensao){
      const n=semAcento(nome);
      if(n==='estilo'||n==='style'){extensoes.add('estilo');importadas.add(chave);return;}
      if(['servidor','server','localhost','servidor-local'].includes(n)){extensoes.add('servidor');importadas.add(chave);return;}
      if(n==='unispeak'){unispeakAtivo=true;importadas.add(chave);return;}
      if(n==='multium'){multiUMAtivo=true;extensoes.add('multium');
        importadas.add(chave);return;}
      if(n==='video'){extensoes.add('video');importadas.add(chave);return;}
      const fonte=host.lerExtensao?host.lerExtensao(nome):null;
      if(fonte){importadas.add(chave);await executarFonte(fonte);return;}
      throw new ErroUM('Extensao "'+nome+'" nao encontrada. Oficiais: estilo, servidor, unispeak, multiUM, video. Propria: coloque em extensoes/'+nome+'.um.',linha);
    }
    let fonte=null;
    if(/^https?:\/\//.test(nome)){
      fonte=host.lerBibliotecaUrl?await host.lerBibliotecaUrl(nome):null;
      if(!fonte){const r=await requisicao('GET',nome,null,{},linha);fonte=r.corpo;
        if(host.guardarBibliotecaUrl)host.guardarBibliotecaUrl(nome,fonte);}
    }else if(host.lerBiblioteca)fonte=host.lerBiblioteca(nome);
    if(!fonte)throw new ErroUM('Biblioteca "'+nome+'" nao encontrada. Oficiais: discord, telegram, banco. Instale na aba Bibliotecas ou coloque em bibliotecas/'+nome+'.um.',linha);
    importadas.add(chave);
    await executarFonte(fonte);
  }

  /* -------- executor de bloco (linhas) -------- */
  function semComentario(t){
    // remove comentario # fora de aspas; '-- ' so e comentario se nao for '-- mostrar'
    let aspas=null;
    for(let i=0;i<t.length;i++){const c=t[i];
      if(aspas){if(c===aspas&&t[i-1]!=='\\')aspas=null;}
      else if(c==='"'||c==="'")aspas=c;
      else if(c==='#')return t.slice(0,i);
      else if(c==='-'&&t[i+1]==='-'&&i>0&&/\s/.test(t[i-1]))return t.slice(0,i);}
    return t;
  }
  const RE={
    fim:/^(fim|end|fin)$/i,
    senao:/^(senão|senao|else|si no|sino|sinon)\s*:?$/i,
    senaoSe:/^(senão se|senao se|else if|si no si|sino si)\b\s*(.*)$/i,
    se:/^(se|if|si)\b\s*(.*)$/i,
    enquanto:/^(enquanto|while|mientras)\b\s*(.*)$/i,
    repetir:/^(repetir|repeat)\b\s*(.*)$/i,
    paraCada:/^(para cada|for each)\b\s*(.*)$/i,
    magia:/^(magia|magic)\s+([\p{L}_][\p{L}\p{N}_]*)\s*\(([^)]*)\)\s*:?\s*$/iu,
    tentar:/^(tentar|try|intentar)\s*:?$/i,
    pegar:/^(pegar|catch|atrapar|capturar)\s+"([^"]+)"\s*:?\s*$/i,
    devolver:/^(devolver|return)\b\s*(.*)$/i,
    mostrar:/^(?:--\s*)?(mostrar|show)\b\s*(.*)$/i,
    importar:/^(importar|import|usar|use)\s*(\+)?\s*"([^"]+)"\s*$/i,
    existe:/^(a|the|la|o)\s+"([^"]+)"\s+(existe|exists)\s*$/i,
    criar:/^(a|the|la|o)\s+"([^"]+)"\s+(?:eh igual a|é igual a|is equal to|is equal a|es igual a|=)\s*(.+)$/i,
    mudarFicha:/^(mudar|change|cambiar)\s+"([^"]+)"\s+(?:de|from)\s+"([^"]+)"\s+(?:para|a|to)\s+(.+)$/i,
    mudar:/^(mudar|change|cambiar)\s+"([^"]+)"\s+(?:para|a|to)\s+(.+)$/i,
    adicionarFicha:/^(adicionar|add|añadir|anadir|colocar)\s+(?:a|the|la)\s+"([^"]+)"\s+(?:a|to)\s+(?:a\s+|the\s+|la\s+)?"([^"]+)"\s*$/i,
    adicionarLista:/^(adicionar|colocar|add)\s+(.+?)\s+(?:em|in|en)\s+"([^"]+)"\s*$/i,
    atribuir:/^([\p{L}_][\p{L}\p{N}_]*)\s*=(?!=)\s*(.+)$/iu,
    darErro:/^(dar erro|dar error|throw)\b\s*(.*)$/i,
    parar:/^(parar|stop|break)$/i,
    continuar:/^(continuar|continue)$/i,
  };
  function tirarParenteses(s){
    s=s.trim();
    if(s.startsWith('(')&&s.endsWith(')')){
      let prof=0,aspas=null;
      for(let i=0;i<s.length;i++){const c=s[i];
        if(aspas){if(c===aspas&&s[i-1]!=='\\')aspas=null;}
        else if(c==='"'||c==="'")aspas=c;
        else if(c==='(')prof++;else if(c===')'){prof--;if(prof===0&&i<s.length-1)return s;}}
      return s.slice(1,-1).trim();
    }
    return s;
  }
  async function valorDe(s,escopos,linha,multiUM){
    s=s.trim();
    // mudar "x" a "1000": texto numerico entre aspas vira numero
    const m=s.match(/^"(-?\d+(?:[.,]\d+)?)"$/);
    return avaliar(parseExpr(s,linha,multiUM),escopos,linha);
  }
  async function condicao(s,escopos,linha,multiUM){
    s=s.trim().replace(/\s*:\s*$/,'').replace(/\s+(então|entao|then|entonces)\s*$/i,'')
      .replace(/\s*:\s*$/,'');
    const m=s.match(/^"([^"]+)"$/);
    if(m)return !!caixa(escopos,m[1]);
    return verdade(await avaliar(parseExpr(tirarParenteses(s),linha,multiUM),escopos,linha));
  }
  // coleta bloco ate fim/senao/pegar no mesmo nivel; devolve [linhas, resto, terminador]
  function coletar(linhas,i){
    const bloco=[];let prof=0;
    while(i<linhas.length){
      const t=semComentario(linhas[i].texto).trim();
      const abre=RE.se.test(t)&&!/fim\s*$/.test(t)||RE.enquanto.test(t)||RE.repetir.test(t)||
        RE.paraCada.test(t)||RE.magia.test(t)||RE.tentar.test(t);
      if(prof===0&&(RE.fim.test(t)||RE.senao.test(t)||RE.senaoSe.test(t)||RE.pegar.test(t)))
        return[bloco,i,t];
      if(abre)prof++;
      else if(RE.fim.test(t))prof--;
      bloco.push(linhas[i]);i++;
    }
    return[bloco,i,null];
  }
  async function executarBloco(linhas,escopos,opcoes){
    opcoes=opcoes||{};
    let i=0;
    while(i<linhas.length){
      const {texto,numero,multiUM}=linhas[i];
      let t=semComentario(texto).trim();
      i++;
      if(!t)continue;
      if(/^--/.test(t)&&!RE.mostrar.test(t))continue;
      let m;
      try{
      if(RE.fim.test(t)||RE.senao.test(t)||RE.pegar.test(t))continue;
      if(m=t.match(RE.importar)){await importar(m[3],!!m[2],numero);continue;}
      if(m=t.match(RE.magia)){
        const params=m[3].trim()?m[3].split(',').map(p=>p.trim().replace(/^"|"$/g,'')):[];
        const[corpo,fimIdx,term]=coletar(linhas,i);
        if(!term)throw new ErroUM('A magia "'+m[2]+'" nao tem fim. Dica: termine com fim.',numero);
        magias.set(m[2],{params,corpo});i=fimIdx+1;continue;}
      if(m=t.match(RE.se)){
        // forma de uma linha: se "chata" então "legal" fim
        const umaLinha=m[2].match(/^(.*?)\s+(?:então|entao|then|entonces)\s+(.+?)\s+(?:fim|end|fin)$/i);
        if(umaLinha){if(await condicao(umaLinha[1],escopos,numero,multiUM))
          await executarBloco([{texto:umaLinha[2],numero,multiUM}],escopos);continue;}
        let condTexto=m[2],feito=false;
        for(;;){
          const[bloco,fimIdx,term]=coletar(linhas,i);
          if(!term)throw new ErroUM('O se nao tem fim. Dica: termine com fim.',numero);
          if(!feito&&await condicao(condTexto,escopos,numero,multiUM)){await executarBloco(bloco,escopos);feito=true;}
          i=fimIdx;
          const termLinha=linhas[i];const tt=semComentario(termLinha.texto).trim();i++;
          const ms=tt.match(RE.senaoSe);
          if(ms){condTexto=ms[2];continue;}
          if(RE.senao.test(tt)){
            const[bloco2,fim2,term2]=coletar(linhas,i);
            if(!feito)await executarBloco(bloco2,escopos);
            i=fim2+1;}
          break;
        }
        continue;}
      if(m=t.match(RE.enquanto)){
        const[bloco,fimIdx,term]=coletar(linhas,i);
        if(!term)throw new ErroUM('O enquanto nao tem fim.',numero);
        let voltas=0;
        while(await condicao(m[2],escopos,numero,multiUM)){
          if(++voltas>100000)throw new ErroUM('O enquanto rodou demais (100 mil voltas) e eu parei pra nao travar. Dica: confira se algo muda dentro dele.',numero);
          try{await executarBloco(bloco,escopos);}catch(e){if(e instanceof Parar)break;if(e instanceof Continuar)continue;throw e;}
        }
        i=fimIdx+1;continue;}
      if(m=t.match(RE.repetir)){
        const vezesTexto=m[2].trim().replace(/\s*:\s*$/,'')
          .replace(/\s+(vezes|times|veces)\s*$/i,'').replace(/\s*:\s*$/,'');
        const vezes=Math.floor(await avaliar(parseExpr(tirarParenteses(vezesTexto),numero,multiUM),escopos,numero));
        const[bloco,fimIdx,term]=coletar(linhas,i);
        if(!term)throw new ErroUM('O repetir nao tem fim.',numero);
        for(let v=0;v<vezes;v++){
          try{await executarBloco(bloco,escopos);}catch(e){if(e instanceof Parar)break;if(e instanceof Continuar)continue;throw e;}}
        i=fimIdx+1;continue;}
      if(m=t.match(RE.paraCada)){
        const mm=m[2].match(/^"([^"]+)"\s+(?:em|in|en)\s+(.+)$/i);
        if(!mm)throw new ErroUM('Para cada se escreve: para cada "item" em "lista"',numero);
        let fonte=mm[2].trim().replace(/\s*:\s*$/,'');let itens;
        const nomeLista=fonte.match(/^"([^"]+)"$/);
        if(nomeLista){const b=caixa(escopos,nomeLista[1]);itens=b?b.valor:null;}
        else itens=await avaliar(parseExpr(tirarParenteses(fonte),numero,multiUM),escopos,numero);
        const[bloco,fimIdx,term]=coletar(linhas,i);
        if(!term)throw new ErroUM('O para cada nao tem fim.',numero);
        let lista=Array.isArray(itens)?itens:typeof itens==='string'?itens.split(''):
          ehMapa(itens)?[...itens.entradas.keys()]:ehFicha(itens)?[...itens.campos.keys()]:[];
        for(const item of lista){
          definir(escopos,mm[1],item);
          try{await executarBloco(bloco,escopos);}catch(e){if(e instanceof Parar)break;if(e instanceof Continuar)continue;throw e;}}
        i=fimIdx+1;continue;}
      if(RE.tentar.test(t)){
        const[bloco,fimIdx,term]=coletar(linhas,i);
        if(!term||!RE.pegar.test(term))throw new ErroUM('O tentar precisa de pegar "erro" ... fim.',numero);
        const nomeErro=term.match(RE.pegar)[2];
        const[blocoErro,fim2]=coletar(linhas,fimIdx+1);
        try{await executarBloco(bloco,escopos);}
        catch(e){if(e instanceof Devolver||e instanceof Parar||e instanceof Continuar)throw e;
          definir(escopos,nomeErro,e.message);await executarBloco(blocoErro,escopos);}
        i=fim2+1;continue;}
      if(m=t.match(RE.devolver)){
        throw new Devolver(m[2]?await avaliar(parseExpr(tirarParenteses(m[2]),numero,multiUM),escopos,numero):null);}
      if(RE.parar.test(t))throw new Parar();
      if(RE.continuar.test(t))throw new Continuar();
      if(m=t.match(RE.darErro)){
        const v=m[2]?await avaliar(parseExpr(tirarParenteses(m[2]),numero,multiUM),escopos,numero):'erro';
        throw new ErroUM(String(v),numero);}
      if(m=t.match(RE.existe)){
        definir(escopos,m[2],{__ficha:true,nome:m[2],campos:new Map()});continue;}
      if(m=t.match(RE.criar)){
        definir(escopos,m[2],await valorDe(tirarParenteses(m[3]),escopos,numero,multiUM));continue;}
      if(m=t.match(RE.mudarFicha)){
        const fichaB=caixa(escopos,m[3]);
        if(!fichaB||!ehFicha(fichaB.valor))throw new ErroUM('A fichinha "'+m[3]+'" nao existe. Dica: a "'+m[3]+'" existe',numero);
        const valor=await valorDe(tirarParenteses(m[4]),escopos,numero,multiUM);
        const campo=fichaB.valor.campos.get(m[2]);
        if(campo)campo.valor=valor;else fichaB.valor.campos.set(m[2],{valor});
        continue;}
      if(m=t.match(RE.mudar)){
        const b=caixa(escopos,m[2]);
        if(!b)throw new ErroUM('A caixinha "'+m[2]+'" ainda nao existe pra mudar. Dica: crie antes com a "'+m[2]+'" eh igual a (valor).',numero);
        let bruto=m[3].trim();
        const numerico=bruto.match(/^"(-?\d+(?:[.,]\d+)?)"$/);
        b.valor=numerico?parseFloat(numerico[1].replace(',','.'))
          :await valorDe(tirarParenteses(bruto),escopos,numero,multiUM);
        continue;}
      if(m=t.match(RE.adicionarFicha)){
        const caixaB=caixa(escopos,m[2]),fichaB=caixa(escopos,m[3]);
        if(!caixaB)throw new ErroUM('A caixinha "'+m[2]+'" nao existe.',numero);
        if(!fichaB||!ehFicha(fichaB.valor))throw new ErroUM('A fichinha "'+m[3]+'" nao existe. Dica: a "'+m[3]+'" existe',numero);
        fichaB.valor.campos.set(m[2],caixaB); // liga, nao copia
        continue;}
      if(m=t.match(RE.adicionarLista)){
        const b=caixa(escopos,m[3]);
        if(!b||!Array.isArray(b.valor))throw new ErroUM('"'+m[3]+'" nao e uma lista.',numero);
        b.valor.push(await valorDe(tirarParenteses(m[2]),escopos,numero,multiUM));continue;}
      if(m=t.match(RE.mostrar)){
        const v=await avaliar(parseExpr(tirarParenteses(m[2]),numero,multiUM),escopos,numero);
        saida(mostrarValor(v));continue;}
      if((m=t.match(RE.atribuir))&&!['se','enquanto'].includes(semAcento(m[1]))){
        definir(escopos,m[1],await valorDe(tirarParenteses(m[2]),escopos,numero,multiUM));continue;}
      // expressao solta (chamada de magia etc.); com a multiUM, o
      // resultado aparece sozinho (chae + 1 mostra 8), sem ambiguidade
      const v=await avaliar(parseExpr(t,numero,multiUM),escopos,numero);
      if(v!==null&&v!==undefined){
        if(opcoes.repl)saida('=> '+mostrarValor(v));
        else if(multiUM)saida(mostrarValor(v));
      }
      }catch(e){
        if(e instanceof Devolver||e instanceof Parar||e instanceof Continuar)throw e;
        if(e instanceof ErroUM){if(!e.linha)e.linha=numero;throw e;}
        throw new ErroUM(e.message,numero);
      }
    }
  }
  async function executarFonte(fonte,opcoes){
    await executarBloco(preparar(fonte),[globalBoxes],opcoes);
  }
  return{
    versao:VERSAO_UM,nucleo:NUCLEO,
    async rodar(fonte){await executarFonte(fonte);},
    async repl(linha){
      const t=linha.trim();
      if(/^(ajuda|help|ayuda)$/i.test(t)){saida('Escreva UM linha a linha. Exemplos:\n  a "brilho" eh igual a (7)\n  mostrar (brilho)\n  cria uma caixinha chamada "x" com o valor 3\nCom importar + "multiUM" ela aceita variacoes e truques:\n  "chae" eh (7)\n  mostrar (chae)\nCom importar + "video" ela desenha e salva MP4:\n  a "filme" eh igual a (video_novo(720, 720, 30))\n  video_fundo(filme, "#050510")\n  video_circulo(filme, 360, 360, 40, "rosa")\n  video_quadro(filme)\n  video_salvar(filme, "galaxia.mp4")\nComandos: ajuda, caixinhas, sair');return;}
      if(/^(caixinhas|boxes|cajitas)$/i.test(t)){
        if(!globalBoxes.size)saida('(nenhuma caixinha ainda)');
        for(const[nome,b]of globalBoxes)saida(nome+' = '+mostrarValor(b.valor));return;}
      if(/^(sair|exit|salir)$/i.test(t)){saida('Tchau! As caixinhas continuam aqui quando voltar.');return;}
      await executarFonte(linha,{repl:true});
    },
    caixinhas(){const o={};for(const[n,b]of globalBoxes)o[n]=paraJS(b.valor);return o;},
    _internos:{globalBoxes,magias,extensoes}
  };
}
const api={criarUM,VERSAO_UM,NUCLEO,MULTIUM_VERSAO,UNISPEAK_EMBUTIDO,normalizarUnispeak,mapaUnispeakCompleto,
  traduzirLinha,conversaParaUM,paginaParaHtml,mostrarValor,ErroUM,
  normalizarMulti,normalizarProgramaMulti,detectarTruqueMulti,dividirComandoE,dividirLinha};
if(typeof module!=='undefined'&&module.exports)module.exports=api;
global.UM=api;
})(typeof window!=='undefined'?window:globalThis);
