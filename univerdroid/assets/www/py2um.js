/* Univerdroid — conversor Python -> UM (modulo reutilizavel).
   Converte de verdade um subconjunto honesto do Python para magias UM:
   def/return, atribuicoes, if/elif/else, while, for in range/lista/texto,
   print, operacoes/comparacoes, listas/dicionarios, metodos comuns de
   texto/lista, import math, try/except. O que nao da (classe, gerador,
   decorador, lambda, comprehensions, with, import de outro modulo...)
   vira relatorio claro por funcao + magia que da erro explicando.
   Nunca finge conversao.
   Uso: const {converterPython} = require('./py2um.js');
        converterPython(codigo, 'nome') -> {um, relatorio:{convertidas,
        naoConvertidas:[{nome,motivo}], avisos:[]}} */
(function (global) {
'use strict';
const MATH={sqrt:'raiz',floor:'piso',ceil:'teto',fabs:'absoluto',pow:'potencia'};
const BUILTINS={len:'tamanho',str:'texto',abs:'absoluto',min:'menor',max:'maior',
  round:'arredondar',sum:'somar',sorted:'ordenar',reversed:'inverter',input:'perguntar',
  print:'mostrar',int:'inteiro',float:'numero'};
const METODOS={upper:'maiusculo',lower:'minusculo',strip:'aparar',title:null,capitalize:null};

function indentacao(linha){const m=linha.match(/^[ ]*/);return m[0].length;}
/* divide em blocos logicos por indentacao (4 espacos ou tab=4) */
function linhasLogicas(fonte){
  const brutas=String(fonte).replace(/\t/g,'    ').replace(/\r\n?/g,'\n').split('\n');
  const out=[];let acumulado=null,prof=0;
  for(const bruta of brutas){
    const semComentario=removerComentario(bruta);
    if(!acumulado&&!semComentario.trim())continue;
    if(acumulado!==null){acumulado+=' '+semComentario.trim();}
    else acumulado=semComentario.replace(/\s+$/,'');
    prof=0;let aspas=null;
    for(const c of acumulado){if(aspas){if(c===aspas)aspas=null;}
      else if(c==='"'||c==="'")aspas=c;else if('([{'.includes(c))prof++;else if(')]}'.includes(c))prof--;}
    if(prof<=0&&!acumulado.trimEnd().endsWith('\\')){out.push(acumulado);acumulado=null;}
    else if(acumulado.trimEnd().endsWith('\\'))acumulado=acumulado.trimEnd().slice(0,-1);
  }
  if(acumulado)out.push(acumulado);
  return out.map(l=>({indent:indentacao(l),texto:l.trim()}));
}
function removerComentario(linha){
  let aspas=null;
  for(let i=0;i<linha.length;i++){const c=linha[i];
    if(aspas){if(c===aspas&&linha[i-1]!=='\\')aspas=null;}
    else if(c==='"'||c==="'")aspas=c;
    else if(c==='#')return linha.slice(0,i);}
  return linha;
}
/* ---- conversao de expressao Python -> UM ---- */
class NaoConversivel extends Error{}
function dividirTopo(s,sep){
  const partes=[];let prof=0,aspas=null,atual='';
  for(let i=0;i<s.length;i++){const c=s[i];
    if(aspas){atual+=c;if(c===aspas&&s[i-1]!=='\\')aspas=null;continue;}
    if(c==='"'||c==="'"){aspas=c;atual+=c;continue;}
    if('([{'.includes(c))prof++;if(')]}'.includes(c))prof--;
    if(prof===0&&s.startsWith(sep,i)){partes.push(atual);atual='';i+=sep.length-1;continue;}
    atual+=c;}
  partes.push(atual);return partes;
}
function expr(py,ctx){
  py=py.trim();
  if(!py)throw new NaoConversivel('expressao vazia');
  if(/\blambda\b/.test(py))throw new NaoConversivel('lambda nao tem equivalente direto na UM');
  if(/\byield\b/.test(py))throw new NaoConversivel('gerador (yield) nao tem equivalente na UM');
  if(/\[.+\bfor\b.+\bin\b.+\]/.test(py)||/\{.+\bfor\b.+\bin\b.+\}/.test(py))
    throw new NaoConversivel('comprehension nao tem equivalente direto; use transformar/filtrar ou um para cada');
  // ternario
  const tern=py.match(/^(.+?)\s+if\s+(.+?)\s+else\s+(.+)$/);
  if(tern&&!py.startsWith('('))throw new NaoConversivel('expressao condicional (a if c else b); reescreva com se/senao');
  // or / and (menor precedencia)
  for(const[pyOp,umOp]of[[' or ',' ou '],[' and ',' e ']]){
    const partes=dividirTopo(py,pyOp);
    if(partes.length>1)return partes.map(p=>'('+expr(p,ctx)+')').join(umOp);
  }
  if(py.startsWith('not '))return 'nao ('+expr(py.slice(4),ctx)+')';
  // comparacoes e "in"
  for(const op of['==','!=','>=','<=','>','<']){
    const partes=dividirTopo(py,' '+op+' ');
    if(partes.length===2)return expr(partes[0],ctx)+' '+op+' '+expr(partes[1],ctx);
  }
  const emPartes=dividirTopo(py,' in ');
  if(emPartes.length===2)return 'contem('+expr(emPartes[1],ctx)+', '+expr(emPartes[0],ctx)+')';
  const naoEm=dividirTopo(py,' not in ');
  if(naoEm.length===2)return 'nao contem('+expr(naoEm[1],ctx)+', '+expr(naoEm[0],ctx)+')';
  // soma/subtracao de topo (cuidado com sinal inicial)
  for(const op of[' + ',' - ']){
    const partes=dividirTopo(py,op);
    if(partes.length>1)return partes.map(p=>expr(p,ctx)).join(op);
  }
  // potencia e divisao inteira
  let partes=dividirTopo(py,' ** ');
  if(partes.length===2)return 'potencia('+expr(partes[0],ctx)+', '+expr(partes[1],ctx)+')';
  partes=dividirTopo(py,' // ');
  if(partes.length===2)return 'piso('+expr(partes[0],ctx)+' / '+expr(partes[1],ctx)+')';
  for(const op of[' * ',' / ',' % ']){
    partes=dividirTopo(py,op);
    if(partes.length>1)return partes.map(p=>expr(p,ctx)).join(op);
  }
  return primario(py,ctx);
}
function primario(py,ctx){
  py=py.trim();
  if(py==='True')return 'sim'; if(py==='False')return 'nao'; if(py==='None')return 'nada';
  if(/^-?\d+(\.\d+)?$/.test(py))return py;
  // f-string simples: f"oi {nome}!"
  let m=py.match(/^f"([^"]*)"$/)||py.match(/^f'([^']*)'$/);
  if(m){
    const pedacos=m[1].split(/\{([^}]+)\}/);
    if(pedacos.length===1)return '"'+m[1]+'"';
    return pedacos.map((p,i)=>i%2===0?'"'+p+'"':'texto('+expr(p,ctx)+')').join(' + ');
  }
  if(/^"[^"]*"$/.test(py)||/^'[^']*'$/.test(py))
    return '"'+py.slice(1,-1).replace(/"/g,'\\"')+'"';
  if(py.startsWith('(')&&py.endsWith(')')){
    const dentro=py.slice(1,-1);
    const partes=dividirTopo(dentro,',');
    if(partes.length>1)return '['+partes.filter(p=>p.trim()).map(p=>expr(p,ctx)).join(', ')+']'; // tupla -> lista
    return '('+expr(dentro,ctx)+')';
  }
  if(py.startsWith('[')&&py.endsWith(']')){
    const dentro=py.slice(1,-1).trim();
    if(!dentro)return '[]';
    return '['+dividirTopo(dentro,',').map(p=>expr(p,ctx)).join(', ')+']';
  }
  if(py.startsWith('{')&&py.endsWith('}')){
    const dentro=py.slice(1,-1).trim();
    if(!dentro)return '{}';
    return '{'+dividirTopo(dentro,',').map(par=>{
      const kv=dividirTopo(par,':');
      if(kv.length!==2)throw new NaoConversivel('conjunto (set) nao tem equivalente direto; use lista');
      return expr(kv[0],ctx)+': '+expr(kv[1],ctx);}).join(', ')+'}';
  }
  // metodo: obj.metodo(args)
  m=py.match(/^(.+)\.(\w+)\((.*)\)$/s);
  if(m&&!m[1].includes('(')||m&&balanceado(m[1])){
    const obj=m[1],metodo=m[2],argsTexto=m[3].trim();
    const args=argsTexto?dividirTopo(argsTexto,',').map(a=>expr(a,ctx)):[];
    if(obj==='math'){
      if(MATH[metodo])return MATH[metodo]+'('+args.join(', ')+')';
      throw new NaoConversivel('math.'+metodo+' nao tem equivalente na UM');
    }
    if(METODOS[metodo])return METODOS[metodo]+'('+expr(obj,ctx)+')';
    switch(metodo){
      case 'replace':return 'trocar('+expr(obj,ctx)+', '+args.join(', ')+')';
      case 'split':return 'separar('+expr(obj,ctx)+(args.length?', '+args[0]:'')+')';
      case 'join':return 'juntar('+args[0]+', '+expr(obj,ctx)+')';
      case 'startswith':return 'comeca('+expr(obj,ctx)+', '+args[0]+')';
      case 'endswith':return 'termina('+expr(obj,ctx)+', '+args[0]+')';
      case 'append':throw new NaoConversivel('__append__:'+obj+'|'+args[0]);
      case 'pop':return 'tirar_ultimo('+expr(obj,ctx)+')';
      case 'index':throw new NaoConversivel('metodo .index() nao tem equivalente direto');
      case 'keys':return 'chaves('+expr(obj,ctx)+')';
      case 'values':return 'valores('+expr(obj,ctx)+')';
      case 'get':return expr(obj,ctx)+'['+args[0]+']';
      case 'format':throw new NaoConversivel('.format() nao convertido; use f-string ou concatenacao com +');
      default:throw new NaoConversivel('metodo .'+metodo+'() nao tem equivalente conhecido na UM');
    }
  }
  // indice / fatia: obj[idx], obj[a:b]
  m=py.match(/^(.+)\[([^\]]+)\]$/s);
  if(m&&balanceado(m[1])){
    const obj=expr(m[1],ctx),idx=m[2].trim();
    if(idx.includes(':')){
      const[a,b]=idx.split(':').map(s=>s.trim());
      const inicio=a?expr(a,ctx)+' + 1':'1';
      if(!b)throw new NaoConversivel('fatia sem fim [a:] nao convertida');
      return 'pedaco('+obj+', '+inicio+', '+expr(b,ctx)+')';
    }
    if(/^-1$/.test(idx))return 'ultimo('+obj+')';
    if(/^\d+$/.test(idx))return obj+'['+(parseInt(idx,10)+1)+']'; // Python conta do 0, UM do 1
    if(/^".*"$/.test(idx)||/^'.*'$/.test(idx))return obj+'['+expr(idx,ctx)+']';
    return obj+'['+expr(idx,ctx)+' + 1]';
  }
  // chamada: nome(args)
  m=py.match(/^([\w.]+)\((.*)\)$/s);
  if(m){
    const nome=m[1],argsTexto=m[2].trim();
    if(nome.includes('.'))throw new NaoConversivel('chamada '+nome+'() de outro modulo nao convertida');
    const args=argsTexto?dividirTopo(argsTexto,',').map(a=>{
      if(/^\w+\s*=/.test(a.trim()))throw new NaoConversivel('argumento nomeado (nome=valor) nao convertido');
      return expr(a,ctx);}) : [];
    if(nome==='range')throw new NaoConversivel('__range__:'+args.join('|'));
    if(BUILTINS[nome])return BUILTINS[nome]+'('+args.join(', ')+')';
    if(ctx.funcoes.has(nome))return nome+'('+args.join(', ')+')';
    if(ctx.importsMath&&ctx.importsMath[nome])return ctx.importsMath[nome]+'('+args.join(', ')+')';
    throw new NaoConversivel('funcao "'+nome+'" desconhecida (nao definida no arquivo nem utilidade da UM)');
  }
  if(py==='math.pi')return '3.141592653589793';
  if(py==='math.e')return '2.718281828459045';
  if(/^\w+$/.test(py))return py;
  if(/^-\s*.+/.test(py))return '-'+expr(py.slice(1),ctx);
  throw new NaoConversivel('expressao nao reconhecida: '+py);
}
function balanceado(s){let p=0;for(const c of s){if('([{'.includes(c))p++;if(')]}'.includes(c))p--;if(p<0)return false;}return p===0;}

