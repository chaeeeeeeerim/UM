//! University M+ (UM) — núcleo da linguagem.
//!
//! Linguagem de programação com sintaxe conversacional, tendo o português
//! como idioma principal e formas alternativas em inglês e espanhol.
//! Sem dependências externas: utiliza somente a biblioteca padrão do Rust,
//! para compilação leve em qualquer ambiente, inclusive no Termux.
//!
//! Regra fundamental: o programa de referência de Andrew deve funcionar
//! permanentemente:
//!   a "fofura" eh igual a (5)
//!   a "chaerin" existe
//!   adicionar a "fofura" a "chaerin"
//!   mudar "fofura" a "1000"
//!   -- mostrar (fofura) - de (chaerin)   =>  1000

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const VERSAO: &str = "0.5.1";

// ---------------------------------------------------------------- valores

pub type Celula = Rc<RefCell<Valor>>;

#[derive(Clone)]
pub struct Objeto {
    pub nome: Option<String>,
    pub campos: Vec<(String, Celula)>,
}

#[derive(Clone)]
pub enum Valor {
    Nada,
    SimNao(bool),
    Numero(f64),
    Texto(String),
    Lista(Rc<RefCell<Vec<Valor>>>),
    Objeto(Rc<RefCell<Objeto>>),
}

impl Valor {
    pub fn tipo(&self) -> &'static str {
        match self {
            Valor::Nada => "nada",
            Valor::SimNao(_) => "sim ou nao",
            Valor::Numero(_) => "numero",
            Valor::Texto(_) => "texto",
            Valor::Lista(_) => "lista",
            Valor::Objeto(o) => {
                if o.borrow().nome.is_some() {
                    "fichinha"
                } else {
                    "mapa"
                }
            }
        }
    }
    pub fn verdade(&self) -> bool {
        match self {
            Valor::Nada => false,
            Valor::SimNao(b) => *b,
            Valor::Numero(n) => *n!= 0.0,
            Valor::Texto(t) =>!t.is_empty() && norm(t)!= "nao" && norm(t)!= "false" && norm(t)!= "no",
            Valor::Lista(_) | Valor::Objeto(_) => true,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            Valor::Texto(t) => t.trim().replace(',', ".").parse::<f64>().ok(),
            Valor::SimNao(b) => Some(if *b { 1.0 } else { 0.0 }),
            _ => None,
        }
    }
}

pub fn fmt_numero(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        let s = format!("{:.10}", n);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Como o valor aparece no `mostrar`.
pub fn mostrar_valor(v: &Valor) -> String {
    fmt_valor(v, 0, false)
}

fn fmt_valor(v: &Valor, profundidade: usize, dentro: bool) -> String {
    if profundidade > 6 {
        return "...".to_string();
    }
    match v {
        Valor::Nada => "nada".to_string(),
        Valor::SimNao(b) => if *b { "sim" } else { "nao" }.to_string(),
        Valor::Numero(n) => fmt_numero(*n),
        Valor::Texto(t) => {
            if dentro {
                format!("\"{}\"", t)
            } else {
                t.clone()
            }
        }
        Valor::Lista(l) => {
            let itens: Vec<String> = l
.borrow()
.iter()
.map(|i| fmt_valor(i, profundidade + 1, true))
.collect();
            format!("[{}]", itens.join(", "))
        }
        Valor::Objeto(o) => {
            let o = o.borrow();
            let prefixo = match &o.nome {
                Some(n) => format!("{} ", n),
                None => String::new(),
            };
            if o.campos.is_empty() {
                return format!("{}{{ }}", prefixo);
            }
            let partes: Vec<String> = o
.campos
.iter()
.map(|(k, c)| format!("{}: {}", k, fmt_valor(&c.borrow(), profundidade + 1, true)))
.collect();
            format!("{}{{ {} }}", prefixo, partes.join(", "))
        }
    }
}

fn valores_iguais(a: &Valor, b: &Valor, profundidade: usize) -> bool {
    if profundidade > 10 {
        return false;
    }
    match (a, b) {
        (Valor::Nada, Valor::Nada) => true,
        (Valor::SimNao(x), Valor::SimNao(y)) => x == y,
        (Valor::Texto(x), Valor::Texto(y)) => x == y,
        (Valor::Lista(x), Valor::Lista(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            x.len() == y.len()
                && x.iter()
.zip(y.iter())
.all(|(i, j)| valores_iguais(i, j, profundidade + 1))
        }
        (Valor::Objeto(x), Valor::Objeto(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            x.campos.len() == y.campos.len()
                && x.campos.iter().all(|(k, c)| {
                    y.campos
.iter()
.find(|(k2, _)| k2 == k)
.map(|(_, c2)| {
                            valores_iguais(&c.borrow(), &c2.borrow(), profundidade + 1)
                        })
.unwrap_or(false)
                })
        }
        _ => match (a.numero(), b.numero()) {
            (Some(x), Some(y)) => x == y,
            _ => false,
        },
    }
}

/// Remove acentos e converte para minúsculas, para reconhecer palavras-chave
/// em suas diferentes formas
/// (então/entao, é/eh, não/nao...).
pub fn norm(s: &str) -> String {
    s.chars()
.map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'Ê' => 'e',
            'í' | 'ì' | 'î' | 'Í' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            outro => outro.to_ascii_lowercase(),
        })
.collect()
}

// ---------------------------------------------------------------- erros

#[derive(Debug, Clone)]
pub struct ErroUm {
    pub linha: usize,
    pub mensagem: String,
    pub dica: Option<String>,
    /// Verdadeiro quando o erro decorre de programa incompleto; o terminal
    /// interativo utiliza essa informação para aguardar o restante do bloco.
    pub incompleto: bool,
}

impl ErroUm {
    fn novo(linha: usize, mensagem: impl Into<String>) -> Self {
        ErroUm {
            linha,
            mensagem: mensagem.into(),
            dica: None,
            incompleto: false,
        }
    }
    fn com_dica(mut self, dica: impl Into<String>) -> Self {
        self.dica = Some(dica.into());
        self
    }
    pub fn texto(&self) -> String {
        let mut s = format!("Erro na linha {}: {}", self.linha, self.mensagem);
        if let Some(d) = &self.dica {
            s.push_str(&format!("\nOrientação: {}", d));
        }
        s
    }
}

pub enum Falha {
    Erro(ErroUm),
    /// Valor lançado com `dar erro (...)`, que o `tentar/pegar` pode pegar.
    Lancado(Valor, usize),
}

impl Falha {
    fn erro(linha: usize, mensagem: impl Into<String>) -> Falha {
        Falha::Erro(ErroUm::novo(linha, mensagem))
    }
    fn texto(&self) -> String {
        match self {
            Falha::Erro(e) => e.texto(),
            Falha::Lancado(v, linha) => {
                format!("Erro na linha {}: {}", linha, mostrar_valor(v))
            }
        }
    }
    #[allow(dead_code)]
    fn linha(&self) -> usize {
        match self {
            Falha::Erro(e) => e.linha,
            Falha::Lancado(_, l) => *l,
        }
    }
}

type Resultado<T> = Result<T, Falha>;

// ---------------------------------------------------------------- lexer

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Nome(String),
    Texto(String),
    Numero(f64),
    Simbolo(String),
    NovaLinha,
    Fim,
}

#[derive(Debug, Clone)]
struct Tok {
    token: Token,
    linha: usize,
}

/// Após `--`, somente estes comandos são reconhecidos como comandos.
/// Qualquer outro conteúdo após `--` é tratado como comentário; assim,
/// `-- Primeiro programa` é comentário e `-- mostrar (...)` é comando.
///
/// O `--` vale em qualquer posição da linha, não somente no início, para
/// o programa colado em uma linha só funcionar:
/// `mudar "fofura" a "1000" -- mostrar (fofura) - de (chaerin)`.
/// No meio da linha, `-- texto livre` também é comentário até o fim da
/// linha, com duas proteções para não quebrar a subtração de negativo:
/// dentro de parênteses, colchetes ou chaves o `--` é sempre dois sinais
/// de menos (`mostrar (10--2)` e `mostrar (10 -- x)` valem 12), e fora
/// deles o `--` só é comando ou comentário com espaço antes e depois e
/// uma palavra depois dele; `mostrar 10 -- 2` continua sendo 10 - -2,
/// porque depois do `--` vem um número, e não uma palavra. Textos entre
/// aspas nunca são afetados: `mostrar ("a -- mostrar b")` é só texto.
const COMANDOS: &[&str] = &[
    "mostrar", "mostra", "imprimir", "falar", "diz", "show", "print", "say", "muestra",
];

fn lex(fonte: &str) -> Result<Vec<Tok>, ErroUm> {
    let chars: Vec<char> = fonte.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0usize;
    let mut linha = 1usize;
    let mut inicio_linha = true;
    // Profundidade de (), [] e {}: dentro deles, "--" é subtração de
    // negativo, nunca comando nem comentário (ver COMANDOS acima).
    let mut profundidade = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            toks.push(Tok {
                token: Token::NovaLinha,
                linha,
            });
            linha += 1;
            i += 1;
            inicio_linha = true;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        // Sinais de abertura do espanhol sao enfeite da frase: ¿...? e ¡...!
        if c == '\u{00bf}' || c == '\u{00a1}' {
            i += 1;
            continue;
        }
        // comentário com #
        if c == '#' {
            while i < chars.len() && chars[i]!= '\n' {
                i += 1;
            }
            continue;
        }
        // "--" em qualquer posição da linha: se depois vem um comando, é
        // só enfeite (setinha), igual no exemplo do Andrew:
        // `-- mostrar (...)`. Se depois vem texto livre, é comentário até
        // o fim da linha. No meio da linha valem as proteções descritas
        // em COMANDOS: fora de (), [] e {}, com espaço antes e depois do
        // "--" (ou logo depois de ;, : ou ,) e uma palavra depois dele.
        // Sem palavra depois (número, parênteses...), é subtração de
        // negativo: `mostrar 10 -- 2` vale 12.
        if c == '-' && i + 1 < chars.len() && chars[i + 1] == '-' && profundidade == 0 {
            let antes_ok = inicio_linha
                || (i > 0
                    && (chars[i - 1].is_whitespace()
                        || matches!(chars[i - 1], ';' | ':' | ',')));
            let depois_ok = inicio_linha
                || i + 2 >= chars.len()
                || chars[i + 2].is_whitespace();
            if antes_ok && depois_ok {
                let resto: String = chars[i + 2..]
.iter()
.take_while(|ch| **ch!= '\n')
.collect();
                let resto = resto.trim();
                let primeira = resto
.split(|ch: char|!ch.is_alphabetic() && ch!= '_')
.next()
.unwrap_or("");
                if COMANDOS.contains(&norm(primeira).as_str()) {
                    i += 2;
                    inicio_linha = false;
                    continue;
                } else if inicio_linha || resto.is_empty() || !primeira.is_empty() {
                    while i < chars.len() && chars[i]!= '\n' {
                        i += 1;
                    }
                    continue;
                }
                // Meio da linha e sem palavra depois do "--": cai para os
                // dois sinais de menos logo abaixo.
            }
        }
        inicio_linha = false;
        // texto entre aspas
        if c == '"' || c == '\'' || c == '\u{00ab}' {
            let aspas = if c == '\u{00ab}' { '\u{00bb}' } else { c };
            i += 1;
            let mut s = String::new();
            let mut fechou = false;
            while i < chars.len() {
                let ch = chars[i];
                if ch == '\\' && i + 1 < chars.len() {
                    let prox = chars[i + 1];
                    s.push(match prox {
                        'n' => '\n',
                        't' => '\t',
                        outro => outro,
                    });
                    i += 2;
                    continue;
                }
                if ch == aspas {
                    fechou = true;
                    i += 1;
                    break;
                }
                if ch == '\n' {
                    linha += 1;
                }
                s.push(ch);
                i += 1;
            }
            if !fechou {
                return Err(ErroUm::novo(
                    linha,
                    "texto entre aspas não encerrado",
                )
.com_dica("verifique se as aspas foram encerradas: \"assim\""));
            }
            toks.push(Tok {
                token: Token::Texto(s),
                linha,
            });
            continue;
        }
        // número
        if c.is_ascii_digit() {
            let mut s = String::new();
            let mut viu_ponto = false;
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || ((chars[i] == '.' || chars[i] == ',')
                        && !viu_ponto
                        && i + 1 < chars.len()
                        && chars[i + 1].is_ascii_digit()))
            {
                if chars[i] == '.' || chars[i] == ',' {
                    viu_ponto = true;
                    s.push('.');
                } else {
                    s.push(chars[i]);
                }
                i += 1;
            }
            let n: f64 = s.parse().unwrap_or(0.0);
            toks.push(Tok {
                token: Token::Numero(n),
                linha,
            });
            continue;
        }
        // nome / palavra
        if c.is_alphabetic() || c == '_' {
            let mut s = String::new();
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                s.push(chars[i]);
                i += 1;
            }
            toks.push(Tok {
                token: Token::Nome(s),
                linha,
            });
            continue;
        }
        // símbolos de dois caracteres
        let dois: String = chars[i..].iter().take(2).collect();
        if ["==", "!=", "<=", ">="].contains(&dois.as_str()) {
            toks.push(Tok {
                token: Token::Simbolo(dois),
                linha,
            });
            i += 2;
            continue;
        }
        if "()[]{},:.;+-*/%=<>".contains(c) {
            if matches!(c, '(' | '[' | '{') {
                profundidade += 1;
            } else if matches!(c, ')' | ']' | '}') {
                profundidade = profundidade.saturating_sub(1);
            }
            toks.push(Tok {
                token: Token::Simbolo(c.to_string()),
                linha,
            });
            i += 1;
            continue;
        }
        return Err(ErroUm::novo(
            linha,
            format!("símbolo não reconhecido: '{}'", c),
        ));
    }
    toks.push(Tok {
        token: Token::Fim,
        linha,
    });
    Ok(toks)
}

// ---------------------------------------------------------------- AST

#[derive(Debug, Clone)]
struct Expr {
    linha: usize,
    tipo: ExprTipo,
}

#[derive(Debug, Clone)]
enum ExprTipo {
    Numero(f64),
    /// Texto puro, garantido: ("assim") com parênteses.
    TextoPuro(String),
    /// "palavra" solta: se existe caixinha com esse nome, é ela; senão é texto.
    NomeOuTexto(String),
    Var(String),
    /// sim/yes/si/nao/no/nada...: se existir caixinha com esse nome,
    /// eh ela; senao eh o valor (assim "si" pode ser nome de caixinha).
    LiteralOuVar(String, Option<bool>),
    Lista(Vec<Expr>),
    Mapa(Vec<(String, Expr)>),
    Chamada(String, Vec<Expr>),
    Binaria(Box<Expr>, String, Box<Expr>),
    Unaria(String, Box<Expr>),
    /// (campo) - de (fichinha)
    Acesso(String, Box<Expr>),
    /// lista[posicao] ou mapa["chave"]
    Indice(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone)]
struct Comando {
    linha: usize,
    tipo: ComandoTipo,
}

#[derive(Debug, Clone)]
enum ComandoTipo {
    CriarCaixinha(String, Expr),
    CriarFichinha(String),
    Mudar(String, Expr),
    MudarCampo(String, String, Expr),
    /// adicionar a "campo" a "fichinha" — liga a caixinha dentro da fichinha
    AdicionarLigado(String, String),
    /// adicionar (valor) em "lista"
    AdicionarNaLista(Expr, Expr),
    Mostrar(Expr),
    Se(Vec<(Expr, Vec<Comando>)>, Option<Vec<Comando>>),
    Enquanto(Expr, Vec<Comando>),
    Repetir(Expr, Vec<Comando>),
    ParaCada(String, Expr, Vec<Comando>),
    Magia(String, Vec<String>, Vec<Comando>),
    Devolver(Option<Expr>),
    Tentar(Vec<Comando>, Option<String>, Vec<Comando>),
    /// importar "nome" (biblioteca) ou importar + "nome" (extensao).
    /// O segundo campo e verdadeiro somente na forma com +.
    Usar(String, bool),
    DarErro(Expr),
    /// apaga a caixinha "nome" (conversa): remove a caixinha.
    Apagar(String),
    /// tira (valor) da lista "lista" (conversa): remove a primeira ocorrencia.
    TirarDaLista(Expr, Expr),
    Parar,
    Continuar,
    Expressao(Expr),
}

// ---------------------------------------------------------------- parser

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    /// Quando verdadeiro, "palavra" entre aspas pode ser o nome de uma
    /// caixinha (se "chata" então..., para cada... em "lista").
    /// Nos outros lugares, "palavra" eh texto puro, igual em Python —
    /// assim banco_guardar(arquivo, "visitas", visitas) usa a chave
    /// "visitas" mesmo existindo uma caixinha chamada visitas.
    aspas_sao_nome: bool,
}

impl Parser {
    fn atual(&self) -> &Tok {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }
    fn espiar(&self, adiante: usize) -> &Tok {
        &self.toks[(self.pos + adiante).min(self.toks.len() - 1)]
    }
    fn avancar(&mut self) -> Tok {
        let t = self.atual().clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }
    fn linha(&self) -> usize {
        self.atual().linha
    }
    fn eh_simbolo(&self, s: &str) -> bool {
        matches!(&self.atual().token, Token::Simbolo(x) if x == s)
    }
    fn espiar_simbolo(&self, adiante: usize, s: &str) -> bool {
        matches!(&self.espiar(adiante).token, Token::Simbolo(x) if x == s)
    }
    fn eh_palavra(&self, p: &str) -> bool {
        matches!(&self.atual().token, Token::Nome(x) if norm(x) == p)
    }
    fn espiar_palavra(&self, adiante: usize, p: &str) -> bool {
        matches!(&self.espiar(adiante).token, Token::Nome(x) if norm(x) == p)
    }
    fn eh_alguma(&self, palavras: &[&str]) -> bool {
        matches!(&self.atual().token, Token::Nome(x) if palavras.contains(&norm(x).as_str()))
    }
    fn espiar_alguma(&self, adiante: usize, palavras: &[&str]) -> bool {
        matches!(&self.espiar(adiante).token, Token::Nome(x) if palavras.contains(&norm(x).as_str()))
    }
    /// Fim de bloco em qualquer lingua: fim (PT) / end (EN) / fin (ES).
    fn eh_fim(&self) -> bool {
        self.eh_alguma(&["fim", "end", "fin"])
    }
    /// "senao" em qualquer lingua: senao / else / sino / si no.
    /// "si no" so eh senao quando depois vem si/entonces/then ou a linha
    /// acaba; "si no (cond) entonces" continua sendo "se nao cond".
    fn eh_senao(&self) -> bool {
        if self.eh_alguma(&["senao", "else", "sino"]) {
            return true;
        }
        self.eh_palavra("si")
            && self.espiar_palavra(1, "no")
            && (self.espiar_alguma(2, &["si", "entonces", "entao", "then"])
                || matches!(self.espiar(2).token, Token::NovaLinha | Token::Fim))
    }
    fn consumir_senao(&mut self) {
        if self.eh_palavra("si") {
            self.avancar();
            self.avancar(); // no
        } else {
            self.avancar();
        }
    }
    /// "pegar" do tentar em qualquer lingua.
    fn eh_pegar(&self) -> bool {
        self.eh_alguma(&["pegar", "catch", "capturar", "atrapar"])
    }
    fn esperar_fim(&mut self, quem: &str) -> Result<(), ErroUm> {
        if self.eh_fim() {
            self.avancar();
            Ok(())
        } else if matches!(self.atual().token, Token::Fim) {
            let mut e = ErroUm::novo(self.linha(), "o programa acabou no meio");
            e.incompleto = true;
            Err(e.com_dica(format!("todo bloco {} deve ser encerrado com fim (end e fin também são aceitos)", quem)))
        } else {
            Err(ErroUm::novo(
                self.linha(),
                format!("era esperado 'fim' para encerrar o bloco {} neste ponto", quem),
            )
.com_dica("fim, end e fin são equivalentes".to_string()))
        }
    }
    fn esperar_alguma(&mut self, palavras: &[&str], dica: &str) -> Result<(), ErroUm> {
        if self.eh_alguma(palavras) {
            self.avancar();
            Ok(())
        } else if matches!(self.atual().token, Token::Fim) {
            let mut e = ErroUm::novo(self.linha(), "o programa acabou no meio");
            e.incompleto = true;
            Err(e.com_dica(dica.to_string()))
        } else {
            Err(ErroUm::novo(
                self.linha(),
                format!("era esperada a palavra '{}' neste ponto", palavras[0]),
            )
.com_dica(dica.to_string()))
        }
    }
    fn palavra_atual(&self) -> Option<String> {
        match &self.atual().token {
            Token::Nome(x) => Some(norm(x)),
            _ => None,
        }
    }
    fn pular_linhas(&mut self) {
        while matches!(self.atual().token, Token::NovaLinha)
            || self.eh_simbolo(";")
        {
            self.avancar();
        }
    }
    fn esperar_simbolo(&mut self, s: &str) -> Result<(), ErroUm> {
        if self.eh_simbolo(s) {
            self.avancar();
            Ok(())
        } else if matches!(self.atual().token, Token::Fim) {
            let mut e = ErroUm::novo(
                self.linha(),
                format!("o programa terminou inesperadamente; faltou o encerramento com '{}'", s),
            );
            e.incompleto = true;
            Err(e)
        } else {
            Err(ErroUm::novo(
                self.linha(),
                format!("era esperado '{}' neste ponto", s),
            ))
        }
    }
    /// Nome de caixinha/fichinha: aceita "assim" ou assim.
    fn esperar_nome(&mut self) -> Result<String, ErroUm> {
        match self.atual().token.clone() {
            Token::Texto(s) | Token::Nome(s) => {
                self.avancar();
                Ok(s)
            }
            Token::Fim => {
                let mut e = ErroUm::novo(self.linha(), "o programa acabou no meio");
                e.incompleto = true;
                Err(e)
            }
            _ => Err(ErroUm::novo(
                self.linha(),
                "eu esperava um nome aqui, tipo \"fofura\"",
            )),
        }
    }

    fn programa(&mut self) -> Result<Vec<Comando>, ErroUm> {
        let cmds = self.bloco(&[])?;
        self.pular_linhas();
        if !matches!(self.atual().token, Token::Fim) {
            return Err(ErroUm::novo(
                self.linha(),
                "trecho não reconhecido nesta posição",
            )
.com_dica("verifique se há um 'fim' excedente; cada bloco se, magia ou enquanto requer um fim"));
        }
        Ok(cmds)
    }

    fn bloco(&mut self, paradas: &[&str]) -> Result<Vec<Comando>, ErroUm> {
        let mut cmds = Vec::new();
        loop {
            self.pular_linhas();
            if matches!(self.atual().token, Token::Fim) {
                break;
            }
            if (paradas.contains(&"fim") && self.eh_fim())
                || (paradas.contains(&"senao") && self.eh_senao())
                || (paradas.contains(&"pegar") && self.eh_pegar())
            {
                break;
            }
            if let Some(p) = self.palavra_atual() {
                if paradas.contains(&p.as_str()) {
                    break;
                }
            }
            cmds.push(self.comando()?);
        }
        Ok(cmds)
    }

    /// Bloco de se/enquanto/magia/etc, que precisa terminar com `fim`
    /// (ou parar numa palavra de parada, tipo senao/pegar).
    fn bloco_ate_fim(&mut self, paradas: &[&str], quem: &str) -> Result<Vec<Comando>, ErroUm> {
        let mut todas: Vec<&str> = paradas.to_vec();
        todas.push("fim");
        let cmds = self.bloco(&todas)?;
        self.pular_linhas();
        if matches!(self.atual().token, Token::Fim) {
            let mut e = ErroUm::novo(
                self.linha(),
                format!("faltou 'fim' para encerrar o bloco {}", quem),
            );
            e.incompleto = true;
            return Err(e.com_dica(format!(
                "todo bloco {} deve ser encerrado com a palavra fim em linha própria (end e fin também são aceitos)",
                quem
            )));
        }
        Ok(cmds)
    }

    /// Artigos das formas de conversa: o/a/um/uma, the/a/an, el/la/un/una.
    fn eh_artigo(&self) -> bool {
        self.eh_alguma(&[
            "o", "a", "os", "as", "um", "uma", "the", "an", "el", "la", "los", "las", "un",
            "una",
        ])
    }

    /// Consome um artigo opcional quando ele acompanha um nome ou texto:
    /// mostra o brilho / show the shine / muestra el brillo. Nao consome
    /// quando o artigo e a propria caixinha (mostra o, no fim da linha)
    /// nem quando a palavra seguinte e uma preposicao de destino.
    fn consumir_artigo(&mut self) {
        if self.eh_artigo()
            && (matches!(self.espiar(1).token, Token::Nome(_) | Token::Texto(_)))
            && !self.espiar_alguma(1, &["para", "a", "to", "em", "in", "en", "de", "from"])
        {
            self.avancar();
        }
    }

    /// Nome de caixinha nas formas de conversa, com artigo opcional e com
    /// a palavra caixinha/fichinha/lista opcional antes do nome:
    /// apaga a caixinha "brilho" / apaga o brilho / delete the box "shine".
    fn nome_conversa(&mut self) -> Result<String, ErroUm> {
        self.consumir_artigo();
        if self.eh_alguma(&[
            "caixinha", "fichinha", "lista", "box", "card", "list", "cajita", "ficha",
        ]) && matches!(self.espiar(1).token, Token::Nome(_) | Token::Texto(_))
        {
            self.avancar();
            self.consumir_artigo();
        }
        self.esperar_nome()
    }

    /// Expressao que designa uma lista nas formas de conversa:
    /// em "frutas", na lista "frutas", da lista frutas, in the list fruits.
    fn lista_conversa(&mut self) -> Result<Expr, ErroUm> {
        self.consumir_artigo();
        if self.eh_alguma(&["lista", "list"])
            && matches!(self.espiar(1).token, Token::Nome(_) | Token::Texto(_))
        {
            self.avancar();
            self.consumir_artigo();
        }
        self.expressao_com_nomes()
    }

    /// Condicao das formas de conversa: se o brilho for maior que 10.
    fn condicao_conversa(&mut self) -> Result<Expr, ErroUm> {
        self.consumir_artigo();
        self.expressao_com_nomes()
    }

    fn palavra_inicia_comando(&self) -> bool {
        if matches!(self.atual().token, Token::Nome(_)) && self.espiar_simbolo(1, "=") {
            return true;
        }
        self.eh_alguma(&[
            "mostrar", "mostra", "imprimir", "falar", "diz", "show", "print", "say",
            "muestra", "mudar", "muda", "change", "cambiar", "cambia", "cria", "criar",
            "create", "crear", "crea", "pergunta", "ask", "pregunta", "guarda", "save",
            "apaga", "delete", "borra", "aumenta", "diminui", "adicionar", "adiciona",
            "add", "se", "if", "si", "enquanto", "while", "mientras", "repetir",
            "repete", "repeat", "repite", "para", "for", "parar", "stop", "continuar",
            "continue", "devolver", "return", "tentar", "try", "importar", "import",
            "dar", "a", "o", "the", "el", "la", "oi", "ola", "hello", "hola",
            "obrigado", "tchau",
        ])
    }

    /// Corpo de bloco nas duas formas: classica, em varias linhas e
    /// terminada em fim, ou de conversa, em uma linha so depois de
    /// virgula, dois-pontos, entao ou diretamente:
    ///   se o brilho for maior que 10, mostra "brilhou"
    ///   repete 3 vezes: mostra "oi"
    /// O segundo valor indica se ainda e preciso esperar o fim.
    /// Consome um `fim` opcional somente quando ele está na mesma linha
    /// em que o comando anterior terminou:
    /// `se (sim) então mostrar (1) senão mostrar (2) fim`.
    /// Um `fim` na linha seguinte não é consumido aqui, porque ele pode
    /// ser o encerramento do bloco de fora (magia, enquanto...), como em
    /// um `se ... senão ...` de uma linha dentro de uma magia, cujo
    /// `fim` próprio é o da magia, na linha seguinte.
    fn consumir_fim_opcional_na_mesma_linha(&mut self) {
        let linha_anterior = if self.pos > 0 {
            self.toks[self.pos - 1].linha
        } else {
            self.linha()
        };
        let posicao = self.pos;
        while self.eh_simbolo(";") {
            self.avancar();
        }
        if self.eh_fim() && self.linha() == linha_anterior {
            self.avancar();
        } else {
            self.pos = posicao;
        }
    }

    fn corpo_conversa_ou_bloco(
        &mut self,
        paradas: &[&str],
        quem: &str,
    ) -> Result<(Vec<Comando>, bool), ErroUm> {
        let linha_anterior = if self.pos > 0 {
            self.toks[self.pos - 1].linha
        } else {
            self.linha()
        };
        let mut inline = false;
        if self.eh_simbolo(",") || self.eh_simbolo(":") {
            self.avancar();
            if self.eh_alguma(&["entao", "then", "entonces"]) {
                self.avancar();
            }
            inline = !matches!(self.atual().token, Token::NovaLinha | Token::Fim);
        } else if self.eh_alguma(&["entao", "then", "entonces", "faca", "do", "hacer"]) {
            let linha_entao = self.linha();
            self.avancar();
            inline = self.linha() == linha_entao && self.palavra_inicia_comando();
        } else if self.linha() == linha_anterior && self.palavra_inicia_comando() {
            inline = true;
        }
        if inline {
            let comando = self.comando()?;
            // Um fim opcional depois do corpo de uma linha e aceito:
            // se cond, mostra "x"  seguido de fim na linha seguinte.
            let posicao = self.pos;
            self.pular_linhas();
            if self.eh_fim() {
                self.avancar();
            } else {
                self.pos = posicao;
            }
            return Ok((vec![comando], false));
        }
        Ok((self.bloco_ate_fim(paradas, quem)?, true))
    }

