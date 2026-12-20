/* Univerdroid — interface. Ponte Android em window.Android; sem ela
   (navegador comum) usa memoria + fetch, pra testar a interface. */
'use strict';
const VERSAO_APP='1.2.0';
const URL_MANIFESTO='https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/univerdroid.json';
const URL_MANUAL_PADRAO='https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/dicionary.md';
const URL_UNISPEAK_PADRAO='https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/unispeak.json';
const URL_CATALOGO_PADRAO='https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/catalogo.json';
const $=id=>document.getElementById(id);
const A=window.Android||null;

/* ---------- armazenamento (ponte ou memoria) ---------- */
const memoria={};
const disco={
  ler(rel){ if(A){try{const r=JSON.parse(A.ler(rel));return r.ok?r.conteudo:null;}catch(e){return null;}}
    return rel in memoria?memoria[rel]:null; },
  escrever(rel,c){ if(A)return A.escrever(rel,c); memoria[rel]=c; return true; },
  existe(rel){ if(A)return A.existe(rel); return rel in memoria; },
  apagar(rel){ if(A)return A.apagar(rel); delete memoria[rel]; return true; },
  renomear(rel,novo){ if(A)return A.renomear(rel,novo);
    memoria[rel.replace(/[^/]+$/,novo)]=memoria[rel];delete memoria[rel];return true; },
  listar(pasta){ if(A){try{return JSON.parse(A.listar(pasta));}catch(e){return[];}}
    return Object.keys(memoria).filter(k=>k.startsWith(pasta+'/'))
      .map(k=>({nome:k.slice(pasta.length+1),pasta:false,tamanho:memoria[k].length}))
      .filter(x=>!x.nome.includes('/')); },
  sha256(t){ return A?A.sha256(t):''; },
  pasta(){ if(A){try{return JSON.parse(A.info()).pasta;}catch(e){}} return '(navegador: memoria temporaria)'; }
};
async function http(metodo,url,corpo,cabecalhos){
  if(A){ const r=JSON.parse(A.http(metodo,url,corpo||'',JSON.stringify(cabecalhos||{})));
    if(r.erro)throw new Error(r.erro); return r; }
  const resp=await fetch(url,{method:metodo,headers:cabecalhos||{},
    body:metodo==='GET'||metodo==='HEAD'?undefined:(corpo||undefined)});
  return{status:resp.status,corpo:await resp.text()};
}

/* ---------- estado ---------- */
let arquivoAtual='programas/programa.um';
let manifesto=null, catalogo=null, unispeakBaixado=null, palavrasExtras=null;
let manualTexto=window.BUNDLED.manual, manualVersao='embutida';
let aguardandoResposta=null;
const CATALOGO_EMBUTIDO={bibliotecas:[
  {nome:'banco',descricao:'Banco de dados simples em arquivo JSON no aparelho.',versao:'0.4.0',
   url:'https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/bibliotecas/banco.um'},
  {nome:'discord',descricao:'Enviar e ler mensagens no Discord (token nas configuracoes).',versao:'0.4.0',
   url:'https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/bibliotecas/discord.um'},
  {nome:'telegram',descricao:'Enviar e ler mensagens no Telegram (token nas configuracoes).',versao:'0.4.0',
   url:'https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/bibliotecas/telegram.um'}]};

/* ---------- navegacao ---------- */
document.querySelectorAll('#nav button').forEach(b=>{
  b.addEventListener('click',()=>mostrarTela(b.dataset.tela));
});
function mostrarTela(nome){
  document.querySelectorAll('#nav button').forEach(b=>b.classList.toggle('ativo',b.dataset.tela===nome));
  document.querySelectorAll('.tela').forEach(t=>t.classList.toggle('ativa',t.id==='tela-'+nome));
  if(nome==='arquivos')listarArquivos();
  if(nome==='bibliotecas')listarBibliotecas();
}