/* ---- conversao de bloco (lista de linhas logicas) ---- */
function converterBloco(linhas,i,indentBase,ctx,nivel){
  const saida=[];const pad='  '.repeat(nivel);
  while(i<linhas.length&&linhas[i].indent>=indentBase){
    const {indent,texto}=linhas[i];
    if(indent>indentBase)throw new NaoConversivel('indentacao inesperada perto de: '+texto);
    let m;
    if(m=texto.match(/^if\s+(.+):$/)){
      let cond=m[1];i++;
      for(;;){
        const[bloco,ni]=converterBloco(linhas,i,indentBase+4,ctx,nivel+1);i=ni;
        saida.push(pad+(saida.length&&saida[saida.length-1].includes('__elif__')?'':'')+
          (cond===null?'senão':'se ('+expr(cond,ctx)+') então'));
        saida.push(...bloco);
        if(i<linhas.length&&linhas[i].indent===indentBase&&/^elif\s+.+:$/.test(linhas[i].texto)){
          cond=linhas[i].texto.match(/^elif\s+(.+):$/)[1];i++;
          // troca o ultimo cabecalho por senao se: marcamos reescrevendo
          saida.push(pad+'__ELIF__ '+expr(cond,ctx));cond='__ja__';continue;}
        if(i<linhas.length&&linhas[i].indent===indentBase&&/^else\s*:$/.test(linhas[i].texto)){
          i++;const[bloco2,ni2]=converterBloco(linhas,i,indentBase+4,ctx,nivel+1);i=ni2;
          saida.push(pad+'senão');saida.push(...bloco2);}
        break;
      }
      saida.push(pad+'fim');continue;
    }
    if(m=texto.match(/^while\s+(.+):$/)){
      i++;const[bloco,ni]=converterBloco(linhas,i,indentBase+4,ctx,nivel+1);i=ni;
      saida.push(pad+'enquanto ('+expr(m[1],ctx)+')');saida.push(...bloco);saida.push(pad+'fim');continue;
    }
    if(m=texto.match(/^for\s+(\w+)\s+in\s+(.+):$/)){
      const variavel=m[1],fonte=m[2].trim();i++;
      const[bloco,ni]=converterBloco(linhas,i,indentBase+4,ctx,nivel+1);i=ni;
      const rm=fonte.match(/^range\((.*)\)$/);
      if(rm){
        const args=dividirTopo(rm[1],',').map(a=>expr(a,ctx));
        let inicio='0',fim,passo='1';
        if(args.length===1)fim=args[0];
        else if(args.length>=2){inicio=args[0];fim=args[1];if(args[2])passo=args[2];}
        saida.push(pad+'a "'+variavel+'" eh igual a ('+inicio+')');
        const comp=passo.startsWith('-')?'maior que':'menor que';
        saida.push(pad+'enquanto ('+variavel+' '+comp+' '+fim+')');
        saida.push(...bloco);
        saida.push(pad+'  mudar "'+variavel+'" para ('+variavel+' + '+passo+')');
        saida.push(pad+'fim');
      }else{
        saida.push(pad+'para cada "'+variavel+'" em ('+expr(fonte,ctx)+')');
        saida.push(...bloco);saida.push(pad+'fim');
      }
      continue;
    }
    if(/^try\s*:$/.test(texto)){
      i++;const[bloco,ni]=converterBloco(linhas,i,indentBase+4,ctx,nivel+1);i=ni;
      let nomeErro='erro';
      if(i<linhas.length&&/^except\b.*:$/.test(linhas[i].texto)){
        const em=linhas[i].texto.match(/^except(?:\s+[\w.]+)?(?:\s+as\s+(\w+))?\s*:$/);
        if(em&&em[1])nomeErro=em[1];i++;}
      else throw new NaoConversivel('try sem except');
      const[blocoErro,ni2]=converterBloco(linhas,i,indentBase+4,ctx,nivel+1);i=ni2;
      saida.push(pad+'tentar');saida.push(...bloco);
      saida.push(pad+'pegar "'+nomeErro+'"');saida.push(...blocoErro);saida.push(pad+'fim');continue;
    }
    if(m=texto.match(/^return(?:\s+(.+))?$/)){
      saida.push(pad+'devolver ('+(m[1]?expr(m[1],ctx):'nada')+')');i++;continue;
    }
    if(texto==='pass'){i++;continue;}
    if(texto==='break'){saida.push(pad+'parar');i++;continue;}
    if(texto==='continue'){saida.push(pad+'continuar');i++;continue;}
    if(m=texto.match(/^raise\s+\w+\((.+)\)$/)){
      saida.push(pad+'dar erro ('+expr(m[1],ctx)+')');i++;continue;
    }
    if(/^(class|with|global|nonlocal|assert|del|async|await)\b/.test(texto)||texto.startsWith('@'))
      throw new NaoConversivel('comando Python sem equivalente direto: '+texto.split(' ')[0]);
    if(m=texto.match(/^(\w+)\s*(\+|-|\*|\/)=(.+)$/)){
      saida.push(pad+'mudar "'+m[1]+'" para ('+m[1]+' '+m[2]+' '+expr(m[3],ctx)+')');i++;continue;
    }
    if(m=texto.match(/^(\w+)\s*=\s*(.+)$/)){
      const nome=m[1];
      if(ctx.declaradas.has(nome))saida.push(pad+'mudar "'+nome+'" para ('+expr(m[2],ctx)+')');
      else{ctx.declaradas.add(nome);saida.push(pad+'a "'+nome+'" eh igual a ('+expr(m[2],ctx)+')');}
      i++;continue;
    }
    if(m=texto.match(/^(\w+)\[([^\]]+)\]\s*=\s*(.+)$/)){
      // dicionario: colocar_no_mapa; lista por posicao: sem equivalente simples
      if(/^["']/.test(m[2].trim()))
        saida.push(pad+'colocar_no_mapa('+m[1]+', '+expr(m[2],ctx)+', '+expr(m[3],ctx)+')');
      else throw new NaoConversivel('atribuir em posicao de lista ('+m[1]+'[...]=) nao tem equivalente simples na UM');
      i++;continue;
    }
    // expressao solta (print, append, chamada)
    try{
      const e=expr(texto,ctx);
      saida.push(pad+e);
    }catch(err){
      if(err.message.startsWith('__append__:')){
        const[obj,val]=err.message.slice(11).split('|');
        if(!/^\w+$/.test(obj.trim()))throw new NaoConversivel('.append em expressao complexa nao convertido');
        saida.push(pad+'adicionar ('+val+') em "'+obj.trim()+'"');
      }else throw err;
    }
    i++;
  }
  // resolve marcadores de elif: "__ELIF__ cond" + proximo cabecalho vira "senão se (cond) então"
  const limpa=[];
  for(let k=0;k<saida.length;k++){
    if(saida[k].includes('__ELIF__')){
      const cond=saida[k].split('__ELIF__ ')[1];
      const padLinha=saida[k].match(/^\s*/)[0];
      limpa.push(padLinha+'senão se ('+cond+') então');
      k++; // pula o cabecalho "se (__ja__) então" gerado
      continue;
    }
    limpa.push(saida[k]);
  }
  return[limpa,i];
}

function converterPython(fonte,nomeBiblioteca){
  const linhas=linhasLogicas(fonte);
  const relatorio={convertidas:[],naoConvertidas:[],avisos:[]};
  const ctx={funcoes:new Set(),importsMath:{},declaradas:new Set()};
  // primeira passada: nomes de funcoes e imports
  for(const l of linhas){
    let m=l.texto.match(/^def\s+(\w+)\s*\(/);if(m)ctx.funcoes.add(m[1]);
  }
  const saida=['-- Biblioteca UM convertida de Python pelo Univerdroid'+(nomeBiblioteca?' ('+nomeBiblioteca+')':''),
    '-- Confira o relatorio de conversao: o que nao deu pra converter esta marcado, nunca fingido.',''];
  let i=0;
  while(i<linhas.length){
    const{indent,texto}=linhas[i];
    let m;
    if(indent>0){relatorio.avisos.push('Linha indentada fora de funcao ignorada: '+texto);i++;continue;}
    if(m=texto.match(/^import\s+(\w+)$/)){
      if(m[1]==='math'){i++;continue;}
      relatorio.avisos.push('import '+m[1]+' nao convertido (so import math tem equivalente); funcoes que usam '+m[1]+' serao reportadas.');
      i++;continue;
    }
    if(m=texto.match(/^from\s+math\s+import\s+(.+)$/)){
      for(const nome of m[1].split(',').map(s=>s.trim())){
        if(MATH[nome])ctx.importsMath[nome]=MATH[nome];
        else relatorio.avisos.push('from math import '+nome+': sem equivalente na UM.');
      }
      i++;continue;
    }
    if(/^from\s+\w+\s+import/.test(texto)){
      relatorio.avisos.push('Import nao convertido: '+texto);i++;continue;
    }
    if(texto.startsWith('@')){
      // decorador: pula e marca a funcao seguinte como nao convertida
      const decorador=texto;i++;
      if(i<linhas.length&&/^def\s+(\w+)/.test(linhas[i].texto)){
        const nome=linhas[i].texto.match(/^def\s+(\w+)/)[1];
        relatorio.naoConvertidas.push({nome,motivo:'decorador '+decorador+' nao tem equivalente na UM'});
        saida.push('magia '+nome+'()','  dar erro ("A funcao Python '+nome+' usa decorador e nao foi convertida. Reescreva em UM.")','fim','');
        i++;while(i<linhas.length&&linhas[i].indent>0)i++;
      }
      continue;
    }
    if(m=texto.match(/^class\s+(\w+)/)){
      relatorio.naoConvertidas.push({nome:m[1],motivo:'classe Python nao tem equivalente direto; na UM use fichinha + magias'});
      saida.push('-- Classe Python "'+m[1]+'" NAO convertida: na UM, use fichinha + magias.','');
      i++;while(i<linhas.length&&linhas[i].indent>0)i++;
      continue;
    }
    if(m=texto.match(/^def\s+(\w+)\s*\(([^)]*)\)\s*:$/)){
      const nome=m[1];
      const paramsBrutos=m[2].trim()?m[2].split(',').map(s=>s.trim()):[];
      const corpoInicio=i+1;
      let j=corpoInicio;while(j<linhas.length&&linhas[j].indent>0)j++;
      const corpoLinhas=linhas.slice(corpoInicio,j);
      i=j;
      const params=[];
      let problema=null;
      for(const p of paramsBrutos){
        if(p.startsWith('*'))problema='parametro variavel ('+p+') nao tem equivalente na UM';
        else if(p.includes('='))problema='parametro com valor padrao ('+p+') nao convertido';
        else if(p.includes(':'))params.push(p.split(':')[0].trim());
        else params.push(p);
      }
      if(problema){
        relatorio.naoConvertidas.push({nome,motivo:problema});
        saida.push('magia '+nome+'('+params.map(p=>'"'+p+'"').join(', ')+')',
          '  dar erro ("A funcao Python '+nome+' nao foi convertida: '+problema+'.")','fim','');
        continue;
      }
      const ctxLocal={funcoes:ctx.funcoes,importsMath:ctx.importsMath,declaradas:new Set(params)};
      try{
        const indentBase=corpoLinhas.length?corpoLinhas[0].indent:4;
        const[bloco]=converterBloco(corpoLinhas,0,indentBase,ctxLocal,1);
        saida.push('magia '+nome+'('+params.map(p=>'"'+p+'"').join(', ')+')');
        saida.push(...bloco);saida.push('fim','');
        relatorio.convertidas.push(nome);
      }catch(err){
        relatorio.naoConvertidas.push({nome,motivo:err.message});
        saida.push('magia '+nome+'('+params.map(p=>'"'+p+'"').join(', ')+')',
          '  dar erro ("A funcao Python '+nome+' nao foi convertida: '+err.message.replace(/"/g,"'")+'")','fim','');
      }
      continue;
    }
    if(/^if\s+__name__\s*==/.test(texto)){
      relatorio.avisos.push('Bloco if __name__ == "__main__" ignorado (codigo de teste do Python).');
      i++;while(i<linhas.length&&linhas[i].indent>0)i++;continue;
    }
    // comando solto no topo
    try{
      const[uma]=converterBloco([linhas[i]],0,0,ctx,0);
      saida.push(...uma);i++;
    }catch(err){
      relatorio.avisos.push('Linha do topo nao convertida ('+texto+'): '+err.message);i++;
    }
  }
  return{um:saida.join('\n'),relatorio};
}
const api={converterPython};
if(typeof module!=='undefined'&&module.exports)module.exports=api;
global.Py2UM=api;
})(typeof window!=='undefined'?window:globalThis);