    fn comando(&mut self) -> Result<Comando, ErroUm> {
        let linha = self.linha();
        let palavra = self.palavra_atual().unwrap_or_default();

        // ---- formas de conversa (v0.5.0) --------------------------------
        // Frases como a pessoa falaria, alem das formas classicas:
        //   oi, cria uma caixinha chamada "brilho" com o valor 7
        //   mostra o brilho
        //   muda o brilho para 42
        //   se o brilho for maior que 10, mostra "brilhou"
        //   repete 3 vezes: mostra "oi"
        //   pergunta "Qual eh o seu nome?" e guarda em "nome"
        // Ingles e espanhol tem as formas equivalentes (secao 15 e 17 do
        // dicionary.md). Nome entre aspas nunca e traduzido nem confundido.
        let seguinte_eh_igual = self.espiar_simbolo(1, "=");
        if !seguinte_eh_igual {
            match palavra.as_str() {
                // Saudacao e gentileza no inicio da frase sao aceitas e
                // ignoradas: oi, mostra o brilho / por favor, mostra...
                "oi" | "ola" | "hello" | "hi" | "hey" | "hola" => {
                    if self.espiar_simbolo(1, ",") {
                        self.avancar();
                        self.avancar();
                        return self.comando();
                    }
                    if matches!(self.espiar(1).token, Token::NovaLinha | Token::Fim) {
                        self.avancar();
                        return Ok(Comando {
                            linha,
                            tipo: ComandoTipo::Mostrar(Expr {
                                linha,
                                tipo: ExprTipo::TextoPuro(
                                    "Oi! Que bom te ver.".to_string(),
                                ),
                            }),
                        });
                    }
                }
                "please" => {
                    self.avancar();
                    if self.eh_simbolo(",") {
                        self.avancar();
                    }
                    return self.comando();
                }
                "por" if self.espiar_palavra(1, "favor") => {
                    self.avancar();
                    self.avancar();
                    if self.eh_simbolo(",") {
                        self.avancar();
                    }
                    if matches!(self.atual().token, Token::NovaLinha | Token::Fim) {
                        return Ok(Comando {
                            linha,
                            tipo: ComandoTipo::Mostrar(Expr {
                                linha,
                                tipo: ExprTipo::TextoPuro("Claro!".to_string()),
                            }),
                        });
                    }
                    return self.comando();
                }
                // me mostra o brilho / me diz "oi"
                "me" if self.espiar_alguma(
                    1,
                    &[
                        "mostra", "mostrar", "diz", "fala", "muda", "mudar", "cria",
                        "pergunta", "apaga", "show", "tell", "muestra",
                    ],
                ) =>
                {
                    self.avancar();
                    return self.comando();
                }
                "obrigado" | "obrigada" | "thanks" | "gracias" => {
                    self.avancar();
                    if self.eh_simbolo(",") {
                        self.avancar();
                    }
                    return Ok(Comando {
                        linha,
                        tipo: ComandoTipo::Mostrar(Expr {
                            linha,
                            tipo: ExprTipo::TextoPuro("De nada!".to_string()),
                        }),
                    });
                }
                "tchau" | "bye" | "adios" => {
                    self.avancar();
                    if self.eh_simbolo(",") {
                        self.avancar();
                    }
                    return Ok(Comando {
                        linha,
                        tipo: ComandoTipo::Mostrar(Expr {
                            linha,
                            tipo: ExprTipo::TextoPuro("Tchau! Ate logo.".to_string()),
                        }),
                    });
                }
                // cria uma caixinha chamada "brilho" com o valor 7
                // cria uma fichinha chamada "chaerin"
                // cria uma lista chamada "frutas" com "maca", "banana"
                // create a box called "shine" with value 7
                // crea una cajita llamada "brillo" con el valor 7
                "cria" | "criar" | "create" | "crear" | "crea"
                    if (1..=5).any(|i| {
                        !(1..i).any(|j| matches!(self.espiar(j).token, Token::NovaLinha))
                            && self.espiar_alguma(
                            i,
                            &[
                                "caixinha", "fichinha", "lista", "box", "card", "list",
                                "cajita", "ficha", "chamada", "chamado", "called",
                                "llamada", "llamado",
                            ],
                        )
                    }) =>
                {
                    self.avancar(); // cria
                    self.consumir_artigo();
                    let mut especie = "caixinha";
                    if self.eh_alguma(&["fichinha", "card", "ficha"]) {
                        especie = "fichinha";
                        self.avancar();
                    } else if self.eh_alguma(&["lista", "list"]) {
                        especie = "lista";
                        self.avancar();
                    } else if self.eh_alguma(&["caixinha", "box", "cajita"]) {
                        self.avancar();
                    }
                    self.consumir_artigo();
                    if self.eh_alguma(&["chamada", "chamado", "called", "llamada", "llamado"])
                    {
                        self.avancar();
                    }
                    if matches!(self.atual().token, Token::NovaLinha | Token::Fim) {
                        return Err(ErroUm::novo(
                            linha,
                            "faltou o nome na frase de criacao",
                        )
                        .com_dica(
                            "assim: cria uma caixinha chamada \"brilho\" com o valor 7",
                        ));
                    }
                    let nome = self.esperar_nome()?;
                    if especie == "fichinha" {
                        if self.eh_alguma(&["com", "with", "con"]) {
                            return Err(ErroUm::novo(
                                linha,
                                "a fichinha nasce vazia; as caixinhas entram depois",
                            )
                            .com_dica(format!(
                                "cria uma fichinha chamada \"{0}\" e depois: adicionar a \"caixinha\" a \"{0}\"",
                                nome
                            )));
                        }
                        return Ok(Comando {
                            linha,
                            tipo: ComandoTipo::CriarFichinha(nome),
                        });
                    }
                    // com o valor 7 / with value 7 / con el valor 7 / = 7
                    if self.eh_alguma(&["com", "with", "con"]) {
                        self.avancar();
                        self.consumir_artigo();
                        if self.eh_alguma(&[
                            "valor", "value", "itens", "items", "elementos", "elements",
                        ]) {
                            self.avancar();
                            if self.eh_alguma(&["de", "of"]) {
                                self.avancar();
                            }
                        }
                    } else if self.eh_alguma(&["eh", "e", "is", "es"]) {
                        self.avancar();
                        if self.eh_alguma(&["igual", "equal"]) {
                            self.avancar();
                        }
                        if self.eh_alguma(&["a", "to"]) {
                            self.avancar();
                        }
                    } else if self.eh_simbolo("=") || self.eh_alguma(&["vale", "equals"]) {
                        self.avancar();
                    } else if matches!(self.atual().token, Token::NovaLinha | Token::Fim) {
                        // cria uma caixinha chamada "x"  -> comeca com nada
                        // cria uma lista chamada "x"     -> comeca vazia
                        let valor = if especie == "lista" {
                            ExprTipo::Lista(Vec::new())
                        } else {
                            ExprTipo::LiteralOuVar("nada".to_string(), None)
                        };
                        return Ok(Comando {
                            linha,
                            tipo: ComandoTipo::CriarCaixinha(
                                nome,
                                Expr { linha, tipo: valor },
                            ),
                        });
                    } else {
                        return Err(ErroUm::novo(
                            linha,
                            format!("depois do nome \"{}\", era esperado 'com o valor'", nome),
                        )
                        .com_dica(format!(
                            "assim: cria uma caixinha chamada \"{}\" com o valor 7",
                            nome
                        )));
                    }
                    let primeiro = self.expressao()?;
                    if especie == "lista" && self.eh_simbolo(",") {
                        let mut itens = vec![primeiro];
                        while self.eh_simbolo(",") {
                            self.avancar();
                            if matches!(self.atual().token, Token::NovaLinha | Token::Fim) {
                                break;
                            }
                            itens.push(self.expressao()?);
                        }
                        return Ok(Comando {
                            linha,
                            tipo: ComandoTipo::CriarCaixinha(
                                nome,
                                Expr {
                                    linha,
                                    tipo: ExprTipo::Lista(itens),
                                },
                            ),
                        });
                    }
                    // cria uma lista chamada "frutas" com "maca" tambem
                    // e lista, mesmo com um item so.
                    let valor = if especie == "lista"
                        && !matches!(primeiro.tipo, ExprTipo::Lista(_))
                    {
                        Expr {
                            linha,
                            tipo: ExprTipo::Lista(vec![primeiro]),
                        }
                    } else {
                        primeiro
                    };
                    return Ok(Comando {
                        linha,
                        tipo: ComandoTipo::CriarCaixinha(nome, valor),
                    });
                }
                // pergunta "Qual eh o seu nome?" e guarda em "nome"
                // ask "What is your name?" and save in "name"
                // pregunta "Como te llamas?" y guarda en "nombre"
                // Sem o guarda, a resposta fica na caixinha "resposta".
                "pergunta" | "ask" | "pregunta" if !self.espiar_simbolo(1, "(") => {
                    self.avancar();
                    // Sem o "e" logico: o e aqui e o da frase
                    // "pergunta ... e guarda em ...".
                    let pergunta = self.expr_comparacao()?;
                    let mut destino = "resposta".to_string();
                    let tem_e = self.eh_alguma(&["e", "and", "y"]);
                    if tem_e
                        && !self.espiar_alguma(
                            1,
                            &["guarda", "guardar", "save", "store"],
                        )
                    {
                        return Err(ErroUm::novo(
                            linha,
                            "depois de pergunta, o esperado e guardar a resposta",
                        )
                        .com_dica(
                            "assim: pergunta \"Qual eh o seu nome?\" e guarda em \"nome\"",
                        ));
                    }
                    if tem_e {
                        self.avancar();
                    }
                    if self.eh_alguma(&["guarda", "guardar", "save", "store"]) {
                        self.avancar();
                        // guarda a resposta em / save it in / guarda la respuesta en
                        if self.eh_alguma(&["it"])
                            || (self.eh_artigo()
                                && self.espiar_alguma(1, &["resposta", "answer"]))
                        {
                            self.avancar();
                            if self.eh_alguma(&["resposta", "answer"]) {
                                self.avancar();
                            }
                        }
                        self.esperar_alguma(
                            &["em", "in", "en", "na", "no"],
                            "assim: pergunta \"Qual eh o seu nome?\" e guarda em \"nome\"",
                        )?;
                        destino = self.nome_conversa()?;
                    }
                    return Ok(Comando {
                        linha,
                        tipo: ComandoTipo::CriarCaixinha(
                            destino,
                            Expr {
                                linha,
                                tipo: ExprTipo::Chamada(
                                    "perguntar".to_string(),
                                    vec![pergunta],
                                ),
                            },
                        ),
                    });
                }
                // guarda 42 em "brilho" / save 42 in "shine" / guarda 42 en "brillo"
                "guarda" | "guardar" | "save" | "store" => {
                    self.avancar();
                    if self.eh_alguma(&["o", "a", "the", "el", "la"])
                        && self.espiar_alguma(1, &["valor", "value"])
                    {
                        self.avancar();
                        self.avancar();
                    } else {
                        self.consumir_artigo();
                    }
                    let valor = self.expressao()?;
                    self.esperar_alguma(
                        &["em", "in", "en", "na", "no"],
                        "assim: guarda 42 em \"brilho\"",
                    )?;
                    let nome = self.nome_conversa()?;
                    return Ok(Comando {
                        linha,
                        tipo: ComandoTipo::CriarCaixinha(nome, valor),
                    });
                }
                // apaga a caixinha "brilho" / delete the box "shine"
                // borra la cajita "brillo" / tira "uva" da lista "frutas"
                "apaga" | "apagar" | "delete" | "remove" | "borra" | "elimina" | "tira"
                | "quita" => {
                    let quer_lista = palavra == "tira"
                        || palavra == "quita"
                        || (1..=8).any(|i| {
                            !(1..i).any(|j| matches!(self.espiar(j).token, Token::NovaLinha))
                                && self.espiar_alguma(i, &["lista", "list"])
                        });
                    self.avancar();
                    if quer_lista {
                        self.consumir_artigo();
                        // Sem o acesso "de": o de aqui e o da frase
                        // "tira \"uva\" da lista \"frutas\"".
                        let valor = self.expr_termo()?;
                        self.esperar_alguma(
                            &["da", "do", "de", "from"],
                            "assim: tira \"uva\" da lista \"frutas\"",
                        )?;
                        let lista = self.lista_conversa()?;
                        return Ok(Comando {
                            linha,
                            tipo: ComandoTipo::TirarDaLista(valor, lista),
                        });
                    }
                    let nome = self.nome_conversa()?;
                    return Ok(Comando {
                        linha,
                        tipo: ComandoTipo::Apagar(nome),
                    });
                }
                // aumenta o brilho em 1 / increase the shine by 1
                // aumenta el brillo en 1 / diminui o brilho em 1
                "aumenta" | "aumentar" | "increase" | "diminui" | "diminuir"
                | "decrease" | "disminuye" => {
                    let sinal = if matches!(
                        palavra.as_str(),
                        "diminui" | "diminuir" | "decrease" | "disminuye"
                    ) {
                        "-"
                    } else {
                        "+"
                    };
                    self.avancar();
                    let nome = self.nome_conversa()?;
                    if self.eh_alguma(&["em", "de", "por", "by", "en"]) {
                        self.avancar();
                    }
                    let quanto = self.expressao()?;
                    let valor = Expr {
                        linha,
                        tipo: ExprTipo::Binaria(
                            Box::new(Expr {
                                linha,
                                tipo: ExprTipo::Var(nome.clone()),
                            }),
                            sinal.to_string(),
                            Box::new(quanto),
                        ),
                    };
                    return Ok(Comando {
                        linha,
                        tipo: ComandoTipo::Mudar(nome, valor),
                    });
                }
                // para (sozinho) para a repeticao, como parar/stop.
                // para cada continua sendo a repeticao da lista.
                "para"
                    if !self.espiar_alguma(1, &["cada", "each"])
                        && (matches!(
                            self.espiar(1).token,
                            Token::NovaLinha | Token::Fim
                        ) || self.espiar_alguma(1, &["ai", "por", "please"])) =>
                {
                    self.avancar();
                    while self.eh_alguma(&["ai", "por", "favor", "please"]) {
                        self.avancar();
                    }
                    return Ok(Comando {
                        linha,
                        tipo: ComandoTipo::Parar,
                    });
                }
                _ => {}
            }
            // o brilho eh 42 / o brilho vale 42 / the shine is 42 /
            // el brillo es 42 / brilho eh igual a 42
            let artigo_e_nome = self.eh_artigo()
                && matches!(self.espiar(1).token, Token::Nome(_) | Token::Texto(_))
                && (self.espiar_alguma(2, &["eh", "e", "is", "es", "vale", "equals"])
                    || self.espiar_simbolo(2, "="));
            let nome_eh_igual = matches!(self.atual().token, Token::Nome(_))
                && self.espiar_alguma(1, &["eh", "is", "es"])
                && self.espiar_alguma(2, &["igual", "equal"]);
            if artigo_e_nome || nome_eh_igual {
                if artigo_e_nome {
                    self.avancar();
                }
                let nome = self.esperar_nome()?;
                if self.eh_alguma(&["eh", "e", "is", "es"]) {
                    self.avancar();
                    if self.eh_alguma(&["igual", "equal"]) {
                        self.avancar();
                    }
                    if self.eh_alguma(&["a", "to"]) {
                        self.avancar();
                    }
                } else if self.eh_simbolo("=") || self.eh_alguma(&["vale", "equals"]) {
                    self.avancar();
                }
                let valor = self.expressao()?;
                return Ok(Comando {
                    linha,
                    tipo: ComandoTipo::CriarCaixinha(nome, valor),
                });
            }
        }
        // Portugues eh a lingua principal; ingles e espanhol sao apelidos
        // (aliases) das mesmas palavras. Nome entre aspas nunca eh traduzido.
        let palavra = match palavra.as_str() {
            "the" | "el" | "la" | "los" | "las" | "create" | "crear" | "cria" | "crea" => "a",
            "change" | "cambiar" | "muda" | "cambia" => "mudar",
            "add" | "anadir" | "agregar" | "put" | "adiciona" | "anade" | "agrega" => "adicionar",
            "show" | "print" | "say" | "mostra" | "muestra" | "diz" | "tell" => "mostrar",
            "if" | "si" => "se",
            "while" | "mientras" => "enquanto",
            "repeat" | "repete" | "repite" => "repetir",
            "for" => "para",
            "magic" => "magia",
            "return" | "regresar" => "devolver",
            "try" | "intentar" => "tentar",
            "use" => "usar",
            "import" => "importar",
            "throw" | "fail" | "fallar" => "falhar",
            "stop" | "break" => "parar",
            "continue" => "continuar",
            outra => outra,
        }
.to_string();
        let tipo = match palavra.as_str() {
            "a" | "o" | "criar" => {
                self.avancar();
                // create the "x" / crear la "x": artigo opcional depois
                if self.eh_alguma(&["the", "el", "la", "los", "las", "a", "o"])
                    && matches!(self.espiar(1).token, Token::Texto(_))
                {
                    self.avancar();
                }
                let nome = self.esperar_nome()?;
                if self.eh_alguma(&["existe", "exists"]) {
                    self.avancar();
                    ComandoTipo::CriarFichinha(nome)
                } else {
                    // a "x" eh igual a (v) | the "x" is equal to/a (v) |
                    // la "x" es igual a (v) | a "x" = valor | a "x" vale valor
                    if self.eh_alguma(&["eh", "e", "is", "es"]) {
                        self.avancar();
                        if self.eh_alguma(&["igual", "equal"]) {
                            self.avancar();
                        }
                        if self.eh_alguma(&["a", "to"]) {
                            self.avancar();
                        }
                    } else if self.eh_simbolo("=") {
                        self.avancar();
                    } else if self.eh_alguma(&["vale", "equals"]) {
                        self.avancar();
                    } else {
                        return Err(ErroUm::novo(
                            linha,
                            format!("após a \"{}\", era esperado 'existe' ou 'eh igual a'", nome),
                        )
.com_dica(format!(
                            "exemplos: a \"{}\" existe  /  a \"{}\" eh igual a (5)  /  the \"{}\" is equal to (5)",
                            nome, nome, nome
                        )));
                    }
                    let valor = self.expressao()?;
                    ComandoTipo::CriarCaixinha(nome, valor)
                }
            }
            "mudar" => {
                self.avancar();
                // muda o brilho para 42 / change the shine to 42
                self.consumir_artigo();
                let nome = self.esperar_nome()?;
                if self.eh_alguma(&["de", "from"]) {
                    // mudar "campo" de "fichinha" para (valor)
                    // change "campo" from "fichinha" to (valor)
                    self.avancar();
                    self.consumir_artigo();
                    let ficha = self.esperar_nome()?;
                    if self.eh_alguma(&["para", "a", "to"]) {
                        self.avancar();
                    }
                    let valor = self.valor_mudar()?;
                    ComandoTipo::MudarCampo(nome, ficha, valor)
                } else {
                    if self.eh_alguma(&["para", "a", "to"]) {
                        self.avancar();
                    }
                    let valor = self.valor_mudar()?;
                    ComandoTipo::Mudar(nome, valor)
                }
            }
            "adicionar" | "colocar" => {
                self.avancar();
                // adicionar a "campo" a "fichinha" (liga, nao copia)
                // add the "campo" to the "fichinha"
                // anadir la "campo" a la "fichinha"
                let artigos = ["a", "o", "the", "el", "la", "los", "las"];
                // adiciona "uva" a la lista "frutas" e lista, nao fichinha.
                let quer_lista = (1..=8).any(|i| {
                    !(1..i).any(|j| matches!(self.espiar(j).token, Token::NovaLinha))
                        && self.espiar_alguma(i, &["lista", "list"])
                });
                let ligado = !quer_lista
                    && ( (self.eh_alguma(&artigos)
                    && matches!(self.espiar(1).token, Token::Texto(_))
                    && self.espiar_alguma(2, &["a", "to", "para"]))
                    || (matches!(self.atual().token, Token::Texto(_))
                        && self.espiar_alguma(1, &["a", "to", "para"])
                        && (matches!(self.espiar(2).token, Token::Texto(_))
                            || (self.espiar_alguma(2, &artigos)
                                && matches!(self.espiar(3).token, Token::Texto(_))))));
                if ligado {
                    if self.eh_alguma(&artigos) {
                        self.avancar();
                    }
                    let campo = self.esperar_nome()?;
                    self.avancar(); // a / to
                    if self.eh_alguma(&artigos) {
                        self.avancar();
                    }
                    let ficha = self.esperar_nome()?;
                    ComandoTipo::AdicionarLigado(campo, ficha)
                } else {
                    let valor = self.expressao()?;
                    self.esperar_alguma(
                        &["em", "in", "en", "to", "a", "na", "no"],
                        "para inserir em uma lista: adiciona (valor) na lista \"frutas\"",
                    )?;
                    let lista = self.lista_conversa()?;
                    ComandoTipo::AdicionarNaLista(valor, lista)
                }
            }
            "mostrar" | "imprimir" | "falar" => {
                self.avancar();
                self.consumir_artigo();
                if matches!(self.atual().token, Token::NovaLinha | Token::Fim) {
                    ComandoTipo::Mostrar(Expr {
                        linha,
                        tipo: ExprTipo::TextoPuro(String::new()),
                    })
                } else {
                    ComandoTipo::Mostrar(self.expressao()?)
                }
            }
            "se" => {
                self.avancar();
                let mut ramos = Vec::new();
                let cond = self.condicao_conversa()?;
                let (corpo, precisa_fim) =
                    self.corpo_conversa_ou_bloco(&["senao"], "se")?;
                ramos.push((cond, corpo));
                let mut senao = None;
                if !precisa_fim {
                    // Corpo de uma linha só, com senão e senão-se
                    // encadeados também em uma linha só:
                    // se (sim) então mostrar (1) senão mostrar (2) fim
                    // se cond, mostra "a" senao se outra, mostra "b"
                    //   senao mostra "c" fim
                    // O fim depois do corpo inline do senão é opcional e
                    // só é consumido na mesma linha (ver
                    // consumir_fim_opcional_na_mesma_linha).
                    let mut ramo_precisa_fim = false;
                    loop {
                        let posicao = self.pos;
                        self.pular_linhas();
                        if !self.eh_senao() {
                            if ramo_precisa_fim {
                                // O corpo do senão-se foi um bloco
                                // clássico: o fim dele é este.
                                self.esperar_fim("se")?;
                            } else {
                                self.pos = posicao;
                            }
                            break;
                        }
                        self.consumir_senao();
                        if self.eh_alguma(&["se", "if", "si"]) {
                            self.avancar();
                            let cond = self.condicao_conversa()?;
                            let (corpo, precisa) =
                                self.corpo_conversa_ou_bloco(&["senao"], "se")?;
                            ramo_precisa_fim = precisa;
                            ramos.push((cond, corpo));
                            continue;
                        }
                        if self.eh_simbolo(",") || self.eh_simbolo(":") {
                            self.avancar();
                        }
                        if self.eh_alguma(&["entao", "then", "entonces"]) {
                            self.avancar();
                        }
                        if matches!(self.atual().token, Token::NovaLinha | Token::Fim)
                        {
                            senao = Some(self.bloco_ate_fim(&[], "se")?);
                            self.pular_linhas();
                            self.esperar_fim("se")?;
                        } else {
                            senao = Some(vec![self.comando()?]);
                            self.consumir_fim_opcional_na_mesma_linha();
                        }
                        break;
                    }
                    ComandoTipo::Se(ramos, senao)
                } else {
                    loop {
                        self.pular_linhas();
                        if self.eh_senao() {
                            self.consumir_senao();
                            if self.eh_alguma(&["se", "if", "si"]) {
                                self.avancar();
                                let cond = self.condicao_conversa()?;
                                let (corpo, _) =
                                    self.corpo_conversa_ou_bloco(&["senao"], "se")?;
                                ramos.push((cond, corpo));
                                continue;
                            }
                            if self.eh_alguma(&["entao", "then", "entonces"]) {
                                self.avancar();
                            }
                            senao = Some(self.bloco_ate_fim(&[], "se")?);
                        }
                        break;
                    }
                    self.pular_linhas();
                    self.esperar_fim("se")?;
                    ComandoTipo::Se(ramos, senao)
                }
            }
            "enquanto" => {
                self.avancar();
                let cond = self.condicao_conversa()?;
                let (corpo, precisa_fim) =
                    self.corpo_conversa_ou_bloco(&[], "enquanto")?;
                if precisa_fim {
                    self.pular_linhas();
                    self.esperar_fim("enquanto")?;
                }
                ComandoTipo::Enquanto(cond, corpo)
            }
            "repetir" => {
                self.avancar();
                self.consumir_artigo();
                let vezes = self.expressao()?;
                if self.eh_alguma(&["vezes", "vez", "times", "veces"]) {
                    self.avancar();
                }
                let (corpo, precisa_fim) =
                    self.corpo_conversa_ou_bloco(&[], "repetir")?;
                if precisa_fim {
                    self.pular_linhas();
                    self.esperar_fim("repetir")?;
                }
                ComandoTipo::Repetir(vezes, corpo)
            }
            "para" => {
                self.avancar();
                self.esperar_alguma(
                    &["cada", "each"],
                    "assim: para cada item da lista \"frutas\": mostra o item",
                )?;
                self.consumir_artigo();
                let item = self.esperar_nome()?;
                self.esperar_alguma(
                    &["em", "in", "en", "da", "do", "de", "from", "na", "no"],
                    "assim: para cada item da lista \"frutas\": mostra o item",
                )?;
                let lista = self.lista_conversa()?;
                let (corpo, precisa_fim) =
                    self.corpo_conversa_ou_bloco(&[], "para cada")?;
                if precisa_fim {
                    self.pular_linhas();
                    self.esperar_fim("para cada")?;
                }
                ComandoTipo::ParaCada(item, lista, corpo)
            }
            "magia" => {
                self.avancar();
                let nome = self.esperar_nome()?;
                let mut parametros = Vec::new();
                if self.eh_simbolo("(") {
                    self.avancar();
                    loop {
                        self.pular_linhas();
                        if self.eh_simbolo(")") {
                            self.avancar();
                            break;
                        }
                        parametros.push(self.esperar_nome()?);
                        self.pular_linhas();
                        if self.eh_simbolo(",") {
                            self.avancar();
                        } else if self.eh_simbolo(")") {
                            self.avancar();
                            break;
                        } else {
                            return Err(ErroUm::novo(
                                self.linha(),
                                "separa os ingredientes da magia com virgula",
                            ));
                        }
                    }
                }
                // Dois-pontos opcional depois dos parâmetros (ou do nome),
                // como no repete: magia dobro(x): devolver (x * 2) fim
                if self.eh_simbolo(":") {
                    self.avancar();
                }
                let corpo = self.bloco_ate_fim(&[], "magia")?;
                self.pular_linhas();
                self.esperar_fim("magia")?;
                ComandoTipo::Magia(nome, parametros, corpo)
            }
            "devolver" | "retornar" => {
                self.avancar();
                if matches!(self.atual().token, Token::NovaLinha | Token::Fim)
                    || self.eh_fim()
                {
                    ComandoTipo::Devolver(None)
                } else {
                    ComandoTipo::Devolver(Some(self.expressao()?))
                }
            }
            "tentar" => {
                self.avancar();
                // Dois-pontos opcional, como na magia:
                // tentar: dar erro ("x") pegar "erro": mostrar (erro) fim
                if self.eh_simbolo(":") {
                    self.avancar();
                }
                let corpo = self.bloco_ate_fim(&["pegar"], "tentar")?;
                self.pular_linhas();
                if self.eh_pegar() {
                    self.avancar();
                } else if matches!(self.atual().token, Token::Fim) {
                    let mut e = ErroUm::novo(self.linha(), "o programa acabou no meio");
                    e.incompleto = true;
                    return Err(e.com_dica(
                        "assim: tentar... pegar \"erro\"... fim".to_string(),
                    ));
                } else {
                    return Err(ErroUm::novo(
                        self.linha(),
                        "eu esperava a palavra 'pegar' aqui",
                    )
.com_dica("forma esperada: tentar ... pegar \"erro\" ... fim".to_string()));
                }
                let nome_erro = if matches!(
                    self.atual().token,
                    Token::Texto(_) | Token::Nome(_)
                ) && !self.eh_fim()
                {
                    Some(self.esperar_nome()?)
                } else {
                    None
                };
                if self.eh_simbolo(":") {
                    self.avancar();
                }
                let socorro = self.bloco_ate_fim(&[], "tentar")?;
                self.pular_linhas();
                self.esperar_fim("tentar")?;
                ComandoTipo::Tentar(corpo, nome_erro, socorro)
            }
            "usar" | "importar" => {
                // Biblioteca: importar "discord" (usar/use sao formas antigas).
                // Extensao: importar + "estilo" / import + "style".
                self.avancar();
                let extensao = if self.eh_simbolo("+") {
                    self.avancar();
                    true
                } else {
                    false
                };
                let nome = self.esperar_nome()?;
                ComandoTipo::Usar(nome, extensao)
            }
            "dar" => {
                self.avancar();
                self.esperar_alguma(&["erro", "error"], "assim: dar erro (\"deu ruim\")")?;
                ComandoTipo::DarErro(self.expressao()?)
            }
            "falhar" => {
                self.avancar();
                ComandoTipo::DarErro(self.expressao()?)
            }
            "parar" => {
                self.avancar();
                ComandoTipo::Parar
            }
            "continuar" => {
                self.avancar();
                ComandoTipo::Continuar
            }
            _ => {
                // atalho: nome = valor
                if matches!(self.atual().token, Token::Nome(_)) && self.espiar_simbolo(1, "=") {
                    let nome = self.esperar_nome()?;
                    self.avancar(); // =
                    let valor = self.expressao()?;
                    ComandoTipo::CriarCaixinha(nome, valor)
                } else {
                    ComandoTipo::Expressao(self.expressao_com_nomes()?)
                }
            }
        };
        Ok(Comando { linha, tipo })
    }

    /// Valor de `mudar`: mudar "fofura" a "1000" produz o número 1000.
    /// Para atribuir um texto, utilizam-se parênteses: mudar "nome" para ("oi").
    fn valor_mudar(&mut self) -> Result<Expr, ErroUm> {
        let linha = self.linha();
        if let Token::Texto(s) = self.atual().token.clone() {
            self.avancar();
            if let Ok(n) = s.trim().replace(',', ".").parse::<f64>() {
                return Ok(Expr {
                    linha,
                    tipo: ExprTipo::Numero(n),
                });
            }
            return Ok(Expr {
                linha,
                tipo: ExprTipo::TextoPuro(s),
            });
        }
        self.expressao()
    }

    fn expressao(&mut self) -> Result<Expr, ErroUm> {
        self.expr_ou()
    }

    /// Expressao onde "palavra" entre aspas pode ser nome de caixinha:
    /// condicao do se/enquanto, lista do para cada/adicionar, comando solto.
    fn expressao_com_nomes(&mut self) -> Result<Expr, ErroUm> {
        let antes = self.aspas_sao_nome;
        self.aspas_sao_nome = true;
        let resultado = self.expressao();
        self.aspas_sao_nome = antes;
        resultado
    }

    fn expr_ou(&mut self) -> Result<Expr, ErroUm> {
        let mut esq = self.expr_e()?;
        while self.eh_alguma(&["ou", "or", "o"]) {
            let linha = self.linha();
            self.avancar();
            let dir = self.expr_e()?;
            esq = Expr {
                linha,
                tipo: ExprTipo::Binaria(Box::new(esq), "ou".into(), Box::new(dir)),
            };
        }
        Ok(esq)
    }

    fn expr_e(&mut self) -> Result<Expr, ErroUm> {
        let mut esq = self.expr_comparacao()?;
        while self.eh_alguma(&["e", "and", "y"]) {
            let linha = self.linha();
            self.avancar();
            let dir = self.expr_comparacao()?;
            esq = Expr {
                linha,
                tipo: ExprTipo::Binaria(Box::new(esq), "e".into(), Box::new(dir)),
            };
        }
        Ok(esq)
    }

    fn expr_comparacao(&mut self) -> Result<Expr, ErroUm> {
        let esq = self.expr_soma()?;
        let linha = self.linha();
        let op = if self.eh_simbolo("==") {
            Some("==")
        } else if self.eh_simbolo("!=") {
            Some("!=")
        } else if self.eh_simbolo("<=") {
            Some("<=")
        } else if self.eh_simbolo(">=") {
            Some(">=")
        } else if self.eh_simbolo("<") {
            Some("<")
        } else if self.eh_simbolo(">") {
            Some(">")
        } else if self.eh_alguma(&["eh", "e", "is", "es"])
            && (self.espiar_alguma(1, &["igual", "equal"])
                || (self.espiar_alguma(1, &["nao", "not", "no"])
                    && self.espiar_alguma(2, &["igual", "equal"]))
                || self.espiar_alguma(
                    1,
                    &["maior", "menor", "greater", "less", "smaller", "mayor", "diferente", "different"],
                ))
        {
            // eh igual a / is equal to / es igual a / is not equal to /
            // is greater than / es mayor que / is different from
            self.avancar(); // eh/is/es
            let negado = if self.eh_alguma(&["nao", "not", "no"]) {
                self.avancar();
                true
            } else {
                false
            };
            if self.eh_alguma(&["igual", "equal"]) {
                self.avancar();
                if self.eh_alguma(&["a", "to"]) {
                    self.avancar();
                }
                Some(if negado { "!=" } else { "==" })
            } else {
                self.comparacao_palavra()
            }
        } else if self.eh_alguma(&["for", "seja"])
            && self.espiar_alguma(
                1,
                &["maior", "menor", "igual", "diferente", "greater", "less"],
            )
        {
            // se o brilho for maior que 10 / for igual a 42
            self.avancar(); // for / seja
            if self.eh_alguma(&["igual", "equal"]) {
                self.avancar();
                if self.eh_alguma(&["a", "to"]) {
                    self.avancar();
                }
                Some("==")
            } else {
                self.comparacao_palavra()
            }
        } else if self.eh_alguma(&["igual", "equal", "equals"]) {
            self.avancar();
            if self.eh_alguma(&["a", "to"]) {
                self.avancar();
            }
            Some("==")
        } else if self.eh_alguma(&[
            "maior", "menor", "greater", "less", "smaller", "mayor", "diferente", "different",
        ]) {
            self.comparacao_palavra()
        } else {
            None
        };
        match op {
            Some(op) => {
                if ["==", "!=", "<=", ">=", "<", ">"].contains(&op)
                    && matches!(&self.atual().token, Token::Simbolo(s) if s == op)
                {
                    self.avancar();
                }
                let dir = self.expr_soma()?;
                // Alemao e holandes colocam o verbo no fim da frase:
                // wenn die fofura groesser als 10 ist, zeige ...
                // traduzido: se a fofura maior que 10 eh, mostra ...
                if self.eh_alguma(&["eh", "is", "es"])
                    && (self.espiar_simbolo(1, ",")
                        || self.espiar_simbolo(1, ":")
                        || self.espiar_alguma(1, &["entao", "then", "entonces"])
                        || matches!(self.espiar(1).token, Token::NovaLinha | Token::Fim))
                {
                    self.avancar();
                }
                Ok(Expr {
                    linha,
                    tipo: ExprTipo::Binaria(Box::new(esq), op.into(), Box::new(dir)),
                })
            }
            None => Ok(esq),
        }
    }