/* ---------- editor ---------- */
const codigoEl=$('codigo');
const PALAVRAS=/\b(video_novo|video_fundo|video_ponto|video_circulo|video_anel|video_linha|video_retangulo|video_quadro|video_quadros|video_salvar|video|seno|cosseno|tangente|pi|multiUM|mostrar|mostra|mostre|se|senão|senao|então|entao|fim|enquanto|repetir|repete|repita|vezes|para cada|magia|devolver|tentar|pegar|importar|adicionar|adicione|mudar|muda|troque|existe|eh igual a|perguntar|pergunta|pergunte|cria|crie|guarda|guarde|sim|nao|nada|parar|continuar|dar erro|show|if|then|else|end|while|magic|return)\b/g;
function destacar(){
  let texto=codigoEl.value;
  const linhas=texto.split('\n').length;
  $('numeros-linha').textContent=Array.from({length:linhas},(_,i)=>i+1).join('\n');
  let html=texto.replace(/&/g,'&amp;').replace(/</g,'&lt;');
  html=html.replace(/(--.*$|#.*$)|("[^"]*")|\b(\d+(?:\.\d+)?)\b/gm,(m,com,txt,num)=>{
    if(com)return '<span class="tk-comentario">'+com+'</span>';
    if(txt)return '<span class="tk-texto">'+txt+'</span>';
    return '<span class="tk-numero">'+num+'</span>';
  });
  // palavras-chave fora das spans ja geradas: aplica so em trechos sem '<'
  html=html.split(/(<span[^>]*>.*?<\/span>)/g).map(p=>
    p.startsWith('<span')?p:p.replace(PALAVRAS,'<span class="tk-palavra">$1</span>')).join('');
  $('destaque').innerHTML=html+'\n';
  sincronizarRolagem();
}
function sincronizarRolagem(){
  $('destaque').scrollTop=codigoEl.scrollTop;$('destaque').scrollLeft=codigoEl.scrollLeft;
  $('numeros-linha').scrollTop=codigoEl.scrollTop;
}
codigoEl.addEventListener('input',destacar);
codigoEl.addEventListener('scroll',sincronizarRolagem);
codigoEl.addEventListener('keydown',e=>{
  if(e.key==='Tab'){e.preventDefault();
    const s=codigoEl.selectionStart;
    codigoEl.setRangeText('  ',s,codigoEl.selectionEnd,'end');destacar();}
});
function abrirNoEditor(nome,conteudo,caminho){
  $('nome-arquivo').value=nome;codigoEl.value=conteudo;
  arquivoAtual=caminho||('programas/'+nome);destacar();
  $('editor-status').textContent='';
  mostrarTela('editor');
}
$('btn-novo').addEventListener('click',()=>{
  abrirNoEditor('programa.um','-- Novo programa em UM\na "fofura" eh igual a (5)\nmostrar (fofura)\n');
});
$('btn-salvar').addEventListener('click',()=>{
  let nome=$('nome-arquivo').value.trim()||'programa.um';
  if(!nome.endsWith('.um'))nome+='.um';
  const pasta=arquivoAtual.includes('/')?arquivoAtual.slice(0,arquivoAtual.lastIndexOf('/')+1):'programas/';
  arquivoAtual=pasta+nome;
  const ok=disco.escrever(arquivoAtual,codigoEl.value);
  $('editor-status').textContent=ok?'Salvo em '+arquivoAtual:'Nao consegui salvar.';
});
$('btn-abrir').addEventListener('click',()=>{mostrarTela('arquivos');});
$('btn-salvar-sistema').addEventListener('click',()=>{
  if(A)A.salvarArquivoSistema($('nome-arquivo').value||'programa.um',codigoEl.value);
  else $('editor-status').textContent='Seletor do sistema so no Android.';
});
$('btn-abrir-sistema').addEventListener('click',()=>{
  if(A)A.abrirArquivoSistema('um');else alert('Seletor do sistema so no Android.');
});
window.__safAberto=function(nome,conteudo,tipo){
  if(tipo==='py'){ $('py-codigo').value=conteudo;
    $('py-nome').value=nome.replace(/\.py$/i,'');mostrarTela('bibliotecas');
    $('bib-status').textContent='Arquivo Python carregado: '+nome+'. Confira e toque em Converter e instalar.';
    return; }
  abrirNoEditor(nome.endsWith('.um')?nome:nome+'.um',conteudo,'programas/'+nome);
  $('editor-status').textContent='Aberto do aparelho. Salvar grava na pasta do Univerdroid; use "Salvar em outra pasta" pra gravar fora.';
};
$('btn-exemplos').addEventListener('click',()=>{
  const caixa=$('lista-exemplos');
  caixa.classList.toggle('escondida');
  caixa.innerHTML='';
  const exemplos=(manifesto&&manifesto.exemplos&&manifesto.exemplos.length)?
    manifesto.exemplos.map(e=>({nome:e.nome,url:e.url})):
    Object.keys(window.BUNDLED.exemplos).map(n=>({nome:n,url:null}));
  for(const ex of exemplos){
    const item=document.createElement('div');item.className='item';
    item.innerHTML='<div class="info"><div class="nome">'+ex.nome+'.um</div></div>';
    const b=document.createElement('button');b.textContent='Abrir';
    b.addEventListener('click',async()=>{
      let fonte=window.BUNDLED.exemplos[ex.nome];
      if(ex.url){try{const r=await http('GET',ex.url);if(r.status<400)fonte=r.corpo;}catch(e){}}
      if(fonte!==undefined)abrirNoEditor(ex.nome+'.um',fonte);
      caixa.classList.add('escondida');
    });
    item.appendChild(b);caixa.appendChild(item);
  }
});