    /// maior que / greater than / mayor que / menor ou igual a /
    /// less or equal to / menor o igual a / diferente de / different from
    fn comparacao_palavra(&mut self) -> Option<&'static str> {
        if self.eh_alguma(&["maior", "greater", "mayor"]) {
            self.avancar();
            if self.eh_alguma(&["ou", "or", "o"]) {
                self.avancar();
                if self.eh_alguma(&["igual", "equal"]) {
                    self.avancar();
                }
                if self.eh_alguma(&["a", "que", "to", "than"]) {
                    self.avancar();
                }
                Some(">=")
            } else {
                if self.eh_alguma(&["que", "than"]) {
                    self.avancar();
                }
                Some(">")
            }
        } else if self.eh_alguma(&["menor", "less", "smaller"]) {
            self.avancar();
            if self.eh_alguma(&["ou", "or", "o"]) {
                self.avancar();
                if self.eh_alguma(&["igual", "equal"]) {
                    self.avancar();
                }
                if self.eh_alguma(&["a", "que", "to", "than"]) {
                    self.avancar();
                }
                Some("<=")
            } else {
                if self.eh_alguma(&["que", "than"]) {
                    self.avancar();
                }
                Some("<")
            }
        } else if self.eh_alguma(&["diferente", "different"]) {
            self.avancar();
            if self.eh_alguma(&["de", "from"]) {
                self.avancar();
            }
            Some("!=")
        } else {
            None
        }
    }

    fn expr_soma(&mut self) -> Result<Expr, ErroUm> {
        let mut esq = self.expr_termo()?;
        loop {
            let linha = self.linha();
            // (campo) - de (fichinha)  /  (campo) de (fichinha)
            let acesso = (self.eh_simbolo("-") && self.espiar_alguma(1, &["de", "from"]))
                || self.eh_alguma(&["de", "from"]);
            if acesso {
                if let Some(campo) = nome_do_acesso(&esq) {
                    if self.eh_simbolo("-") {
                        self.avancar();
                    }
                    self.avancar(); // de / from
                    let objeto = self.expr_posfixo()?;
                    esq = Expr {
                        linha,
                        tipo: ExprTipo::Acesso(campo, Box::new(objeto)),
                    };
                    continue;
                }
            }
            if self.eh_simbolo("+") || self.eh_simbolo("-") {
                let op = if self.eh_simbolo("+") { "+" } else { "-" };
                self.avancar();
                let dir = self.expr_termo()?;
                esq = Expr {
                    linha,
                    tipo: ExprTipo::Binaria(Box::new(esq), op.into(), Box::new(dir)),
                };
            } else {
                break;
            }
        }
        Ok(esq)
    }

    fn expr_termo(&mut self) -> Result<Expr, ErroUm> {
        let mut esq = self.expr_unario()?;
        while self.eh_simbolo("*") || self.eh_simbolo("/") || self.eh_simbolo("%") {
            let linha = self.linha();
            let op = match &self.atual().token {
                Token::Simbolo(s) => s.clone(),
                _ => unreachable!(),
            };
            self.avancar();
            let dir = self.expr_unario()?;
            esq = Expr {
                linha,
                tipo: ExprTipo::Binaria(Box::new(esq), op, Box::new(dir)),
            };
        }
        Ok(esq)
    }

    fn expr_unario(&mut self) -> Result<Expr, ErroUm> {
        let linha = self.linha();
        if self.eh_simbolo("-") {
            self.avancar();
            let dentro = self.expr_unario()?;
            return Ok(Expr {
                linha,
                tipo: ExprTipo::Unaria("-".into(), Box::new(dentro)),
            });
        }
        // "nao" isolado é o valor falso; "nao <expressão>" é a negação.
        if self.eh_alguma(&["nao", "not", "no"])
            && (matches!(
                self.espiar(1).token,
                Token::Nome(_) | Token::Numero(_) | Token::Texto(_)
            ) || self.espiar_simbolo(1, "("))
            && !self.espiar_alguma(
                1,
                &["fim", "end", "fin", "senao", "else", "sino", "entao", "then", "entonces"],
            )
        {
            self.avancar();
            let dentro = self.expr_unario()?;
            return Ok(Expr {
                linha,
                tipo: ExprTipo::Unaria("nao".into(), Box::new(dentro)),
            });
        }
        self.expr_posfixo()
    }

    fn expr_posfixo(&mut self) -> Result<Expr, ErroUm> {
        let mut expr = self.primario()?;
        loop {
            let linha = self.linha();
            if self.eh_simbolo("[") {
                self.avancar();
                let indice = self.expressao()?;
                self.esperar_simbolo("]")?;
                expr = Expr {
                    linha,
                    tipo: ExprTipo::Indice(Box::new(expr), Box::new(indice)),
                };
            } else if self.eh_simbolo(".") {
                self.avancar();
                let campo = self.esperar_nome()?;
                expr = Expr {
                    linha,
                    tipo: ExprTipo::Acesso(campo, Box::new(expr)),
                };
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn primario(&mut self) -> Result<Expr, ErroUm> {
        let linha = self.linha();
        match self.atual().token.clone() {
            Token::Numero(n) => {
                self.avancar();
                Ok(Expr {
                    linha,
                    tipo: ExprTipo::Numero(n),
                })
            }
            Token::Texto(s) => {
                self.avancar();
                Ok(Expr {
                    linha,
                    tipo: if self.aspas_sao_nome {
                        ExprTipo::NomeOuTexto(s)
                    } else {
                        ExprTipo::TextoPuro(s)
                    },
                })
            }
            Token::Nome(nome) => {
                let n = norm(&nome);
                match n.as_str() {
                    "sim" | "verdadeiro" | "true" | "yes" | "si" | "verdadero" => {
                        self.avancar();
                        Ok(Expr {
                            linha,
                            tipo: ExprTipo::LiteralOuVar(nome, Some(true)),
                        })
                    }
                    "nao" | "falso" | "false" | "no" => {
                        self.avancar();
                        Ok(Expr {
                            linha,
                            tipo: ExprTipo::LiteralOuVar(nome, Some(false)),
                        })
                    }
                    "nada" | "nenhum" | "null" | "nothing" | "none" | "ninguno" | "ningun" => {
                        self.avancar();
                        Ok(Expr {
                            linha,
                            tipo: ExprTipo::LiteralOuVar(nome, None),
                        })
                    }
                    _ => {
                        self.avancar();
                        if self.eh_simbolo("(") {
                            self.avancar();
                            // dentro dos ingredientes, aspas sao texto
                            let antes = self.aspas_sao_nome;
                            self.aspas_sao_nome = false;
                            let mut args = Vec::new();
                            loop {
                                self.pular_linhas();
                                if self.eh_simbolo(")") {
                                    self.avancar();
                                    break;
                                }
                                args.push(self.expressao()?);
                                self.pular_linhas();
                                if self.eh_simbolo(",") {
                                    self.avancar();
                                } else if self.eh_simbolo(")") {
                                    self.avancar();
                                    break;
                                } else {
                                    return Err(ErroUm::novo(
                                        self.linha(),
                                        "separa os ingredientes com virgula",
                                    ));
                                }
                            }
                            self.aspas_sao_nome = antes;
                            Ok(Expr {
                                linha,
                                tipo: ExprTipo::Chamada(nome, args),
                            })
                        } else {
                            Ok(Expr {
                                linha,
                                tipo: ExprTipo::Var(nome),
                            })
                        }
                    }
                }
            }
            Token::Simbolo(ref s) if s == "(" => {
                self.avancar();
                // ("texto") com parênteses é texto puro, garantido
                if let Token::Texto(texto) = self.atual().token.clone() {
                    if self.espiar_simbolo(1, ")") {
                        self.avancar();
                        self.avancar();
                        return Ok(Expr {
                            linha,
                            tipo: ExprTipo::TextoPuro(texto),
                        });
                    }
                }
                let antes = self.aspas_sao_nome;
                self.aspas_sao_nome = false;
                let dentro = self.expressao()?;
                self.aspas_sao_nome = antes;
                self.esperar_simbolo(")")?;
                Ok(dentro)
            }
            Token::Simbolo(ref s) if s == "[" => {
                self.avancar();
                let mut itens = Vec::new();
                loop {
                    self.pular_linhas();
                    if self.eh_simbolo("]") {
                        self.avancar();
                        break;
                    }
                    itens.push(self.expressao()?);
                    self.pular_linhas();
                    if self.eh_simbolo(",") {
                        self.avancar();
                    } else if self.eh_simbolo("]") {
                        self.avancar();
                        break;
                    } else {
                        return Err(ErroUm::novo(
                            self.linha(),
                            "separa os itens da lista com virgula",
                        ));
                    }
                }
                Ok(Expr {
                    linha,
                    tipo: ExprTipo::Lista(itens),
                })
            }
            Token::Simbolo(ref s) if s == "{" => {
                self.avancar();
                let mut campos = Vec::new();
                loop {
                    self.pular_linhas();
                    if self.eh_simbolo("}") {
                        self.avancar();
                        break;
                    }
                    let chave = self.esperar_nome()?;
                    self.esperar_simbolo(":")?;
                    let valor = self.expressao()?;
                    campos.push((chave, valor));
                    self.pular_linhas();
                    if self.eh_simbolo(",") {
                        self.avancar();
                    } else if self.eh_simbolo("}") {
                        self.avancar();
                        break;
                    } else {
                        return Err(ErroUm::novo(
                            self.linha(),
                            "separa os campos do mapa com virgula",
                        ));
                    }
                }
                Ok(Expr {
                    linha,
                    tipo: ExprTipo::Mapa(campos),
                })
            }
            Token::Fim => {
                let mut e = ErroUm::novo(linha, "o programa acabou no meio");
                e.incompleto = true;
                Err(e)
            }
            _ => Err(ErroUm::novo(
                linha,
                "trecho não reconhecido",
            )
.com_dica("verifique a linha: nomes entre aspas e valores entre parênteses")),
        }
    }
}

fn nome_do_acesso(expr: &Expr) -> Option<String> {
    match &expr.tipo {
        ExprTipo::Var(n) => Some(n.clone()),
        ExprTipo::NomeOuTexto(n) => Some(n.clone()),
        ExprTipo::TextoPuro(n) => Some(n.clone()),
        _ => None,
    }
}

fn analisar(fonte: &str) -> Result<Vec<Comando>, ErroUm> {
    let toks = lex(fonte)?;
    let mut parser = Parser { toks, pos: 0, aspas_sao_nome: false };
    parser.programa()
}

// ---------------------------------------------------------------- UniSpeakEngine
//
// Extensao oficial `importar + "unispeak"`: o programa passa a entender
// palavras-chave de outras linguas (frances, alemao, italiano e holandes
// no mapa atual), traduzindo por contexto para o portugues canonico da UM
// antes da analise sintatica. O mapa vive em `unispeak.json`, na raiz do
// repositorio, e e embutido no executavel com include_str!; lingua nova
// significa acrescentar uma entrada nesse arquivo.
//
// Regras de contexto:
// - nomes e textos entre aspas nunca sao traduzidos;
// - comentarios nao sao traduzidos (exceto `-- mostrar` e equivalentes);
// - palavra depois de ponto (campo de fichinha) nao e traduzida;
// - palavra seguida de `=` ou `:` e nome de caixinha ou chave de mapa;
// - palavra depois de chamada/appellee/genannt/chiamata/genaamd e nome;
// - artigos so sao traduzidos quando acompanham um nome ou texto;
// - a lingua predominante e detectada pela contagem de palavras-chave,
//   o que resolve ambiguidades entre linguas, como `si` (frances: se;
//   italiano: sim, fora do inicio do comando).
// Sem importar a extensao, palavra estrangeira continua sendo erro normal.
// A unica excecao e a linha de importacao, reconhecida nas linguas do
// mapa: importer/importieren/importare/importeer + "unispeak".

const UNISPEAK_JSON: &str = include_str!("../unispeak.json");

const BOOTSTRAP_UNISPEAK: &[&str] = &[
    "importar",
    "import",
    "importer",
    "importieren",
    "importare",
    "importeer",
];

struct LinguaUniSpeak {
    chave: String,
    codigo: String,
    nome: String,
    palavras: HashMap<String, String>,
    frases: HashMap<String, String>,
}

struct MapaUniSpeak {
    versao: String,
    linguas: Vec<LinguaUniSpeak>,
}

fn campos_do_mapa(valor: &Valor) -> Vec<(String, Valor)> {
    match valor {
        Valor::Objeto(o) => o
            .borrow()
            .campos
            .iter()
            .map(|(k, c)| (k.clone(), c.borrow().clone()))
            .collect(),
        _ => Vec::new(),
    }
}

fn texto_do_campo(campos: &[(String, Valor)], chave: &str) -> String {
    campos
        .iter()
        .find(|(k, _)| k == chave)
        .and_then(|(_, v)| match v {
            Valor::Texto(t) => Some(t.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

fn mapa_de_textos(valor: Option<&Valor>) -> HashMap<String, String> {
    let mut mapa = HashMap::new();
    if let Some(valor) = valor {
        for (chave, item) in campos_do_mapa(valor) {
            if let Valor::Texto(canonico) = item {
                mapa.insert(norm_unispeak(&chave), canonico);
            }
        }
    }
    mapa
}

/// Le o mapa embutido de unispeak.json com o analisador JSON da propria UM.
fn carregar_unispeak() -> MapaUniSpeak {
    let vazio = MapaUniSpeak {
        versao: "0.0.0".to_string(),
        linguas: Vec::new(),
    };
    let Ok(valor) = json_para_valor(UNISPEAK_JSON) else {
        return vazio;
    };
    let campos = campos_do_mapa(&valor);
    let versao = texto_do_campo(&campos, "versao");
    let mut linguas = Vec::new();
    if let Some((_, linguas_valor)) = campos.iter().find(|(k, _)| k == "linguas") {
        for (chave, lingua_valor) in campos_do_mapa(linguas_valor) {
            let campos_lingua = campos_do_mapa(&lingua_valor);
            let palavras = mapa_de_textos(
                campos_lingua
                    .iter()
                    .find(|(k, _)| k == "palavras")
                    .map(|(_, v)| v),
            );
            let frases = mapa_de_textos(
                campos_lingua
                    .iter()
                    .find(|(k, _)| k == "frases")
                    .map(|(_, v)| v),
            );
            linguas.push(LinguaUniSpeak {
                chave,
                codigo: texto_do_campo(&campos_lingua, "codigo"),
                nome: texto_do_campo(&campos_lingua, "nome"),
                palavras,
                frases,
            });
        }
    }
    MapaUniSpeak {
        versao: if versao.is_empty() {
            "0.0.0".to_string()
        } else {
            versao
        },
        linguas,
    }
}

/// Normalizacao do UniSpeak: minusculas, sem acentos, ß vira ss, œ vira oe.
fn norm_unispeak(s: &str) -> String {
    let mut saida = String::new();
    for c in s.chars() {
        match c {
            'ß' | 'ẞ' => saida.push_str("ss"),
            'œ' | 'Œ' => saida.push_str("oe"),
            'æ' | 'Æ' => saida.push_str("ae"),
            '\'' | '\u{2019}' => saida.push(' '),
            outro => {
                let base = match outro {
                    'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
                    'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
                    'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
                    'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ø' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
                    'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
                    'ç' | 'Ç' => 'c',
                    'ñ' | 'Ñ' => 'n',
                    'ÿ' | 'ý' => 'y',
                    outro => outro.to_ascii_lowercase(),
                };
                saida.push(base);
            }
        }
    }
    saida.trim().to_string()
}

#[derive(Clone, Debug)]
enum ParteUniSpeak {
    Palavra(String),
    Texto(String),
    Outro(String),
}

/// Separa o comentario do codigo de uma linha, sem tocar em textos.
/// `-- palavra` so e codigo quando a palavra e um comando de mostrar
/// (na lingua do programa ou em portugues); nos demais casos, e comentario.
fn separar_comentario_unispeak(linha: &str, mapa: &MapaUniSpeak) -> (String, String) {
    let aparada = linha.trim_start();
    if aparada.starts_with("--") {
        let resto = aparada[2..].trim_start();
        let primeira: String = resto
            .chars()
            .take_while(|c| c.is_alphabetic() || *c == '_')
            .collect();
        let chave = norm_unispeak(&primeira);
        let eh_comando = COMANDOS.contains(&chave.as_str())
            || mapa.linguas.iter().any(|lingua| {
                matches!(
                    lingua.palavras.get(&chave).map(|v| v.as_str()),
                    Some("mostrar") | Some("mostra")
                )
            });
        if !eh_comando {
            return (String::new(), linha.to_string());
        }
        return (linha.to_string(), String::new());
    }
    let chars: Vec<char> = linha.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' || c == '\u{00ab}' {
            let fecha = if c == '\u{00ab}' { '\u{00bb}' } else { c };
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' {
                    i += 2;
                    continue;
                }
                if chars[i] == fecha {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if c == '#' {
            let corte: usize = chars[..i].iter().map(|c| c.len_utf8()).sum();
            return (linha[..corte].to_string(), linha[corte..].to_string());
        }
        i += 1;
    }
    (linha.to_string(), String::new())
}

fn tokenizar_unispeak(codigo: &str) -> Vec<ParteUniSpeak> {
    let chars: Vec<char> = codigo.chars().collect();
    let mut partes = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' || c == '\u{00ab}' {
            let fecha = if c == '\u{00ab}' { '\u{00bb}' } else { c };
            let inicio = i;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 2;
                    continue;
                }
                if chars[i] == fecha {
                    i += 1;
                    break;
                }
                i += 1;
            }
            partes.push(ParteUniSpeak::Texto(
                chars[inicio..i].iter().collect(),
            ));
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let inicio = i;
            while i < chars.len()
                && (chars[i].is_alphanumeric()
                    || chars[i] == '_'
                    || ((chars[i] == '\'' || chars[i] == '\u{2019}')
                        && i + 1 < chars.len()
                        && chars[i + 1].is_alphabetic()))
            {
                i += 1;
            }
            partes.push(ParteUniSpeak::Palavra(
                chars[inicio..i].iter().collect(),
            ));
            continue;
        }
        partes.push(ParteUniSpeak::Outro(c.to_string()));
        i += 1;
    }
    partes
}

fn eh_significativa(parte: &ParteUniSpeak) -> bool {
    match parte {
        ParteUniSpeak::Palavra(_) | ParteUniSpeak::Texto(_) => true,
        ParteUniSpeak::Outro(s) => !s.trim().is_empty(),
    }
}

fn palavra_da_parte(parte: &ParteUniSpeak) -> Option<&str> {
    match parte {
        ParteUniSpeak::Palavra(p) => Some(p),
        _ => None,
    }
}

fn conteudo_do_texto(parte: &ParteUniSpeak) -> Option<String> {
    match parte {
        ParteUniSpeak::Texto(t) => {
            let mut chars = t.chars();
            let _ = chars.next();
            let mut conteudo: String = chars.collect();
            if conteudo.ends_with('"')
                || conteudo.ends_with('\'')
                || conteudo.ends_with('\u{00bb}')
            {
                conteudo.pop();
            }
            Some(conteudo)
        }
        _ => None,
    }
}

/// A linha de importacao da extensao, em qualquer lingua do mapa:
/// importar/importer/importieren/importare/importeer + "unispeak".
fn tem_bootstrap_unispeak(fonte: &str) -> bool {
    let mapa = carregar_unispeak();
    for linha in fonte.lines() {
        let (codigo, _) = separar_comentario_unispeak(linha, &mapa);
        let partes = tokenizar_unispeak(&codigo);
        let significativas: Vec<&ParteUniSpeak> =
            partes.iter().filter(|p| eh_significativa(p)).collect();
        for janela in significativas.windows(3) {
            let palavra_ok = palavra_da_parte(janela[0])
                .map(|p| BOOTSTRAP_UNISPEAK.contains(&norm_unispeak(p).as_str()))
                .unwrap_or(false);
            let mais_ok =
                matches!(janela[1], ParteUniSpeak::Outro(s) if s == "+");
            let nome_ok = conteudo_do_texto(janela[2])
                .map(|t| norm_unispeak(&t) == "unispeak")
                .unwrap_or(false);
            if palavra_ok && mais_ok && nome_ok {
                return true;
            }
        }
    }
    false
}

fn pontos_unispeak(fonte: &str) -> usize {
    let mapa = carregar_unispeak();
    let codigos: Vec<Vec<ParteUniSpeak>> = fonte
        .split('\n')
        .map(|linha| {
            let (codigo, _) = separar_comentario_unispeak(linha, &mapa);
            tokenizar_unispeak(&codigo)
        })
        .collect();
    mapa.linguas
        .iter()
        .map(|lingua| {
            codigos
                .iter()
                .flat_map(|partes| partes.iter())
                .filter_map(|parte| palavra_da_parte(parte).map(norm_unispeak))
                .filter(|palavra| {
                    lingua
                        .palavras
                        .get(palavra)
                        .map(|canonico| canonico != palavra)
                        .unwrap_or(false)
                })
                .count()
        })
        .max()
        .unwrap_or(0)
}

fn detectar_lingua_unispeak(
    linhas: &[Vec<ParteUniSpeak>],
    mapa: &MapaUniSpeak,
) -> Option<usize> {
    let mut melhor: Option<(usize, usize)> = None;
    for (indice, lingua) in mapa.linguas.iter().enumerate() {
        let mut pontos = 0usize;
        for partes in linhas {
            let palavras: Vec<String> = partes
                .iter()
                .filter_map(|p| palavra_da_parte(p).map(norm_unispeak))
                .collect();
            for (posicao, palavra) in palavras.iter().enumerate() {
                if let Some(canonico) = lingua.palavras.get(palavra) {
                    if canonico != palavra {
                        pontos += 1;
                    }
                }
                for tamanho in 2..=4 {
                    if posicao + tamanho <= palavras.len() {
                        let frase = palavras[posicao..posicao + tamanho].join(" ");
                        if lingua.frases.contains_key(&frase) {
                            pontos += 3;
                        }
                    }
                }
            }
        }
        if pontos > 0 && melhor.map(|(_, p)| pontos > p).unwrap_or(true) {
            melhor = Some((indice, pontos));
        }
    }
    melhor.map(|(indice, _)| indice)
}

fn traduzir_linha_unispeak(
    partes: &[ParteUniSpeak],
    lingua: Option<&LinguaUniSpeak>,
) -> String {
    let significativas: Vec<usize> = partes
        .iter()
        .enumerate()
        .filter(|(_, p)| eh_significativa(p))
        .map(|(i, _)| i)
        .collect();
    let posicao_significativa = |indice: usize| {
        significativas
            .iter()
            .position(|i| *i == indice)
            .unwrap_or(usize::MAX)
    };
    let mut saida = String::new();
    let mut i = 0usize;
    while i < partes.len() {
        let ParteUniSpeak::Palavra(palavra) = &partes[i] else {
            match &partes[i] {
                ParteUniSpeak::Texto(t) => saida.push_str(t),
                ParteUniSpeak::Outro(s) => saida.push_str(s),
                ParteUniSpeak::Palavra(_) => unreachable!(),
            }
            i += 1;
            continue;
        };
        let chave = norm_unispeak(palavra);
        let pos = posicao_significativa(i);
        let anterior = if pos > 0 {
            Some(&partes[significativas[pos - 1]])
        } else {
            None
        };
        let seguinte = significativas.get(pos + 1).map(|j| &partes[*j]);
        let depois_do_seguinte = significativas.get(pos + 2).map(|j| &partes[*j]);

        // Linha de importacao: sempre vira importar + "unispeak".
        if BOOTSTRAP_UNISPEAK.contains(&chave.as_str())
            && matches!(seguinte, Some(ParteUniSpeak::Outro(s)) if s == "+")
            && depois_do_seguinte
                .and_then(conteudo_do_texto)
                .map(|t| norm_unispeak(&t) == "unispeak")
                .unwrap_or(false)
        {
            saida.push_str("importar");
            i += 1;
            continue;
        }

        let Some(lingua) = lingua else {
            saida.push_str(palavra);
            i += 1;
            continue;
        };

        // Contextos em que a palavra e nome, e nao palavra-chave.
        let depois_de_ponto =
            matches!(anterior, Some(ParteUniSpeak::Outro(s)) if s == ".");
        let antes_de_igual_ou_dois_pontos =
            matches!(seguinte, Some(ParteUniSpeak::Outro(s)) if s == "=")
                || (matches!(seguinte, Some(ParteUniSpeak::Outro(s)) if s == ":")
                    && matches!(anterior, Some(ParteUniSpeak::Outro(s)) if s == "{" || s == ","));
        let depois_de_chamada = anterior
            .and_then(palavra_da_parte)
            .map(|p| {
                let anterior_chave = norm_unispeak(p);
                anterior_chave == "chamada"
                    || lingua
                        .palavras
                        .get(&anterior_chave)
                        .map(|v| v == "chamada")
                        .unwrap_or(false)
            })
            .unwrap_or(false);
        // Nome igual a uma palavra-chave, depois de artigo, e nome:
        // montre le montre (a caixinha chamada "montre").
        let depois_de_artigo = anterior
            .and_then(palavra_da_parte)
            .map(|p| {
                lingua
                    .palavras
                    .get(&norm_unispeak(p))
                    .map(|v| matches!(v.as_str(), "a" | "o" | "um" | "uma" | "os" | "as"))
                    .unwrap_or(false)
            })
            .unwrap_or(false);
        let eh_verbo = lingua
            .palavras
            .get(&chave)
            .map(|v| {
                matches!(
                    v.as_str(),
                    "mostra" | "mostrar" | "muda" | "cria" | "pergunta" | "guarda"
                        | "apaga" | "aumenta" | "diminui" | "adiciona" | "repete"
                )
            })
            .unwrap_or(false);
        if depois_de_ponto
            || antes_de_igual_ou_dois_pontos
            || depois_de_chamada
            || (depois_de_artigo && eh_verbo)
        {
            saida.push_str(palavra);
            i += 1;
            continue;
        }

        // Frases primeiro, da mais longa para a mais curta.
        let mut traduziu_frase = false;
        for tamanho in (2..=4).rev() {
            let mut indices = vec![i];
            let mut j = i;
            while indices.len() < tamanho {
                // Proxima palavra separada somente por espacos.
                let mut k = j + 1;
                let mut so_espacos = true;
                while k < partes.len() {
                    match &partes[k] {
                        ParteUniSpeak::Outro(s) if s.trim().is_empty() => k += 1,
                        ParteUniSpeak::Palavra(_) => break,
                        _ => {
                            so_espacos = false;
                            break;
                        }
                    }
                }
                if !so_espacos || k >= partes.len() {
                    break;
                }
                indices.push(k);
                j = k;
            }
            if indices.len() != tamanho {
                continue;
            }
            let frase = indices
                .iter()
                .map(|indice| {
                    norm_unispeak(palavra_da_parte(&partes[*indice]).unwrap_or(""))
                })
                .collect::<Vec<_>>()
                .join(" ");
            if let Some(canonico) = lingua.frases.get(&frase) {
                saida.push_str(canonico);
                i = indices[tamanho - 1] + 1;
                traduziu_frase = true;
                break;
            }
        }
        if traduziu_frase {
            continue;
        }

        // si: frances e "se"; italiano e "sim", exceto no inicio do comando.
        if chave == "si" && lingua.palavras.contains_key("si") {
            let no_inicio = pos == 0
                || matches!(anterior, Some(ParteUniSpeak::Outro(s)) if s == "," || s == ":");
            if lingua.codigo == "it" && !no_inicio {
                saida.push_str("sim");
            } else {
                saida.push_str("se");
            }
            i += 1;
            continue;
        }

        match lingua.palavras.get(&chave) {
            Some(canonico) => {
                let eh_artigo = matches!(
                    canonico.as_str(),
                    "a" | "o" | "um" | "uma" | "os" | "as"
                );
                let acompanha_nome = matches!(
                    seguinte,
                    Some(ParteUniSpeak::Palavra(_)) | Some(ParteUniSpeak::Texto(_))
                );
                if eh_artigo && !acompanha_nome {
                    saida.push_str(palavra);
                } else {
                    saida.push_str(canonico);
                }
            }
            None => saida.push_str(palavra),
        }
        i += 1;
    }
    saida
}

/// Traduz um programa de uma lingua do mapa para o portugues canonico da
/// UM, preservando linhas, textos, nomes entre aspas e comentarios.
pub fn traduzir_unispeak(fonte: &str) -> String {
    let mapa = carregar_unispeak();
    let mut codigos: Vec<Vec<ParteUniSpeak>> = Vec::new();
    let mut comentarios: Vec<String> = Vec::new();
    for linha in fonte.split('\n') {
        let (codigo, comentario) = separar_comentario_unispeak(linha, &mapa);
        codigos.push(tokenizar_unispeak(&codigo));
        comentarios.push(comentario);
    }
    let lingua = detectar_lingua_unispeak(&codigos, &mapa)
        .map(|indice| &mapa.linguas[indice]);
    codigos
        .iter()
        .zip(comentarios.iter())
        .map(|(partes, comentario)| {
            let mut linha = traduzir_linha_unispeak(partes, lingua);
            linha.push_str(comentario);
            linha
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Prepara a fonte para analise: com a extensao importada (ou ja ativa no
/// terminal interativo), traduz; sem importar, nao traduz nada.
fn preparar_fonte_unispeak(fonte: &str, ja_ativo: bool) -> (String, bool) {
    if ja_ativo || tem_bootstrap_unispeak(fonte) {
        (traduzir_unispeak(fonte), true)
    } else {
        (fonte.to_string(), false)
    }
}

pub fn unispeak_versao_mapa() -> String {
    carregar_unispeak().versao
}

pub fn unispeak_linguas_disponiveis() -> Vec<String> {
    carregar_unispeak()
        .linguas
        .iter()
        .map(|lingua| format!("{} - {} ({})", lingua.codigo, lingua.nome, lingua.chave))
        .collect()
}


// ---------------------------------------------------------------- interpretador

enum Fluxo {
    Normal,
    Devolver(Valor),
    Parar,
    Continuar,
}

struct Magia {
    parametros: Vec<String>,
    corpo: Vec<Comando>,
}

pub struct Interpretador {
    escopos: Vec<HashMap<String, Celula>>,
    magias: HashMap<String, Magia>,
    pub saida: Vec<String>,
    ecoar: bool,
    respostas: VecDeque<String>,
    argumentos: Vec<String>,
    pasta_base: PathBuf,
    bibliotecas_carregadas: HashSet<String>,
    extensoes_carregadas: HashSet<String>,
    /// Pasta do usuario da UM (~/.um ou $UM_HOME); os testes podem trocar.
    pasta_usuario: Option<PathBuf>,
    profundidade: usize,
    /// Verdadeiro depois de importar + "unispeak" nesta sessao.
    unispeak_ativo: bool,
    semente: u64,
    pub ultima_expressao: Option<Valor>,
}

impl Interpretador {
    pub fn novo() -> Self {
        let semente = SystemTime::now()
.duration_since(UNIX_EPOCH)
.map(|d| d.as_nanos() as u64)
.unwrap_or(0x9e3779b97f4a7c15)
            | 1;
        Interpretador {
            escopos: vec![HashMap::new()],
            magias: HashMap::new(),
            saida: Vec::new(),
            ecoar: true,
            respostas: VecDeque::new(),
            argumentos: Vec::new(),
            pasta_base: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            bibliotecas_carregadas: HashSet::new(),
            extensoes_carregadas: HashSet::new(),
            pasta_usuario: None,
            profundidade: 0,
            unispeak_ativo: false,
            semente,
            ultima_expressao: None,
        }
    }

    fn celula(&self, nome: &str) -> Option<Celula> {
        for escopo in self.escopos.iter().rev() {
            if let Some(c) = escopo.get(nome) {
                return Some(c.clone());
            }
        }
        None
    }

    fn guardar(&mut self, nome: &str, valor: Valor) {
        if let Some(c) = self.celula(nome) {
            *c.borrow_mut() = valor;
        } else {
            let celula = Rc::new(RefCell::new(valor));
            self.escopos
.last_mut()
.unwrap()
.insert(nome.to_string(), celula);
        }
    }

    fn imprimir(&mut self, texto: String) {
        if self.ecoar {
            println!("{}", texto);
        }
        self.saida.push(texto);
    }

    pub fn executar_fonte(&mut self, fonte: &str) -> Result<(), Falha> {
        let (fonte_preparada, ativo) = preparar_fonte_unispeak(fonte, self.unispeak_ativo);
        self.unispeak_ativo = ativo;
        let resultado = analisar(&fonte_preparada)
            .map_err(Falha::Erro)
            .and_then(|comandos| self.executar_bloco(&comandos).map(|_| ()));
        match resultado {
            Ok(()) => Ok(()),
            Err(Falha::Erro(mut erro)) if !ativo && pontos_unispeak(fonte) >= 7 => {
                let dica = "se o programa estiver em outra lingua (frances, alemao, italiano ou holandes), importe a UniSpeakEngine na primeira linha: importar + \"unispeak\" (na lingua do programa: importer, importieren, importare ou importeer + \"unispeak\")";
                erro.dica = Some(match erro.dica {
                    Some(atual) => format!("{}. {}", atual, dica),
                    None => dica.to_string(),
                });
                Err(Falha::Erro(erro))
            }
            Err(falha) => Err(falha),
        }
    }

    fn executar_bloco(&mut self, comandos: &[Comando]) -> Resultado<Fluxo> {
        for comando in comandos {
            match self.executar(comando)? {
                Fluxo::Normal => {}
                outro => return Ok(outro),
            }
        }
        Ok(Fluxo::Normal)
    }

    fn executar(&mut self, comando: &Comando) -> Resultado<Fluxo> {
        let linha = comando.linha;
        match &comando.tipo {
            ComandoTipo::CriarCaixinha(nome, expr) => {
                let valor = self.avaliar(expr)?;
                self.guardar(nome, valor);
                Ok(Fluxo::Normal)
            }
            ComandoTipo::CriarFichinha(nome) => {
                let objeto = Valor::Objeto(Rc::new(RefCell::new(Objeto {
                    nome: Some(nome.clone()),
                    campos: Vec::new(),
                })));
                self.guardar(nome, objeto);
                Ok(Fluxo::Normal)
            }
            ComandoTipo::Mudar(nome, expr) => {
                let valor = self.avaliar(expr)?;
                match self.celula(nome) {
                    Some(c) => {
                        *c.borrow_mut() = valor;
                        Ok(Fluxo::Normal)
                    }
                    None => Err(Falha::Erro(
                        ErroUm::novo(
                            linha,
                            format!("a caixinha \"{}\" ainda não existe", nome),
                        )
.com_dica(format!(
                            "cria ela primeiro: a \"{}\" eh igual a (valor)",
                            nome
                        )),
                    )),
                }
            }
            ComandoTipo::MudarCampo(campo, ficha, expr) => {
                let valor = self.avaliar(expr)?;
                let objeto = self.pegar_objeto(ficha, linha)?;
                let mut obj = objeto.borrow_mut();
                if let Some((_, celula)) = obj.campos.iter().find(|(k, _)| k == campo) {
                    *celula.borrow_mut() = valor;
                } else {
                    obj.campos
.push((campo.clone(), Rc::new(RefCell::new(valor))));
                }
                Ok(Fluxo::Normal)
            }
            ComandoTipo::AdicionarLigado(campo, ficha) => {
                // Liga a MESMA caixinha dentro da fichinha (não é cópia!):
                // mudar a caixinha depois muda o que a fichinha enxerga.
                let celula = self.celula(campo).ok_or_else(|| {
                    Falha::Erro(
                        ErroUm::novo(
                            linha,
                            format!("a caixinha \"{}\" ainda não existe", campo),
                        )
.com_dica(format!(
                            "cria ela primeiro: a \"{}\" eh igual a (valor)",
                            campo
                        )),
                    )
                })?;
                let objeto = self.pegar_objeto(ficha, linha)?;
                let mut obj = objeto.borrow_mut();
                if let Some((_, existente)) =
                    obj.campos.iter_mut().find(|(k, _)| k == campo)
                {
                    *existente = celula;
                } else {
                    obj.campos.push((campo.clone(), celula));
                }
                Ok(Fluxo::Normal)
            }
            ComandoTipo::AdicionarNaLista(valor_expr, lista_expr) => {
                let valor = self.avaliar(valor_expr)?;
                let lista = self.avaliar(lista_expr)?;
                match lista {
                    Valor::Lista(l) => {
                        l.borrow_mut().push(valor);
                        Ok(Fluxo::Normal)
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!(
                            "a operação adicionar em aplica-se somente a listas; o valor informado é {}",
                            outro.tipo()
                        ),
                    )),
                }
            }
            ComandoTipo::Mostrar(expr) => {
                let valor = self.avaliar(expr)?;
                self.imprimir(mostrar_valor(&valor));
                Ok(Fluxo::Normal)
            }
            ComandoTipo::Se(ramos, senao) => {
                for (cond, corpo) in ramos {
                    if self.avaliar(cond)?.verdade() {
                        return self.executar_bloco(corpo);
                    }
                }
                if let Some(corpo) = senao {
                    return self.executar_bloco(corpo);
                }
                Ok(Fluxo::Normal)
            }
            ComandoTipo::Enquanto(cond, corpo) => {
                let mut voltas = 0u64;
                while self.avaliar(cond)?.verdade() {
                    voltas += 1;
                    if voltas > 10_000_000 {
                        return Err(Falha::Erro(
                            ErroUm::novo(linha, "o bloco enquanto excedeu o limite de iterações e foi interrompido").com_dica("verifique se algum valor é alterado no interior do enquanto; caso contrário, ele não terminará")));
                    }
                    match self.executar_bloco(corpo)? {
                        Fluxo::Normal | Fluxo::Continuar => {}
                        Fluxo::Parar => break,
                        devolver => return Ok(devolver),
                    }
                }
                Ok(Fluxo::Normal)
            }
            ComandoTipo::Repetir(vezes_expr, corpo) => {
                let vezes = self.avaliar(vezes_expr)?.numero().ok_or_else(|| {
                    Falha::erro(linha, "repetir requer um número de vezes")
                })?;
                let mut i = 0i64;
                while (i as f64) < vezes {
                    i += 1;
                    match self.executar_bloco(corpo)? {
                        Fluxo::Normal | Fluxo::Continuar => {}
                        Fluxo::Parar => break,
                        devolver => return Ok(devolver),
                    }
                }
                Ok(Fluxo::Normal)
            }
            ComandoTipo::ParaCada(item, lista_expr, corpo) => {
                let valor = self.avaliar(lista_expr)?;
                let itens: Vec<Valor> = match &valor {
                    Valor::Lista(l) => l.borrow().clone(),
                    Valor::Texto(t) => t
.chars()
.map(|c| Valor::Texto(c.to_string()))
.collect(),
                    Valor::Objeto(o) => o
.borrow()
.campos
.iter()
.map(|(k, _)| Valor::Texto(k.clone()))
.collect(),
                    outro => {
                        return Err(Falha::erro(
                            linha,
                            format!(
                                "para cada aplica-se a lista, texto ou mapa, e não a {}",
                                outro.tipo()
                            ),
                        ))
                    }
                };
                for valor_item in itens {
                    self.guardar(item, valor_item);
                    match self.executar_bloco(corpo)? {
                        Fluxo::Normal | Fluxo::Continuar => {}
                        Fluxo::Parar => break,
                        devolver => return Ok(devolver),
                    }
                }
                Ok(Fluxo::Normal)
            }
            ComandoTipo::Magia(nome, parametros, corpo) => {
                self.magias.insert(
                    norm(nome),
                    Magia {
                        parametros: parametros.clone(),
                        corpo: corpo.clone(),
                    },
                );
                Ok(Fluxo::Normal)
            }
            ComandoTipo::Devolver(expr) => {
                let valor = match expr {
                    Some(e) => self.avaliar(e)?,
                    None => Valor::Nada,
                };
                Ok(Fluxo::Devolver(valor))
            }
            ComandoTipo::Tentar(corpo, nome_erro, socorro) => {
                match self.executar_bloco(corpo) {
                    Ok(fluxo) => Ok(fluxo),
                    Err(falha) => {
                        if let Some(nome) = nome_erro {
                            let mensagem = match &falha {
                                Falha::Lancado(v, _) => mostrar_valor(v),
                                Falha::Erro(e) => e.mensagem.clone(),
                            };
                            self.guardar(nome, Valor::Texto(mensagem));
                        }
                        self.executar_bloco(socorro)
                    }
                }
            }
            ComandoTipo::Usar(nome, extensao) => {
                if *extensao {
                    self.carregar_extensao(nome, linha)?;
                } else {
                    self.carregar_biblioteca(nome, linha)?;
                }
                Ok(Fluxo::Normal)
            }
            ComandoTipo::Apagar(nome) => {
                let mut apagou = false;
                for escopo in self.escopos.iter_mut().rev() {
                    if escopo.remove(nome).is_some() {
                        apagou = true;
                        break;
                    }
                }
                if apagou {
                    Ok(Fluxo::Normal)
                } else {
                    Err(Falha::Erro(
                        ErroUm::novo(
                            linha,
                            format!("a caixinha \"{}\" ainda não existe, então não dá para apagar", nome),
                        )
                        .com_dica(format!(
                            "cria ela primeiro: cria uma caixinha chamada \"{}\" com o valor 0",
                            nome
                        )),
                    ))
                }
            }
            ComandoTipo::TirarDaLista(valor_expr, lista_expr) => {
                let valor = self.avaliar(valor_expr)?;
                let lista = self.avaliar(lista_expr)?;
                match lista {
                    Valor::Lista(l) => {
                        let mut itens = l.borrow_mut();
                        match itens
                            .iter()
                            .position(|item| valores_iguais(item, &valor, 0))
                        {
                            Some(posicao) => {
                                itens.remove(posicao);
                                Ok(Fluxo::Normal)
                            }
                            None => Err(Falha::Erro(
                                ErroUm::novo(
                                    linha,
                                    format!(
                                        "a lista não contém {}",
                                        mostrar_valor(&valor)
                                    ),
                                )
                                .com_dica(
                                    "confira o valor, ou coloca ele antes: adiciona (valor) na lista \"frutas\"",
                                ),
                            )),
                        }
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!(
                            "tira da lista aplica-se somente a listas; o valor informado é {}",
                            outro.tipo()
                        ),
                    )),
                }
            }
            ComandoTipo::DarErro(expr) => {
                let valor = self.avaliar(expr)?;
                Err(Falha::Lancado(valor, linha))
            }
            ComandoTipo::Parar => Ok(Fluxo::Parar),
            ComandoTipo::Continuar => Ok(Fluxo::Continuar),
            ComandoTipo::Expressao(expr) => {
                let valor = self.avaliar(expr)?;
                self.ultima_expressao = Some(valor);
                Ok(Fluxo::Normal)
            }
        }
    }

    fn pegar_objeto(
        &self,
        nome: &str,
        linha: usize,
    ) -> Resultado<Rc<RefCell<Objeto>>> {
        match self.celula(nome) {
            Some(c) => match &*c.borrow() {
                Valor::Objeto(o) => Ok(o.clone()),
                outro => Err(Falha::erro(
                    linha,
                    format!(
                        "\"{}\" é {}, e não fichinha nem mapa",
                        nome,
                        outro.tipo()
                    ),
                )),
            },
            None => Err(Falha::Erro(
                ErroUm::novo(linha, format!("a fichinha \"{}\" ainda não existe", nome))
.com_dica(format!("crie-a previamente com: a \"{}\" existe", nome)),
            )),
        }
    }

    fn avaliar(&mut self, expr: &Expr) -> Resultado<Valor> {
        let linha = expr.linha;
        match &expr.tipo {
            ExprTipo::LiteralOuVar(nome, valor) => match self.celula(nome) {
                Some(c) => Ok(c.borrow().clone()),
                None => Ok(match valor {
                    Some(b) => Valor::SimNao(*b),
                    None => Valor::Nada,
                }),
            },
            ExprTipo::Numero(n) => Ok(Valor::Numero(*n)),
            ExprTipo::TextoPuro(t) => Ok(Valor::Texto(t.clone())),
            ExprTipo::NomeOuTexto(nome) => match self.celula(nome) {
                Some(c) => Ok(c.borrow().clone()),
                None => Ok(Valor::Texto(nome.clone())),
            },
            ExprTipo::Var(nome) => match self.celula(nome) {
                Some(c) => Ok(c.borrow().clone()),
                None => Err(Falha::Erro(
                    ErroUm::novo(
                        linha,
                        format!("a caixinha \"{}\" ainda não existe", nome),
                    )
.com_dica(format!(
                        "cria ela primeiro: a \"{}\" eh igual a (valor)",
                        nome
                    )),
                )),
            },
            ExprTipo::Lista(itens) => {
                let mut valores = Vec::new();
                for item in itens {
                    valores.push(self.avaliar(item)?);
                }
                Ok(Valor::Lista(Rc::new(RefCell::new(valores))))
            }
            ExprTipo::Mapa(campos) => {
                let mut objeto = Objeto {
                    nome: None,
                    campos: Vec::new(),
                };
                for (chave, valor_expr) in campos {
                    let valor = self.avaliar(valor_expr)?;
                    objeto
.campos
.push((chave.clone(), Rc::new(RefCell::new(valor))));
                }
                Ok(Valor::Objeto(Rc::new(RefCell::new(objeto))))
            }
            ExprTipo::Acesso(campo, objeto_expr) => {
                let objeto = self.avaliar(objeto_expr)?;
                match objeto {
                    Valor::Objeto(o) => {
                        let o = o.borrow();
                        match o.campos.iter().find(|(k, _)| k == campo) {
                            Some((_, celula)) => Ok(celula.borrow().clone()),
                            None => Err(Falha::Erro(
                                ErroUm::novo(
                                    linha,
                                    format!(
                                        "a fichinha não contém \"{}\"",
                                        campo
                                    ),
                                )
.com_dica(format!(
                                    "coloca primeiro: adicionar a \"{}\" a \"fichinha\"",
                                    campo
                                )),
                            )),
                        }
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!(
                            "so fichinha e mapa tem coisas dentro, isso eh {}",
                            outro.tipo()
                        ),
                    )),
                }
            }
            ExprTipo::Indice(alvo_expr, indice_expr) => {
                let alvo = self.avaliar(alvo_expr)?;
                let indice = self.avaliar(indice_expr)?;
                match (&alvo, &indice) {
                    (Valor::Lista(l), _) => {
                        let pos = indice.numero().ok_or_else(|| {
                            Falha::erro(linha, "a posição na lista deve ser um número")
                        })? as i64;
                        let l = l.borrow();
                        // Na UM a primeira posicao eh 1, igual contando nos dedos.
                        if pos < 1 || pos as usize > l.len() {
                            return Err(Falha::Erro(
                                ErroUm::novo(
                                    linha,
                                    format!(
                                        "a lista não possui a posição {} (contém {} itens)",
                                        pos,
                                        l.len()
                                    ),
                                )
.com_dica("a primeira posição é 1"),
                            ));
                        }
                        Ok(l[(pos - 1) as usize].clone())
                    }
                    (Valor::Texto(t), _) => {
                        let pos = indice.numero().ok_or_else(|| {
                            Falha::erro(linha, "a posição no texto deve ser um número")
                        })? as i64;
                        let letras: Vec<char> = t.chars().collect();
                        if pos < 1 || pos as usize > letras.len() {
                            return Err(Falha::erro(
                                linha,
                                format!("o texto não possui a posição {}", pos),
                            ));
                        }
                        Ok(Valor::Texto(letras[(pos - 1) as usize].to_string()))
                    }
                    (Valor::Objeto(o), Valor::Texto(chave)) => {
                        let o = o.borrow();
                        match o.campos.iter().find(|(k, _)| k == chave) {
                            Some((_, celula)) => Ok(celula.borrow().clone()),
                            None => Ok(Valor::Nada),
                        }
                    }
                    _ => Err(Falha::erro(
                        linha,
                        format!("não é possível obter posição de {}", alvo.tipo()),
                    )),
                }
            }
            ExprTipo::Unaria(op, dentro) => {
                let valor = self.avaliar(dentro)?;
                match op.as_str() {
                    "-" => match valor.numero() {
                        Some(n) => Ok(Valor::Numero(-n)),
                        None => Err(Falha::erro(linha, "o sinal de menos aplica-se somente a números")),
                    },
                    "nao" => Ok(Valor::SimNao(!valor.verdade())),
                    _ => unreachable!(),
                }
            }
            ExprTipo::Binaria(esq, op, dir) => self.avaliar_binaria(esq, op, dir, linha),
            ExprTipo::Chamada(nome, args) => {
                let mut valores = Vec::new();
                for arg in args {
                    valores.push(self.avaliar(arg)?);
                }
                self.chamar(nome, valores, linha)
            }
        }
    }

    fn avaliar_binaria(
        &mut self,
        esq: &Expr,
        op: &str,
        dir: &Expr,
        linha: usize,
    ) -> Resultado<Valor> {
        // Avaliação de curto-circuito para e/ou.
        if op == "e" {
            let a = self.avaliar(esq)?;
            if !a.verdade() {
                return Ok(Valor::SimNao(false));
            }
            return Ok(Valor::SimNao(self.avaliar(dir)?.verdade()));
        }
        if op == "ou" {
            let a = self.avaliar(esq)?;
            if a.verdade() {
                return Ok(Valor::SimNao(true));
            }
            return Ok(Valor::SimNao(self.avaliar(dir)?.verdade()));
        }
        let a = self.avaliar(esq)?;
        let b = self.avaliar(dir)?;
        match op {
            "==" => Ok(Valor::SimNao(valores_iguais(&a, &b, 0))),
            "!=" => Ok(Valor::SimNao(!valores_iguais(&a, &b, 0))),
            "<" | ">" | "<=" | ">=" => {
                let ordem = match (a.numero(), b.numero()) {
                    (Some(x), Some(y)) => x.partial_cmp(&y),
                    _ => match (&a, &b) {
                        (Valor::Texto(x), Valor::Texto(y)) => Some(x.cmp(y)),
                        _ => None,
                    },
                };
                match ordem {
                    Some(o) => Ok(Valor::SimNao(match op {
                        "<" => o == std::cmp::Ordering::Less,
                        ">" => o == std::cmp::Ordering::Greater,
                        "<=" => o!= std::cmp::Ordering::Greater,
                        _ => o!= std::cmp::Ordering::Less,
                    })),
                    None => Err(Falha::erro(
                        linha,
                        format!("não é possível comparar {} com {}", a.tipo(), b.tipo()),
                    )),
                }
            }
            "+" => match (&a, &b) {
                (Valor::Texto(_), _) | (_, Valor::Texto(_)) => Ok(Valor::Texto(format!(
                    "{}{}",
                    mostrar_valor(&a),
                    mostrar_valor(&b)
                ))),
                (Valor::Lista(x), Valor::Lista(y)) => {
                    let mut nova = x.borrow().clone();
                    nova.extend(y.borrow().iter().cloned());
                    Ok(Valor::Lista(Rc::new(RefCell::new(nova))))
                }
                (Valor::Lista(x), outro) => {
                    let mut nova = x.borrow().clone();
                    nova.push(outro.clone());
                    Ok(Valor::Lista(Rc::new(RefCell::new(nova))))
                }
                _ => self.conta(&a, &b, op, linha),
            },
            "*" => match (&a, &b) {
                (Valor::Texto(t), Valor::Numero(n)) | (Valor::Numero(n), Valor::Texto(t)) => {
                    let vezes = (*n as i64).max(0) as usize;
                    Ok(Valor::Texto(t.repeat(vezes)))
                }
                _ => self.conta(&a, &b, op, linha),
            },
            "-" | "/" | "%" => self.conta(&a, &b, op, linha),
            _ => unreachable!(),
        }
    }

    fn conta(&self, a: &Valor, b: &Valor, op: &str, linha: usize) -> Resultado<Valor> {
        let (x, y) = match (a.numero(), b.numero()) {
            (Some(x), Some(y)) => (x, y),
            _ => {
                return Err(Falha::erro(
                    linha,
                    format!(
                        "a operação aritmética requer números; foram informados {} e {}",
                        a.tipo(),
                        b.tipo()
                    ),
                ))
            }
        };
        let resultado = match op {
            "+" => x + y,
            "-" => x - y,
            "*" => x * y,
            "/" => {
                if y == 0.0 {
                    return Err(Falha::Erro(
                        ErroUm::novo(linha, "não é possível dividir por zero").com_dica("verifique o número após a barra /")));
                }
                x / y
            }
            "%" => {
                if y == 0.0 {
                    return Err(Falha::erro(linha, "não é possível calcular o resto de divisão por zero"));
                }
                x % y
            }
            _ => unreachable!(),
        };
        Ok(Valor::Numero(resultado))
    }

    fn chamar(&mut self, nome: &str, args: Vec<Valor>, linha: usize) -> Resultado<Valor> {
        let chave = norm(nome);
        if self.magias.contains_key(&chave) {
            return self.chamar_magia(&chave, nome, args, linha);
        }
        // apelido em ingles/espanhol de magia de biblioteca
        // (discord_send -> discord_enviar), se ela estiver carregada
        if let Some(alvo) = alias_magia_biblioteca(&chave) {
            if self.magias.contains_key(alvo) {
                return self.chamar_magia(alvo, nome, args, linha);
            }
        }
        let canonica = alias_utilidade(&chave);
        // Magias de extensão oficial so destravam depois do importar +.
        if let Some(extensao) = extensao_da_magia(canonica) {
            if !self.extensoes_carregadas.contains(extensao) {
                return Err(Falha::Erro(
                    ErroUm::novo(
                        linha,
                        format!(
                            "a magia \"{}\" pertence a extensão \"{}\", que ainda não foi importada",
                            nome, extensao
                        ),
                    )
                    .com_dica(format!(
                        "importe a extensão no início do programa: importar + \"{}\"",
                        extensao
                    )),
                ));
            }
        }
        self.chamar_pronta(canonica, nome, args, linha)
    }

    fn chamar_magia(
        &mut self,
        chave: &str,
        nome: &str,
        args: Vec<Valor>,
        linha: usize,
    ) -> Resultado<Valor> {
        let (parametros, corpo) = {
            let magia = &self.magias[chave];
            (magia.parametros.clone(), magia.corpo.clone())
        };
        if args.len()!= parametros.len() {
            return Err(Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!(
                        "a magia {} espera {} parâmetro(s) e recebeu {}",
                        nome,
                        parametros.len(),
                        args.len()
                    ),
                )
.com_dica(format!(
                    "assim: {}({})",
                    nome,
                    parametros.join(", ")
                )),
            ));
        }
        if self.profundidade > 500 {
            return Err(Falha::Erro(
                ErroUm::novo(linha, "a magia excedeu o limite de chamadas recursivas").com_dica("verifique se existe condição de parada (um se com devolver)")));
        }
        let mut escopo = HashMap::new();
        for (parametro, valor) in parametros.iter().zip(args.into_iter()) {
            escopo.insert(parametro.clone(), Rc::new(RefCell::new(valor)));
        }
        self.escopos.push(escopo);
        self.profundidade += 1;
        let resultado = self.executar_bloco(&corpo);
        self.profundidade -= 1;
        self.escopos.pop();
        match resultado? {
            Fluxo::Devolver(valor) => Ok(valor),
            _ => Ok(Valor::Nada),
        }
    }

    fn pasta_usuario(&self) -> Option<PathBuf> {
        if let Some(pasta) = &self.pasta_usuario {
            return Some(pasta.clone());
        }
        pasta_usuario_um()
    }

    /// Executa a fonte de uma biblioteca/extensao uma unica vez por chave.
    fn executar_fonte_importada(
        &mut self,
        chave: String,
        fonte: &str,
        pasta_da_fonte: Option<PathBuf>,
    ) -> Resultado<()> {
        if self.bibliotecas_carregadas.contains(&chave) {
            return Ok(());
        }
        self.bibliotecas_carregadas.insert(chave);
        // Biblioteca ou extensao propria pode importar o UniSpeak na
        // propria fonte; a traducao vale somente para aquela fonte.
        let (fonte, _) = preparar_fonte_unispeak(fonte, false);
        let comandos = analisar(&fonte).map_err(Falha::Erro)?;
        let pasta_anterior = self.pasta_base.clone();
        if let Some(pasta) = pasta_da_fonte {
            self.pasta_base = pasta;
        }
        let resultado = self.executar_bloco(&comandos);
        self.pasta_base = pasta_anterior;
        resultado?;
        Ok(())
    }

    fn carregar_arquivo_importado(
        &mut self,
        caminho: &Path,
        nome: &str,
        linha: usize,
    ) -> Resultado<()> {
        let canonico = caminho
            .canonicalize()
            .unwrap_or_else(|_| caminho.to_path_buf());
        let fonte = std::fs::read_to_string(caminho).map_err(|e| {
            Falha::erro(
                linha,
                format!("não foi possível ler \"{}\": {}", nome, e),
            )
        })?;
        let pasta = caminho.parent().map(|p| p.to_path_buf());
        self.executar_fonte_importada(
            format!("arquivo:{}", canonico.display()),
            &fonte,
            pasta,
        )
    }

    /// importar "nome" — categorias, nesta ordem:
    /// 1. arquivo local (caminho direto ou bibliotecas/<nome>.um);
    /// 2. biblioteca oficial embutida no executável (discord, telegram,
    ///    banco), instalada em ~/.um/bibliotecas quando possivel;
    /// 3. biblioteca da internet: importar "https://.../lib.um", baixada
    ///    com o curl do sistema e guardada em cache.
    fn carregar_biblioteca(&mut self, nome: &str, linha: usize) -> Resultado<()> {
        if eh_url(nome) {
            return self.carregar_biblioteca_url(nome, linha);
        }
        if let Some(caminho) = encontrar_biblioteca(nome, &self.pasta_base) {
            return self.carregar_arquivo_importado(&caminho, nome, linha);
        }
        if let Some(fonte) = biblioteca_oficial(nome) {
            let chave_oficial = norm(nome);
            // A UM instala e reconhece a biblioteca oficial sozinha: grava
            // em ~/.um/bibliotecas (ou $UM_HOME/bibliotecas) e carrega de
            // la; se nao puder gravar, carrega da fonte embutida mesmo assim.
            if let Some(caminho) =
                instalar_biblioteca_oficial(self.pasta_usuario().as_deref(), &chave_oficial)
            {
                return self.carregar_arquivo_importado(&caminho, nome, linha);
            }
            return self.executar_fonte_importada(
                format!("oficial:{}", chave_oficial),
                fonte,
                None,
            );
        }
        Err(Falha::Erro(
            ErroUm::novo(
                linha,
                format!("biblioteca \"{}\" não localizada", nome),
            )
            .com_dica(format!(
                "categorias de importação: biblioteca oficial ({}), com importar \"discord\"; \
                 biblioteca própria, como arquivo bibliotecas/{}.um ao lado do programa ou em ~/.um/bibliotecas; \
                 biblioteca da internet, com importar \"https://exemplo.com/{}.um\"; \
                 extensão oficial, com importar + \"estilo\", importar + \"servidor\" ou importar + \"unispeak\". \
                 Veja a lista com: um bibliotecas",
                nomes_bibliotecas_oficiais(),
                nome,
                nome
            )),
        ))
    }

    fn carregar_biblioteca_url(&mut self, url: &str, linha: usize) -> Resultado<()> {
        let chave = format!("url:{}", url);
        if self.bibliotecas_carregadas.contains(&chave) {
            return Ok(());
        }
        let cache = self
            .pasta_usuario()
            .map(|p| p.join("bibliotecas").join("baixadas").join(nome_cache_url(url)));
        if let Some(caminho) = &cache {
            if caminho.is_file() {
                // Cache: nas proximas vezes nao baixa de novo.
                let fonte = std::fs::read_to_string(caminho).map_err(|e| {
                    Falha::erro(linha, format!("não foi possível ler o cache de \"{}\": {}", url, e))
                })?;
                let pasta = caminho.parent().map(|p| p.to_path_buf());
                return self.executar_fonte_importada(chave, &fonte, pasta);
            }
        }
        let fonte = baixar_texto_url(url, linha)?;
        if let Some(caminho) = &cache {
            if let Some(pasta) = caminho.parent() {
                let _ = std::fs::create_dir_all(pasta);
            }
            let _ = std::fs::write(caminho, &fonte);
        }
        let pasta = cache
            .as_ref()
            .and_then(|c| c.parent().map(|p| p.to_path_buf()));
        self.executar_fonte_importada(chave, &fonte, pasta)
    }

    /// importar + "nome" — extensao. As oficiais (estilo, servidor) sao
    /// nativas do nucleo e so destravam suas magias depois deste import.
    /// Extensão própria: arquivo extensoes/<nome>.um escrito em UM.
    fn carregar_extensao(&mut self, nome: &str, linha: usize) -> Resultado<()> {
        if let Some(oficial) = extensao_oficial(nome) {
            self.extensoes_carregadas.insert(oficial.to_string());
            return Ok(());
        }
        if let Some(caminho) = encontrar_extensao(nome, &self.pasta_base) {
            let chave = norm(nome).replace('-', "_");
            if self.extensoes_carregadas.contains(&chave) {
                return Ok(());
            }
            self.carregar_arquivo_importado(&caminho, nome, linha)?;
            self.extensoes_carregadas.insert(chave);
            return Ok(());
        }
        Err(Falha::Erro(
            ErroUm::novo(linha, format!("extensão \"{}\" não localizada", nome))
                .com_dica(format!(
                    "extensões oficiais: importar + \"estilo\" (páginas com HTML e CSS misturados), \
                     importar + \"servidor\" (localhost e servidores locais) e \
                     importar + \"unispeak\" (outras línguas). \
                     Extensão própria: crie o arquivo extensoes/{}.um ao lado do programa ou em ~/.um/extensoes. \
                     Biblioteca comum importa sem o sinal de mais: importar \"discord\"",
                    nome
                )),
        ))
    }
}

/// Bibliotecas oficiais embutidas no executavel, para `importar "discord"`
/// funcionar mesmo com o binario solto, sem a pasta bibliotecas/.
const BIBLIOTECAS_OFICIAIS: &[(&str, &str)] = &[
    ("discord", include_str!("../bibliotecas/discord.um")),
    ("telegram", include_str!("../bibliotecas/telegram.um")),
    ("banco", include_str!("../bibliotecas/banco.um")),
];

fn biblioteca_oficial(nome: &str) -> Option<&'static str> {
    let chave = norm(nome);
    BIBLIOTECAS_OFICIAIS
        .iter()
        .find(|(n, _)| *n == chave)
        .map(|(_, fonte)| *fonte)
}

fn nomes_bibliotecas_oficiais() -> String {
    BIBLIOTECAS_OFICIAIS
        .iter()
        .map(|(n, _)| *n)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Extensões oficiais nativas: nome canonico em portugues.
fn extensao_oficial(nome: &str) -> Option<&'static str> {
    match norm(nome).replace('-', "_").as_str() {
        "estilo" | "style" => Some("estilo"),
        "servidor" | "server" | "localhost" | "servidor_local" | "local_server" => {
            Some("servidor")
        }
        "unispeak" => Some("unispeak"),
        _ => None,
    }
}

/// A qual extensão oficial uma magia (nome canonico) pertence, se pertencer.
fn extensao_da_magia(canonica: &str) -> Option<&'static str> {
    match canonica {
        "pagina_nova" | "pagina_cor" | "pagina_adicionar" | "elemento" | "imagem"
        | "estilo" | "adicionar_elemento" | "pagina_html" | "pagina_salvar" | "cor" => {
            Some("estilo")
        }
        "servidor_ligar" | "servidor_pagina" | "servidor_arquivos" | "servidor_buscar"
        | "localhost_buscar" => Some("servidor"),
        "unispeak_linguas" | "unispeak_traduzir" | "unispeak_versao" => {
            Some("unispeak")
        }
        _ => None,
    }
}

fn eh_url(nome: &str) -> bool {
    let baixo = nome.to_ascii_lowercase();
    baixo.starts_with("http://") || baixo.starts_with("https://")
}

/// Pasta do usuario da UM: $UM_HOME, ou ~/.um.
fn pasta_usuario_um() -> Option<PathBuf> {
    if let Ok(um_home) = std::env::var("UM_HOME") {
        if !um_home.is_empty() {
            return Some(PathBuf::from(um_home));
        }
    }
    std::env::var("HOME")
        .ok()
        .filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".um"))
}

/// Grava a biblioteca oficial em <pasta_usuario>/bibliotecas/<nome>.um, se
/// ainda nao existir, e devolve o caminho. Nao substitui arquivo existente
/// (a pessoa pode ter ajustado a copia dela).
fn instalar_biblioteca_oficial(pasta_usuario: Option<&Path>, nome: &str) -> Option<PathBuf> {
    let fonte = biblioteca_oficial(nome)?;
    let pasta = pasta_usuario?.join("bibliotecas");
    let caminho = pasta.join(format!("{}.um", norm(nome)));
    if caminho.is_file() {
        return Some(caminho);
    }
    std::fs::create_dir_all(&pasta).ok()?;
    std::fs::write(&caminho, fonte).ok()?;
    Some(caminho)
}

/// Nome seguro de arquivo de cache para uma URL importada.
fn nome_cache_url(url: &str) -> String {
    // FNV-1a: resumo curto e estavel para evitar colisao entre URLs.
    let mut resumo: u64 = 0xcbf29ce484222325;
    for byte in url.bytes() {
        resumo ^= byte as u64;
        resumo = resumo.wrapping_mul(0x100000001b3);
    }
    let base = url.rsplit('/').next().unwrap_or("biblioteca");
    let base = base.split(['?', '#']).next().unwrap_or("biblioteca");
    let limpo: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let limpo = if limpo.is_empty() || limpo == ".um" {
        "biblioteca.um".to_string()
    } else if limpo.ends_with(".um") {
        limpo
    } else {
        format!("{}.um", limpo)
    };
    format!("{}-{:016x}.um", limpo.trim_end_matches(".um"), resumo)
}

/// Baixa o texto de uma URL com o curl do sistema (a std do Rust nao tem
/// TLS). Somente a URL exatamente escrita no programa e acessada.
fn baixar_texto_url(url: &str, linha: usize) -> Resultado<String> {
    let saida = std::process::Command::new("curl")
        .args(["-fsSL", "--max-time", "30", url])
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Falha::Erro(
                    ErroUm::novo(
                        linha,
                        "para importar biblioteca da internet, a UM requer o curl, que não está instalado",
                    )
                    .com_dica("no Termux: pkg install curl; no Linux: instale o pacote curl"),
                )
            } else {
                Falha::erro(linha, format!("não foi possível executar o curl: {}", e))
            }
        })?;
    if !saida.status.success() {
        let detalhe = String::from_utf8_lossy(&saida.stderr).trim().to_string();
        return Err(Falha::Erro(
            ErroUm::novo(
                linha,
                format!("não foi possível baixar a biblioteca de \"{}\"", url),
            )
            .com_dica(format!(
                "verifique o endereço e a conexão. Detalhe do curl: {}",
                detalhe
            )),
        ));
    }
    String::from_utf8(saida.stdout).map_err(|_| {
        Falha::erro(
            linha,
            format!("a biblioteca baixada de \"{}\" não é texto válido", url),
        )
    })
}