/* ---------- terminal + host do interpretador ---------- */
const saidaEl=$('saida-terminal');
function imprimir(texto,classe){
  const div=document.createElement('div');
  if(classe)div.className=classe;
  div.textContent=texto;saidaEl.appendChild(div);
  saidaEl.scrollTop=saidaEl.scrollHeight;
}
function formatarTamanho(bytes){
  if(!bytes&&bytes!==0)return '?';
  if(bytes<1024)return bytes+' bytes';
  if(bytes<1024*1024)return (bytes/1024).toFixed(1).replace('.',',')+' KB';
  return (bytes/(1024*1024)).toFixed(1).replace('.',',')+' MB';
}
function mostrarBotoesVideo(caminhoRelativo){
  if(!A||!A.videoAbrir)return;
  const div=document.createElement('div');
  const abrir=document.createElement('button');abrir.textContent='Abrir video';
  abrir.addEventListener('click',()=>{
    const r=JSON.parse(A.videoAbrir(caminhoRelativo));
    if(!r.ok)imprimir(r.erro||'Nao consegui abrir o video.','erro');
  });
  const compartilhar=document.createElement('button');
  compartilhar.textContent='Compartilhar video';
  compartilhar.addEventListener('click',()=>{
    const r=JSON.parse(A.videoCompartilhar(caminhoRelativo));
    if(!r.ok)imprimir(r.erro||'Nao consegui compartilhar o video.','erro');
  });
  div.append(abrir,compartilhar);saidaEl.appendChild(div);
  saidaEl.scrollTop=saidaEl.scrollHeight;
}
function criarHost(){
  return{
    saida:t=>imprimir(t),
    perguntar:pergunta=>new Promise(resolve=>{
      imprimir(pergunta,'pergunta');
      aguardandoResposta=resolve;
      $('prompt-terminal').textContent='?';
      $('entrada-terminal').placeholder='Sua resposta...';
      $('entrada-terminal').focus();
    }),
    lerArquivo:nome=>disco.ler(caminhoDados(nome)),
    escreverArquivo:(nome,c)=>disco.escrever(caminhoDados(nome),c),
    acrescentarArquivo:(nome,c)=>disco.escrever(caminhoDados(nome),(disco.ler(caminhoDados(nome))||'')+c),
    arquivoExiste:nome=>disco.existe(caminhoDados(nome)),
    apagarArquivo:nome=>disco.apagar(caminhoDados(nome)),
    listarPasta:pasta=>disco.listar(pasta||'programas').map(x=>x.nome),
    ambiente:nome=>{
      if(A){const t=A.token(nome);return t||null;}
      return null;
    },
    sistema:'univerdroid',
    requisicao:(metodo,url,corpo,cab)=>http(metodo,url,corpo,cab),
    lerBiblioteca:nome=>{
      const instalada=disco.ler('bibliotecas/'+nome+'.um');
      if(instalada!==null)return instalada;
      if(window.BUNDLED.bibliotecas[nome]){
        disco.escrever('bibliotecas/'+nome+'.um',window.BUNDLED.bibliotecas[nome]);
        return window.BUNDLED.bibliotecas[nome];
      }
      return null;
    },
    lerExtensao:nome=>disco.ler('extensoes/'+nome+'.um'),
    lerBibliotecaUrl:url=>disco.ler('bibliotecas/baixadas/'+nomeCacheUrl(url)),
    guardarBibliotecaUrl:(url,c)=>disco.escrever('bibliotecas/baixadas/'+nomeCacheUrl(url),c),
    unispeakBaixado:()=>unispeakBaixado,
    palavrasExtras:()=>palavrasExtras,
    previaPagina:(html,nome)=>{
      $('previa-pagina').classList.remove('escondida');
      $('iframe-previa').srcdoc=html;
      imprimir('Pagina "'+nome+'" salva na pasta do app. Previa logo abaixo da saida.');
    },
    ligarServidor:(porta,rotas,visitas,endereco)=>{
      if(!A){imprimir('Servidor de verdade so no Android (aqui e so previa da interface).','erro');return false;}
      const ok=A.servidorLigar(porta,JSON.stringify(rotas),visitas,endereco);
      atualizarEstadoServidor();return ok;
    },
    servidorArquivos:(porta,pasta,visitas)=>{
      if(!A)return false;
      const ok=A.servidorArquivos(porta,pasta||'programas',visitas);
      atualizarEstadoServidor();return ok;
    },
    ...(A&&A.videoSalvar?{
      videoIniciar:(id,largura,altura,fps)=>{
        const r=JSON.parse(A.videoIniciar(id,largura,altura,fps));
        if(!r.ok)throw new Error(r.erro||'Nao consegui comecar o video.');
        return true;
      },
      videoQuadro:(id,rgbaBase64)=>{
        const r=JSON.parse(A.videoQuadro(id,rgbaBase64));
        if(!r.ok)throw new Error(r.erro||'Nao consegui codificar o quadro.');
        return true;
      },
      videoSalvar:(id,nome)=>{
        const r=JSON.parse(A.videoSalvar(id,nome));
        if(!r.ok)throw new Error(r.erro||'Nao consegui salvar o video.');
        imprimir('Video salvo: '+r.caminho+' ('+formatarTamanho(r.tamanho)+
          (r.quadros?', '+r.quadros+' quadros':'')+')');
        mostrarBotoesVideo('programas/'+(r.nome||nome));
        return r.caminho;
      },
      videoCancelar:id=>{try{A.videoCancelar(id);}catch(e){} return true;}
    }:{})
  };
}
function caminhoDados(nome){
  nome=String(nome).replace(/^\.?\//,'');
  if(nome.includes('/'))return nome;
  if(nome.endsWith('.html'))return 'programas/'+nome;
  return 'dados/'+nome;
}
function nomeCacheUrl(url){return url.replace(/[^a-zA-Z0-9]+/g,'_').slice(-80)+'.um';}
function atualizarEstadoServidor(){
  if(!A)return;
  try{const e=JSON.parse(A.servidorEstado());
    $('servidor-estado').textContent=e.ligado?('servidor em http://localhost:'+e.porta+'/'):'';
    $('btn-parar-servidor').classList.toggle('escondido',!e.ligado);
  }catch(err){}
}
$('btn-parar-servidor').addEventListener('click',()=>{
  if(A)A.servidorParar();atualizarEstadoServidor();imprimir('Servidor desligado.');
});
$('btn-fechar-previa').addEventListener('click',()=>$('previa-pagina').classList.add('escondida'));
$('btn-limpar-terminal').addEventListener('click',()=>{saidaEl.innerHTML='';});

let umTerminal=window.UM.criarUM(criarHost());
async function executarComErro(fn){
  try{await fn();}
  catch(e){imprimir('Erro'+(e.linha?' na linha '+e.linha:'')+': '+e.message,'erro');}
  atualizarEstadoServidor();
}
$('form-terminal').addEventListener('submit',async e=>{
  e.preventDefault();
  const entrada=$('entrada-terminal');const texto=entrada.value;entrada.value='';
  if(aguardandoResposta){
    imprimir('> '+texto,'eco');
    const resolver=aguardandoResposta;aguardandoResposta=null;
    $('prompt-terminal').textContent='>';
    $('entrada-terminal').placeholder='Escreva UM aqui';
    resolver(texto);return;
  }
  if(!texto.trim())return;
  imprimir('> '+texto,'eco');
  await executarComErro(()=>umTerminal.repl(texto));
});
$('btn-rodar').addEventListener('click',async()=>{
  mostrarTela('terminal');
  imprimir('— rodando '+$('nome-arquivo').value+' —','eco');
  const um=window.UM.criarUM(criarHost());
  await executarComErro(()=>um.rodar(codigoEl.value));
  imprimir('— fim —','eco');
});

/* ---------- arquivos ---------- */
function listarArquivos(){
  $('caminho-pasta').textContent=disco.pasta()+'/programas';
  const caixa=$('lista-arquivos');caixa.innerHTML='';
  const arquivos=disco.listar('programas').filter(x=>!x.pasta);
  if(!arquivos.length)caixa.innerHTML='<p class="ajuda">Nenhum arquivo ainda. Escreva no Editor e toque em Salvar.</p>';
  for(const arq of arquivos){
    const item=document.createElement('div');item.className='item';
    item.innerHTML='<div class="info"><div class="nome"></div><div class="detalhe">'+arq.tamanho+' bytes</div></div>';
    item.querySelector('.nome').textContent=arq.nome;
    const ehVideo=arq.nome.toLowerCase().endsWith('.mp4');
    const abrir=document.createElement('button');
    abrir.textContent=ehVideo?'Abrir video':'Abrir';
    abrir.addEventListener('click',()=>{
      if(ehVideo){
        if(A&&A.videoAbrir){
          const r=JSON.parse(A.videoAbrir('programas/'+arq.nome));
          if(!r.ok)alert(r.erro||'Nao consegui abrir o video.');
        }else alert('Abrir video so no Android.');
        return;
      }
      abrirNoEditor(arq.nome,disco.ler('programas/'+arq.nome)||'','programas/'+arq.nome);});
    const apagar=document.createElement('button');apagar.textContent='Apagar';
    apagar.addEventListener('click',()=>{
      if(confirm('Apagar '+arq.nome+'?')){disco.apagar('programas/'+arq.nome);listarArquivos();}});
    if(ehVideo){
      const compartilhar=document.createElement('button');
      compartilhar.textContent='Compartilhar';
      compartilhar.addEventListener('click',()=>{
        if(A&&A.videoCompartilhar){
          const r=JSON.parse(A.videoCompartilhar('programas/'+arq.nome));
          if(!r.ok)alert(r.erro||'Nao consegui compartilhar o video.');
        }else alert('Compartilhar video so no Android.');
      });
      item.append(abrir,compartilhar,apagar);
    }else{
      const renomear=document.createElement('button');renomear.textContent='Renomear';
      renomear.addEventListener('click',()=>{
        const novo=prompt('Novo nome:',arq.nome);
        if(novo){disco.renomear('programas/'+arq.nome,novo.endsWith('.um')?novo:novo+'.um');listarArquivos();}});
      item.append(abrir,renomear,apagar);
    }
    caixa.appendChild(item);
  }
}
$('btn-atualizar-arquivos').addEventListener('click',listarArquivos);

/* ---------- bibliotecas ---------- */
function metaBibliotecas(){
  try{return JSON.parse(disco.ler('cache/bibliotecas-meta.json')||'{}');}catch(e){return{};}
}
function guardarMeta(meta){disco.escrever('cache/bibliotecas-meta.json',JSON.stringify(meta));}
function catalogoAtual(){
  if(catalogo&&catalogo.bibliotecas)return catalogo;
  if(manifesto&&manifesto.bibliotecas_oficiais)
    return{bibliotecas:manifesto.bibliotecas_oficiais};
  if(manifesto&&manifesto.bibliotecas)return{bibliotecas:manifesto.bibliotecas};
  return CATALOGO_EMBUTIDO;
}
async function instalarBiblioteca(nome,url,versao,shaEsperado,origem){
  const r=await http('GET',url);
  if(r.status>=400)throw new Error('O servidor respondeu '+r.status+' ao baixar '+nome+'.');
  const sha=disco.sha256(r.corpo);
  if(shaEsperado&&sha&&sha.toLowerCase()!==String(shaEsperado).toLowerCase())
    throw new Error('O SHA-256 de '+nome+' nao bateu com o catalogo. Nao instalei, por seguranca.');
  disco.escrever('bibliotecas/'+nome+'.um',r.corpo);
  const meta=metaBibliotecas();
  meta[nome]={versao:versao||'',sha256:sha,origem:origem||url,url};
  guardarMeta(meta);
  return sha;
}
function listarBibliotecas(){
  const meta=metaBibliotecas();
  const caixaCat=$('lista-catalogo');caixaCat.innerHTML='';
  for(const bib of catalogoAtual().bibliotecas||[]){
    const instalada=disco.existe('bibliotecas/'+bib.nome+'.um');
    const item=document.createElement('div');item.className='item';
    item.innerHTML='<div class="info"><div class="nome"></div><div class="detalhe"></div></div>';
    item.querySelector('.nome').textContent=bib.nome+(bib.versao?'  v'+bib.versao:'');
    item.querySelector('.detalhe').textContent=(bib.descricao||'')+
      (bib.sha256?'  SHA-256: '+String(bib.sha256).slice(0,12)+'…':'');
    const b=document.createElement('button');
    b.textContent=instalada?'Atualizar':'Instalar';
    b.addEventListener('click',async()=>{
      b.disabled=true;$('bib-status').textContent='Baixando '+bib.nome+'...';
      try{await instalarBiblioteca(bib.nome,bib.url,bib.versao,bib.sha256,'catalogo');
        $('bib-status').textContent=bib.nome+' instalada. Use importar "'+bib.nome+'".';}
      catch(e){$('bib-status').textContent='Erro: '+e.message;}
      listarBibliotecas();
    });
    item.appendChild(b);caixaCat.appendChild(item);
  }
  const caixaInst=$('lista-instaladas');caixaInst.innerHTML='';
  const instaladas=disco.listar('bibliotecas').filter(x=>!x.pasta&&x.nome.endsWith('.um'));
  if(!instaladas.length)caixaInst.innerHTML='<p class="ajuda">Nenhuma instalada ainda (as oficiais embutidas instalam sozinhas no primeiro importar).</p>';
  for(const arq of instaladas){
    const nome=arq.nome.replace(/\.um$/,'');const m=meta[nome]||{};
    const item=document.createElement('div');item.className='item';
    item.innerHTML='<div class="info"><div class="nome"></div><div class="detalhe"></div></div>';
    item.querySelector('.nome').textContent=nome+(m.versao?'  v'+m.versao:'');
    item.querySelector('.detalhe').textContent=(m.origem?m.origem+'  ':'')+
      (m.sha256?'SHA-256: '+m.sha256.slice(0,12)+'…':'');
    const abrir=document.createElement('button');abrir.textContent='Abrir';
    abrir.addEventListener('click',()=>
      abrirNoEditor(arq.nome,disco.ler('bibliotecas/'+arq.nome)||'','bibliotecas/'+arq.nome));
    const remover=document.createElement('button');remover.textContent='Remover';
    remover.addEventListener('click',()=>{
      if(confirm('Remover a biblioteca '+nome+'?')){
        disco.apagar('bibliotecas/'+arq.nome);
        const meta2=metaBibliotecas();delete meta2[nome];guardarMeta(meta2);
        listarBibliotecas();}});
    item.append(abrir,remover);caixaInst.appendChild(item);
  }
}
$('btn-instalar-repo').addEventListener('click',async()=>{
  let url=$('repo-url').value.trim();
  const donoRepo=$('repo-dono').value.trim(),caminho=$('repo-caminho').value.trim();
  if(!url&&donoRepo&&caminho)
    url='https://raw.githubusercontent.com/'+donoRepo.replace(/^\/|\/$/g,'')+'/main/'+caminho.replace(/^\//,'');
  if(!url){$('bib-status').textContent='Informe dono/repositorio + caminho, ou a URL direta.';return;}
  let nome=$('repo-nome').value.trim()||
    url.split('/').pop().replace(/\.um$/,'');
  $('bib-status').textContent='Baixando '+nome+' de '+url+' ...';
  try{await instalarBiblioteca(nome,url,'','','repositorio: '+url);
    $('bib-status').textContent=nome+' instalada. Use importar "'+nome+'".';listarBibliotecas();}
  catch(e){$('bib-status').textContent='Erro: '+e.message;}
});
$('btn-criar-bib').addEventListener('click',()=>{
  const nome=$('nova-bib-nome').value.trim().replace(/[^a-zA-Z0-9_-]/g,'-');
  if(!nome){$('bib-status').textContent='De um nome pra biblioteca.';return;}
  const caminho='bibliotecas/'+nome+'.um';
  if(!disco.existe(caminho))
    disco.escrever(caminho,'-- Biblioteca '+nome+'\n-- Quem escrever importar "'+nome+'" ganha estas magias.\n\nmagia exemplo("valor")\n  devolver (valor)\nfim\n');
  abrirNoEditor(nome+'.um',disco.ler(caminho),caminho);
  $('editor-status').textContent='Editando a biblioteca. Salvar grava em '+caminho+'.';
});
$('btn-salvar-tokens').addEventListener('click',()=>{
  if(A){A.guardarToken('DISCORD_TOKEN',$('token-discord').value.trim());
        A.guardarToken('TELEGRAM_TOKEN',$('token-telegram').value.trim());}
  $('bib-status').textContent='Tokens guardados neste aparelho.';
});

/* ---------- conversor Python ---------- */
function mostrarRelatorioPy(nome,resultado){
  const r=resultado.relatorio;
  let texto='Biblioteca "'+nome+'" instalada em bibliotecas/'+nome+'.um\n';
  texto+='Convertidas: '+(r.convertidas.join(', ')||'nenhuma')+'\n';
  if(r.naoConvertidas.length){
    texto+='Nao convertidas (magia de erro no lugar, sem fingir):\n';
    for(const n of r.naoConvertidas)texto+='- '+n.nome+': '+n.motivo+'\n';
  }
  for(const a of r.avisos)texto+='Aviso: '+a+'\n';
  texto+='Use: importar "'+nome+'"';
  $('py-relatorio').textContent=texto;
}
function converterEInstalar(codigo,nome){
  nome=(nome||'python').trim().replace(/[^a-zA-Z0-9_-]/g,'-')||'python';
  const resultado=window.Py2UM.converterPython(codigo,nome);
  disco.escrever('bibliotecas/'+nome+'.um',resultado.um);
  const meta=metaBibliotecas();
  meta[nome]={versao:'',sha256:disco.sha256(resultado.um),origem:'convertida de Python',url:''};
  guardarMeta(meta);
  mostrarRelatorioPy(nome,resultado);listarBibliotecas();
  return resultado;
}
$('btn-py-converter').addEventListener('click',()=>{
  const codigo=$('py-codigo').value;
  if(!codigo.trim()){$('bib-status').textContent='Cole o codigo Python primeiro.';return;}
  converterEInstalar(codigo,$('py-nome').value);
});
$('btn-py-arquivo').addEventListener('click',()=>{
  if(A)A.abrirArquivoSistema('py');else alert('Seletor do sistema so no Android.');
});
$('btn-py-url').addEventListener('click',async()=>{
  const url=$('py-url').value.trim();if(!url)return;
  $('bib-status').textContent='Baixando '+url+' ...';
  try{const r=await http('GET',url);
    if(r.status>=400)throw new Error('servidor respondeu '+r.status);
    const nome=$('py-nome').value.trim()||url.split('/').pop().replace(/\.py$/,'');
    converterEInstalar(r.corpo,nome);$('bib-status').textContent='';}
  catch(e){$('bib-status').textContent='Erro: '+e.message;}
});
$('btn-pypi').addEventListener('click',async()=>{
  const nome=$('pypi-nome').value.trim();if(!nome)return;
  $('bib-status').textContent='Consultando o PyPI: '+nome+' ...';
  try{
    const r=await http('GET','https://pypi.org/pypi/'+encodeURIComponent(nome)+'/json');
    if(r.status>=400)throw new Error('pacote nao encontrado no PyPI ('+r.status+').');
    const dados=JSON.parse(r.corpo);
    const arquivos=dados.urls||[];
    const wheel=arquivos.find(a=>a.packagetype==='bdist_wheel')||
      arquivos.find(a=>a.filename&&a.filename.endsWith('.whl'));
    if(!wheel)throw new Error('Este pacote so tem codigo-fonte (sdist), sem wheel. '+
      'Nao da pra converter automaticamente com seguranca: baixe o .py principal e cole aqui, ou use a URL dele.');
    if(!A)throw new Error('Extrair o wheel precisa do app Android.');
    $('bib-status').textContent='Baixando e abrindo o wheel '+wheel.filename+' ...';
    const extraido=JSON.parse(A.baixarWheelPy(wheel.url));
    if(!extraido.ok)throw new Error(extraido.erro||'nao consegui abrir o wheel');
    const nomes=Object.keys(extraido.arquivos)
      .filter(n=>!n.includes('test')&&!n.endsWith('__main__.py'));
    if(!nomes.length)throw new Error('O wheel nao tinha arquivos .py aproveitaveis.');
    const codigo=nomes.map(n=>'# ---- '+n+' ----\n'+extraido.arquivos[n]).join('\n\n');
    converterEInstalar(codigo,$('py-nome').value.trim()||nome.replace(/-/g,'_'));
    $('bib-status').textContent='Convertido de '+nomes.length+' arquivo(s) .py do wheel.';
  }catch(e){$('bib-status').textContent='Erro: '+e.message;}
});

/* ---------- manual ---------- */
const SUPLEMENTO_MANUAL=`

---

## 17. Conversa natural e UniSpeakEngine (UM 0.5.0)

A UM tambem entende conversa:

\`\`\`um
oi
cria uma caixinha chamada "brilho" com o valor 7
mostra o brilho
muda o brilho para 42
se o brilho for maior que 10, mostra "brilhou"
repete 3 vezes: mostra "oi"
pergunta "Qual o seu nome?" e guarda em "nome"
\`\`\`

Com \`importar + "unispeak"\` ela entende frances, alemao, italiano e
holandes (importer / importieren / importare / importeer + "unispeak"),
traduzindo as palavras para o portugues canonico, fora das aspas:

\`\`\`um
importer + "unispeak"
la "fofura" est egal a (5)
afficher (fofura)
\`\`\`
`;
const SUPLEMENTO_MULTIUM=`

---

## Extensao multiUM: variacoes e truques rapidos

Com \`importar + "multiUM"\` (as aspas sao opcionais: \`importar + multiUM\`)
a UM valida variacoes de escrita e libera truques rapidos:

\`\`\`um
importar + "multiUM"
oie
"chae" eh (7)
mostrar (chae)
mostra "oi" e mostra "tchau"
chae + 1
\`\`\`

Ela entende saudacoes como oie e eae, gentilezas como por favor e
valeu, "e" e "é" como "eh", igual e igual a, acento faltando ou
sobrando em palavra-chave, verbos como mostre, crie, troque, guarde,
pergunte, repita e adicione, e erro leve de digitacao em palavra
longa, como mostar, criia e perguta. Nome e texto entre aspas nunca
sao corrigidos. Sem importar, um truque reconhecivel da erro
ensinando a importar, sem executar. A magia \`multiUM_versao()\`
devolve a versao da extensao depois do import.
`;
const SUPLEMENTO_VIDEO=`

---

## Extensao video: desenhar e salvar MP4

Com \`importar + "video"\` (as aspas sao opcionais) o programa desenha
quadros e salva um MP4 de verdade, codificado no aparelho:

\`\`\`um
importar + "video"
a "filme" eh igual a (video_novo(720, 720, 30))
repetir (180) vezes:
  video_fundo(filme, "#050510")
  video_circulo(filme, 360, 360, 40, "rosa")
  video_ponto(filme, 100, 120, "branco")
  video_linha(filme, 0, 0, 720, 720, "azul")
  video_retangulo(filme, 10, 10, 80, 40, "roxo")
  video_quadro(filme)
fim
video_salvar(filme, "galaxia.mp4")
\`\`\`

Magias: \`video_novo(largura, altura, fps)\`, \`video_fundo\`,
\`video_ponto\`, \`video_circulo\`, \`video_anel\`, \`video_linha\`,
\`video_retangulo\`, \`video_quadro\` (fecha o quadro),
\`video_quadros\` (quantos ja tem) e \`video_salvar\` (devolve o
caminho). Cores por nome (rosa, azul, branco...) ou hexadecimal
(#050510, com alfa em #rrggbbaa). Largura e altura pares, de 16 a
1280; fps de 1 a 60; no maximo 1800 quadros. O arquivo fica na pasta
programas do app e aparece na tela Arquivos, com abrir e compartilhar.
Para animar, use seno, cosseno, tangente e pi() (radianos).
`;
function renderManual(){
  let texto=manualTexto;
  if(!/UniSpeak/i.test(texto))texto+=SUPLEMENTO_MANUAL;
  if(!/multiUM/i.test(texto))texto+=SUPLEMENTO_MULTIUM;
  if(!/video_novo/i.test(texto))texto+=SUPLEMENTO_VIDEO;
  $('manual-versao').textContent='UM '+window.UM.VERSAO_UM+' · manual '+manualVersao;
  $('conteudo-manual').innerHTML=markdownParaHtml(texto);
}
function markdownParaHtml(md){
  const linhas=md.split('\n');let html='',emCodigo=false,emLista=false,emTabela=false;
  const inline=s=>s.replace(/&/g,'&amp;').replace(/</g,'&lt;')
    .replace(/\*\*([^*]+)\*\*/g,'<strong>$1</strong>')
    .replace(/`([^`]+)`/g,'<code>$1</code>');
  for(const linha of linhas){
    if(linha.startsWith('```')){
      html+=emCodigo?'</pre>':'<pre>';emCodigo=!emCodigo;continue;}
    if(emCodigo){html+=linha.replace(/&/g,'&amp;').replace(/</g,'&lt;')+'\n';continue;}
    if(/^\|.*\|$/.test(linha.trim())){
      if(/^\|[\s:|-]+\|$/.test(linha.trim()))continue;
      const celulas=linha.trim().slice(1,-1).split('|').map(c=>'<td>'+inline(c.trim())+'</td>').join('');
      if(!emTabela){html+='<table>';emTabela=true;}
      html+='<tr>'+celulas+'</tr>';continue;
    }
    if(emTabela){html+='</table>';emTabela=false;}
    let m;
    if(m=linha.match(/^(#{1,4})\s+(.*)$/)){
      if(emLista){html+='</ul>';emLista=false;}
      html+='<h'+m[1].length+'>'+inline(m[2])+'</h'+m[1].length+'>';continue;}
    if(/^\s*[-*]\s+/.test(linha)){
      if(!emLista){html+='<ul>';emLista=true;}
      html+='<li>'+inline(linha.replace(/^\s*[-*]\s+/,''))+'</li>';continue;}
    if(emLista){html+='</ul>';emLista=false;}
    if(/^---+$/.test(linha.trim())){html+='<hr>';continue;}
    if(linha.trim())html+='<p>'+inline(linha.replace(/^>\s?/,''))+'</p>';
  }
  if(emCodigo)html+='</pre>';if(emLista)html+='</ul>';if(emTabela)html+='</table>';
  return html;
}
$('busca-manual').addEventListener('input',e=>{
  renderManual();
  const termo=e.target.value.trim();
  if(termo.length<2)return;
  const caixa=$('conteudo-manual');
  const walker=document.createTreeWalker(caixa,NodeFilter.SHOW_TEXT);
  const nos=[];while(walker.nextNode())nos.push(walker.currentNode);
  let primeiro=null,conta=0;
  for(const no of nos){
    const idx=no.textContent.toLowerCase().indexOf(termo.toLowerCase());
    if(idx>=0){
      const mark=document.createElement('mark');
      const depois=no.splitText(idx);depois.splitText(termo.length);
      mark.textContent=depois.textContent;
      depois.parentNode.replaceChild(mark,depois);
      if(!primeiro)primeiro=mark;conta++;
    }
  }
  $('manual-versao').textContent=conta?conta+' resultado(s)':'nada encontrado';
  if(primeiro)primeiro.scrollIntoView({block:'center'});
});

/* ---------- atualizacoes ---------- */
function compararVersao(a,b){
  const pa=String(a).split('.').map(Number),pb=String(b).split('.').map(Number);
  for(let i=0;i<3;i++){if((pa[i]||0)!==(pb[i]||0))return (pa[i]||0)-(pb[i]||0);}
  return 0;
}
function mostrarVersoes(){
  const caixa=$('info-versoes');caixa.innerHTML='';
  const linhas=[
    ['Univerdroid (app)',VERSAO_APP],
    ['University M+ (nucleo neste app)',window.UM.VERSAO_UM+' (nucleo '+window.UM.NUCLEO+')'],
    ['Ultima UM no GitHub',manifesto?(manifesto.versao_um||'?'):'ainda nao baixado'],
    ['Manual',manualVersao],
    ['Linguas UniSpeak',unispeakBaixado?'baixadas do GitHub (FR/DE/IT/NL)':'embutidas (FR/DE/IT/NL)'],
    ['Extensao multiUM','embutida (importar + "multiUM")'],
    ['Extensao video','embutida (importar + "video", MP4 H.264 no aparelho)'],
    ['Catalogo de bibliotecas',catalogo?'baixado do GitHub':'embutido']
  ];
  for(const[nome,valor]of linhas){
    const item=document.createElement('div');item.className='item';
    item.innerHTML='<div class="info"><div class="nome"></div><div class="detalhe"></div></div>';
    item.querySelector('.nome').textContent=nome;
    item.querySelector('.detalhe').textContent=valor;
    caixa.appendChild(item);
  }
  $('sobre-texto').textContent='Univerdroid '+VERSAO_APP+' · UM '+window.UM.VERSAO_UM+
    ' · pasta: '+disco.pasta();
}
function aplicarManifesto(m){
  manifesto=m;
  if(m.palavras_extras&&typeof m.palavras_extras==='object')palavrasExtras=m.palavras_extras;
  if(m.aliases&&typeof m.aliases==='object')palavrasExtras=m.aliases;
  let precisaApk=false;
  if(typeof m.nucleo_minimo==='number'&&m.nucleo_minimo>window.UM.NUCLEO)precisaApk=true;
  if(typeof m.nucleo_minimo==='string'&&compararVersao(m.nucleo_minimo,window.UM.VERSAO_UM)>0)precisaApk=true;
  if(m.versao_app_minima&&compararVersao(m.versao_app_minima,VERSAO_APP)>0)precisaApk=true;
  const btn=$('btn-baixar-apk');
  btn.classList.toggle('escondido',!precisaApk);
  if(precisaApk){
    $('atualizacao-status').textContent='A UM nova usa sintaxe que este app ainda nao conhece. '+
      'Baixe o APK novo pra continuar adaptado; seus arquivos e bibliotecas ficam.';
    btn.onclick=()=>{
      const url=m.url_apk||m.url_release;
      if(A&&url)A.baixarEInstalarApk(url);
      else if(url)window.open(url);
    };
  }
  mostrarVersoes();
}
async function buscarAtualizacoes(manual){
  const status=$('atualizacao-status');
  if(manual)status.textContent='Buscando no GitHub...';
  try{
    const r=await http('GET',URL_MANIFESTO);
    if(r.status>=400)throw new Error('manifesto respondeu '+r.status);
    const m=JSON.parse(r.corpo);
    disco.escrever('cache/manifesto.json',r.corpo);
    aplicarManifesto(m);
    // manual
    const urlManual=(m.manual&&m.manual.url)||URL_MANUAL_PADRAO;
    try{const rm=await http('GET',urlManual);
      if(rm.status<400&&rm.corpo.length>500){
        manualTexto=rm.corpo;manualVersao=(m.manual&&m.manual.versao)||m.versao_um||'baixada';
        disco.escrever('cache/manual.md',rm.corpo);
        disco.escrever('cache/manual-versao.txt',manualVersao);
        renderManual();
      }}catch(e){}
    // unispeak
    const urlUni=(m.unispeak&&m.unispeak.url)||URL_UNISPEAK_PADRAO;
    try{const ru=await http('GET',urlUni);
      if(ru.status<400){unispeakBaixado=JSON.parse(ru.corpo);
        disco.escrever('cache/unispeak.json',ru.corpo);}}catch(e){}
    // catalogo
    const urlCat=(m.catalogo&&m.catalogo.url)||URL_CATALOGO_PADRAO;
    try{const rc=await http('GET',urlCat);
      if(rc.status<400){catalogo=JSON.parse(rc.corpo);
        disco.escrever('cache/catalogo.json',rc.corpo);}}catch(e){}
    mostrarVersoes();listarBibliotecas();
    if(manual&&$('btn-baixar-apk').classList.contains('escondido'))
      status.textContent='Tudo atualizado: manual, catalogo, linguas e bibliotecas oficiais '+
        'se adaptam sem reinstalar o app.';
  }catch(e){
    if(manual)status.textContent='Sem internet ou manifesto ainda nao publicado ('+e.message+
      '). Usando cache/embutido, tudo continua funcionando.';
  }
}
$('btn-atualizar').addEventListener('click',()=>buscarAtualizacoes(true));

/* ---------- inicio ---------- */
function carregarCache(){
  try{const m=disco.ler('cache/manifesto.json');if(m)aplicarManifesto(JSON.parse(m));}catch(e){}
  const manualCache=disco.ler('cache/manual.md');
  if(manualCache){manualTexto=manualCache;
    manualVersao=disco.ler('cache/manual-versao.txt')||'baixada';}
  try{const u=disco.ler('cache/unispeak.json');if(u)unispeakBaixado=JSON.parse(u);}catch(e){}
  try{const c=disco.ler('cache/catalogo.json');if(c)catalogo=JSON.parse(c);}catch(e){}
  if(A){$('token-discord').value=A.token('DISCORD_TOKEN')||'';
        $('token-telegram').value=A.token('TELEGRAM_TOKEN')||'';}
}
$('versao-app').textContent='UM '+window.UM.VERSAO_UM+' · app '+VERSAO_APP;
abrirNoEditor('fofura.um',window.BUNDLED.exemplos.fofura||'mostrar ("Oi!")\n');
imprimir('Univerdroid — terminal da University M+ (UM '+window.UM.VERSAO_UM+')','eco');
imprimir('Escreva UM linha a linha, ou conversa: cria uma caixinha chamada "brilho" com o valor 7');
imprimir('Com importar + "multiUM" ela aceita variacoes e truques: "chae" eh (7)');
imprimir('Com importar + "video" ela desenha e salva MP4: video_novo(720, 720, 30)');
imprimir('Comandos: ajuda, caixinhas, sair');
carregarCache();
renderManual();
mostrarVersoes();
atualizarEstadoServidor();
setTimeout(()=>buscarAtualizacoes(false),600);