/// Onde a UM procura `importar "nome"` (arquivo bibliotecas/<nome>.um),
/// nessa ordem: do lado do programa, uma pasta acima, pasta atual,
/// $UM_LIBS, do lado do executavel, ~/.local/share/um, $PREFIX/share/um
/// (Termux), $UM_HOME/bibliotecas e ~/.um/bibliotecas.
pub fn pastas_bibliotecas(pasta_base: &Path) -> Vec<PathBuf> {
    let mut pastas = vec![
        pasta_base.join("bibliotecas"),
        pasta_base.join("../bibliotecas"),
        PathBuf::from("bibliotecas"),
    ];
    if let Ok(libs) = std::env::var("UM_LIBS") {
        for parte in libs.split(':') {
            if !parte.is_empty() {
                pastas.push(PathBuf::from(parte));
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(pasta_exe) = exe.parent() {
            pastas.push(pasta_exe.join("bibliotecas"));
            pastas.push(pasta_exe.join("../share/um/bibliotecas"));
            pastas.push(pasta_exe.join("../bibliotecas"));
        }
    }
    if let Ok(prefix) = std::env::var("PREFIX") {
        pastas.push(PathBuf::from(prefix).join("share/um/bibliotecas"));
    }
    if let Ok(home) = std::env::var("HOME") {
        pastas.push(PathBuf::from(&home).join(".local/share/um/bibliotecas"));
    }
    if let Some(pasta_usuario) = pasta_usuario_um() {
        pastas.push(pasta_usuario.join("bibliotecas"));
    }
    pastas
}

pub fn encontrar_biblioteca(nome: &str, pasta_base: &Path) -> Option<PathBuf> {
    let arquivo = if nome.ends_with(".um") {
        nome.to_string()
    } else {
        format!("{}.um", nome)
    };
    // caminho direto, tipo importar "minhas-coisas/ajudante"
    let direto = pasta_base.join(&arquivo);
    if direto.is_file() {
        return Some(direto);
    }
    for pasta in pastas_bibliotecas(pasta_base) {
        let candidato = pasta.join(&arquivo);
        if candidato.is_file() {
            return Some(candidato);
        }
    }
    None
}

/// Onde a UM procura extensão propria `importar + "nome"`
/// (arquivo extensoes/<nome>.um): ao lado do programa, na instalacao e em
/// ~/.um/extensoes (ou $UM_HOME/extensoes).
pub fn pastas_extensoes(pasta_base: &Path) -> Vec<PathBuf> {
    let mut pastas = vec![
        pasta_base.join("extensoes"),
        pasta_base.join("../extensoes"),
        PathBuf::from("extensoes"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(pasta_exe) = exe.parent() {
            pastas.push(pasta_exe.join("extensoes"));
            pastas.push(pasta_exe.join("../share/um/extensoes"));
            pastas.push(pasta_exe.join("../extensoes"));
        }
    }
    if let Ok(prefix) = std::env::var("PREFIX") {
        pastas.push(PathBuf::from(prefix).join("share/um/extensoes"));
    }
    if let Ok(home) = std::env::var("HOME") {
        pastas.push(PathBuf::from(&home).join(".local/share/um/extensoes"));
    }
    if let Some(pasta_usuario) = pasta_usuario_um() {
        pastas.push(pasta_usuario.join("extensoes"));
    }
    pastas
}

pub fn encontrar_extensao(nome: &str, pasta_base: &Path) -> Option<PathBuf> {
    let arquivo = if nome.ends_with(".um") {
        nome.to_string()
    } else {
        format!("{}.um", nome)
    };
    let direto = pasta_base.join("extensoes").join(&arquivo);
    if direto.is_file() {
        return Some(direto);
    }
    for pasta in pastas_extensoes(pasta_base) {
        let candidato = pasta.join(&arquivo);
        if candidato.is_file() {
            return Some(candidato);
        }
    }
    None
}


/// Apelidos (aliases) das utilidades prontas: portugues eh o nome
/// principal; ingles e espanhol chamam a mesma utilidade.
/// Nome de magia criada pela pessoa sempre ganha do apelido.
fn alias_utilidade(chave: &str) -> &str {
    match chave {
        "show" | "print" | "say" | "decir" | "mostra" | "muestra" | "diz" => "mostrar",
        "ask" | "preguntar" | "pergunta" | "pregunta" => "perguntar",
        "type" => "tipo",
        "size" | "length" | "tamano" | "longitud" => "tamanho",
        "uppercase" | "mayusculo" | "mayuscula" | "mayusculas" => "maiusculo",
        "lowercase" | "minuscula" | "minusculas" => "minusculo",
        "replace" | "reemplazar" => "trocar",
        "split" => "separar",
        "join" | "unir" => "juntar",
        "contains" | "contiene" => "contem",
        "starts_with" | "starts" | "empieza" | "comienza" => "comeca",
        "ends_with" | "ends" => "termina",
        "slice" | "substring" | "pedazo" | "trozo" => "pedaco",
        "trim" | "recortar" => "aparar",
        "reverse" | "invertir" => "inverter",
        "first" | "primero" => "primeiro",
        "last" => "ultimo",
        "get" | "obtener" => "pegar",
        "pop" | "quitar_ultimo" => "tirar_ultimo",
        "sort" => "ordenar",
        "sum" | "sumar" => "somar",
        "keys" | "claves" => "chaves",
        "values" => "valores",
        "transform" | "map" => "transformar",
        "filter" => "filtrar",
        "number" => "numero",
        "integer" | "entero" => "inteiro",
        "text" => "texto",
        "round" | "redondear" => "arredondar",
        "sqrt" | "root" => "raiz",
        "power" => "potencia",
        "abs" => "absoluto",
        "floor" => "piso",
        "ceil" | "ceiling" | "techo" => "teto",
        "min" => "menor",
        "max" | "mayor" => "maior",
        "random_between" | "random_number" => "sortear",
        "choose" | "pick" | "elegir" => "escolher",
        "shuffle" | "mezclar" | "barajar" => "embaralhar",
        "now" | "ahora" => "agora",
        "today" | "hoy" => "hoje",
        "time" => "hora",
        "read_file" | "leer_archivo" => "ler_arquivo",
        "write_file" | "escribir_archivo" => "escrever_arquivo",
        "append_file" | "anadir_archivo" | "agregar_archivo" => "acrescentar_arquivo",
        "file_exists" | "archivo_existe" => "arquivo_existe",
        "delete_file" | "borrar_archivo" => "apagar_arquivo",
        "list_folder" | "list_dir" | "listar_carpeta" => "listar_pasta",
        "to_json" | "convertir_json" => "virar_json",
        "from_json" | "parse_json" | "convertir_mapa" => "virar_mapa",
        "read_json" | "leer_json" => "ler_json",
        "env" | "environment" => "ambiente",
        "args" | "arguments" => "argumentos",
        "system" => "sistema",
        "wait" | "sleep" => "esperar",
        "fetch" | "get_url" => "buscar",
        "post_json" => "enviar_json",
        "http_request" | "peticion_internet" | "solicitud_internet" => "internet_requisicao",
        "map_put" | "poner_en_mapa" => "colocar_no_mapa",
        "map_remove" | "quitar_del_mapa" => "tirar_do_mapa",
        // extensao estilo (importar + "estilo" / import + "style")
        "page_new" | "new_page" | "pagina_nueva" | "crear_pagina" | "nova_pagina" => "pagina_nova",
        "page_color" | "pagina_color" => "pagina_cor",
        "page_add" | "pagina_anadir" | "pagina_agregar" => "pagina_adicionar",
        "element" => "elemento",
        "image" | "imagen" => "imagem",
        "style" => "estilo",
        "add_element" | "anadir_elemento" | "agregar_elemento" => "adicionar_elemento",
        "page_html" => "pagina_html",
        "page_save" | "save_page" | "guardar_pagina" | "pagina_guardar" => "pagina_salvar",
        "color" => "cor",
        // extensao servidor (importar + "servidor" / import + "server")
        "server_start" | "start_server" | "servidor_iniciar" | "iniciar_servidor"
        | "servidor_encender" | "encender_servidor" | "localhost_ligar" => "servidor_ligar",
        "server_page" => "servidor_pagina",
        "server_files" | "servidor_archivos" | "archivos_servidor" => "servidor_arquivos",
        "server_fetch" | "server_get" | "buscar_servidor" => "servidor_buscar",
        "localhost_fetch" | "localhost_get" | "buscar_localhost" => "localhost_buscar",
        // extensao unispeak (importar + "unispeak")
        "unispeak_languages" | "unispeak_lingue" | "unispeak_sprachen" => {
            "unispeak_linguas"
        }
        "unispeak_translate" | "unispeak_traduire" | "unispeak_ubersetzen" => {
            "unispeak_traduzir"
        }
        "unispeak_version" => "unispeak_versao",
        outra => outra,
    }
}

/// Apelidos das magias das bibliotecas que vem com a UM.
fn alias_magia_biblioteca(chave: &str) -> Option<&'static str> {
    Some(match chave {
        "discord_send" => "discord_enviar",
        "discord_read" => "discord_ler",
        "discord_delete" => "discord_apagar",
        "telegram_send" => "telegram_enviar",
        "telegram_read" => "telegram_ler",
        "database_load" | "db_load" => "banco_carregar",
        "database_save" | "db_save" => "banco_salvar",
        "database_put" | "db_put" | "database_set" | "db_set" => "banco_guardar",
        "database_get" | "db_get" => "banco_pegar",
        "database_delete" | "db_delete" => "banco_apagar",
        _ => return None,
    })
}

// ---------------------------------------------------------------- utilidades prontas

fn arg_texto(args: &[Valor], pos: usize, nome: &str, linha: usize) -> Resultado<String> {
    match args.get(pos) {
        Some(Valor::Texto(t)) => Ok(t.clone()),
        Some(outro) => Ok(mostrar_valor(outro)),
        None => Err(Falha::erro(
            linha,
            format!("{} requer um parâmetro adicional", nome),
        )),
    }
}

fn arg_numero(args: &[Valor], pos: usize, nome: &str, linha: usize) -> Resultado<f64> {
    match args.get(pos).and_then(|v| v.numero()) {
        Some(n) => Ok(n),
        None => Err(Falha::erro(
            linha,
            format!("{} requer um número no parâmetro {}", nome, pos + 1),
        )),
    }
}

impl Interpretador {
    fn aleatorio(&mut self) -> u64 {
        // xorshift64: algoritmo simples e leve, suficiente para sorteio.
        let mut x = self.semente;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.semente = x;
        x
    }

    fn chamar_pronta(
        &mut self,
        chave: &str,
        nome: &str,
        args: Vec<Valor>,
        linha: usize,
    ) -> Resultado<Valor> {
        let falta = |quantos: usize| -> Resultado<()> {
            if args.len() < quantos {
                Err(Falha::Erro(
                    ErroUm::novo(
                        linha,
                        format!("{} espera {} parâmetro(s)", nome, quantos),
                    )
.com_dica("consulte o dicionary.md para a utilização desta utilidade"),
                ))
            } else {
                Ok(())
            }
        };
        match chave {
            // conversa
            "mostrar" | "imprimir" | "falar" => {
                let partes: Vec<String> = args.iter().map(mostrar_valor).collect();
                self.imprimir(partes.join(" "));
                Ok(Valor::Nada)
            }
            "perguntar" => {
                let pergunta = if args.is_empty() {
                    String::new()
                } else {
                    arg_texto(&args, 0, nome, linha)?
                };
                if let Some(resposta) = self.respostas.pop_front() {
                    return Ok(Valor::Texto(resposta));
                }
                print!("{}", pergunta);
                if !pergunta.is_empty() && !pergunta.ends_with(' ') {
                    print!(" ");
                }
                let _ = std::io::stdout().flush();
                let mut entrada = String::new();
                match std::io::stdin().lock().read_line(&mut entrada) {
                    Ok(0) => Ok(Valor::Texto(String::new())),
                    Ok(_) => Ok(Valor::Texto(
                        entrada.trim_end_matches(['\n', '\r']).to_string(),
                    )),
                    Err(e) => Err(Falha::erro(linha, format!("não foi possível ler a resposta: {}", e))),
                }
            }
            "tipo" => {
                falta(1)?;
                Ok(Valor::Texto(args[0].tipo().to_string()))
            }
            // extensao unispeak: linguas do mapa, versao do mapa e
            // traducao de um texto de programa para portugues canonico.
            "unispeak_linguas" => Ok(Valor::Lista(Rc::new(RefCell::new(
                unispeak_linguas_disponiveis()
                    .into_iter()
                    .map(Valor::Texto)
                    .collect(),
            )))),
            "unispeak_versao" => Ok(Valor::Texto(unispeak_versao_mapa())),
            "unispeak_traduzir" => {
                falta(1)?;
                Ok(Valor::Texto(traduzir_unispeak(&arg_texto(
                    &args, 0, nome, linha,
                )?)))
            }
            // texto
            "tamanho" => {
                falta(1)?;
                let n = match &args[0] {
                    Valor::Texto(t) => t.chars().count(),
                    Valor::Lista(l) => l.borrow().len(),
                    Valor::Objeto(o) => o.borrow().campos.len(),
                    outro => {
                        return Err(Falha::erro(
                            linha,
                            format!("tamanho não se aplica a {}", outro.tipo()),
                        ))
                    }
                };
                Ok(Valor::Numero(n as f64))
            }
            "maiusculo" => {
                falta(1)?;
                Ok(Valor::Texto(arg_texto(&args, 0, nome, linha)?.to_uppercase()))
            }
            "minusculo" => {
                falta(1)?;
                Ok(Valor::Texto(arg_texto(&args, 0, nome, linha)?.to_lowercase()))
            }
            "trocar" => {
                falta(3)?;
                Ok(Valor::Texto(
                    arg_texto(&args, 0, nome, linha)?
.replace(&arg_texto(&args, 1, nome, linha)?, &arg_texto(&args, 2, nome, linha)?),
                ))
            }
            "separar" => {
                falta(1)?;
                let texto = arg_texto(&args, 0, nome, linha)?;
                let separador = if args.len() > 1 {
                    arg_texto(&args, 1, nome, linha)?
                } else {
                    " ".to_string()
                };
                let partes: Vec<Valor> = if separador.is_empty() {
                    texto.chars().map(|c| Valor::Texto(c.to_string())).collect()
                } else {
                    texto
.split(&separador)
.map(|p| Valor::Texto(p.to_string()))
.collect()
                };
                Ok(Valor::Lista(Rc::new(RefCell::new(partes))))
            }
            "juntar" => {
                falta(1)?;
                let separador = if args.len() > 1 {
                    arg_texto(&args, 1, nome, linha)?
                } else {
                    String::new()
                };
                match &args[0] {
                    Valor::Lista(l) => Ok(Valor::Texto(
                        l.borrow()
.iter()
.map(mostrar_valor)
.collect::<Vec<_>>()
.join(&separador),
                    )),
                    outro => Err(Falha::erro(
                        linha,
                        format!("juntar requer uma lista, e não {}", outro.tipo()),
                    )),
                }
            }
            "contem" => {
                falta(2)?;
                let achou = match (&args[0], &args[1]) {
                    (Valor::Texto(t), Valor::Texto(p)) => t.contains(p.as_str()),
                    (Valor::Lista(l), procurado) => l
.borrow()
.iter()
.any(|i| valores_iguais(i, procurado, 0)),
                    (Valor::Objeto(o), Valor::Texto(chave)) => {
                        o.borrow().campos.iter().any(|(k, _)| k == chave)
                    }
                    _ => false,
                };
                Ok(Valor::SimNao(achou))
            }
            "comeca" => {
                falta(2)?;
                Ok(Valor::SimNao(
                    arg_texto(&args, 0, nome, linha)?
.starts_with(&arg_texto(&args, 1, nome, linha)?),
                ))
            }
            "termina" => {
                falta(2)?;
                Ok(Valor::SimNao(
                    arg_texto(&args, 0, nome, linha)?
.ends_with(&arg_texto(&args, 1, nome, linha)?),
                ))
            }
            "pedaco" => {
                falta(2)?;
                let texto: Vec<char> = arg_texto(&args, 0, nome, linha)?.chars().collect();
                let inicio = (arg_numero(&args, 1, nome, linha)? as i64).max(1) as usize;
                let fim = if args.len() > 2 {
                    (arg_numero(&args, 2, nome, linha)? as i64).max(0) as usize
                } else {
                    texto.len()
                };
                if inicio > texto.len() {
                    return Ok(Valor::Texto(String::new()));
                }
                let fim = fim.min(texto.len());
                if fim < inicio {
                    return Ok(Valor::Texto(String::new()));
                }
                Ok(Valor::Texto(
                    texto[inicio - 1..fim].iter().collect(),
                ))
            }
            "aparar" => {
                falta(1)?;
                Ok(Valor::Texto(
                    arg_texto(&args, 0, nome, linha)?.trim().to_string(),
                ))
            }
            "inverter" => {
                falta(1)?;
                match &args[0] {
                    Valor::Texto(t) => Ok(Valor::Texto(t.chars().rev().collect())),
                    Valor::Lista(l) => {
                        let mut nova = l.borrow().clone();
                        nova.reverse();
                        Ok(Valor::Lista(Rc::new(RefCell::new(nova))))
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!("inverter não se aplica a {}", outro.tipo()),
                    )),
                }
            }
            // listas e mapas
            "primeiro" | "ultimo" => {
                falta(1)?;
                match &args[0] {
                    Valor::Lista(l) => {
                        let l = l.borrow();
                        let item = if chave == "primeiro" {
                            l.first()
                        } else {
                            l.last()
                        };
                        Ok(item.cloned().unwrap_or(Valor::Nada))
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!("{} requer uma lista, e não {}", nome, outro.tipo()),
                    )),
                }
            }
            "pegar" => {
                falta(2)?;
                let pos = arg_numero(&args, 1, nome, linha)? as i64;
                match &args[0] {
                    Valor::Lista(l) => {
                        let l = l.borrow();
                        if pos < 1 || pos as usize > l.len() {
                            Ok(Valor::Nada)
                        } else {
                            Ok(l[(pos - 1) as usize].clone())
                        }
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!("pegar requer uma lista, e não {}", outro.tipo()),
                    )),
                }
            }
            "tirar_ultimo" => {
                falta(1)?;
                match &args[0] {
                    Valor::Lista(l) => Ok(l.borrow_mut().pop().unwrap_or(Valor::Nada)),
                    outro => Err(Falha::erro(
                        linha,
                        format!("tirar_ultimo requer uma lista, e não {}", outro.tipo()),
                    )),
                }
            }
            "ordenar" => {
                falta(1)?;
                match &args[0] {
                    Valor::Lista(l) => {
                        let mut nova = l.borrow().clone();
                        nova.sort_by(|a, b| {
                            match (a.numero(), b.numero()) {
                                (Some(x), Some(y)) => {
                                    x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal)
                                }
                                _ => mostrar_valor(a).cmp(&mostrar_valor(b)),
                            }
                        });
                        Ok(Valor::Lista(Rc::new(RefCell::new(nova))))
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!("ordenar requer uma lista, e não {}", outro.tipo()),
                    )),
                }
            }
            "somar" => {
                falta(1)?;
                match &args[0] {
                    Valor::Lista(l) => {
                        let mut total = 0.0;
                        for item in l.borrow().iter() {
                            total += item.numero().ok_or_else(|| {
                                Falha::erro(linha, "somar so funciona com lista de numeros")
                            })?;
                        }
                        Ok(Valor::Numero(total))
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!("somar requer uma lista, e não {}", outro.tipo()),
                    )),
                }
            }
            "chaves" | "valores" => {
                falta(1)?;
                match &args[0] {
                    Valor::Objeto(o) => {
                        let o = o.borrow();
                        let itens: Vec<Valor> = if chave == "chaves" {
                            o.campos
.iter()
.map(|(k, _)| Valor::Texto(k.clone()))
.collect()
                        } else {
                            o.campos.iter().map(|(_, c)| c.borrow().clone()).collect()
                        };
                        Ok(Valor::Lista(Rc::new(RefCell::new(itens))))
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!("{} requer um mapa ou fichinha, e não {}", nome, outro.tipo()),
                    )),
                }
            }
            "transformar" | "filtrar" => {
                falta(2)?;
                let lista = match &args[0] {
                    Valor::Lista(l) => l.borrow().clone(),
                    outro => {
                        return Err(Falha::erro(
                            linha,
                            format!("{} requer uma lista, e não {}", nome, outro.tipo()),
                        ))
                    }
                };
                let magia = arg_texto(&args, 1, nome, linha)?;
                let mut resultado = Vec::new();
                for item in lista {
                    let resposta = self.chamar(&magia, vec![item.clone()], linha)?;
                    if chave == "transformar" {
                        resultado.push(resposta);
                    } else if resposta.verdade() {
                        resultado.push(item);
                    }
                }
                Ok(Valor::Lista(Rc::new(RefCell::new(resultado))))
            }
            // matemática
            "numero" => {
                falta(1)?;
                match args[0].numero() {
                    Some(n) => Ok(Valor::Numero(n)),
                    None => Err(Falha::erro(
                        linha,
                        format!("não é possível converter {} em número", mostrar_valor(&args[0])),
                    )),
                }
            }
            "inteiro" => {
                falta(1)?;
                Ok(Valor::Numero(arg_numero(&args, 0, nome, linha)?.trunc()))
            }
            "texto" => {
                falta(1)?;
                Ok(Valor::Texto(mostrar_valor(&args[0])))
            }
            "arredondar" => {
                falta(1)?;
                let n = arg_numero(&args, 0, nome, linha)?;
                let casas = if args.len() > 1 {
                    arg_numero(&args, 1, nome, linha)?
                } else {
                    0.0
                };
                let fator = 10f64.powf(casas);
                Ok(Valor::Numero((n * fator).round() / fator))
            }
            "raiz" => {
                falta(1)?;
                Ok(Valor::Numero(arg_numero(&args, 0, nome, linha)?.sqrt()))
            }
            "potencia" => {
                falta(2)?;
                Ok(Valor::Numero(
                    arg_numero(&args, 0, nome, linha)?
.powf(arg_numero(&args, 1, nome, linha)?),
                ))
            }
            "absoluto" => {
                falta(1)?;
                Ok(Valor::Numero(arg_numero(&args, 0, nome, linha)?.abs()))
            }
            "piso" => {
                falta(1)?;
                Ok(Valor::Numero(arg_numero(&args, 0, nome, linha)?.floor()))
            }
            "teto" => {
                falta(1)?;
                Ok(Valor::Numero(arg_numero(&args, 0, nome, linha)?.ceil()))
            }
            "menor" | "maior" => {
                falta(1)?;
                let mut escolhido = arg_numero(&args, 0, nome, linha)?;
                for i in 1..args.len() {
                    let n = arg_numero(&args, i, nome, linha)?;
                    if (chave == "menor" && n < escolhido)
                        || (chave == "maior" && n > escolhido)
                    {
                        escolhido = n;
                    }
                }
                Ok(Valor::Numero(escolhido))
            }
            // sorteio
            "sortear" => {
                falta(2)?;
                let min = arg_numero(&args, 0, nome, linha)? as i64;
                let max = arg_numero(&args, 1, nome, linha)? as i64;
                if max < min {
                    return Err(Falha::erro(
                        linha,
                        "sortear requer o menor número primeiro: sortear(1, 6)",
                    ));
                }
                let faixa = (max - min + 1) as u64;
                Ok(Valor::Numero(
                    (min + (self.aleatorio() % faixa) as i64) as f64,
                ))
            }
            "escolher" => {
                falta(1)?;
                match &args[0] {
                    Valor::Lista(l) => {
                        let l = l.borrow();
                        if l.is_empty() {
                            return Err(Falha::erro(linha, "a lista está vazia; não há elemento a escolher"));
                        }
                        let pos = (self.aleatorio() % l.len() as u64) as usize;
                        Ok(l[pos].clone())
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!("escolher requer uma lista, e não {}", outro.tipo()),
                    )),
                }
            }
            "embaralhar" => {
                falta(1)?;
                match &args[0] {
                    Valor::Lista(l) => {
                        let mut nova = l.borrow().clone();
                        for i in (1..nova.len()).rev() {
                            let j = (self.aleatorio() % (i as u64 + 1)) as usize;
                            nova.swap(i, j);
                        }
                        Ok(Valor::Lista(Rc::new(RefCell::new(nova))))
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!("embaralhar requer uma lista, e não {}", outro.tipo()),
                    )),
                }
            }
            // data e hora
            "agora" => Ok(Valor::Texto(data_hora("%Y-%m-%d %H:%M:%S"))),
            "hoje" => Ok(Valor::Texto(data_hora("%Y-%m-%d"))),
            "hora" => Ok(Valor::Texto(data_hora("%H:%M:%S"))),
            // arquivos
            "ler_arquivo" => {
                falta(1)?;
                let caminho = arg_texto(&args, 0, nome, linha)?;
                std::fs::read_to_string(&caminho)
.map(Valor::Texto)
.map_err(|e| {
                        Falha::Erro(
                            ErroUm::novo(
                                linha,
                                format!("não foi possível ler o arquivo \"{}\": {}", caminho, e),
                            )
.com_dica("verifique a existência do arquivo com arquivo_existe(\"nome\")"),
                        )
                    })
            }
            "escrever_arquivo" => {
                falta(2)?;
                let caminho = arg_texto(&args, 0, nome, linha)?;
                let conteudo = arg_texto(&args, 1, nome, linha)?;
                std::fs::write(&caminho, conteudo)
.map(|_| Valor::SimNao(true))
.map_err(|e| {
                        Falha::erro(
                            linha,
                            format!("não foi possível escrever o arquivo \"{}\": {}", caminho, e),
                        )
                    })
            }
            "acrescentar_arquivo" => {
                falta(2)?;
                let caminho = arg_texto(&args, 0, nome, linha)?;
                let conteudo = arg_texto(&args, 1, nome, linha)?;
                let mut arquivo = std::fs::OpenOptions::new()
.create(true)
.append(true)
.open(&caminho)
.map_err(|e| {
                        Falha::erro(
                            linha,
                            format!("não foi possível abrir \"{}\": {}", caminho, e),
                        )
                    })?;
                arquivo
.write_all(conteudo.as_bytes())
.map(|_| Valor::SimNao(true))
.map_err(|e| Falha::erro(linha, format!("não foi possível escrever: {}", e)))
            }
            "arquivo_existe" => {
                falta(1)?;
                Ok(Valor::SimNao(
                    Path::new(&arg_texto(&args, 0, nome, linha)?).exists(),
                ))
            }
            "apagar_arquivo" => {
                falta(1)?;
                let caminho = arg_texto(&args, 0, nome, linha)?;
                std::fs::remove_file(&caminho)
.map(|_| Valor::SimNao(true))
.map_err(|e| {
                        Falha::erro(
                            linha,
                            format!("não foi possível excluir \"{}\": {}", caminho, e),
                        )
                    })
            }
            "listar_pasta" => {
                let caminho = if args.is_empty() {
                    ".".to_string()
                } else {
                    arg_texto(&args, 0, nome, linha)?
                };
                let mut nomes: Vec<Valor> = Vec::new();
                let leitura = std::fs::read_dir(&caminho).map_err(|e| {
                    Falha::erro(
                        linha,
                        format!("não foi possível listar o diretório \"{}\": {}", caminho, e),
                    )
                })?;
                for entrada in leitura.flatten() {
                    nomes.push(Valor::Texto(
                        entrada.file_name().to_string_lossy().to_string(),
                    ));
                }
                Ok(Valor::Lista(Rc::new(RefCell::new(nomes))))
            }
            // JSON
            "virar_json" => {
                falta(1)?;
                Ok(Valor::Texto(valor_para_json(&args[0], 0)?))
            }
            "virar_mapa" | "ler_json" => {
                falta(1)?;
                json_para_valor(&arg_texto(&args, 0, nome, linha)?).map_err(|mensagem| {
                    Falha::erro(linha, format!("JSON inválido: {}", mensagem))
                })
            }
            // sistema
            "ambiente" => {
                falta(1)?;
                match std::env::var(arg_texto(&args, 0, nome, linha)?) {
                    Ok(valor) => Ok(Valor::Texto(valor)),
                    Err(_) => Ok(Valor::Nada),
                }
            }
            "argumentos" => Ok(Valor::Lista(Rc::new(RefCell::new(
                self.argumentos
.iter()
.map(|a| Valor::Texto(a.clone()))
.collect(),
            )))),
            "sistema" => {
                if std::env::var("PREFIX")
.map(|p| p.contains("com.termux"))
.unwrap_or(false)
                {
                    Ok(Valor::Texto("termux".to_string()))
                } else {
                    Ok(Valor::Texto(std::env::consts::OS.to_string()))
                }
            }
            "esperar" => {
                falta(1)?;
                let segundos = arg_numero(&args, 0, nome, linha)?.max(0.0);
                std::thread::sleep(Duration::from_secs_f64(segundos));
                Ok(Valor::Nada)
            }
            // internet (usa o curl do sistema; veja o README)
            "buscar" => {
                falta(1)?;
                let url = arg_texto(&args, 0, nome, linha)?;
                let resposta = requisicao("GET", &url, None, &[], linha)?;
                Ok(Valor::Texto(resposta.1))
            }
            "enviar_json" => {
                falta(2)?;
                let url = arg_texto(&args, 0, nome, linha)?;
                let corpo = valor_para_json(&args[1], 0)?;
                let cabecalhos = vec![(
                    "Content-Type".to_string(),
                    "application/json".to_string(),
                )];
                let resposta = requisicao("POST", &url, Some(&corpo), &cabecalhos, linha)?;
                Ok(mapa_resposta(resposta))
            }
            "internet_requisicao" => {
                falta(2)?;
                let metodo = arg_texto(&args, 0, nome, linha)?;
                let url = arg_texto(&args, 1, nome, linha)?;
                let corpo = match args.get(2) {
                    Some(Valor::Texto(t)) => Some(t.clone()),
                    Some(Valor::Nada) | None => None,
                    Some(outro) => Some(valor_para_json(outro, 0)?),
                };
                let mut cabecalhos = Vec::new();
                if let Some(Valor::Objeto(o)) = args.get(3) {
                    for (k, c) in &o.borrow().campos {
                        cabecalhos.push((k.clone(), mostrar_valor(&c.borrow())));
                    }
                }
                let resposta =
                    requisicao(&metodo, &url, corpo.as_deref(), &cabecalhos, linha)?;
                Ok(mapa_resposta(resposta))
            }
            "colocar_no_mapa" => {
                falta(3)?;
                match &args[0] {
                    Valor::Objeto(o) => {
                        let chave_mapa = arg_texto(&args, 1, nome, linha)?;
                        let mut objeto = o.borrow_mut();
                        if let Some((_, celula)) =
                            objeto.campos.iter().find(|(k, _)| k == &chave_mapa)
                        {
                            *celula.borrow_mut() = args[2].clone();
                        } else {
                            objeto.campos.push((
                                chave_mapa,
                                Rc::new(RefCell::new(args[2].clone())),
                            ));
                        }
                        drop(objeto);
                        Ok(args[0].clone())
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!(
                            "colocar_no_mapa requer um mapa ou fichinha, e não {}",
                            outro.tipo()
                        ),
                    )),
                }
            }
            "tirar_do_mapa" => {
                falta(2)?;
                match &args[0] {
                    Valor::Objeto(o) => {
                        let chave_mapa = arg_texto(&args, 1, nome, linha)?;
                        o.borrow_mut()
.campos
.retain(|(k, _)| k!= &chave_mapa);
                        Ok(args[0].clone())
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!(
                            "tirar_do_mapa requer um mapa ou fichinha, e não {}",
                            outro.tipo()
                        ),
                    )),
                }
            }
            // ---- extensao estilo (importar + "estilo") ----
            "pagina_nova" => {
                let titulo = if args.is_empty() {
                    "Minha página".to_string()
                } else {
                    arg_texto(&args, 0, nome, linha)?
                };
                Ok(mapa_um(
                    "pagina",
                    vec![
                        ("_um_tipo", Valor::Texto("pagina".to_string())),
                        ("titulo", Valor::Texto(titulo)),
                        (
                            "elementos",
                            Valor::Lista(Rc::new(RefCell::new(Vec::new()))),
                        ),
                        (
                            "estilos",
                            Valor::Lista(Rc::new(RefCell::new(Vec::new()))),
                        ),
                    ],
                ))
            }
            "pagina_cor" => {
                falta(3)?;
                if !eh_do_tipo(&args[0], "pagina") {
                    return Err(Falha::erro(
                        linha,
                        "pagina_cor requer uma página criada com pagina_nova(...)",
                    ));
                }
                let onde = norm(&arg_texto(&args, 1, nome, linha)?);
                let propriedade = match onde.as_str() {
                    "fundo" | "background" | "fondo" => "background-color",
                    "texto" | "text" | "cor" | "color" => "color",
                    outra => {
                        return Err(Falha::Erro(
                            ErroUm::novo(
                                linha,
                                format!("pagina_cor não reconhece \"{}\"", outra),
                            )
                            .com_dica(
                                "assim: pagina_cor(pagina, \"fundo\", \"rosa_claro\") ou pagina_cor(pagina, \"texto\", \"#5b2140\")",
                            ),
                        ))
                    }
                };
                let valor = valor_css(
                    propriedade,
                    &arg_texto(&args, 2, nome, linha)?,
                    linha,
                )?;
                aplicar_estilo(&args[0], propriedade, &valor);
                Ok(args[0].clone())
            }
            "elemento" => {
                falta(1)?;
                let tipo = arg_texto(&args, 0, nome, linha)?;
                if marca_do_elemento(&tipo).is_none() {
                    return Err(Falha::Erro(
                        ErroUm::novo(
                            linha,
                            format!("tipo de elemento não reconhecido: \"{}\"", tipo),
                        )
                        .com_dica(
                            "tipos: titulo, subtitulo, texto, caixa, botao, ligacao, separador, lista, item; imagem tem magia propria: imagem(\"foto.png\", \"descrição\")",
                        ),
                    ));
                }
                let texto = if args.len() > 1 {
                    arg_texto(&args, 1, nome, linha)?
                } else {
                    String::new()
                };
                let mut campos: Vec<(&str, Valor)> = vec![
                    ("_um_tipo", Valor::Texto("elemento".to_string())),
                    ("tipo", Valor::Texto(norm(&tipo))),
                    ("texto", Valor::Texto(texto)),
                    (
                        "filhos",
                        Valor::Lista(Rc::new(RefCell::new(Vec::new()))),
                    ),
                    (
                        "estilos",
                        Valor::Lista(Rc::new(RefCell::new(Vec::new()))),
                    ),
                ];
                if marca_do_elemento(&tipo) == Some("a") {
                    // elemento("ligacao", "texto", "endereco")
                    let endereco = if args.len() > 2 {
                        arg_texto(&args, 2, nome, linha)?
                    } else {
                        return Err(Falha::Erro(
                            ErroUm::novo(linha, "ligacao requer texto e endereço")
                                .com_dica(
                                    "assim: elemento(\"ligacao\", \"clique aqui\", \"https://exemplo.com\")",
                                ),
                        ));
                    };
                    validar_endereco(&endereco, linha, "ligacao")?;
                    campos.push(("endereco", Valor::Texto(endereco)));
                }
                Ok(mapa_um("elemento", campos))
            }
            "imagem" => {
                falta(1)?;
                let endereco = arg_texto(&args, 0, nome, linha)?;
                validar_endereco(&endereco, linha, "imagem")?;
                let descrição = if args.len() > 1 {
                    arg_texto(&args, 1, nome, linha)?
                } else {
                    String::new()
                };
                Ok(mapa_um(
                    "elemento",
                    vec![
                        ("_um_tipo", Valor::Texto("elemento".to_string())),
                        ("tipo", Valor::Texto("imagem".to_string())),
                        ("texto", Valor::Texto(String::new())),
                        ("endereco", Valor::Texto(endereco)),
                        ("descrição", Valor::Texto(descrição)),
                        (
                            "filhos",
                            Valor::Lista(Rc::new(RefCell::new(Vec::new()))),
                        ),
                        (
                            "estilos",
                            Valor::Lista(Rc::new(RefCell::new(Vec::new()))),
                        ),
                    ],
                ))
            }
            "estilo" => {
                falta(3)?;
                if !eh_do_tipo(&args[0], "elemento") && !eh_do_tipo(&args[0], "pagina") {
                    return Err(Falha::erro(
                        linha,
                        "estilo requer um elemento ou uma página da extensão estilo",
                    ));
                }
                let propriedade =
                    propriedade_css(&arg_texto(&args, 1, nome, linha)?, linha)?;
                let valor_bruto = match &args[2] {
                    Valor::Numero(n) => fmt_numero(*n),
                    outro => mostrar_valor(outro),
                };
                let valor = valor_css(&propriedade, &valor_bruto, linha)?;
                aplicar_estilo(&args[0], &propriedade, &valor);
                Ok(args[0].clone())
            }
            "pagina_adicionar" => {
                falta(2)?;
                if !eh_do_tipo(&args[0], "pagina") {
                    return Err(Falha::erro(
                        linha,
                        "pagina_adicionar requer uma página criada com pagina_nova(...)",
                    ));
                }
                if !eh_do_tipo(&args[1], "elemento") {
                    return Err(Falha::erro(
                        linha,
                        "pagina_adicionar requer um elemento criado com elemento(...) ou imagem(...)",
                    ));
                }
                acrescentar_elemento(&args[0], "elementos", args[1].clone());
                Ok(args[0].clone())
            }
            "adicionar_elemento" => {
                falta(2)?;
                if !eh_do_tipo(&args[0], "elemento") {
                    return Err(Falha::erro(
                        linha,
                        "adicionar_elemento requer uma caixa criada com elemento(\"caixa\")",
                    ));
                }
                if !eh_do_tipo(&args[1], "elemento") {
                    return Err(Falha::erro(
                        linha,
                        "adicionar_elemento requer um elemento criado com elemento(...) ou imagem(...)",
                    ));
                }
                acrescentar_elemento(&args[0], "filhos", args[1].clone());
                Ok(args[0].clone())
            }
            "pagina_html" => {
                falta(1)?;
                Ok(Valor::Texto(pagina_para_html(&args[0], linha)?))
            }
            "pagina_salvar" => {
                falta(2)?;
                let html = pagina_para_html(&args[0], linha)?;
                let caminho_texto = arg_texto(&args, 1, nome, linha)?;
                let caminho = {
                    let p = PathBuf::from(&caminho_texto);
                    if p.is_absolute() {
                        p
                    } else {
                        self.pasta_base.join(p)
                    }
                };
                if let Some(pasta) = caminho.parent() {
                    if !pasta.as_os_str().is_empty() {
                        let _ = std::fs::create_dir_all(pasta);
                    }
                }
                std::fs::write(&caminho, html)
                    .map(|_| Valor::SimNao(true))
                    .map_err(|e| {
                        Falha::erro(
                            linha,
                            format!(
                                "não foi possível salvar a página em \"{}\": {}",
                                caminho_texto, e
                            ),
                        )
                    })
            }
            "cor" => {
                falta(1)?;
                Ok(Valor::Texto(cor_hex(
                    &arg_texto(&args, 0, nome, linha)?,
                    linha,
                )?))
            }
            // ---- extensao servidor (importar + "servidor") ----
            "servidor_ligar" => {
                falta(2)?;
                let porta = arg_numero(&args, 0, nome, linha)?;
                if !(0.0..=65535.0).contains(&porta) {
                    return Err(Falha::erro(
                        linha,
                        "a porta do servidor deve ficar entre 0 e 65535 (exemplo: 8080)",
                    ));
                }
                let conteudo = conteudo_servidor_de_valor(&args[1], linha)?;
                // servidor_ligar(porta, conteudo[, visitas[, endereco]])
                let mut visitas: Option<u64> = None;
                let mut endereco = "127.0.0.1".to_string();
                for extra in args.iter().skip(2) {
                    match extra {
                        Valor::Numero(n) if *n > 0.0 => visitas = Some(*n as u64),
                        Valor::Texto(t) => endereco = t.clone(),
                        Valor::Nada => {}
                        outro => {
                            return Err(Falha::erro(
                                linha,
                                format!(
                                    "servidor_ligar: parametro não reconhecido: {}",
                                    mostrar_valor(outro)
                                ),
                            ))
                        }
                    }
                }
                self.servir(porta as u16, &endereco, conteudo, visitas, linha)
            }
            "servidor_pagina" => {
                falta(2)?;
                let porta = arg_numero(&args, 0, nome, linha)?;
                if !(0.0..=65535.0).contains(&porta) {
                    return Err(Falha::erro(
                        linha,
                        "a porta do servidor deve ficar entre 0 e 65535 (exemplo: 8080)",
                    ));
                }
                if !eh_do_tipo(&args[1], "pagina") {
                    return Err(Falha::Erro(
                        ErroUm::novo(
                            linha,
                            "servidor_pagina requer uma página da extensão estilo",
                        )
                        .com_dica(
                            "importe as duas extensoes: importar + \"estilo\" e importar + \"servidor\"; crie a página com pagina_nova(...)",
                        ),
                    ));
                }
                let conteudo = conteudo_servidor_de_valor(&args[1], linha)?;
                let visitas = match args.get(2) {
                    Some(Valor::Numero(n)) if *n > 0.0 => Some(*n as u64),
                    _ => None,
                };
                self.servir(porta as u16, "127.0.0.1", conteudo, visitas, linha)
            }
            "servidor_arquivos" => {
                falta(2)?;
                let porta = arg_numero(&args, 0, nome, linha)?;
                if !(0.0..=65535.0).contains(&porta) {
                    return Err(Falha::erro(
                        linha,
                        "a porta do servidor deve ficar entre 0 e 65535 (exemplo: 8080)",
                    ));
                }
                let pasta_texto = arg_texto(&args, 1, nome, linha)?;
                let pasta = {
                    let p = PathBuf::from(&pasta_texto);
                    if p.is_absolute() {
                        p
                    } else {
                        self.pasta_base.join(p)
                    }
                };
                if !pasta.is_dir() {
                    return Err(Falha::Erro(
                        ErroUm::novo(
                            linha,
                            format!("pasta não localizada: \"{}\"", pasta_texto),
                        )
                        .com_dica(
                            "assim: servidor_arquivos(8080, \"minha-pasta\") serve os arquivos dessa pasta, com index.html na raiz",
                        ),
                    ));
                }
                let visitas = match args.get(2) {
                    Some(Valor::Numero(n)) if *n > 0.0 => Some(*n as u64),
                    _ => None,
                };
                self.servir(
                    porta as u16,
                    "127.0.0.1",
                    ConteudoServidor::Arquivos(pasta),
                    visitas,
                    linha,
                )
            }
            "servidor_buscar" => {
                falta(1)?;
                let url = arg_texto(&args, 0, nome, linha)?;
                let resposta = buscar_http_local(&url, linha)?;
                Ok(mapa_resposta(resposta))
            }
            "localhost_buscar" => {
                falta(1)?;
                let porta = arg_numero(&args, 0, nome, linha)? as u16;
                let caminho = if args.len() > 1 {
                    arg_texto(&args, 1, nome, linha)?
                } else {
                    "/".to_string()
                };
                let caminho = if caminho.starts_with('/') {
                    caminho
                } else {
                    format!("/{}", caminho)
                };
                let url = format!("http://localhost:{}{}", porta, caminho);
                let resposta = buscar_http_local(&url, linha)?;
                Ok(mapa_resposta(resposta))
            }
            _ => Err(Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!("magia ou utilidade não reconhecida: \"{}\"", nome),
                )
.com_dica("verifique o nome no dicionary.md ou defina uma magia: magia nome() ... fim"),
            )),
        }
    }
}

fn mapa_resposta(resposta: (u32, String)) -> Valor {
    let objeto = Objeto {
        nome: None,
        campos: vec![
            (
                "status".to_string(),
                Rc::new(RefCell::new(Valor::Numero(resposta.0 as f64))),
            ),
            (
                "corpo".to_string(),
                Rc::new(RefCell::new(Valor::Texto(resposta.1))),
            ),
        ],
    };
    Valor::Objeto(Rc::new(RefCell::new(objeto)))
}

/// Requisição HTTP/HTTPS usando o `curl` do sistema.
/// A biblioteca padrão do Rust não tem TLS, então a UM usa o curl quando ele
/// existe (no Termux: pkg install curl) e avisa com clareza quando não existe.
fn requisicao(
    metodo: &str,
    url: &str,
    corpo: Option<&str>,
    cabecalhos: &[(String, String)],
    linha: usize,
) -> Resultado<(u32, String)> {
    let mut comando = std::process::Command::new("curl");
    comando
.args(["-sS", "-L", "--max-time", "30", "-X", metodo])
.arg("-w")
.arg("\n%{http_code}");
    for (nome, valor) in cabecalhos {
        comando.arg("-H").arg(format!("{}: {}", nome, valor));
    }
    if corpo.is_some() {
        comando.args(["--data-binary", "@-"]);
    }
    comando.arg(url);
    comando.stdin(std::process::Stdio::piped());
    comando.stdout(std::process::Stdio::piped());
    comando.stderr(std::process::Stdio::piped());
    let mut filho = comando.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Falha::Erro(
                ErroUm::novo(linha, "para acesso à internet, a UM requer o curl, que não está instalado").com_dica("no Termux: pkg install curl; no Linux: instale o pacote curl"))
        } else {
            Falha::erro(linha, format!("não foi possível executar o curl: {}", e))
        }
    })?;
    if let Some(corpo) = corpo {
        if let Some(mut entrada) = filho.stdin.take() {
            let _ = entrada.write_all(corpo.as_bytes());
        }
    }
    let saida = filho
.wait_with_output()
.map_err(|e| Falha::erro(linha, format!("a requisição falhou: {}", e)))?;
    if !saida.status.success() {
        let erro = String::from_utf8_lossy(&saida.stderr).trim().to_string();
        return Err(Falha::erro(
            linha,
            format!("resposta de rede inválida: {}", erro),
        ));
    }
    let texto = String::from_utf8_lossy(&saida.stdout).to_string();
    match texto.rfind('\n') {
        Some(pos) => {
            let status: u32 = texto[pos + 1..].trim().parse().unwrap_or(0);
            Ok((status, texto[..pos].to_string()))
        }
        None => Ok((0, texto)),
    }
}

fn data_hora(formato: &str) -> String {
    // Utiliza o comando `date` do sistema para obter a hora local.
    if let Ok(saida) = std::process::Command::new("date")
.arg(format!("+{}", formato))
.output()
    {
        if saida.status.success() {
            let texto = String::from_utf8_lossy(&saida.stdout).trim().to_string();
            if !texto.is_empty() {
                return texto;
            }
        }
    }
    // Sem `date` (ex.: Windows): calcula em UTC a partir do relógio do sistema.
    let segundos = SystemTime::now()
.duration_since(UNIX_EPOCH)
.map(|d| d.as_secs() as i64)
.unwrap_or(0);
    let dias = segundos.div_euclid(86400);
    let resto = segundos.rem_euclid(86400);
    let (ano, mes, dia) = civil_de_dias(dias);
    let (h, m, s) = (resto / 3600, (resto % 3600) / 60, resto % 60);
    match formato {
        "%Y-%m-%d" => format!("{:04}-{:02}-{:02}", ano, mes, dia),
        "%H:%M:%S" => format!("{:02}:{:02}:{:02}", h, m, s),
        _ => format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            ano, mes, dia, h, m, s
        ),
    }
}

fn civil_de_dias(dias: i64) -> (i64, u32, u32) {
    // Algoritmo de Howard Hinnant para conversão de dias desde 1970 em data.
    let z = dias + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let ano = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if mes <= 2 { ano + 1 } else { ano }, mes, dia)
}

// ---------------------------------------------------------------- JSON

pub fn valor_para_json(valor: &Valor, profundidade: usize) -> Resultado<String> {
    if profundidade > 50 {
        return Err(Falha::erro(
            0,
            "o valor excede a profundidade permitida para conversão em JSON (possível referência circular)",
        ));
    }
    Ok(match valor {
        Valor::Nada => "null".to_string(),
        Valor::SimNao(b) => b.to_string(),
        Valor::Numero(n) => fmt_numero(*n),
        Valor::Texto(t) => json_texto(t),
        Valor::Lista(l) => {
            let mut partes = Vec::new();
            for item in l.borrow().iter() {
                partes.push(valor_para_json(item, profundidade + 1)?);
            }
            format!("[{}]", partes.join(","))
        }
        Valor::Objeto(o) => {
            let mut partes = Vec::new();
            for (k, c) in &o.borrow().campos {
                partes.push(format!(
                    "{}:{}",
                    json_texto(k),
                    valor_para_json(&c.borrow(), profundidade + 1)?
                ));
            }
            format!("{{{}}}", partes.join(","))
        }
    })
}

fn json_texto(t: &str) -> String {
    let mut s = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

pub fn json_para_valor(texto: &str) -> Result<Valor, String> {
    let chars: Vec<char> = texto.chars().collect();
    let mut pos = 0usize;
    let valor = json_valor(&chars, &mut pos)?;
    json_pular_espacos(&chars, &mut pos);
    if pos < chars.len() {
        return Err("sobrou coisa depois do fim do JSON".to_string());
    }
    Ok(valor)
}

fn json_pular_espacos(chars: &[char], pos: &mut usize) {
    while *pos < chars.len() && chars[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn json_valor(chars: &[char], pos: &mut usize) -> Result<Valor, String> {
    json_pular_espacos(chars, pos);
    if *pos >= chars.len() {
        return Err("o JSON acabou no meio".to_string());
    }
    match chars[*pos] {
        '{' => {
            *pos += 1;
            let mut objeto = Objeto {
                nome: None,
                campos: Vec::new(),
            };
            json_pular_espacos(chars, pos);
            if *pos < chars.len() && chars[*pos] == '}' {
                *pos += 1;
                return Ok(Valor::Objeto(Rc::new(RefCell::new(objeto))));
            }
            loop {
                json_pular_espacos(chars, pos);
                let chave = match json_valor(chars, pos)? {
                    Valor::Texto(t) => t,
                    _ => return Err("a chave do mapa precisa ser texto".to_string()),
                };
                json_pular_espacos(chars, pos);
                if *pos >= chars.len() || chars[*pos]!= ':' {
                    return Err("faltou o: depois da chave".to_string());
                }
                *pos += 1;
                let valor = json_valor(chars, pos)?;
                objeto
.campos
.push((chave, Rc::new(RefCell::new(valor))));
                json_pular_espacos(chars, pos);
                if *pos < chars.len() && chars[*pos] == ',' {
                    *pos += 1;
                    continue;
                }
                if *pos < chars.len() && chars[*pos] == '}' {
                    *pos += 1;
                    break;
                }
                return Err("faltou fechar o mapa com }".to_string());
            }
            Ok(Valor::Objeto(Rc::new(RefCell::new(objeto))))
        }
        '[' => {
            *pos += 1;
            let mut itens = Vec::new();
            json_pular_espacos(chars, pos);
            if *pos < chars.len() && chars[*pos] == ']' {
                *pos += 1;
                return Ok(Valor::Lista(Rc::new(RefCell::new(itens))));
            }
            loop {
                itens.push(json_valor(chars, pos)?);
                json_pular_espacos(chars, pos);
                if *pos < chars.len() && chars[*pos] == ',' {
                    *pos += 1;
                    continue;
                }
                if *pos < chars.len() && chars[*pos] == ']' {
                    *pos += 1;
                    break;
                }
                return Err("faltou fechar a lista com ]".to_string());
            }
            Ok(Valor::Lista(Rc::new(RefCell::new(itens))))
        }
        '"' => {
            *pos += 1;
            let mut s = String::new();
            loop {
                if *pos >= chars.len() {
                    return Err("texto do JSON não encerrado".to_string());
                }
                let c = chars[*pos];
                *pos += 1;
                match c {
                    '"' => break,
                    '\\' => {
                        if *pos >= chars.len() {
                            return Err("o JSON acabou no meio de um escape".to_string());
                        }
                        let e = chars[*pos];
                        *pos += 1;
                        match e {
                            'n' => s.push('\n'),
                            't' => s.push('\t'),
                            'r' => s.push('\r'),
                            'u' => {
                                if *pos + 4 > chars.len() {
                                    return Err("escape unicode incompleto".to_string());
                                }
                                let hex: String = chars[*pos..*pos + 4].iter().collect();
                                *pos += 4;
                                let codigo = u32::from_str_radix(&hex, 16)
.map_err(|_| "escape unicode estranho".to_string())?;
                                s.push(char::from_u32(codigo).unwrap_or('�'));
                            }
                            outro => s.push(outro),
                        }
                    }
                    outro => s.push(outro),
                }
            }
            Ok(Valor::Texto(s))
        }
        't' | 'f' | 'n' => {
            let resto: String = chars[*pos..].iter().take(5).collect();
            if resto.starts_with("true") {
                *pos += 4;
                Ok(Valor::SimNao(true))
            } else if resto.starts_with("false") {
                *pos += 5;
                Ok(Valor::SimNao(false))
            } else if resto.starts_with("null") {
                *pos += 4;
                Ok(Valor::Nada)
            } else {
                Err("palavra estranha no JSON".to_string())
            }
        }
        _ => {
            let inicio = *pos;
            while *pos < chars.len()
                && (chars[*pos].is_ascii_digit()
                    || matches!(chars[*pos], '-' | '+' | '.' | 'e' | 'E'))
            {
                *pos += 1;
            }
            if inicio == *pos {
                return Err(format!("trecho de JSON não reconhecido: '{}'", chars[*pos]));
            }
            let numero: String = chars[inicio..*pos].iter().collect();
            numero
.parse::<f64>()
.map(Valor::Numero)
.map_err(|_| format!("número inválido no JSON: {}", numero))
        }
    }
}

// ---------------------------------------------------------------- extensao estilo
//
// importar + "estilo": HTML e CSS misturados na UM. A pessoa monta a página
// com magias (pagina_nova, elemento, imagem, estilo...) e a UM gera um
// unico arquivo .html com o CSS embutido em <style>, sem arquivos .css e
// .html separados escritos a mao.

fn mapa_um(tipo: &str, campos: Vec<(&str, Valor)>) -> Valor {
    Valor::Objeto(Rc::new(RefCell::new(Objeto {
        nome: Some(tipo.to_string()),
        campos: campos
            .into_iter()
            .map(|(k, v)| (k.to_string(), Rc::new(RefCell::new(v))))
            .collect(),
    })))
}

fn campo_valor(valor: &Valor, chave: &str) -> Option<Valor> {
    match valor {
        Valor::Objeto(o) => o
            .borrow()
            .campos
            .iter()
            .find(|(k, _)| k == chave)
            .map(|(_, c)| c.borrow().clone()),
        _ => None,
    }
}

fn campo_texto(valor: &Valor, chave: &str) -> Option<String> {
    match campo_valor(valor, chave) {
        Some(Valor::Texto(t)) => Some(t),
        _ => None,
    }
}

fn definir_campo(valor: &Valor, chave: &str, novo: Valor) {
    if let Valor::Objeto(o) = valor {
        let mut objeto = o.borrow_mut();
        if let Some((_, celula)) = objeto.campos.iter().find(|(k, _)| k == chave) {
            *celula.borrow_mut() = novo;
        } else {
            objeto
                .campos
                .push((chave.to_string(), Rc::new(RefCell::new(novo))));
        }
    }
}

fn eh_do_tipo(valor: &Valor, tipo: &str) -> bool {
    campo_texto(valor, "_um_tipo").as_deref() == Some(tipo)
}

fn escapar_html(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escapar_atributo(texto: &str) -> String {
    escapar_html(texto).replace('"', "&quot;")
}

/// Enderecos aceitos em imagem/ligacao: relativo, http://, https:// e
/// data:image/. Esquemas perigosos (javascript: e afins) sao recusados.
fn validar_endereco(endereco: &str, linha: usize, contexto: &str) -> Resultado<()> {
    let limpo = endereco.trim();
    let baixo = limpo.to_ascii_lowercase();
    if limpo.is_empty() {
        return Err(Falha::erro(
            linha,
            format!("{} requer um endereço não vazio", contexto),
        ));
    }
    if baixo.starts_with("http://")
        || baixo.starts_with("https://")
        || baixo.starts_with("data:image/")
        || baixo.starts_with('#')
        || baixo.starts_with('/')
        || baixo.starts_with("./")
        || baixo.starts_with("../")
    {
        return Ok(());
    }
    // Relativo sem esquema: nao tem ':' antes de qualquer '/'.
    let pos_dois_pontos = baixo.find(':');
    let pos_barra = baixo.find('/');
    let tem_esquema = match (pos_dois_pontos, pos_barra) {
        (Some(c), Some(b)) => c < b,
        (Some(_), None) => true,
        _ => false,
    };
    if !tem_esquema {
        return Ok(());
    }
    Err(Falha::Erro(
        ErroUm::novo(
            linha,
            format!("endereco não permitido em {}: \"{}\"", contexto, endereco),
        )
        .com_dica(
            "enderecos aceitos: arquivo relativo (\"foto.png\"), https://, http:// e data:image/. \
             Esquemas como javascript: sao recusados por seguranca",
        ),
    ))
}

/// Cores nomeadas em portugues (e formas em ingles/espanhol) viram hex.
fn cor_nomeada(nome: &str) -> Option<&'static str> {
    Some(match norm(nome).replace('-', "_").as_str() {
        "rosa" | "pink" => "#ff8fab",
        "rosa_claro" | "light_pink" | "rosa_clara" => "#ffd6e0",
        "rosa_choque" | "hot_pink" | "rosa_fuerte" => "#ff2e88",
        "vermelho" | "red" | "rojo" => "#e63946",
        "azul" | "blue" => "#4361ee",
        "azul_claro" | "light_blue" | "celeste" => "#8ecae6",
        "verde" | "green" => "#2a9d8f",
        "amarelo" | "yellow" | "amarillo" => "#ffd60a",
        "roxo" | "purple" | "morado" => "#7b2cbf",
        "laranja" | "orange" | "naranja" => "#fb8500",
        "marrom" | "brown" | "marron" => "#7f5539",
        "dourado" | "gold" | "dorado" => "#d4af37",
        "preto" | "black" | "negro" => "#1a1a1a",
        "branco" | "white" | "blanco" => "#ffffff",
        "cinza" | "gray" | "grey" | "gris" => "#8d99ae",
        "transparente" | "transparent" => "transparent",
        _ => return None,
    })
}

fn cor_hex(nome: &str, linha: usize) -> Resultado<String> {
    let limpo = nome.trim();
    if let Some(hex) = cor_nomeada(limpo) {
        return Ok(hex.to_string());
    }
    let baixo = limpo.to_ascii_lowercase();
    if baixo.starts_with('#')
        || baixo.starts_with("rgb(")
        || baixo.starts_with("rgba(")
        || baixo.starts_with("hsl(")
        || baixo.starts_with("hsla(")
    {
        return Ok(limpo.to_string());
    }
    // Nome de cor do proprio CSS (pink, crimson, teal...): passa direto.
    if !limpo.is_empty()
        && limpo
            .chars()
            .all(|c| c.is_ascii_alphabetic())
    {
        return Ok(baixo);
    }
    Err(Falha::Erro(
        ErroUm::novo(linha, format!("cor não reconhecida: \"{}\"", nome)).com_dica(
            "cores nomeadas: rosa, rosa_claro, rosa_choque, vermelho, azul, verde, amarelo, \
             roxo, laranja, marrom, dourado, preto, branco, cinza, transparente; \
             ou escreva o hex, como \"#ff2e88\"",
        ),
    ))
}

/// Troca nomes de cores em portugues dentro de um valor de estilo
/// (ex.: borda "2px solid rosa" vira "2px solid #ff8fab").
fn traduzir_cores_no_valor(valor: &str) -> String {
    valor
        .split(' ')
        .map(|parte| cor_nomeada(parte).map(|h| h.to_string()).unwrap_or_else(|| parte.to_string()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Propriedade de estilo em portugues -> propriedade CSS. Propriedade CSS
/// real com hifen (ex.: "letter-spacing") passa direto, para versatilidade.
fn propriedade_css(nome: &str, linha: usize) -> Resultado<String> {
    let chave = norm(nome).replace('-', "_");
    let css = match chave.as_str() {
        "cor" | "color" => "color",
        "fundo" | "background" | "cor_fundo" | "background_color" | "fondo" => {
            "background-color"
        }
        "imagem_fundo" | "background_image" => "background-image",
        "tamanho" | "font_size" | "tamano" => "font-size",
        "fonte" | "font_family" | "fuente" => "font-family",
        "alinhamento" | "text_align" | "alineacion" => "text-align",
        "largura" | "width" | "ancho" => "width",
        "altura" | "height" | "alto" => "height",
        "largura_maxima" | "max_width" | "ancho_maximo" => "max-width",
        "largura_minima" | "min_width" | "ancho_minimo" => "min-width",
        "altura_maxima" | "max_height" | "alto_maximo" => "max-height",
        "altura_minima" | "min_height" | "alto_minimo" => "min-height",
        "margem" | "margin" | "margen" => "margin",
        "preenchimento" | "padding" | "relleno" => "padding",
        "cantos" | "border_radius" | "esquinas" => "border-radius",
        "borda" | "border" | "borde" => "border",
        "sombra" | "box_shadow" => "box-shadow",
        "peso" | "font_weight" => "font-weight",
        "posicao" | "position" | "posicion" => "position",
        "exibicao" | "display" | "visualizacion" => "display",
        "espacamento_entre" | "gap" | "espacio_entre" => "gap",
        "espacamento_letras" | "letter_spacing" => "letter-spacing",
        "altura_linha" | "line_height" => "line-height",
        "estilo_fonte" | "font_style" => "font-style",
        "decoracao" | "text_decoration" => "text-decoration",
        "opacidade" | "opacity" | "opacidad" => "opacity",
        "cursor" => "cursor",
        "transbordo" | "overflow" => "overflow",
        "alinhar_itens" | "align_items" => "align-items",
        "justificar" | "justify_content" => "justify-content",
        "direcao" | "flex_direction" | "direccion" => "flex-direction",
        "flexivel" | "flex" => "flex",
        "cima" | "top" | "arriba" => "top",
        "baixo" | "bottom" | "abajo" => "bottom",
        "esquerda" | "left" | "izquierda" => "left",
        "direita" | "right" | "derecha" => "right",
        "camada" | "z_index" => "z-index",
        "transformacao" | "transform" => "transform",
        "transicao" | "transition" => "transition",
        _ => {
            // Passagem direta de propriedade CSS real com hifen.
            if nome.contains('-')
                && nome
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '-')
            {
                return Ok(nome.to_string());
            }
            return Err(Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!("propriedade de estilo não reconhecida: \"{}\"", nome),
                )
                .com_dica(
                    "propriedades em portugues: cor, fundo, tamanho, fonte, alinhamento, largura, \
                     altura, largura_maxima, margem, preenchimento, cantos, borda, sombra, peso, \
                     posicao, exibicao, espacamento_entre; ou uma propriedade CSS real com hifen, \
                     como \"letter-spacing\"",
                ),
            ));
        }
    };
    Ok(css.to_string())
}

fn valor_css(propriedade: &str, valor: &str, linha: usize) -> Resultado<String> {
    let limpo = valor.trim();
    if limpo.is_empty()
        || limpo.contains(['<', '>', ';', '{', '}'])
        || limpo.to_ascii_lowercase().contains("javascript:")
        || limpo.to_ascii_lowercase().contains("expression(")
    {
        return Err(Falha::erro(
            linha,
            format!("valor de estilo não permitido: \"{}\"", valor),
        ));
    }
    // Palavras de valor em portugues viram a palavra do CSS.
    let traduzido = match norm(limpo).as_str() {
        "centro" | "center" => "center".to_string(),
        "esquerda" | "left" | "izquierda" => "left".to_string(),
        "direita" | "right" | "derecha" => "right".to_string(),
        "justificado" | "justify" => "justify".to_string(),
        "negrito" | "bold" => "bold".to_string(),
        "normal" => "normal".to_string(),
        "italico" | "italic" => "italic".to_string(),
        "nenhum" | "none" | "ninguno" => "none".to_string(),
        "bloco" | "block" | "bloque" => "block".to_string(),
        "flexivel" | "flex" => "flex".to_string(),
        "grade" | "grid" => "grid".to_string(),
        "fixo" | "fixed" | "fijo" => "fixed".to_string(),
        "absoluto" | "absolute" => "absolute".to_string(),
        "relativo" | "relative" => "relative".to_string(),
        "coluna" | "column" | "columna" => "column".to_string(),
        "linha" | "row" | "fila" => "row".to_string(),
        _ => traduzir_cores_no_valor(limpo),
    };
    let _ = propriedade;
    Ok(traduzido)
}

fn estilos_de(valor: &Valor) -> Vec<(String, String)> {
    let mut saida = Vec::new();
    if let Some(Valor::Lista(lista)) = campo_valor(valor, "estilos") {
        for item in lista.borrow().iter() {
            if let Valor::Lista(par) = item {
                let par = par.borrow();
                if let (Some(Valor::Texto(p)), Some(Valor::Texto(v))) =
                    (par.first(), par.get(1))
                {
                    saida.push((p.clone(), v.clone()));
                }
            }
        }
    }
    saida
}

fn aplicar_estilo(alvo: &Valor, propriedade: &str, valor: &str) {
    let mut estilos = estilos_de(alvo);
    if let Some(existente) = estilos.iter_mut().find(|(p, _)| p == propriedade) {
        existente.1 = valor.to_string();
    } else {
        estilos.push((propriedade.to_string(), valor.to_string()));
    }
    let lista: Vec<Valor> = estilos
        .into_iter()
        .map(|(p, v)| {
            Valor::Lista(Rc::new(RefCell::new(vec![
                Valor::Texto(p),
                Valor::Texto(v),
            ])))
        })
        .collect();
    definir_campo(alvo, "estilos", Valor::Lista(Rc::new(RefCell::new(lista))));
}

fn lista_de_elementos(valor: &Valor, chave: &str) -> Vec<Valor> {
    match campo_valor(valor, chave) {
        Some(Valor::Lista(lista)) => lista.borrow().clone(),
        _ => Vec::new(),
    }
}

fn acrescentar_elemento(alvo: &Valor, chave: &str, elemento: Valor) {
    let mut elementos = lista_de_elementos(alvo, chave);
    elementos.push(elemento);
    definir_campo(
        alvo,
        chave,
        Valor::Lista(Rc::new(RefCell::new(elementos))),
    );
}

/// Tipo de elemento em portugues/ingles/espanhol -> marca HTML.
fn marca_do_elemento(tipo: &str) -> Option<&'static str> {
    Some(match norm(tipo).replace('-', "_").as_str() {
        "titulo" | "title" | "h1" => "h1",
        "subtitulo" | "subtitle" | "h2" => "h2",
        "texto" | "text" | "paragrafo" | "paragraph" | "p" => "p",
        "caixa" | "box" | "caja" | "div" | "secao" | "section" => "div",
        "botao" | "button" | "boton" => "button",
        "ligacao" | "link" | "enlace" | "a" => "a",
        "separador" | "separator" | "hr" => "hr",
        "imagem" | "image" | "imagen" | "img" => "img",
        "lista" | "list" | "ul" => "ul",
        "item" | "li" => "li",
        _ => return None,
    })
}

fn coletar_estilos_elementos(
    elementos: &[Valor],
    contador: &mut usize,
    regras: &mut Vec<String>,
) {
    for elemento in elementos {
        *contador += 1;
        let classe = format!("um-elemento-{}", contador);
        let estilos = estilos_de(elemento);
        if !estilos.is_empty() {
            let corpo: Vec<String> = estilos
                .iter()
                .map(|(p, v)| format!("{}: {};", p, v))
                .collect();
            regras.push(format!(".{} {{ {} }}", classe, corpo.join(" ")));
        }
        let filhos = lista_de_elementos(elemento, "filhos");
        coletar_estilos_elementos(&filhos, contador, regras);
    }
}

fn renderizar_elemento(elemento: &Valor, contador: &mut usize, linha: usize) -> Resultado<String> {
    *contador += 1;
    let classe = format!("um-elemento-{}", contador);
    let tipo = campo_texto(elemento, "tipo").unwrap_or_else(|| "texto".to_string());
    let marca = marca_do_elemento(&tipo).unwrap_or("p");
    let texto = campo_texto(elemento, "texto").unwrap_or_default();
    if marca == "hr" {
        return Ok(format!("<hr class=\"{}\">", classe));
    }
    if marca == "img" {
        let endereco = campo_texto(elemento, "endereco").unwrap_or_default();
        validar_endereco(&endereco, linha, "imagem")?;
        let descrição = campo_texto(elemento, "descrição").unwrap_or_default();
        return Ok(format!(
            "<img class=\"{}\" src=\"{}\" alt=\"{}\">",
            classe,
            escapar_atributo(&endereco),
            escapar_atributo(&descrição)
        ));
    }
    let mut dentro = escapar_html(&texto);
    for filho in lista_de_elementos(elemento, "filhos") {
        dentro.push_str(&renderizar_elemento(&filho, contador, linha)?);
    }
    if marca == "a" {
        let endereco = campo_texto(elemento, "endereco").unwrap_or_default();
        validar_endereco(&endereco, linha, "ligacao")?;
        return Ok(format!(
            "<a class=\"{}\" href=\"{}\">{}</a>",
            classe,
            escapar_atributo(&endereco),
            dentro
        ));
    }
    Ok(format!(
        "<{marca} class=\"{classe}\">{dentro}</{marca}>",
        marca = marca,
        classe = classe,
        dentro = dentro
    ))
}

/// Gera o HTML completo da página: doctype, lang pt-BR, meta viewport,
/// titulo escapado, CSS embutido em <style> com classes geradas e o corpo.
fn pagina_para_html(pagina: &Valor, linha: usize) -> Resultado<String> {
    if !eh_do_tipo(pagina, "pagina") {
        return Err(Falha::Erro(
            ErroUm::novo(linha, "isto não é uma página da extensão estilo").com_dica(
                "crie a página com: a \"pagina\" eh igual a (pagina_nova(\"Minha página\"))",
            ),
        ));
    }
    let titulo = campo_texto(pagina, "titulo").unwrap_or_else(|| "Minha página".to_string());
    let elementos = lista_de_elementos(pagina, "elementos");
    let mut regras: Vec<String> = vec![
        "body { font-family: system-ui, sans-serif; margin: 24px; line-height: 1.5; }"
            .to_string(),
        "img { max-width: 100%; }".to_string(),
        "button { cursor: pointer; }".to_string(),
    ];
    let estilos_pagina = estilos_de(pagina);
    if !estilos_pagina.is_empty() {
        let corpo: Vec<String> = estilos_pagina
            .iter()
            .map(|(p, v)| format!("{}: {};", p, v))
            .collect();
        regras.push(format!("body.um-pagina {{ {} }}", corpo.join(" ")));
    }
    let mut contador = 0usize;
    coletar_estilos_elementos(&elementos, &mut contador, &mut regras);
    let mut contador = 0usize;
    let mut corpo = String::new();
    for elemento in &elementos {
        corpo.push_str(&renderizar_elemento(elemento, &mut contador, linha)?);
        corpo.push('\n');
    }
    Ok(format!(
        "<!DOCTYPE html>\n<html lang=\"pt-BR\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{}</title>\n<style>\n{}\n</style>\n</head>\n\
         <body class=\"um-pagina\">\n{}</body>\n</html>\n",
        escapar_html(&titulo),
        regras.join("\n"),
        corpo
    ))
}


// ---------------------------------------------------------------- extensao servidor
//
// importar + "servidor": servidor HTTP local real, com TcpListener da
// biblioteca padrao, sem crates. Por padrao escuta somente em 127.0.0.1
// (localhost); o endereco "0.0.0.0" expoe na rede local e deve ser usado
// com cuidado. O servidor bloqueia o programa ate Ctrl+C, ou ate atender
// o numero de visitas informado, quando ele e dado.

enum ConteudoServidor {
    /// (corpo, tipo de conteudo)
    Fixo(Vec<u8>, String),
    /// rotas: caminho -> (corpo, tipo de conteudo)
    Rotas(Vec<(String, Vec<u8>, String)>),
    /// pasta de arquivos estaticos locais
    Arquivos(PathBuf),
}

fn conteudo_de_valor(valor: &Valor, linha: usize) -> Resultado<(Vec<u8>, String)> {
    match valor {
        Valor::Texto(texto) => {
            if texto.trim_start().starts_with('<') {
                Ok((texto.clone().into_bytes(), "text/html; charset=utf-8".to_string()))
            } else {
                Ok((texto.clone().into_bytes(), "text/plain; charset=utf-8".to_string()))
            }
        }
        _ if eh_do_tipo(valor, "pagina") => Ok((
            pagina_para_html(valor, linha)?.into_bytes(),
            "text/html; charset=utf-8".to_string(),
        )),
        outro => Ok((
            mostrar_valor(outro).into_bytes(),
            "text/plain; charset=utf-8".to_string(),
        )),
    }
}

fn conteudo_servidor_de_valor(valor: &Valor, linha: usize) -> Resultado<ConteudoServidor> {
    if let Valor::Objeto(objeto) = valor {
        if !eh_do_tipo(valor, "pagina") {
            let campos = objeto.borrow().campos.clone();
            let eh_rotas = !campos.is_empty()
                && campos.iter().all(|(k, _)| k.starts_with('/'));
            if eh_rotas {
                let mut rotas = Vec::new();
                for (caminho, celula) in campos {
                    let conteudo = conteudo_de_valor(&celula.borrow().clone(), linha)?;
                    rotas.push((caminho, conteudo.0, conteudo.1));
                }
                return Ok(ConteudoServidor::Rotas(rotas));
            }
        }
    }
    let (corpo, tipo) = conteudo_de_valor(valor, linha)?;
    Ok(ConteudoServidor::Fixo(corpo, tipo))
}

fn decodificar_url(caminho: &str) -> String {
    let bytes = caminho.as_bytes();
    let mut saida: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && (bytes[i + 1] as char).is_ascii_hexdigit()
            && (bytes[i + 2] as char).is_ascii_hexdigit()
        {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("0");
            if let Ok(valor) = u8::from_str_radix(hex, 16) {
                saida.push(valor);
                i += 3;
                continue;
            }
        }
        saida.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&saida).to_string()
}

fn tipo_mime(caminho: &Path) -> &'static str {
    match caminho
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("html") | Some("htm") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("txt") | Some("md") => "text/plain; charset=utf-8",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        _ => "application/octet-stream",
    }
}

fn responder_http(
    fluxo: &mut TcpStream,
    status: u32,
    motivo: &str,
    tipo: &str,
    corpo: &[u8],
    somente_cabecalho: bool,
) {
    let cabecalho = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        motivo,
        tipo,
        corpo.len()
    );
    let _ = fluxo.write_all(cabecalho.as_bytes());
    if !somente_cabecalho {
        let _ = fluxo.write_all(corpo);
    }
    let _ = fluxo.flush();
}

/// Atende uma conexao e devolve verdadeiro se uma resposta foi enviada.
fn atender_conexao(mut fluxo: TcpStream, conteudo: &ConteudoServidor) -> bool {
    let _ = fluxo.set_read_timeout(Some(Duration::from_secs(10)));
    let mut leitor = std::io::BufReader::new(match fluxo.try_clone() {
        Ok(clone) => clone,
        Err(_) => return false,
    });
    let mut primeira_linha = String::new();
    if leitor.read_line(&mut primeira_linha).unwrap_or(0) == 0 {
        return false;
    }
    // Consome os cabecalhos da requisicao.
    loop {
        let mut linha = String::new();
        match leitor.read_line(&mut linha) {
            Ok(0) => break,
            Ok(_) if linha == "\r\n" || linha == "\n" => break,
            Ok(_) => continue,
            Err(_) => break,
        }
    }
    let partes: Vec<&str> = primeira_linha.split_whitespace().collect();
    if partes.len() < 2 {
        responder_http(
            &mut fluxo,
            400,
            "Bad Request",
            "text/plain; charset=utf-8",
            "Requisicao não reconhecida.".as_bytes(),
            false,
        );
        return true;
    }
    let metodo = partes[0].to_ascii_uppercase();
    let caminho_bruto = partes[1].split(['?', '#']).next().unwrap_or("/");
    let caminho = decodificar_url(caminho_bruto);
    if metodo != "GET" && metodo != "HEAD" {
        responder_http(
            &mut fluxo,
            405,
            "Method Not Allowed",
            "text/plain; charset=utf-8",
            "Metodo não permitido: este servidor local responde a GET e HEAD.".as_bytes(),
            false,
        );
        return true;
    }
    let somente_cabecalho = metodo == "HEAD";
    match conteudo {
        ConteudoServidor::Fixo(corpo, tipo) => {
            responder_http(&mut fluxo, 200, "OK", tipo, corpo, somente_cabecalho);
        }
        ConteudoServidor::Rotas(rotas) => {
            match rotas.iter().find(|(rota, _, _)| rota == &caminho) {
                Some((_, corpo, tipo)) => {
                    responder_http(&mut fluxo, 200, "OK", tipo, corpo, somente_cabecalho);
                }
                None => {
                    let corpo = format!(
                        "404: rota não encontrada: {}. Rotas disponíveis: {}",
                        caminho,
                        rotas
                            .iter()
                            .map(|(r, _, _)| r.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                    responder_http(
                        &mut fluxo,
                        404,
                        "Not Found",
                        "text/plain; charset=utf-8",
                        corpo.as_bytes(),
                        somente_cabecalho,
                    );
                }
            }
        }
        ConteudoServidor::Arquivos(raiz) => {
            atender_arquivo(&mut fluxo, raiz, &caminho, somente_cabecalho);
        }
    }
    true
}

fn atender_arquivo(
    fluxo: &mut TcpStream,
    raiz: &Path,
    caminho: &str,
    somente_cabecalho: bool,
) {
    let raiz_canonica = match raiz.canonicalize() {
        Ok(r) => r,
        Err(_) => {
            responder_http(
                fluxo,
                500,
                "Internal Server Error",
                "text/plain; charset=utf-8",
                "A pasta do servidor não foi localizada.".as_bytes(),
                somente_cabecalho,
            );
            return;
        }
    };
    let relativo = caminho.trim_start_matches('/');
    let mut candidato = raiz_canonica.join(relativo);
    if candidato.is_dir() {
        candidato = candidato.join("index.html");
    }
    // Protecao contra ../: o arquivo final precisa ficar dentro da raiz.
    let canonico = match candidato.canonicalize() {
        Ok(c) => c,
        Err(_) => {
            let corpo = format!("404: arquivo não encontrado: {}", caminho);
            responder_http(
                fluxo,
                404,
                "Not Found",
                "text/plain; charset=utf-8",
                corpo.as_bytes(),
                somente_cabecalho,
            );
            return;
        }
    };
    if !canonico.starts_with(&raiz_canonica) || !canonico.is_file() {
        responder_http(
            fluxo,
            403,
            "Forbidden",
            "text/plain; charset=utf-8",
            "403: acesso recusado: o arquivo está fora da pasta servida.".as_bytes(),
            somente_cabecalho,
        );
        return;
    }
    match std::fs::read(&canonico) {
        Ok(corpo) => {
            responder_http(
                fluxo,
                200,
                "OK",
                tipo_mime(&canonico),
                &corpo,
                somente_cabecalho,
            );
        }
        Err(_) => {
            responder_http(
                fluxo,
                500,
                "Internal Server Error",
                "text/plain; charset=utf-8",
                "Não foi possível ler o arquivo.".as_bytes(),
                somente_cabecalho,
            );
        }
    }
}

/// Cliente HTTP simples por TCP nativo, para http:// (https continua pelo
/// curl existente, com buscar/internet_requisicao).
fn buscar_http_local(url: &str, linha: usize) -> Resultado<(u32, String)> {
    let baixo = url.to_ascii_lowercase();
    if baixo.starts_with("https://") {
        return Err(Falha::Erro(
            ErroUm::novo(
                linha,
                "servidor_buscar atende http:// (localhost e rede local); https requer o curl",
            )
            .com_dica("para https, utilize buscar(\"https://...\") ou internet_requisicao(...)"),
        ));
    }
    let resto = url.strip_prefix("http://").ok_or_else(|| {
        Falha::Erro(
            ErroUm::novo(linha, format!("endereco não reconhecido: \"{}\"", url))
                .com_dica("assim: servidor_buscar(\"http://localhost:8080/caminho\")"),
        )
    })?;
    let (autoridade, caminho) = match resto.find('/') {
        Some(pos) => (&resto[..pos], &resto[pos..]),
        None => (resto, "/"),
    };
    let (hospedeiro, porta) = match autoridade.rsplit_once(':') {
        Some((h, p)) => (
            h.to_string(),
            p.parse::<u16>().map_err(|_| {
                Falha::erro(linha, format!("porta não reconhecida em \"{}\"", url))
            })?,
        ),
        None => (autoridade.to_string(), 80),
    };
    let destino = if hospedeiro == "localhost" {
        "127.0.0.1".to_string()
    } else {
        hospedeiro.clone()
    };
    let mut fluxo = TcpStream::connect((destino.as_str(), porta)).map_err(|e| {
        Falha::Erro(
            ErroUm::novo(
                linha,
                format!("não foi possível ligar em {}:{} ({})", hospedeiro, porta, e),
            )
            .com_dica("verifique se o servidor local está ligado nessa porta"),
        )
    })?;
    let _ = fluxo.set_read_timeout(Some(Duration::from_secs(15)));
    let requisicao = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        caminho, autoridade
    );
    fluxo
        .write_all(requisicao.as_bytes())
        .map_err(|e| Falha::erro(linha, format!("falha ao enviar a requisição: {}", e)))?;
    let mut resposta: Vec<u8> = Vec::new();
    fluxo
        .read_to_end(&mut resposta)
        .map_err(|e| Falha::erro(linha, format!("falha ao ler a resposta: {}", e)))?;
    let texto = String::from_utf8_lossy(&resposta).to_string();
    let (cabecalhos, corpo) = match texto.split_once("\r\n\r\n") {
        Some((c, b)) => (c.to_string(), b.to_string()),
        None => (texto.clone(), String::new()),
    };
    let status: u32 = cabecalhos
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    let corpo = if cabecalhos
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        decodificar_chunked(&corpo)
    } else {
        corpo
    };
    Ok((status, corpo))
}

fn decodificar_chunked(corpo: &str) -> String {
    let mut saida = String::new();
    let mut resto = corpo;
    loop {
        let Some(pos) = resto.find("\r\n") else { break };
        let tamanho =
            usize::from_str_radix(resto[..pos].trim(), 16).unwrap_or(0);
        if tamanho == 0 {
            break;
        }
        let inicio = pos + 2;
        let fim = (inicio + tamanho).min(resto.len());
        saida.push_str(&resto[inicio..fim]);
        resto = &resto[fim.min(resto.len())..];
        resto = resto.strip_prefix("\r\n").unwrap_or(resto);
    }
    saida
}

impl Interpretador {
    /// Liga o servidor e serve ate Ctrl+C ou ate o numero de visitas.
    fn servir(
        &mut self,
        porta: u16,
        endereco: &str,
        conteudo: ConteudoServidor,
        visitas: Option<u64>,
        linha: usize,
    ) -> Resultado<Valor> {
        let ouvinte = TcpListener::bind((endereco, porta)).map_err(|e| {
            Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!(
                        "não foi possível ligar o servidor em {}:{} ({})",
                        endereco, porta, e
                    ),
                )
                .com_dica(
                    "a porta pode estar ocupada por outro programa; tente outra porta, como 8081",
                ),
            )
        })?;
        let porta_real = ouvinte
            .local_addr()
            .map(|a| a.port())
            .unwrap_or(porta);
        if endereco == "0.0.0.0" {
            self.imprimir(format!(
                "Servidor ligado em http://localhost:{}/ e exposto na rede local (0.0.0.0). Cuidado: outros aparelhos da rede podem acessar. Ctrl+C para desligar.",
                porta_real
            ));
        } else {
            self.imprimir(format!(
                "Servidor ligado em http://localhost:{}/ (somente neste aparelho). Ctrl+C para desligar.",
                porta_real
            ));
        }
        let _ = std::io::stdout().flush();
        let mut atendidas: u64 = 0;
        for conexao in ouvinte.incoming() {
            match conexao {
                Ok(fluxo) => {
                    if atender_conexao(fluxo, &conteudo) {
                        atendidas += 1;
                        if let Some(limite) = visitas {
                            if atendidas >= limite {
                                break;
                            }
                        }
                    }
                }
                Err(_) => continue,
            }
        }
        self.imprimir("Servidor desligado.".to_string());
        Ok(Valor::SimNao(true))
    }
}


// ---------------------------------------------------------------- CLI

const AJUDA: &str = "\
University M+ (UM) — linguagem de programação simples, poderosa e
universal, com sintaxe conversacional.

Utilização:
  um                      terminal interativo
  um rodar programa.um    executa um programa
  um programa.um          executa um programa (forma abreviada)
  um verificar prog.um    verifica a sintaxe, sem executar
  um novo nome            cria um programa inicial denominado nome.um
  um importar \"discord\"   instala e reconhece uma biblioteca oficial
  um importar + \"estilo\"  confirma uma extensão oficial (estilo, servidor, unispeak)
  um unispeak prog.um     imprime o programa traduzido para portugues, sem executar
  um bibliotecas          lista bibliotecas e extensões disponíveis
  um --ajuda              apresenta esta ajuda
  um --versao             apresenta a versão

Programa de referência:
  a \"fofura\" eh igual a (5)
  a \"chaerin\" existe
  adicionar a \"fofura\" a \"chaerin\"
  mudar \"fofura\" a \"1000\"
  -- mostrar (fofura) - de (chaerin)

Saída: 1000

A UM também reconhece inglês e espanhol; o português é o idioma principal:
  the \"chaerin\" is equal a (5)
  la \"chaerin\" es igual a (5)

Importadores: biblioteca importa normal (importar \"discord\", forma antiga
usar \"discord\"); extensão importa com mais (importar + \"estilo\" para
páginas com HTML e CSS misturados, importar + \"servidor\" para localhost,
importar + \"unispeak\" para o programa entender frances, alemao, italiano
e holandes, traduzindo por contexto para portugues).

Formas de conversa: oi, cria uma caixinha chamada \"brilho\" com o valor 7;
mostra o brilho; muda o brilho para 42; se o brilho for maior que 10,
mostra \"brilhou\"; repete 3 vezes: mostra \"oi\"; pergunta \"Qual eh o
seu nome?\" e guarda em \"nome\".

A documentação completa encontra-se no arquivo dicionary.md, que descreve
cada palavra da linguagem de forma acessível.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let codigo = rodar_cli(&args);
    std::process::exit(codigo);
}

fn rodar_cli(args: &[String]) -> i32 {
    if args.is_empty() {
        return conversa();
    }
    match args[0].as_str() {
        "--ajuda" | "-h" | "ajuda" | "--help" | "help" | "--ayuda" | "ayuda" => {
            println!("{}", AJUDA);
            0
        }
        "--versao" | "-v" | "versao" | "--version" | "version" => {
            println!("University M+ (UM), versão {}", VERSAO);
            0
        }
        "rodar" | "run" | "ejecutar" | "correr" => {
            if args.len() < 2 {
                eprintln!("Erro: informe o nome do programa. Exemplo: um rodar programa.um");
                return 1;
            }
            rodar_arquivo(&args[1], &args[2..])
        }
        "verificar" | "check" | "comprobar" => {
            if args.len() < 2 {
                eprintln!("Erro: informe o nome do programa. Exemplo: um verificar programa.um");
                return 1;
            }
            verificar_arquivo(&args[1])
        }
        "importar" | "import" => importar_cli(&args[1..]),
        "unispeak" => {
            if args.len() < 2 {
                eprintln!(
                    "Erro: informe o nome do programa. Exemplo: um unispeak programa.um"
                );
                return 1;
            }
            unispeak_cli(&args[1])
        }
        "bibliotecas" | "libraries" | "extensoes" | "extensions" | "extensiones" => {
            bibliotecas_cli()
        }
        "novo" | "new" | "nuevo" => {
            if args.len() < 2 {
                eprintln!("Erro: informe o nome. Exemplo: um novo meu-programa");
                return 1;
            }
            novo_programa(&args[1])
        }
        arquivo if arquivo.ends_with(".um") => rodar_arquivo(arquivo, &args[1..]),
        outro => {
            eprintln!(
                "Erro: comando não reconhecido: \"{}\".\nOrientação: execute um --ajuda para consultar os comandos disponíveis.",
                outro
            );
            1
        }
    }
}

fn ler_programa(caminho: &str) -> Result<String, i32> {
    std::fs::read_to_string(caminho).map_err(|e| {
        eprintln!(
            "Erro: não foi possível abrir \"{}\": {}\nOrientação: verifique se o arquivo existe e se o nome termina com .um.",
            caminho, e
        );
        1
    })
}

fn rodar_arquivo(caminho: &str, argumentos: &[String]) -> i32 {
    let fonte = match ler_programa(caminho) {
        Ok(f) => f,
        Err(c) => return c,
    };
    let mut interpretador = Interpretador::novo();
    interpretador.argumentos = argumentos.to_vec();
    if let Some(pasta) = Path::new(caminho).parent() {
        if !pasta.as_os_str().is_empty() {
            interpretador.pasta_base = pasta.to_path_buf();
        }
    }
    match interpretador.executar_fonte(&fonte) {
        Ok(()) => 0,
        Err(falha) => {
            eprintln!("{}", falha.texto());
            1
        }
    }
}

/// um unispeak programa.um: imprime o programa traduzido para o
/// portugues canonico da UM, sem executar nada.
fn unispeak_cli(caminho: &str) -> i32 {
    let fonte = match ler_programa(caminho) {
        Ok(f) => f,
        Err(c) => return c,
    };
    let traduzido = traduzir_unispeak(&fonte);
    print!("{}", traduzido);
    if !traduzido.ends_with('\n') {
        println!();
    }
    0
}

fn verificar_arquivo(caminho: &str) -> i32 {
    let fonte = match ler_programa(caminho) {
        Ok(f) => f,
        Err(c) => return c,
    };
    let pasta = Path::new(caminho)
.parent()
.filter(|p|!p.as_os_str().is_empty())
.map(|p| p.to_path_buf())
.unwrap_or_else(|| PathBuf::from("."));
    let mut visitadas = HashSet::new();
    match verificar_fonte(&fonte, &pasta, &mut visitadas) {
        Ok(()) => {
            println!("Verificação concluída: {} está sintaticamente correto.", caminho);
            0
        }
        Err(mensagem) => {
            eprintln!("{}", mensagem);
            1
        }
    }
}

/// Confere a sintaxe do programa e das bibliotecas/extensoes que ele
/// importa, sem executar nada: biblioteca oficial, biblioteca de URL e
/// extensão oficial nao exigem rede nem token na verificacao; biblioteca
/// ou extensao local e verificada recursivamente.
fn verificar_fonte(
    fonte: &str,
    pasta_base: &Path,
    visitadas: &mut HashSet<PathBuf>,
) -> Result<(), String> {
    let (fonte, _) = preparar_fonte_unispeak(fonte, false);
    let comandos = analisar(&fonte).map_err(|e| e.texto())?;
    let mut importacoes = Vec::new();
    coletar_usar(&comandos, &mut importacoes);
    for (nome, extensao) in importacoes {
        if extensao {
            if extensao_oficial(&nome).is_some() {
                continue;
            }
            let caminho = encontrar_extensao(&nome, pasta_base).ok_or_else(|| {
                format!(
                    "Erro: extensao não localizada: \"{}\" (extensoes/{}.um). Extensões oficiais: importar + \"estilo\", importar + \"servidor\", importar + \"unispeak\"",
                    nome, nome
                )
            })?;
            verificar_arquivo_importado(&caminho, &nome, visitadas)?;
            continue;
        }
        if eh_url(&nome) || biblioteca_oficial(&nome).is_some() {
            // Se houver copia local da oficial, ela e verificada; sem copia,
            // a fonte embutida ja e conhecida e nao exige rede nem token.
            if let Some(caminho) = encontrar_biblioteca(&nome, pasta_base) {
                verificar_arquivo_importado(&caminho, &nome, visitadas)?;
            }
            continue;
        }
        let caminho = encontrar_biblioteca(&nome, pasta_base).ok_or_else(|| {
            format!(
                "Erro: biblioteca não localizada: \"{}\" (bibliotecas/{}.um). Bibliotecas oficiais: {}. Veja: um bibliotecas",
                nome,
                nome,
                nomes_bibliotecas_oficiais()
            )
        })?;
        verificar_arquivo_importado(&caminho, &nome, visitadas)?;
    }
    Ok(())
}

fn verificar_arquivo_importado(
    caminho: &Path,
    nome: &str,
    visitadas: &mut HashSet<PathBuf>,
) -> Result<(), String> {
    let canonico = caminho.canonicalize().unwrap_or_else(|_| caminho.to_path_buf());
    if !visitadas.insert(canonico) {
        return Ok(());
    }
    let fonte = std::fs::read_to_string(caminho)
        .map_err(|e| format!("Erro: não foi possível ler \"{}\": {}", nome, e))?;
    let pasta = caminho
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    verificar_fonte(&fonte, &pasta, visitadas)
}

fn coletar_usar(comandos: &[Comando], saida: &mut Vec<(String, bool)>) {
    for comando in comandos {
        match &comando.tipo {
            ComandoTipo::Usar(nome, extensao) => saida.push((nome.clone(), *extensao)),
            ComandoTipo::Se(ramos, senao) => {
                for (_, corpo) in ramos {
                    coletar_usar(corpo, saida);
                }
                if let Some(corpo) = senao {
                    coletar_usar(corpo, saida);
                }
            }
            ComandoTipo::Enquanto(_, corpo)
            | ComandoTipo::Repetir(_, corpo)
            | ComandoTipo::ParaCada(_, _, corpo)
            | ComandoTipo::Magia(_, _, corpo) => coletar_usar(corpo, saida),
            ComandoTipo::Tentar(corpo, _, socorro) => {
                coletar_usar(corpo, saida);
                coletar_usar(socorro, saida);
            }
            _ => {}
        }
    }
}

/// um importar "discord" / um importar + "estilo": instala e reconhece a
/// biblioteca oficial, ou confirma a extensão oficial.
fn importar_cli(args: &[String]) -> i32 {
    let mut extensao = false;
    let mut nome: Option<String> = None;
    for arg in args {
        if arg == "+" {
            extensao = true;
        } else if nome.is_none() {
            nome = Some(arg.trim_matches('"').to_string());
        }
    }
    let Some(nome) = nome else {
        eprintln!(
            "Erro: informe o que importar. Exemplos: um importar \"discord\"; um importar + \"estilo\""
        );
        return 1;
    };
    if extensao || extensao_oficial(&nome).is_some() {
        if let Some(oficial) = extensao_oficial(&nome) {
            println!(
                "Extensão oficial \"{}\" disponível. Utilização no programa: importar + \"{}\"",
                oficial, oficial
            );
            return 0;
        }
        let pasta_base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        if let Some(caminho) = encontrar_extensao(&nome, &pasta_base) {
            println!(
                "Extensao \"{}\" localizada em {}. Utilização: importar + \"{}\"",
                nome,
                caminho.display(),
                nome
            );
            return 0;
        }
        eprintln!(
            "Erro: extensao não localizada: \"{}\".\nOrientação: extensões oficiais sao \"estilo\", \"servidor\" e \"unispeak\" (um importar + \"estilo\"); extensão própria fica em extensoes/{}.um.",
            nome, nome
        );
        return 1;
    }
    if eh_url(&nome) {
        let pasta_usuario = pasta_usuario_um();
        let cache = pasta_usuario
            .as_ref()
            .map(|p| p.join("bibliotecas").join("baixadas").join(nome_cache_url(&nome)));
        if let Some(caminho) = &cache {
            if caminho.is_file() {
                println!(
                    "Biblioteca de \"{}\" já está no cache: {}. Utilização: importar \"{}\"",
                    nome,
                    caminho.display(),
                    nome
                );
                return 0;
            }
        }
        return match baixar_texto_url(&nome, 0) {
            Ok(fonte) => {
                if let Some(caminho) = &cache {
                    if let Some(pasta) = caminho.parent() {
                        let _ = std::fs::create_dir_all(pasta);
                    }
                    let _ = std::fs::write(caminho, &fonte);
                    println!(
                        "Biblioteca baixada de \"{}\" e guardada em {}. Utilização: importar \"{}\"",
                        nome,
                        caminho.display(),
                        nome
                    );
                } else {
                    println!("Biblioteca baixada de \"{}\". Utilização: importar \"{}\"", nome, nome);
                }
                0
            }
            Err(falha) => {
                eprintln!("{}", falha.texto());
                1
            }
        };
    }
    if biblioteca_oficial(&nome).is_some() {
        match instalar_biblioteca_oficial(pasta_usuario_um().as_deref(), &nome) {
            Some(caminho) => println!(
                "Biblioteca oficial \"{}\" instalada e reconhecida em {}. Utilização no programa: importar \"{}\"",
                norm(&nome),
                caminho.display(),
                norm(&nome)
            ),
            None => println!(
                "Biblioteca oficial \"{}\" reconhecida (embutida no executável). Utilização no programa: importar \"{}\"",
                norm(&nome),
                norm(&nome)
            ),
        }
        return 0;
    }
    let pasta_base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if let Some(caminho) = encontrar_biblioteca(&nome, &pasta_base) {
        println!(
            "Biblioteca \"{}\" localizada em {}. Utilização: importar \"{}\"",
            nome,
            caminho.display(),
            nome
        );
        return 0;
    }
    eprintln!(
        "Erro: biblioteca não localizada: \"{}\".\nOrientação: bibliotecas oficiais sao {} (um importar \"discord\"); biblioteca própria fica em bibliotecas/{}.um ou em ~/.um/bibliotecas; da internet: um importar \"https://exemplo.com/{}.um\". Veja: um bibliotecas",
        nome,
        nomes_bibliotecas_oficiais(),
        nome,
        nome
    );
    1
}

/// um bibliotecas: lista bibliotecas oficiais e instaladas e as extensoes.
fn bibliotecas_cli() -> i32 {
    println!("Bibliotecas oficiais (importar \"nome\"):");
    for (nome, _) in BIBLIOTECAS_OFICIAIS {
        println!("  {} — embutida no executável; instala em ~/.um/bibliotecas", nome);
    }
    println!("Extensões oficiais (importar + \"nome\"):");
    println!("  estilo — páginas gráficas com HTML e CSS misturados na UM");
    println!("  servidor — localhost e servidores locais (alias: localhost)");
    println!(
        "  unispeak — outras linguas ({}), mapa versao {}",
        unispeak_linguas_disponiveis().join(", "),
        unispeak_versao_mapa()
    );
    if let Some(pasta_usuario) = pasta_usuario_um() {
        let pasta_libs = pasta_usuario.join("bibliotecas");
        let instaladas = listar_um(&pasta_libs);
        if !instaladas.is_empty() {
            println!("Bibliotecas instaladas em {}:", pasta_libs.display());
            for nome in instaladas {
                println!("  {}", nome);
            }
        }
        let baixadas = listar_um(&pasta_libs.join("baixadas"));
        if !baixadas.is_empty() {
            println!("Bibliotecas baixadas da internet (cache):");
            for nome in baixadas {
                println!("  {}", nome);
            }
        }
        let pasta_exts = pasta_usuario.join("extensoes");
        let extensoes = listar_um(&pasta_exts);
        if !extensoes.is_empty() {
            println!("Extensoes proprias instaladas em {}:", pasta_exts.display());
            for nome in extensoes {
                println!("  {}", nome);
            }
        }
    }
    println!("Biblioteca própria: bibliotecas/nome.um ao lado do programa ou em ~/.um/bibliotecas.");
    println!("Extensão própria: extensoes/nome.um ao lado do programa ou em ~/.um/extensoes.");
    println!("Biblioteca da internet: importar \"https://exemplo.com/minha-lib.um\" (cache em ~/.um/bibliotecas/baixadas).");
    0
}

fn listar_um(pasta: &Path) -> Vec<String> {
    let mut nomes: Vec<String> = std::fs::read_dir(pasta)
        .map(|entradas| {
            entradas
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    let nome = e.file_name().to_string_lossy().to_string();
                    nome.strip_suffix(".um").map(|n| n.to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    nomes.sort();
    nomes
}


fn novo_programa(nome: &str) -> i32 {
    let arquivo = if nome.ends_with(".um") {
        nome.to_string()
    } else {
        format!("{}.um", nome)
    };
    if Path::new(&arquivo).exists() {
        eprintln!(
            "Erro: já existe um arquivo denominado \"{}\"; nenhum arquivo foi substituído.",
            arquivo
        );
        return 1;
    }
    let conteudo = "\
-- Primeiro programa em University M+ (UM)
-- Execução: um rodar NOME.um

a \"fofura\" eh igual a (5)
a \"chaerin\" existe
adicionar a \"fofura\" a \"chaerin\"
mudar \"fofura\" a \"1000\"
-- mostrar (fofura) - de (chaerin)

-- Interação com a pessoa usuária:
a \"nome\" eh igual a (perguntar(\"Qual eh o seu nome?\"))
mostrar (\"Oi, \" + nome + \"! Que bom te ver aqui.\")
"
.replace("NOME.um", &arquivo);
    match std::fs::write(&arquivo, conteudo) {
        Ok(()) => {
            println!(
                "Arquivo {} criado.\nPara executá-lo: um rodar {}",
                arquivo, arquivo
            );
            0
        }
        Err(e) => {
            eprintln!("Erro: não foi possível criar \"{}\": {}", arquivo, e);
            1
        }
    }
}

/// Terminal interativo da UM, com memória das caixinhas.
fn conversa() -> i32 {
    println!("University M+ (UM), versão {}", VERSAO);
    println!("Terminal interativo. Digite um comando e pressione Enter.");
    println!("Comandos internos: ajuda, caixinhas e sair. Também são aceitos help, boxes e exit, bem como ayuda, cajitas e salir.");
    let mut interpretador = Interpretador::novo();
    let entrada = std::io::stdin();
    let mut linhas = entrada.lock().lines();
    let mut acumulado = String::new();
    loop {
        if acumulado.is_empty() {
            print!("> ");
        } else {
            print!("... ");
        }
        let _ = std::io::stdout().flush();
        let linha = match linhas.next() {
            Some(Ok(l)) => l,
            _ => {
                println!();
                break;
            }
        };
        let limpa = linha.trim().to_string();
        if acumulado.is_empty() {
            match norm(&limpa).as_str() {
                "sair" | "tchau" | "exit" | "quit" | "salir" | "adios" => {
                    println!("Sessão encerrada.");
                    break;
                }
                "ajuda" | "help" | "ayuda" => {
                    println!("{}", AJUDA);
                    continue;
                }
                "caixinhas" | "boxes" | "cajitas" => {
                    let mut nomes: Vec<(&String, &Celula)> =
                        interpretador.escopos[0].iter().collect();
                    nomes.sort_by(|a, b| a.0.cmp(b.0));
                    if nomes.is_empty() {
                        println!("(nenhuma caixinha definida)");
                    }
                    for (nome, celula) in nomes {
                        println!("{} = {}", nome, mostrar_valor(&celula.borrow()));
                    }
                    continue;
                }
                "" => continue,
                _ => {}
            }
        }
        if !acumulado.is_empty() {
            acumulado.push('\n');
        }
        acumulado.push_str(&linha);
        let (fonte_preparada, unispeak_ativo) =
            preparar_fonte_unispeak(&acumulado, interpretador.unispeak_ativo);
        match analisar(&fonte_preparada) {
            Ok(comandos) => {
                interpretador.unispeak_ativo = unispeak_ativo;
                interpretador.ultima_expressao = None;
                match interpretador.executar_bloco(&comandos) {
                    Ok(_) => {
                        if let Some(valor) = interpretador.ultima_expressao.take() {
                            if !matches!(valor, Valor::Nada) {
                                println!("=> {}", mostrar_valor(&valor));
                            }
                        }
                    }
                    Err(falha) => println!("{}", falha.texto()),
                }
                acumulado.clear();
            }
            Err(erro) if erro.incompleto => {
                // bloco ainda aberto (se/magia/...): espera o resto
                continue;
            }
            Err(erro) => {
                println!("{}", erro.texto());
                acumulado.clear();
            }
        }
    }
    0
}

// ---------------------------------------------------------------- testes

#[cfg(test)]
mod testes {
    use super::*;

    fn rodar(fonte: &str) -> Vec<String> {
        let mut interpretador = Interpretador::novo();
        interpretador.ecoar = false;
        interpretador
.executar_fonte(fonte)
.unwrap_or_else(|f| panic!("deu erro: {}", f.texto()));
        interpretador.saida
    }

    fn rodar_com_respostas(fonte: &str, respostas: &[&str]) -> Vec<String> {
        let mut interpretador = Interpretador::novo();
        interpretador.ecoar = false;
        interpretador.respostas = respostas.iter().map(|r| r.to_string()).collect();
        interpretador
.executar_fonte(fonte)
.unwrap_or_else(|f| panic!("deu erro: {}", f.texto()));
        interpretador.saida
    }

    #[test]
    fn exemplo_do_andrew_da_1000() {
        // O exemplo sagrado, palavra por palavra.
        let saida = rodar(
            "a \"fofura\" eh igual a (5)\n\
             a \"chaerin\" existe\n\
             adicionar a \"fofura\" a \"chaerin\"\n\
             mudar \"fofura\" a \"1000\"\n\
             -- mostrar (fofura) - de (chaerin)",
        );
        assert_eq!(saida, vec!["1000"]);
    }

    #[test]
    fn andrew_tudo_numa_linha_so() {
        // As linhas exatas coladas por Andrew no terminal, em uma linha
        // só. A segunda imprime exatamente 1000, sem erro depois, e o
        // mostrar seguinte, na mesma sessão, continua dando 1000.
        let sem_mostrar = "a \"fofura\" eh igual a (5) a \"chaerin\" existe \
             adicionar a \"fofura\" a \"chaerin\" mudar \"fofura\" a \"1000\"";
        let com_mostrar = "a \"fofura\" eh igual a (5) a \"chaerin\" existe \
             adicionar a \"fofura\" a \"chaerin\" mudar \"fofura\" a \"1000\" \
             -- mostrar (fofura) - de (chaerin)";

        let mut interpretador = Interpretador::novo();
        interpretador.ecoar = false;
        interpretador
.executar_fonte(sem_mostrar)
.unwrap_or_else(|f| panic!("deu erro: {}", f.texto()));
        assert_eq!(interpretador.saida, Vec::<String>::new());
        interpretador
.executar_fonte("mostrar (fofura)")
.unwrap_or_else(|f| panic!("deu erro: {}", f.texto()));
        assert_eq!(interpretador.saida, vec!["1000"]);

        let mut interpretador = Interpretador::novo();
        interpretador.ecoar = false;
        interpretador
.executar_fonte(com_mostrar)
.unwrap_or_else(|f| panic!("deu erro: {}", f.texto()));
        assert_eq!(interpretador.saida, vec!["1000"]);
        interpretador
.executar_fonte("mostrar (fofura)")
.unwrap_or_else(|f| panic!("deu erro: {}", f.texto()));
        assert_eq!(interpretador.saida, vec!["1000", "1000"]);
    }

    #[test]
    fn se_senao_inline_numa_linha_so() {
        // Os dois ramos, com o fim na mesma linha, e o senão-se
        // encadeado também em uma linha só.
        assert_eq!(
            rodar("se (sim) então mostrar (1) senão mostrar (2) fim"),
            vec!["1"]
        );
        assert_eq!(
            rodar("se (nao) então mostrar (1) senão mostrar (2) fim"),
            vec!["2"]
        );
        assert_eq!(
            rodar(
                "se (nao) então mostrar (1) senão se (sim) então mostrar (2) \
                 senão mostrar (3) fim"
            ),
            vec!["2"]
        );
        assert_eq!(
            rodar(
                "se (nao) então mostrar (1) senão se (nao) então mostrar (2) \
                 senão mostrar (3) fim"
            ),
            vec!["3"]
        );
        // Sem o fim também continua valendo, e dentro de uma magia o
        // fim da linha seguinte é o da magia, não o do se.
        assert_eq!(
            rodar("se (sim) então mostrar (1) senão mostrar (2)"),
            vec!["1"]
        );
        assert_eq!(
            rodar(
                "magia escolhe()\n\
                   se (sim) então mostrar (1) senão mostrar (2)\n\
                 fim\n\
                 escolhe()"
            ),
            vec!["1"]
        );
    }

    #[test]
    fn magia_e_tentar_com_dois_pontos_numa_linha_so() {
        assert_eq!(
            rodar("magia dobro(x): devolver (x * 2) fim mostrar (dobro(21))"),
            vec!["42"]
        );
        assert_eq!(
            rodar(
                "tentar: dar erro (\"deu ruim\") pegar \"erro\": mostrar (erro) fim"
            ),
            vec!["deu ruim"]
        );
    }

    #[test]
    fn ponto_virgula_e_tracos_no_meio_da_linha() {
        // ; separa comandos; -- texto no meio da linha é comentário até
        // o fim da linha; -- mostrar (e equivalentes) no meio da linha é
        // comando; -- dentro de texto entre aspas é só texto.
        let saida = rodar(
            "mostrar (1); mostrar (2)\n\
             mostrar (3) -- texto livre qualquer\n\
             mostrar (4) -- mostrar (5)\n\
             mostrar (6) -- show (7)\n\
             -- texto livre no inicio da linha\n\
             mostrar (\"a -- mostrar b\")",
        );
        assert_eq!(saida, vec!["1", "2", "3", "4", "5", "6", "7", "a -- mostrar b"]);
    }

    #[test]
    fn subtracao_de_negativo_nao_quebra() {
        // Dentro de parênteses o -- é sempre dois sinais de menos; fora
        // deles, sem palavra depois do --, também é subtração.
        let saida = rodar(
            "a \"x\" eh igual a (2)\n\
             mostrar (10 - -2)\n\
             mostrar (10--2)\n\
             mostrar (10 -- 2)\n\
             mostrar (10 -- x)\n\
             mostrar 10 -- 2",
        );
        assert_eq!(saida, vec!["12", "12", "12", "12", "12"]);
    }

    #[test]
    fn adicionar_liga_nao_copia() {
        let saida = rodar(
            "a \"fofura\" eh igual a (5)\n\
             a \"chaerin\" existe\n\
             adicionar a \"fofura\" a \"chaerin\"\n\
             mostrar ((fofura) - de (chaerin))\n\
             mudar \"fofura\" a \"1000\"\n\
             mostrar ((fofura) - de (chaerin))\n\
             mostrar (chaerin)",
        );
        assert_eq!(saida, vec!["5", "1000", "chaerin { fofura: 1000 }"]);
    }

    #[test]
    fn fichinhas_vazias_e_se() {
        let saida = rodar(
            "a \"legal\" existe\n\
             a \"chata\" existe\n\
             se \"chata\" então \"legal\" fim\n\
             mostrar (chata)",
        );
        assert_eq!(saida, vec!["chata { }"]);
    }

    #[test]
    fn licao_um_brilho() {
        let saida = rodar(
            "a \"brilho\" eh igual a (7)\n\
             mostrar (brilho)\n\
             mudar \"brilho\" a \"42\"\n\
             mostrar (brilho)",
        );
        assert_eq!(saida, vec!["7", "42"]);
    }

    #[test]
    fn contas_e_comparacoes() {
        let saida = rodar(
            "mostrar (2 + 3 * 4)\n\
             mostrar ((2 + 3) * 4)\n\
             mostrar (10 / 4)\n\
             mostrar (10 % 3)\n\
             mostrar (5 maior que 3)\n\
             mostrar (5 eh igual a 5)\n\
             mostrar (sim e nao)\n\
             mostrar (nao falso)",
        );
        assert_eq!(
            saida,
            vec!["14", "20", "2.5", "1", "sim", "sim", "nao", "sim"]
        );
    }

    #[test]
    fn se_senao_enquanto_repetir_para_cada() {
        let saida = rodar(
            "a \"idade\" eh igual a (17)\n\
             se (idade maior ou igual a 18) então\n\
               mostrar (\"adulto\")\n\
             senão se (idade maior ou igual a 13) então\n\
               mostrar (\"adolescente\")\n\
             senão\n\
               mostrar (\"crianca\")\n\
             fim\n\
             a \"contador\" eh igual a (0)\n\
             enquanto (contador menor que 3)\n\
               mudar \"contador\" para (contador + 1)\n\
             fim\n\
             mostrar (contador)\n\
             a \"total\" eh igual a (0)\n\
             repetir (4) vezes\n\
               mudar \"total\" para (total + 2)\n\
             fim\n\
             mostrar (total)\n\
             para cada \"fruta\" em ([\"maca\", \"banana\"])\n\
               mostrar (fruta)\n\
             fim",
        );
        assert_eq!(
            saida,
            vec!["adolescente", "3", "8", "maca", "banana"]
        );
    }

    #[test]
    fn magia_com_recursao_fatorial() {
        let saida = rodar(
            "magia fatorial(\"numero\")\n\
               se (numero menor ou igual a 1) então\n\
                 devolver (1)\n\
               fim\n\
               devolver (numero * fatorial(numero - 1))\n\
             fim\n\
             mostrar (fatorial(5))",
        );
        assert_eq!(saida, vec!["120"]);
    }

    #[test]
    fn listas_e_mapas() {
        let saida = rodar(
            "a \"frutas\" eh igual a ([\"maca\", \"banana\"])\n\
             adicionar (\"uva\") em \"frutas\"\n\
             mostrar (frutas)\n\
             mostrar (frutas[1])\n\
             mostrar (tamanho(frutas))\n\
             a \"pessoa\" eh igual a ({\"nome\": \"Andrew\", \"idade\": 17})\n\
             mostrar ((nome) - de (pessoa))\n\
             mostrar (pessoa[\"idade\"])\n\
             mostrar (pessoa.idade)",
        );
        assert_eq!(
            saida,
            vec![
                "[\"maca\", \"banana\", \"uva\"]",
                "maca",
                "3",
                "Andrew",
                "17",
                "17"
            ]
        );
    }

    #[test]
    fn texto_e_utilidades() {
        let saida = rodar(
            "mostrar (maiusculo(\"oi\"))\n\
             mostrar (minusculo(\"OI\"))\n\
             mostrar (trocar(\"gato preto\", \"preto\", \"rosa\"))\n\
             mostrar (separar(\"a,b,c\", \",\"))\n\
             mostrar (juntar([\"a\", \"b\"], \"-\"))\n\
             mostrar (contem(\"university m+\", \"m+\"))\n\
             mostrar (arredondar(3.14159, 2))\n\
             mostrar (raiz(144))\n\
             mostrar (tipo(5))\n\
             mostrar (tipo(\"oi\"))",
        );
        assert_eq!(
            saida,
            vec![
                "OI",
                "oi",
                "gato rosa",
                "[\"a\", \"b\", \"c\"]",
                "a-b",
                "sim",
                "3.14",
                "12",
                "numero",
                "texto"
            ]
        );
    }

    #[test]
    fn tentar_pegar_e_dar_erro() {
        let saida = rodar(
            "tentar\n\
               dar erro (\"deu ruim\")\n\
             pegar \"erro\"\n\
               mostrar (\"peguei: \" + erro)\n\
             fim\n\
             tentar\n\
               mostrar (1 / 0)\n\
             pegar \"erro\"\n\
               mostrar (erro)\n\
             fim",
        );
        assert_eq!(
            saida,
            vec!["peguei: deu ruim", "não é possível dividir por zero"]
        );
    }

    #[test]
    fn perguntar_conversa() {
        let saida = rodar_com_respostas(
            "a \"nome\" eh igual a (perguntar(\"Qual eh o seu nome?\"))\n\
             mostrar (\"Oi, \" + nome + \"!\")",
            &["Andrew"],
        );
        assert_eq!(saida, vec!["Oi, Andrew!"]);
    }

    #[test]
    fn json_vai_e_volta() {
        let saida = rodar(
            "a \"pessoa\" eh igual a ({\"nome\": \"Andrew\", \"fofura\": 1000})\n\
             a \"texto_json\" eh igual a (virar_json(pessoa))\n\
             mostrar (texto_json)\n\
             a \"de_volta\" eh igual a (virar_mapa(texto_json))\n\
             mostrar ((fofura) - de (de_volta))",
        );
        assert_eq!(
            saida,
            vec!["{\"nome\":\"Andrew\",\"fofura\":1000}", "1000"]
        );
    }

    #[test]
    fn transformar_e_filtrar() {
        let saida = rodar(
            "magia dobrar(\"n\")\n\
               devolver (n * 2)\n\
             fim\n\
             magia eh_par(\"n\")\n\
               devolver (n % 2 eh igual a 0)\n\
             fim\n\
             mostrar (transformar([1, 2, 3], \"dobrar\"))\n\
             mostrar (filtrar([1, 2, 3, 4], \"eh_par\"))",
        );
        assert_eq!(saida, vec!["[2, 4, 6]", "[2, 4]"]);
    }

    #[test]
    fn erro_tem_linha_e_dica() {
        let mut interpretador = Interpretador::novo();
        interpretador.ecoar = false;
        let falha = interpretador
.executar_fonte("a \"x\" eh igual a (1)\nmostrar (nao_existe)")
.unwrap_err();
        assert_eq!(falha.linha(), 2);
        let texto = falha.texto();
        assert!(texto.contains("linha 2"), "{}", texto);
        assert!(texto.contains("Orientação:"), "{}", texto);
    }

    #[test]
    fn erro_de_sintaxe_tem_linha() {
        let erro = analisar("se (sim) então\n  mostrar (\"oi\")").unwrap_err();
        assert!(erro.incompleto);
        assert!(erro.texto().contains("fim"), "{}", erro.texto());
    }

    #[test]
    fn comentarios() {
        let saida = rodar(
            "# isso eh um comentario\n\
             -- isso tambem eh comentario\n\
             mostrar (\"oi\") # comentario no fim da linha",
        );
        assert_eq!(saida, vec!["oi"]);
    }

    #[test]
    fn aspas_sao_texto_mas_no_se_sao_nome() {
        // "visitas" como ingrediente eh a chave de texto, mesmo existindo
        // uma caixinha chamada visitas. Ja no se, "chata" eh a fichinha.
        let saida = rodar(
            "a \"visitas\" eh igual a (1)\n\
             a \"dados\" eh igual a ({})\n\
             colocar_no_mapa(dados, \"visitas\", visitas)\n\
             mostrar (dados)\n\
             a \"chata\" existe\n\
             se \"chata\" então\n\
               mostrar (\"a chata existe\")\n\
             fim",
        );
        assert_eq!(saida, vec!["{ visitas: 1 }", "a chata existe"]);
    }

    #[test]
    fn sorteio_dentro_da_faixa() {
        let saida = rodar(
            "repetir (50) vezes\n\
               a \"dado\" eh igual a (sortear(1, 6))\n\
               se (dado menor que 1 ou dado maior que 6) então\n\
                 dar erro (\"dado fora da faixa\")\n\
               fim\n\
             fim\n\
             mostrar (\"ok\")",
        );
        assert_eq!(saida, vec!["ok"]);
    }
    #[test]
    fn exemplo_do_andrew_em_ingles_is_equal_a() {
        // O pedido dele, palavra por palavra: "is equal a" tambem vale.
        let saida = rodar(
            "the \"chaerin\" is equal a (5)\n\
             show (chaerin)",
        );
        assert_eq!(saida, vec!["5"]);
    }

    #[test]
    fn fofura_em_ingles_da_1000() {
        let saida = rodar(
            "the \"cuteness\" is equal to (5)\n\
             the \"chaerin\" exists\n\
             add the \"cuteness\" to the \"chaerin\"\n\
             change \"cuteness\" to \"1000\"\n\
             -- show (cuteness) - from (chaerin)",
        );
        assert_eq!(saida, vec!["1000"]);
    }

    #[test]
    fn fofura_em_espanhol_da_1000() {
        let saida = rodar(
            "la \"ternura\" es igual a (5)\n\
             la \"chaerin\" existe\n\
             añadir la \"ternura\" a la \"chaerin\"\n\
             cambiar \"ternura\" a \"1000\"\n\
             -- mostrar (ternura) - de (chaerin)",
        );
        assert_eq!(saida, vec!["1000"]);
        // agregar tambem vale
        let saida = rodar(
            "la \"ternura\" es igual a (5)\n\
             la \"chaerin\" existe\n\
             agregar la \"ternura\" a la \"chaerin\"\n\
             cambiar \"ternura\" a \"1000\"\n\
             mostrar (chaerin)",
        );
        assert_eq!(saida, vec!["chaerin { ternura: 1000 }"]);
    }

    #[test]
    fn misturando_linguas_no_mesmo_programa() {
        let saida = rodar(
            "a \"fofura\" eh igual a (5)\n\
             the \"chaerin\" exists\n\
             añadir la \"fofura\" a la \"chaerin\"\n\
             change \"fofura\" to \"1000\"\n\
             mostrar ((fofura) - de (chaerin))\n\
             show ((fofura) - from (chaerin))",
        );
        assert_eq!(saida, vec!["1000", "1000"]);
    }

    #[test]
    fn ingles_se_enquanto_para_cada_magia() {
        let saida = rodar(
            "the \"age\" is equal to (17)\n\
             if (age is greater than 18) then\n\
               show (\"adult\")\n\
             else if (age is greater or equal to 13) then\n\
               show (\"teen\")\n\
             else\n\
               show (\"kid\")\n\
             end\n\
             the \"count\" is equal to (0)\n\
             while (count is less than 3)\n\
               change \"count\" to (count + 1)\n\
             end\n\
             show (count)\n\
             the \"total\" is equal to (0)\n\
             repeat (4) times\n\
               change \"total\" to (total + 2)\n\
             end\n\
             show (total)\n\
             for each \"fruit\" in ([\"apple\", \"banana\"])\n\
               show (fruit)\n\
             end\n\
             magic factorial(\"n\")\n\
               if (n is less or equal to 1) then\n\
                 return (1)\n\
               end\n\
               return (n * factorial(n - 1))\n\
             end\n\
             show (factorial(5))",
        );
        assert_eq!(
            saida,
            vec!["teen", "3", "8", "apple", "banana", "120"]
        );
    }

    #[test]
    fn espanhol_si_mientras_para_cada() {
        let saida = rodar(
            "la \"edad\" es igual a (17)\n\
             si (edad es mayor que 18) entonces\n\
               mostrar (\"adulto\")\n\
             si no si (edad es mayor o igual a 13) entonces\n\
               mostrar (\"adolescente\")\n\
             si no\n\
               mostrar (\"nino\")\n\
             fin\n\
             la \"contador\" es igual a (0)\n\
             mientras (contador es menor que 3)\n\
               cambiar \"contador\" a (contador + 1)\n\
             fin\n\
             mostrar (contador)\n\
             para cada \"fruta\" en ([\"manzana\", \"banana\"])\n\
               mostrar (fruta)\n\
             fin",
        );
        assert_eq!(saida, vec!["adolescente", "3", "manzana", "banana"]);
    }

    #[test]
    fn logica_e_valores_em_outras_linguas() {
        let saida = rodar(
            "mostrar (yes and not false)\n\
             mostrar (si y no falso)\n\
             mostrar (true or false)\n\
             mostrar (verdadero o falso)\n\
             mostrar (5 is different from 3)\n\
             mostrar (5 es diferente de 3)\n\
             mostrar (nothing)\n\
             mostrar (nada)",
        );
        assert_eq!(
            saida,
            vec!["sim", "sim", "sim", "sim", "sim", "sim", "nada", "nada"]
        );
    }

    #[test]
    fn utilidades_em_ingles_e_espanhol() {
        let saida = rodar(
            "show (size([1, 2, 3]))\n\
             mostrar (tamaño([1, 2]))\n\
             show (uppercase(\"oi\"))\n\
             show (replace(\"gato preto\", \"preto\", \"rosa\"))\n\
             mostrar (reemplazar(\"gato preto\", \"preto\", \"rosa\"))\n\
             show (join(split(\"a,b\", \",\"), \"-\"))\n\
             show (sqrt(144))\n\
             mostrar (raiz(144))\n\
             show (type(5))",
        );
        assert_eq!(
            saida,
            vec!["3", "2", "OI", "gato rosa", "gato rosa", "a-b", "12", "12", "numero"]
        );
    }

    #[test]
    fn tentar_e_perguntar_em_ingles() {
        let saida = rodar_com_respostas(
            "try\n\
               throw (\"deu ruim\")\n\
             catch \"erro\"\n\
               show (\"peguei: \" + erro)\n\
             end\n\
             the \"name\" is equal to (ask(\"Your name?\"))\n\
             show (\"Oi, \" + name + \"!\")",
            &["Andrew"],
        );
        assert_eq!(saida, vec!["peguei: deu ruim", "Oi, Andrew!"]);
    }

    #[test]
    fn nome_entre_aspas_nunca_e_traduzido() {
        // Caixinhas denominadas "the", "show" e "si": os nomes são preservados.
        let saida = rodar(
            "a \"the\" eh igual a (7)\n\
             a \"show\" eh igual a (8)\n\
             a \"si\" eh igual a (9)\n\
             mostrar (the)\n\
             mostrar (show)\n\
             mostrar (si)\n\
             mostrar ((\"the show si\"))",
        );
        assert_eq!(saida, vec!["7", "8", "9", "the show si"]);
    }


    fn pasta_temporaria(nome: &str) -> PathBuf {
        let pasta = std::env::temp_dir().join(format!(
            "um-teste-{}-{}",
            nome,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    fn rodar_em(fonte: &str, pasta_base: &Path, pasta_usuario: &Path) -> Vec<String> {
        let mut interpretador = Interpretador::novo();
        interpretador.ecoar = false;
        interpretador.pasta_base = pasta_base.to_path_buf();
        interpretador.pasta_usuario = Some(pasta_usuario.to_path_buf());
        interpretador
            .executar_fonte(fonte)
            .unwrap_or_else(|f| panic!("deu erro: {}", f.texto()));
        interpretador.saida
    }

    fn erro_de(fonte: &str) -> String {
        let mut interpretador = Interpretador::novo();
        interpretador.ecoar = false;
        match interpretador.executar_fonte(fonte) {
            Ok(()) => panic!("era para dar erro"),
            Err(falha) => falha.texto(),
        }
    }

    #[test]
    fn importar_biblioteca_oficial_embutida_instala_e_reconhece() {
        // Pasta base vazia e pasta de usuario vazia: a oficial vem embutida,
        // e instalada em <usuario>/bibliotecas e importar duas vezes nao
        // recarrega.
        let base = pasta_temporaria("importar-oficial-base");
        let usuario = pasta_temporaria("importar-oficial-usuario");
        // A busca local tambem olha ./bibliotecas (pasta atual dos testes,
        // que e a raiz do repo); por isso a prova da instalacao usa a
        // funcao de instalacao diretamente, e a prova completa sem pasta
        // bibliotecas/ esta no teste de integracao com o binario solto.
        let caminho = instalar_biblioteca_oficial(Some(&usuario), "discord")
            .expect("deveria instalar a biblioteca oficial");
        assert!(caminho.is_file());
        assert!(std::fs::read_to_string(&caminho)
            .unwrap()
            .contains("magia discord_enviar"));
        let saida = rodar_em(
            "importar \"discord\"\nimportar \"discord\"\nusar \"banco\"\nmostrar (\"ok\")",
            &base,
            &usuario,
        );
        assert_eq!(saida, vec!["ok"]);
    }

    #[test]
    fn importar_biblioteca_inexistente_lista_categorias() {
        let erro = erro_de("importar \"nao-existe-mesmo\"");
        assert!(erro.contains("discord"), "{}", erro);
        assert!(erro.contains("categorias de importação"), "{}", erro);
        assert!(erro.contains("importar + \"estilo\""), "{}", erro);
    }

    #[test]
    fn importar_url_usa_cache_sem_rede() {
        // Cache pre-semeado: nenhuma rede e acessada.
        let base = pasta_temporaria("importar-url-base");
        let usuario = pasta_temporaria("importar-url-usuario");
        let url = "https://exemplo.com/minha-lib.um";
        let cache = usuario
            .join("bibliotecas")
            .join("baixadas")
            .join(nome_cache_url(url));
        std::fs::create_dir_all(cache.parent().unwrap()).unwrap();
        std::fs::write(
            &cache,
            "magia saudacao_da_url()\n  devolver (\"oi da url\")\nfim\n",
        )
        .unwrap();
        let saida = rodar_em(
            &format!(
                "importar \"{}\"\nimportar \"{}\"\nmostrar (saudacao_da_url())",
                url, url
            ),
            &base,
            &usuario,
        );
        assert_eq!(saida, vec!["oi da url"]);
    }

    #[test]
    fn extensao_estilo_gera_html_com_imagem_cor_e_escape() {
        let base = pasta_temporaria("estilo-base");
        let usuario = pasta_temporaria("estilo-usuario");
        let saida = rodar_em(
            "importar + \"estilo\"\n\
             a \"pagina\" eh igual a (pagina_nova(\"Minha <pagina>\"))\n\
             pagina_cor(pagina, \"fundo\", \"rosa_claro\")\n\
             pagina_cor(pagina, \"texto\", \"#5b2140\")\n\
             a \"titulo\" eh igual a (elemento(\"titulo\", \"Oi!\"))\n\
             estilo(titulo, \"cor\", \"rosa_choque\")\n\
             estilo(titulo, \"tamanho\", \"42px\")\n\
             estilo(titulo, \"alinhamento\", \"centro\")\n\
             estilo(titulo, \"letter-spacing\", \"1px\")\n\
             pagina_adicionar(pagina, titulo)\n\
             a \"foto\" eh igual a (imagem(\"foto.png\", \"descrição da foto\"))\n\
             estilo(foto, \"largura\", \"240px\")\n\
             estilo(foto, \"cantos\", \"24px\")\n\
             pagina_adicionar(pagina, foto)\n\
             a \"caixa\" eh igual a (elemento(\"caixa\"))\n\
             estilo(caixa, \"fundo\", \"branco\")\n\
             estilo(caixa, \"preenchimento\", \"16px\")\n\
             adicionar_elemento(caixa, elemento(\"texto\", \"Dentro <script>\"))\n\
             pagina_adicionar(pagina, caixa)\n\
             pagina_salvar(pagina, \"minha-pagina.html\")\n\
             mostrar (cor(\"rosa\"))\n\
             mostrar (pagina_html(pagina))",
            &base,
            &usuario,
        );
        assert_eq!(saida[0], "#ff8fab");
        let html = &saida[1];
        assert!(html.contains("<!DOCTYPE html>"), "{}", html);
        assert!(html.contains("lang=\"pt-BR\""), "{}", html);
        assert!(html.contains("<title>Minha &lt;pagina&gt;</title>"), "{}", html);
        assert!(html.contains("<style>"), "{}", html);
        assert!(html.contains("background-color: #ffd6e0"), "{}", html);
        assert!(html.contains("color: #ff2e88"), "{}", html);
        assert!(html.contains("font-size: 42px"), "{}", html);
        assert!(html.contains("text-align: center"), "{}", html);
        assert!(html.contains("letter-spacing: 1px"), "{}", html);
        assert!(
            html.contains("<img class=\"um-elemento-2\" src=\"foto.png\" alt=\"descrição da foto\">"),
            "{}",
            html
        );
        assert!(html.contains("border-radius: 24px"), "{}", html);
        assert!(html.contains("Dentro &lt;script&gt;"), "{}", html);
        assert!(!html.contains("Dentro <script>"), "{}", html);
        // O arquivo salvo e um unico .html com o CSS embutido.
        let salvo = std::fs::read_to_string(base.join("minha-pagina.html")).unwrap();
        assert_eq!(&salvo, html);
    }

    #[test]
    fn magia_de_extensao_sem_importar_da_erro_com_dica() {
        let erro = erro_de("mostrar (pagina_nova(\"x\"))");
        assert!(erro.contains("importar + \"estilo\""), "{}", erro);
        let erro = erro_de("servidor_ligar(8080, \"oi\")");
        assert!(erro.contains("importar + \"servidor\""), "{}", erro);
    }

    #[test]
    fn imagem_recusa_javascript_e_aceita_data_image() {
        let erro = erro_de(
            "importar + \"estilo\"\na \"x\" eh igual a (imagem(\"javascript:alert(1)\", \"x\"))",
        );
        assert!(erro.contains("não permitido"), "{}", erro);
        let saida = rodar(
            "importar + \"estilo\"\n\
             a \"pagina\" eh igual a (pagina_nova(\"Foto\"))\n\
             pagina_adicionar(pagina, imagem(\"data:image/png;base64,iVBORw0KGgo=\", \"foto embutida\"))\n\
             mostrar (pagina_html(pagina))",
        );
        assert!(saida[0].contains("data:image/png;base64,"), "{}", saida[0]);
    }

    #[test]
    fn importar_extensao_propria_de_arquivo_um() {
        let base = pasta_temporaria("extensao-propria-base");
        let usuario = pasta_temporaria("extensao-propria-usuario");
        std::fs::create_dir_all(base.join("extensoes")).unwrap();
        std::fs::write(
            base.join("extensoes").join("saudacao.um"),
            "magia saudar()\n  devolver (\"oi da extensao\")\nfim\n",
        )
        .unwrap();
        let saida = rodar_em(
            "importar + \"saudacao\"\nimportar + \"saudacao\"\nmostrar (saudar())",
            &base,
            &usuario,
        );
        assert_eq!(saida, vec!["oi da extensao"]);
        let erro = erro_de("importar + \"nao-existe-mesmo\"");
        assert!(erro.contains("importar + \"estilo\""), "{}", erro);
        assert!(erro.contains("extensoes/nao-existe-mesmo.um"), "{}", erro);
    }

    #[test]
    fn importadores_em_ingles_e_espanhol() {
        // English: import + "style", import + "server" (apelido localhost).
        let saida = rodar(
            "import + \"style\"\n\
             the \"page\" is equal to (new_page(\"My page\"))\n\
             page_color(page, \"fundo\", \"rosa_claro\")\n\
             the \"title\" is equal to (element(\"titulo\", \"Hello!\"))\n\
             style(title, \"cor\", \"rosa_choque\")\n\
             page_add(page, title)\n\
             show (page_html(page))\n\
             show (color(\"rosa\"))",
        );
        assert!(saida[0].contains("<h1"), "{}", saida[0]);
        assert!(saida[0].contains("color: #ff2e88"), "{}", saida[0]);
        assert_eq!(saida[1], "#ff8fab");
        // Espanol: importar + "estilo", importar + "servidor".
        let saida = rodar(
            "importar + \"estilo\"\n\
             la \"pagina\" es igual a (pagina_nueva(\"Mi pagina\"))\n\
             pagina_color(pagina, \"fondo\", \"rosa_claro\")\n\
             la \"foto\" es igual a (imagen(\"foto.png\", \"descripcion\"))\n\
             estilo(foto, \"ancho\", \"240px\")\n\
             pagina_agregar(pagina, foto)\n\
             mostrar (pagina_html(pagina))",
        );
        assert!(saida[0].contains("width: 240px"), "{}", saida[0]);
        // As formas de importacao das tres linguas sao reconhecidas na
        // verificacao, sem rede nem token.
        for fonte in [
            "importar \"discord\"\nimportar + \"estilo\"\nimportar + \"servidor\"",
            "import \"discord\"\nimport + \"style\"\nimport + \"server\"",
            "importar \"discord\"\nimportar + \"estilo\"\nimportar + \"servidor\"",
            "usar \"discord\"\nuse \"telegram\"",
            "importar \"https://exemplo.com/minha-lib.um\"",
            "importar + \"localhost\"",
        ] {
            let pasta = pasta_temporaria("verificar-importadores");
            verificar_fonte(fonte, &pasta, &mut HashSet::new())
                .unwrap_or_else(|e| panic!("verificacao falhou para {:?}: {}", fonte, e));
        }
    }

    #[test]
    fn conversa_natural_do_andrew() {
        // As frases exatas pedidas para a v0.5.0.
        let saida = rodar_com_respostas(
            "oi, cria uma caixinha chamada \"brilho\" com o valor 7\n\
             mostra o brilho\n\
             muda o brilho para 42\n\
             se o brilho for maior que 10, mostra \"brilhou\"\n\
             repete 3 vezes: mostra \"oi\"\n\
             pergunta \"Qual é o seu nome?\" e guarda em \"nome\"\n\
             mostra \"Oi, \" + nome",
            &["Andrew"],
        );
        assert_eq!(
            saida,
            vec!["7", "brilhou", "oi", "oi", "oi", "Oi, Andrew"]
        );
    }

    #[test]
    fn conversa_natural_extras() {
        let saida = rodar(
            "por favor, cria uma fichinha chamada \"chaerin\"\n\
             cria uma caixinha chamada \"fofura\" com o valor 5\n\
             adiciona a \"fofura\" a \"chaerin\"\n\
             muda a fofura para 1000\n\
             mostra a fofura\n\
             cria uma lista chamada \"frutas\" com \"maca\", \"banana\"\n\
             adiciona \"uva\" na lista \"frutas\"\n\
             para cada item da lista frutas: mostra o item\n\
             tira \"uva\" da lista \"frutas\"\n\
             mostra as frutas\n\
             guarda 41 em \"resposta\"\n\
             aumenta a resposta em 1\n\
             diminui a resposta em 2\n\
             mostra a resposta\n\
             o brilho eh 7\n\
             mostra o brilho\n\
             se o brilho for menor que 10, mostra \"pouco\" senao mostra \"muito\"\n\
             apaga a caixinha \"brilho\"\n\
             obrigado\n\
             tchau",
        );
        assert_eq!(
            saida,
            vec![
                "1000",
                "maca",
                "banana",
                "uva",
                "[\"maca\", \"banana\"]",
                "40",
                "7",
                "pouco",
                "De nada!",
                "Tchau! Ate logo.",
            ]
        );
        // pergunta sem guarda fica na caixinha "resposta".
        let saida = rodar_com_respostas(
            "pergunta \"Tudo bem?\"\nmostra a resposta",
            &["sim"],
        );
        assert_eq!(saida, vec!["sim"]);
        // para sozinho para a repeticao.
        let saida = rodar(
            "repete 5 vezes:\n  mostra \"oi\"\n  para\nfim\nmostra \"acabou\"",
        );
        assert_eq!(saida, vec!["oi", "acabou"]);
    }

    #[test]
    fn conversa_natural_em_ingles_e_espanhol() {
        let saida = rodar_com_respostas(
            "hello, create a box called \"shine\" with value 7\n\
             show the shine\n\
             change the shine to 42\n\
             if the shine is greater than 10, show \"shone\"\n\
             repeat 2 times: show \"hi\"\n\
             ask \"What is your name?\" and save in \"name\"\n\
             show \"Hi, \" + name\n\
             create a list called \"fruits\" with \"apple\", \"banana\"\n\
             for each item in the list fruits: show the item\n\
             delete the box \"shine\"\n\
             thanks",
            &["Andrew"],
        );
        assert_eq!(
            saida,
            vec![
                "7", "shone", "hi", "hi", "Hi, Andrew", "apple", "banana",
                "De nada!",
            ]
        );
        let saida = rodar_com_respostas(
            "hola, crea una cajita llamada \"brillo\" con el valor 7\n\
             muestra el brillo\n\
             cambia el brillo a 42\n\
             si el brillo es mayor que 10, muestra \"brillo mucho\"\n\
             repite 2 veces: muestra \"hola\"\n\
             pregunta \"¿Cómo te llamas?\" y guarda en \"nombre\"\n\
             muestra \"Hola, \" + nombre\n\
             crea una lista llamada \"frutas\" con \"manzana\", \"banana\"\n\
             para cada item de la lista frutas: muestra el item\n\
             borra la cajita \"brillo\"\n\
             gracias",
            &["Andrew"],
        );
        assert_eq!(
            saida,
            vec![
                "7",
                "brillo mucho",
                "hola",
                "hola",
                "Hola, Andrew",
                "manzana",
                "banana",
                "De nada!",
            ]
        );
    }

    #[test]
    fn conversa_erros_tem_linha_e_dica() {
        let erro = erro_de("cria uma caixinha chamada");
        assert!(erro.contains("linha 1"), "{}", erro);
        assert!(erro.contains("Orientação:"), "{}", erro);
        assert!(erro.contains("cria uma caixinha chamada"), "{}", erro);
        let erro = erro_de("apaga a caixinha \"nada-aqui\"");
        assert!(erro.contains("ainda não existe"), "{}", erro);
        assert!(erro.contains("Orientação:"), "{}", erro);
        let erro = erro_de("pergunta \"Oi?\" e mostra \"x\"");
        assert!(erro.contains("guarda em"), "{}", erro);
        // Caixinha chamada "oi", "mostra" ou "o" continua funcionando.
        let saida = rodar(
            "a \"oi\" eh igual a (3)\nmostra o oi\na \"o\" eh igual a (4)\nmostra o",
        );
        assert_eq!(saida, vec!["3", "4"]);
    }

    #[test]
    fn unispeak_frances_da_1000() {
        let saida = rodar(
            "importer + \"unispeak\"\n\
             bonjour, cree une boite appelee \"fofura\" avec la valeur 5\n\
             cree une fiche appelee \"chaerin\"\n\
             ajoute la \"fofura\" a la \"chaerin\"\n\
             change la \"fofura\" pour \"1000\"\n\
             -- afficher (fofura) - de (chaerin)\n\
             si la fofura est plus grand que 10, montre \"ca brille\"\n\
             repete 2 fois: montre \"salut\"",
        );
        assert_eq!(saida, vec!["1000", "ca brille", "salut", "salut"]);
    }

    #[test]
    fn unispeak_alemao_da_1000() {
        let saida = rodar(
            "importieren + \"unispeak\"\n\
             hallo, erstelle ein Kästchen genannt \"fofura\" mit dem Wert 5\n\
             erstelle eine Karte genannt \"chaerin\"\n\
             füge die \"fofura\" zu der \"chaerin\" hinzu\n\
             ändere die \"fofura\" zu \"1000\"\n\
             -- zeigen (fofura) - von (chaerin)\n\
             wenn die fofura größer als 10 ist, zeige \"es leuchtet\"\n\
             wiederhole 2 mal: zeige \"hallo\"",
        );
        assert_eq!(saida, vec!["1000", "es leuchtet", "hallo", "hallo"]);
    }

    #[test]
    fn unispeak_italiano_e_holandes_dao_1000() {
        let saida = rodar(
            "importare + \"unispeak\"\n\
             ciao, crea una scatola chiamata \"fofura\" con il valore 5\n\
             crea una scheda chiamata \"chaerin\"\n\
             aggiungi la \"fofura\" alla \"chaerin\"\n\
             cambia la \"fofura\" a \"1000\"\n\
             -- mostrare (fofura) - di (chaerin)",
        );
        assert_eq!(saida, vec!["1000"]);
        let saida = rodar(
            "importeer + \"unispeak\"\n\
             hallo, maak een doosje genaamd \"fofura\" met de waarde 5\n\
             maak een kaart genaamd \"chaerin\"\n\
             voeg de \"fofura\" aan de \"chaerin\" toe\n\
             verander de \"fofura\" naar \"1000\"\n\
             -- tonen (fofura) - van (chaerin)\n\
             als de fofura groter dan 10 is, toon \"het schijnt\"\n\
             herhaal 2 keer: toon \"hallo\"",
        );
        assert_eq!(saida, vec!["1000", "het schijnt", "hallo", "hallo"]);
    }

    #[test]
    fn unispeak_so_com_importar_e_nomes_intactos() {
        // Sem importar, palavra estrangeira continua erro normal, com a
        // orientacao de importar a UniSpeakEngine.
        let erro = erro_de(
            "cree une boite appelee \"brilho\" avec la valeur 7\nmontre le brilho",
        );
        assert!(erro.contains("linha 1"), "{}", erro);
        assert!(erro.contains("unispeak"), "{}", erro);
        // Nomes e textos entre aspas e comentarios nunca sao traduzidos.
        let saida = rodar_com_respostas(
            "importer + \"unispeak\"\n\
             # montre le brilho\n\
             cree une boite appelee \"montre\" avec la valeur 7\n\
             montre le montre\n\
             montre \"montre le brilho\"\n\
             cree une liste appelee \"fruits\" avec \"pomme\", \"banane\"\n\
             pour chaque fruit dans la liste fruits: montre le fruit\n\
             demande \"Quel est ton nom ?\" et garde dans \"nom\"\n\
             montre \"Bonjour, \" + nom\n\
             si le montre est egal a 7 alors\n\
             montre \"sept\"\n\
             sinon\n\
             montre \"autre\"\n\
             fin",
            &["Andrew"],
        );
        assert_eq!(
            saida,
            vec![
                "7",
                "montre le brilho",
                "pomme",
                "banane",
                "Bonjour, Andrew",
                "sept",
            ]
        );
        // Magias da extensao so depois do import.
        let erro = erro_de("mostrar (unispeak_versao())");
        assert!(erro.contains("unispeak"), "{}", erro);
        let saida = rodar(
            "importar + \"unispeak\"\n\
             mostrar (unispeak_versao())\n\
             mostrar (tamanho(unispeak_linguas()))",
        );
        assert_eq!(saida, vec![unispeak_versao_mapa(), "4".to_string()]);
    }

    #[test]
    fn unispeak_traducao_para_portugues_canonico() {
        let traduzido = traduzir_unispeak(
            "importer + \"unispeak\"\n\
             cree une boite appelee \"fofura\" avec la valeur 5\n\
             montre la fofura",
        );
        assert_eq!(
            traduzido,
            "importar + \"unispeak\"\n\
             cria uma caixinha chamada \"fofura\" com o valor 5\n\
             mostra a fofura"
        );
        let traduzido = traduzir_unispeak(
            "importieren + \"unispeak\"\n\
             erstelle ein Kästchen genannt \"fofura\" mit dem Wert 5\n\
             zeige die fofura",
        );
        assert!(traduzido.contains("importar + \"unispeak\""), "{}", traduzido);
        assert!(
            traduzido.contains("cria um caixinha chamada \"fofura\" com o valor 5"),
            "{}",
            traduzido
        );
        assert!(traduzido.contains("mostra a fofura"), "{}", traduzido);
        // O mapa embutido e o unispeak.json da raiz, com as quatro linguas.
        let mapa = carregar_unispeak();
        assert_eq!(mapa.linguas.len(), 4);
        assert!(!mapa.versao.is_empty());
        for lingua in &mapa.linguas {
            assert!(!lingua.palavras.is_empty(), "{}", lingua.chave);
            assert!(!lingua.frases.is_empty(), "{}", lingua.chave);
        }
        // Verificacao reconhece programa em frances sem executar.
        let pasta = pasta_temporaria("verificar-unispeak");
        verificar_fonte(
            "importer + \"unispeak\"\ncree une boite appelee \"x\" avec la valeur 1",
            &pasta,
            &mut HashSet::new(),
        )
        .unwrap();
    }

    #[test]
    fn manifesto_univerdroid_e_catalogo_validos() {
        // Os arquivos que o Univerdroid baixa do repositorio precisam ser
        // JSON valido, com a versao desta release e URLs raw oficiais.
        for (arquivo, conteudo) in [
            ("univerdroid.json", include_str!("../univerdroid.json")),
            ("catalogo.json", include_str!("../catalogo.json")),
            ("unispeak.json", UNISPEAK_JSON),
        ] {
            json_para_valor(conteudo)
                .unwrap_or_else(|e| panic!("{} invalido: {}", arquivo, e));
        }
        let manifesto = json_para_valor(include_str!("../univerdroid.json")).unwrap();
        let campos = campos_do_mapa(&manifesto);
        assert_eq!(texto_do_campo(&campos, "versao_um"), VERSAO);
        assert_eq!(texto_do_campo(&campos, "nucleo_minimo"), VERSAO);
        assert!(texto_do_campo(&campos, "url_apk").ends_with("/Univerdroid.apk"));
        let unispeak = campos
            .iter()
            .find(|(k, _)| k == "unispeak")
            .map(|(_, v)| campos_do_mapa(v))
            .unwrap_or_default();
        assert_eq!(
            texto_do_campo(&unispeak, "versao"),
            unispeak_versao_mapa()
        );
    }

}
