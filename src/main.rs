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

pub const VERSAO: &str = "0.7.0";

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



// ---------------------------------------------------------------- multiUM
//
// Extensao oficial `importar + "multiUM"` (v0.6.0): valida variacoes de
// escrita e libera truques rapidos, normalizando o programa para a forma
// canonica da UM antes da analise sintatica, como a UniSpeakEngine faz com
// outras linguas. Exemplos:
//   "chae" eh (7)          ->  a "chae" eh igual a (7)
//   mostrar (chae)         ->  7
//   oie, mostar "oi" e valeu
//                          ->  oi, mostrar "oi"; obrigado
// Sem importar a extensao, o comportamento e o atual; a unica excecao e o
// truque reconhecivel (por exemplo `"chae" eh (7)` sem importar), que da
// erro em portugues ensinando a importar a multiUM, sem executar nada.
//
// Regras de protecao, iguais as da UniSpeakEngine:
// - textos entre aspas e comentarios nunca sao alterados;
// - nome de caixinha, fichinha ou magia definido no programa ou na sessao
//   nunca e corrigido, mesmo que pareca erro de digitacao de palavra-chave
//   (uma caixinha chamada "mostar" continua sendo "mostar");
// - palavra depois de ponto, de artigo ou de operador nao e palavra-chave;
// - erro de digitacao leve (distancia de edicao 1) so e corrigido em
//   palavra-chave longa (5 letras ou mais) e em posicao de palavra-chave;
//   se duas palavras-chave diferentes estiverem a distancia 1, o erro
//   apresenta as opcoes em portugues, sem adivinhar.

/// Versao da extensao multiUM, devolvida por multiUM_versao().
pub const MULTI_UM_VERSAO: &str = "0.7.0";

const SAUDACOES_MULTI: &[&str] = &["oi", "oie", "ola", "eae", "ei", "opa"];
const VERBOS_COMANDO_MULTI: &[&str] = &[
    "mostrar", "mostra", "mostre", "imprimir", "falar", "diz", "show", "print",
    "say", "muestra", "cria", "criar", "crie", "create", "crear", "crea",
    "muda", "mudar", "mude", "troca", "troque", "change", "cambiar", "cambia",
    "guarda", "guardar", "guarde", "pergunta", "pergunte", "ask", "pregunta",
    "repete", "repetir", "repita", "repeat", "repite", "adiciona", "adicionar",
    "adicione", "add", "apaga", "apagar", "aumenta", "diminui", "tira",
    "se", "if", "si", "enquanto", "while", "mientras", "para", "for",
    "magia", "tentar", "try", "devolver", "return", "importar", "import",
    "usar", "use", "parar", "continuar", "dar",
];

/// Grupos de palavras-chave de comando para correcao de digitacao: cada
/// grupo tem a forma canonica e as formas aceitas. A ambiguidade e medida
/// entre grupos diferentes; "mostraa" esta a distancia 1 de "mostra" e de
/// "mostrar", mas as duas levam a "mostrar", entao nao ha ambiguidade.
const GRUPOS_COMANDO_MULTI: &[(&str, &[&str])] = &[
    ("mostrar", &["mostrar", "mostra", "mostre", "muestra"]),
    ("imprimir", &["imprimir"]),
    ("falar", &["falar"]),
    ("cria", &["cria", "criar", "crie", "crea", "crear"]),
    ("muda", &["muda", "mudar", "mude", "troca", "troque", "cambia", "cambiar"]),
    ("guarda", &["guarda", "guardar", "guarde"]),
    ("pergunta", &["pergunta", "perguntar", "pergunte", "pregunta", "preguntar"]),
    ("repete", &["repete", "repetir", "repita", "repite"]),
    ("adiciona", &["adiciona", "adicionar", "adicione"]),
    ("apaga", &["apaga", "apagar"]),
    ("aumenta", &["aumenta", "aumentar"]),
    ("diminui", &["diminui", "diminuir"]),
    ("enquanto", &["enquanto", "mientras"]),
    ("magia", &["magia"]),
    ("devolver", &["devolver"]),
    ("tentar", &["tentar"]),
    ("importar", &["importar"]),
    ("obrigado", &["obrigado", "obrigada", "valeu"]),
    ("tchau", &["tchau"]),
    ("então", &["entao", "entonces"]),
    ("senão", &["senao", "sino"]),
];

/// Palavras-chave estruturais, corrigidas somente na posicao esperada da
/// frase (depois de artigo, de "eh", de numero, de "para" etc.).
const GRUPOS_ESTRUTURAIS_MULTI: &[(&str, &[&str])] = &[
    ("caixinha", &["caixinha"]),
    ("fichinha", &["fichinha"]),
    ("chamada", &["chamada", "chamado"]),
    ("valor", &["valor"]),
    ("igual", &["igual"]),
    ("então", &["entao"]),
    ("senão", &["senao"]),
    ("vezes", &["vezes"]),
    ("existe", &["existe"]),
    ("lista", &["lista"]),
    ("cada", &["cada"]),
];

/// Palavras conhecidas que nunca sao erro de digitacao de outra.
const PALAVRAS_CONHECIDAS_MULTI: &[&str] = &[
    "a", "o", "os", "as", "um", "uma", "the", "an", "el", "la", "los", "las",
    "un", "una", "e", "ou", "eh", "is", "es", "igual", "equal", "vale",
    "equals", "se", "if", "si", "entao", "then", "entonces", "senao", "else",
    "sino", "fim", "end", "fin", "enquanto", "while", "mientras", "para",
    "cada", "each", "em", "in", "en", "na", "no", "de", "da", "do", "from",
    "com", "with", "con", "por", "que", "for", "seja", "maior", "menor",
    "greater", "less", "diferente", "different", "nao", "not", "sim",
    "verdadeiro", "true", "yes", "falso", "false", "nada", "nenhum", "null",
    "caixinha", "fichinha", "lista", "box", "card", "list", "cajita",
    "ficha", "chamada", "chamado", "called", "llamada", "llamado", "valor",
    "value", "itens", "items", "existe", "exists", "vezes", "vez", "times",
    "veces", "magia", "magic", "tentar", "try", "pegar", "catch", "devolver",
    "return", "parar", "stop", "continuar", "continue", "dar", "erro",
    "error", "importar", "import", "usar", "use", "oi", "oie", "ola", "eae",
    "ei", "opa", "hello", "hi", "hey", "hola", "obrigado", "obrigada",
    "valeu", "thanks", "gracias", "tchau", "bye", "adios", "please", "favor",
    "me", "resposta", "answer", "mostrar", "mostra", "mostre", "imprimir",
    "falar", "diz", "show", "print", "say", "muestra", "cria", "criar",
    "crie", "create", "crear", "crea", "muda", "mudar", "mude", "troca",
    "troque", "change", "cambiar", "cambia", "guarda", "guardar", "guarde",
    "pergunta", "perguntar", "pergunte", "ask", "pregunta", "preguntar",
    "repete", "repetir", "repita", "repeat", "repite", "adiciona",
    "adicionar", "adicione", "add", "apaga", "apagar", "delete", "remove",
    "borra", "aumenta", "aumentar", "diminui", "diminuir", "tira", "quita",
    "colocar", "faca", "do", "hacer",
];

#[derive(Clone, Debug, PartialEq)]
enum ParteMulti {
    Palavra(String),
    Texto(String),
    Numero(String),
    Simbolo(String),
    Espaco(String),
    Comentario(String),
}

impl ParteMulti {
    fn texto(&self) -> &str {
        match self {
            ParteMulti::Palavra(s)
            | ParteMulti::Texto(s)
            | ParteMulti::Numero(s)
            | ParteMulti::Simbolo(s)
            | ParteMulti::Espaco(s)
            | ParteMulti::Comentario(s) => s,
        }
    }
    fn significativa(&self) -> bool {
        !matches!(self, ParteMulti::Espaco(_) | ParteMulti::Comentario(_))
    }
    fn palavra_norm(&self) -> Option<String> {
        match self {
            ParteMulti::Palavra(p) => Some(norm(p)),
            _ => None,
        }
    }
    fn eh_palavra(&self, palavras: &[&str]) -> bool {
        self.palavra_norm()
            .map(|p| palavras.contains(&p.as_str()))
            .unwrap_or(false)
    }
    fn eh_simbolo(&self, simbolos: &[&str]) -> bool {
        match self {
            ParteMulti::Simbolo(s) => simbolos.contains(&s.as_str()),
            _ => false,
        }
    }
    fn termina_valor(&self) -> bool {
        matches!(
            self,
            ParteMulti::Texto(_) | ParteMulti::Numero(_)
        ) || self.eh_simbolo(&[")", "]", "}"])
            || (matches!(self, ParteMulti::Palavra(_))
                && !self.eh_palavra(&[
                    "e", "ou", "eh", "is", "es", "igual", "de", "para", "em",
                    "com", "a", "o", "um", "uma", "the", "el", "la", "na",
                    "no", "da", "do", "que", "for", "seja", "maior", "menor",
                    "entao", "senao", "se", "enquanto", "cria", "criar",
                    "mostra", "mostrar", "muda", "mudar", "guarda",
                    "pergunta", "repete", "adiciona", "adicionar",
                ]))
    }
    fn comeca_valor(&self) -> bool {
        matches!(
            self,
            ParteMulti::Texto(_) | ParteMulti::Numero(_) | ParteMulti::Palavra(_)
        ) || self.eh_simbolo(&["(", "[", "{", "-"])
    }
}

/// Conteudo de um texto entre aspas, sem as aspas (sem desfazer escapes:
/// serve para reconhecer nomes simples, como "multiUM").
fn conteudo_texto_multi(parte: &ParteMulti) -> Option<String> {
    let ParteMulti::Texto(t) = parte else {
        return None;
    };
    let mut chars = t.chars();
    let _ = chars.next();
    let mut conteudo: String = chars.collect();
    if conteudo.ends_with('"') || conteudo.ends_with('\'') || conteudo.ends_with('\u{00bb}') {
        conteudo.pop();
    }
    Some(conteudo)
}

fn chave_nome_multi(nome: &str) -> String {
    norm(nome).replace(['-', '_'], "")
}

/// Verdadeiro quando o nome escrito e a extensao multiUM, em qualquer
/// caixa: multiUM, multiUm, MULTIUM, "multi-um".
fn eh_nome_multi_um(parte: &ParteMulti) -> bool {
    let nome = match parte {
        ParteMulti::Palavra(p) => Some(p.clone()),
        ParteMulti::Texto(_) => conteudo_texto_multi(parte),
        _ => None,
    };
    nome.map(|n| chave_nome_multi(&n) == "multium")
        .unwrap_or(false)
}

fn tokenizar_multi(fonte: &str) -> Vec<ParteMulti> {
    let chars: Vec<char> = fonte.chars().collect();
    let mut partes = Vec::new();
    let mut i = 0usize;
    let mut profundidade = 0usize;
    let mut inicio_linha = true;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            let inicio = i;
            while i < chars.len() && chars[i].is_whitespace() {
                if chars[i] == '\n' {
                    inicio_linha = true;
                }
                i += 1;
            }
            partes.push(ParteMulti::Espaco(chars[inicio..i].iter().collect()));
            continue;
        }
        if c == '#' {
            let inicio = i;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            partes.push(ParteMulti::Comentario(
                chars[inicio..i].iter().collect(),
            ));
            continue;
        }
        // "-- mostrar ..." e comando; "-- texto livre" e comentario, com as
        // mesmas protecoes do analisador lexico (dentro de parenteses e
        // subtracao de negativo, nunca comentario).
        if c == '-' && i + 1 < chars.len() && chars[i + 1] == '-' && profundidade == 0 {
            let resto: String = chars[i + 2..]
                .iter()
                .take_while(|ch| **ch != '\n')
                .collect();
            let resto_aparado = resto.trim_start();
            let primeira: String = resto_aparado
                .chars()
                .take_while(|ch| ch.is_alphabetic() || *ch == '_')
                .collect();
            let chave = norm(&primeira);
            let eh_comando = COMANDOS.contains(&chave.as_str())
                || ["mostre", "mostar"].contains(&chave.as_str());
            let antes_ok = inicio_linha
                || (i > 0
                    && (chars[i - 1].is_whitespace()
                        || matches!(chars[i - 1], ';' | ':' | ',')));
            let depois_ok = i + 2 >= chars.len() || chars[i + 2].is_whitespace();
            if !eh_comando && antes_ok && depois_ok && (inicio_linha || !primeira.is_empty()) {
                let inicio = i;
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                partes.push(ParteMulti::Comentario(
                    chars[inicio..i].iter().collect(),
                ));
                continue;
            }
            partes.push(ParteMulti::Simbolo("--".to_string()));
            i += 2;
            inicio_linha = false;
            continue;
        }
        inicio_linha = false;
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
            partes.push(ParteMulti::Texto(chars[inicio..i].iter().collect()));
            continue;
        }
        if c.is_ascii_digit() {
            let inicio = i;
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
                }
                i += 1;
            }
            partes.push(ParteMulti::Numero(chars[inicio..i].iter().collect()));
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let inicio = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            partes.push(ParteMulti::Palavra(chars[inicio..i].iter().collect()));
            continue;
        }
        let dois: String = chars[i..].iter().take(2).collect();
        if ["==", "!=", "<=", ">="].contains(&dois.as_str()) {
            partes.push(ParteMulti::Simbolo(dois));
            i += 2;
            continue;
        }
        if matches!(c, '(' | '[' | '{') {
            profundidade += 1;
        } else if matches!(c, ')' | ']' | '}') {
            profundidade = profundidade.saturating_sub(1);
        }
        partes.push(ParteMulti::Simbolo(c.to_string()));
        i += 1;
    }
    partes
}

fn significativos_multi(partes: &[ParteMulti]) -> Vec<usize> {
    partes
        .iter()
        .enumerate()
        .filter(|(_, p)| p.significativa())
        .map(|(i, _)| i)
        .collect()
}

fn profundidades_multi(partes: &[ParteMulti]) -> Vec<usize> {
    let mut profundidade = 0usize;
    let mut saida = Vec::with_capacity(partes.len());
    for parte in partes {
        if parte.eh_simbolo(&[")", "]", "}"]) {
            profundidade = profundidade.saturating_sub(1);
        }
        saida.push(profundidade);
        if parte.eh_simbolo(&["(", "[", "{"]) {
            profundidade += 1;
        }
    }
    saida
}

fn linha_da_parte_multi(partes: &[ParteMulti], indice: usize) -> usize {
    1 + partes[..indice.min(partes.len())]
        .iter()
        .map(|p| p.texto().matches('\n').count())
        .sum::<usize>()
}

fn tem_quebra_entre_multi(partes: &[ParteMulti], de: usize, ate: usize) -> bool {
    partes[de + 1..ate]
        .iter()
        .any(|p| p.texto().contains('\n'))
}

fn reconstruir_multi(partes: &[ParteMulti]) -> String {
    partes.iter().map(|p| p.texto()).collect()
}

/// Distancia de edicao (Levenshtein) entre duas palavras ja normalizadas.
fn distancia_edicao_multi(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut anterior: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut atual = vec![i];
        for j in 1..=b.len() {
            let custo = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            atual.push(
                (anterior[j] + 1)
                    .min(atual[j - 1] + 1)
                    .min(anterior[j - 1] + custo),
            );
        }
        anterior = atual;
    }
    anterior[b.len()]
}

/// Formas canonicas a distancia de edicao 1 da palavra, sem repetir.
fn candidatos_typo_multi(
    palavra: &str,
    grupos: &[(&'static str, &[&str])],
) -> Vec<&'static str> {
    let mut saida: Vec<&'static str> = Vec::new();
    if palavra.chars().count() < 5
        || palavra.contains('_')
        || !palavra.chars().all(|c| c.is_alphabetic())
        || PALAVRAS_CONHECIDAS_MULTI.contains(&palavra)
    {
        return saida;
    }
    for (canonica, formas) in grupos {
        if formas
            .iter()
            .any(|forma| distancia_edicao_multi(palavra, forma) == 1)
            && !saida.contains(canonica)
        {
            saida.push(canonica);
        }
    }
    saida
}

fn erro_ambiguidade_multi(
    partes: &[ParteMulti],
    indice: usize,
    palavra: &str,
    opcoes: &[&str],
) -> ErroUm {
    let lista = opcoes
        .iter()
        .map(|o| format!("\"{}\"", o))
        .collect::<Vec<_>>()
        .join(" ou ");
    ErroUm::novo(
        linha_da_parte_multi(partes, indice),
        format!(
            "a palavra \"{}\" pode ser {}; a multiUM não adivinha quando há duas opções",
            palavra, lista
        ),
    )
    .com_dica(format!(
        "escreva a palavra desejada por extenso: {}",
        opcoes.join(" ou ")
    ))
}

/// Nomes definidos no programa (caixinha, fichinha, magia, parametro,
/// item de para cada, nome do pegar), normalizados. Esses nomes nunca sao
/// corrigidos nem confundidos com variacao de palavra-chave.
fn nomes_definidos_multi(
    partes: &[ParteMulti],
    conhecidos: &HashSet<String>,
) -> HashSet<String> {
    let mut nomes: HashSet<String> = conhecidos.clone();
    let sig = significativos_multi(partes);
    let palavra = |pos: usize| -> Option<String> {
        sig.get(pos).and_then(|i| partes[*i].palavra_norm())
    };
    let nome_em = |pos: usize| -> Option<String> {
        let parte = &partes[*sig.get(pos)?];
        match parte {
            ParteMulti::Palavra(p) => Some(norm(p)),
            ParteMulti::Texto(_) => conteudo_texto_multi(parte).map(|t| norm(&t)),
            _ => None,
        }
    };
    for pos in 0..sig.len() {
        let Some(atual) = palavra(pos) else { continue };
        match atual.as_str() {
            "chamada" | "chamado" | "called" | "llamada" | "llamado" => {
                if let Some(nome) = nome_em(pos + 1) {
                    nomes.insert(nome);
                }
            }
            "magia" | "magic" => {
                if let Some(nome) = nome_em(pos + 1) {
                    nomes.insert(nome);
                }
                // Parametros entre parenteses tambem sao nomes.
                let mut q = pos + 2;
                if sig.get(q).map(|i| partes[*i].eh_simbolo(&["("])).unwrap_or(false) {
                    q += 1;
                    while q < sig.len()
                        && !partes[sig[q]].eh_simbolo(&[")"])
                    {
                        if let Some(nome) = nome_em(q) {
                            nomes.insert(nome);
                        }
                        q += 1;
                    }
                }
            }
            "cada" | "each" => {
                if let Some(nome) = nome_em(pos + 1) {
                    nomes.insert(nome);
                }
            }
            "pegar" | "catch" | "capturar" | "atrapar" => {
                if let Some(nome) = nome_em(pos + 1) {
                    nomes.insert(nome);
                }
            }
            _ => {}
        }
        // Nome a esquerda de atribuicao ou de truque: nome = / nome eh /
        // nome igual / "nome" eh / a "nome" ... / muda "nome" ...
        let seguinte = palavra(pos + 1).unwrap_or_default();
        let seguinte_simbolo = sig
            .get(pos + 1)
            .map(|i| partes[*i].eh_simbolo(&["="]))
            .unwrap_or(false);
        if seguinte_simbolo
            || ["eh", "e", "igual", "existe", "exists", "vale"].contains(&seguinte.as_str())
        {
            if let Some(nome) = nome_em(pos) {
                nomes.insert(nome);
            }
        }
        // Artigo so define nome no inicio do comando (a "x" eh igual a,
        // o brilho eh 42); no meio da frase ele acompanha palavra-chave
        // ou nome ja definido (com o valor, mostra o brilho).
        let artigo_no_inicio = ["a", "o", "the", "el", "la"]
            .contains(&atual.as_str())
            && (pos == 0
                || tem_quebra_entre_multi(partes, sig[pos - 1], sig[pos])
                || partes[sig[pos - 1]].eh_simbolo(&[";", ":", ","])
                || partes[sig[pos - 1]].eh_palavra(&[
                    "entao", "senao", "fim", "end", "fin",
                ]));
        if artigo_no_inicio
            || ["muda", "mudar", "mude", "troca", "troque", "change",
                "cambia", "apaga", "apagar", "delete"]
                .contains(&atual.as_str())
        {
            if let Some(nome) = nome_em(pos + 1) {
                nomes.insert(nome);
            }
            // muda o brilho / apaga a caixinha "brilho"
            if palavra(pos + 1)
                .map(|p| {
                    ["o", "a", "the", "el", "la", "caixinha", "fichinha", "lista"]
                        .contains(&p.as_str())
                })
                .unwrap_or(false)
            {
                if let Some(nome) = nome_em(pos + 2) {
                    nomes.insert(nome);
                }
            }
        }
        if atual == "em" || atual == "in" || atual == "en" {
            // guarda 42 em "brilho": o destino tambem e nome definido.
            if let Some(nome) = nome_em(pos + 1) {
                nomes.insert(nome);
            }
        }
    }
    nomes
}

/// Posicao (no vetor de significativos) do inicio do comando/segmento ao
/// qual a posicao pertence: volta ate quebra de linha, ;, :, virgula,
/// entao, senao ou fim.
fn inicio_segmento_multi(partes: &[ParteMulti], sig: &[usize], pos: usize) -> usize {
    let mut inicio = pos;
    while inicio > 0 {
        let anterior = &partes[sig[inicio - 1]];
        if tem_quebra_entre_multi(partes, sig[inicio - 1], sig[inicio]) {
            break;
        }
        if anterior.eh_simbolo(&[";", ":", ","])
            || anterior.eh_palavra(&[
                "entao", "then", "entonces", "senao", "else", "sino", "fim",
                "end", "fin",
            ])
        {
            break;
        }
        inicio -= 1;
    }
    inicio
}

fn primeira_palavra_segmento_multi(
    partes: &[ParteMulti],
    sig: &[usize],
    pos: usize,
) -> Option<String> {
    let inicio = inicio_segmento_multi(partes, sig, pos);
    partes[sig[inicio]].palavra_norm()
}

/// Verdadeiro quando a posicao inicia um comando: inicio do programa ou
/// da linha, depois de ;, :, virgula, entao, senao, fim, saudacao,
/// gentileza, "vezes" (corpo do repete) ou depois de um valor completo na
/// mesma linha (`a "x" eh igual a (7) mostra x`, como no programa de uma
/// linha so). Dentro de parenteses e depois de operador nunca e comando.
fn eh_inicio_comando_multi(
    partes: &[ParteMulti],
    sig: &[usize],
    profundidades: &[usize],
    pos: usize,
) -> bool {
    if profundidades[sig[pos]] > 0 {
        return false;
    }
    if pos == 0 {
        return true;
    }
    let anterior = &partes[sig[pos - 1]];
    if tem_quebra_entre_multi(partes, sig[pos - 1], sig[pos]) {
        if anterior.eh_simbolo(&[
            "+", "-", "*", "/", "%", "=", "==", "!=", "<", ">", "<=", ">=",
            "(", "[", "{", ".", ",",
        ]) {
            return false;
        }
        if anterior.eh_palavra(&[
            "e", "ou", "eh", "is", "es", "igual", "de", "para", "em", "com",
            "a", "o", "um", "uma", "the", "el", "la", "na", "no", "da", "do",
            "que", "for", "seja", "maior", "menor", "chamada", "chamado",
        ]) {
            return false;
        }
        return true;
    }
    if anterior.eh_simbolo(&[";", ":", ",", "--"]) {
        return true;
    }
    if anterior.eh_palavra(&[
        "entao", "then", "entonces", "senao", "else", "sino", "fim", "end",
        "fin", "faca", "do", "hacer", "favor", "please", "vezes", "vez",
        "times", "veces", "oi", "oie", "ola", "eae", "ei", "opa", "hello",
        "hi", "hey", "hola", "obrigado", "obrigada", "valeu", "tchau",
        "thanks", "gracias", "bye", "adios",
    ]) {
        return true;
    }
    // Depois de um valor completo, uma palavra de comando inicia outro
    // comando na mesma linha, exceto na condicao do se/enquanto, onde ela
    // pode ser o nome de uma caixinha (`se chae mostra entao` nao existe,
    // mas `se mostra entao` e a caixinha "mostra").
    if anterior.termina_valor() {
        let segmento = primeira_palavra_segmento_multi(partes, sig, pos)
            .unwrap_or_default();
        if ["se", "if", "si", "enquanto", "while", "mientras"]
            .contains(&segmento.as_str())
        {
            return false;
        }
        if let Some(palavra) = partes[sig[pos]].palavra_norm() {
            if ["entao", "then", "entonces", "senao", "else", "sino", "fim",
                "end", "fin"]
                .contains(&palavra.as_str())
            {
                return true;
            }
            return VERBOS_COMANDO_MULTI.contains(&palavra.as_str())
                || SAUDACOES_MULTI.contains(&palavra.as_str())
                || ["obrigado", "obrigada", "valeu", "tchau"]
                    .contains(&palavra.as_str())
                || !candidatos_typo_multi(&palavra, GRUPOS_COMANDO_MULTI).is_empty();
        }
        // Texto de truque depois de valor: mostra "oi" "chae" eh (7)
        if matches!(partes[sig[pos]], ParteMulti::Texto(_)) {
            if let Some(seguinte) = sig.get(pos + 1) {
                return partes[*seguinte].eh_palavra(&["eh", "e", "igual"])
                    || partes[*seguinte].eh_simbolo(&["="]);
            }
        }
    }
    false
}

/// A linha de importacao da extensao, em portugues, ingles ou espanhol,
/// com ou sem aspas e em qualquer caixa:
/// importar + "multiUM" / import + multiUM / importar + MULTIUM.
fn tem_import_multi_um(fonte: &str) -> bool {
    let partes = tokenizar_multi(fonte);
    let sig = significativos_multi(&partes);
    sig.windows(3).any(|janela| {
        partes[janela[0]].eh_palavra(&["importar", "import", "usar", "use"])
            && partes[janela[1]].eh_simbolo(&["+"])
            && eh_nome_multi_um(&partes[janela[2]])
    })
}

/// Canonicaliza a linha de importacao para importar + "multiUM".
fn canonicalizar_import_multi(partes: &mut [ParteMulti]) {
    let sig = significativos_multi(partes);
    for janela in sig.windows(3) {
        if partes[janela[0]].eh_palavra(&["importar", "import", "usar", "use"])
            && partes[janela[1]].eh_simbolo(&["+"])
            && eh_nome_multi_um(&partes[janela[2]])
        {
            partes[janela[0]] = ParteMulti::Palavra("importar".to_string());
            partes[janela[2]] = ParteMulti::Texto("\"multiUM\"".to_string());
        }
    }
}

/// Comandos ligados por "e": mostra "oi" e mostra "tchau" vira
/// mostra "oi"; mostrar "tchau". O "e" logico nao e tocado: dentro de
/// parenteses, na condicao do se/enquanto antes do entao, no para cada e
/// no repete antes do corpo, e em `pergunta ... e guarda em ...`, ele
/// continua sendo o "e" da frase ou da expressao. Tambem vale para
/// "and" e "y" ligando comandos em ingles e espanhol.
fn separar_comandos_por_e_multi(
    partes: &mut [ParteMulti],
) -> Result<(), ErroUm> {
    let sig = significativos_multi(partes);
    let profundidades = profundidades_multi(partes);
    for pos in 0..sig.len() {
        let indice = sig[pos];
        if profundidades[indice] > 0
            || !partes[indice].eh_palavra(&["e", "and", "y"])
            || pos == 0
            || pos + 1 >= sig.len()
        {
            continue;
        }
        if tem_quebra_entre_multi(partes, sig[pos - 1], indice)
            || tem_quebra_entre_multi(partes, indice, sig[pos + 1])
        {
            continue;
        }
        let anterior = &partes[sig[pos - 1]];
        if !anterior.termina_valor() {
            continue;
        }
        // O seguinte precisa iniciar um comando de verdade, com argumento
        // ou sozinho (saudacao, gentileza, truque de atribuicao).
        let seguinte = &partes[sig[pos + 1]];
        let seguinte_palavra = seguinte.palavra_norm().unwrap_or_default();
        let seguinte_inicia = if VERBOS_COMANDO_MULTI.contains(&seguinte_palavra.as_str())
            || SAUDACOES_MULTI.contains(&seguinte_palavra.as_str())
            || ["obrigado", "obrigada", "valeu", "tchau", "por"]
                .contains(&seguinte_palavra.as_str())
            || !candidatos_typo_multi(&seguinte_palavra, GRUPOS_COMANDO_MULTI).is_empty()
        {
            // Verbo de comando precisa de argumento depois dele, para
            // `mostrar a e mostra` continuar sendo expressao logica.
            let precisa_argumento = !SAUDACOES_MULTI.contains(&seguinte_palavra.as_str())
                && !["obrigado", "obrigada", "valeu", "tchau"]
                    .contains(&seguinte_palavra.as_str());
            !precisa_argumento
                || sig
                    .get(pos + 2)
                    .map(|i| {
                        !tem_quebra_entre_multi(partes, sig[pos + 1], *i)
                            && !partes[*i].eh_simbolo(&[";", ")"])
                            && !partes[*i].eh_palavra(&["fim", "end", "fin"])
                    })
                    .unwrap_or(false)
        } else if matches!(seguinte, ParteMulti::Texto(_)) {
            // Truque depois do e: mostra "oi" e "chae" eh (7)
            sig.get(pos + 2)
                .map(|i| {
                    partes[*i].eh_palavra(&["eh", "e", "igual"])
                        || partes[*i].eh_simbolo(&["="])
                })
                .unwrap_or(false)
        } else {
            false
        };
        if !seguinte_inicia {
            continue;
        }
        // Guardas de frase: condicao e corpo ainda nao abertos.
        let inicio = inicio_segmento_multi(partes, &sig, pos);
        let primeira = partes[sig[inicio]].palavra_norm().unwrap_or_default();
        let segmento_tem = |palavras: &[&str]| {
            (inicio..pos).any(|q| partes[sig[q]].eh_palavra(palavras))
        };
        let segmento_tem_simbolo = |simbolos: &[&str]| {
            (inicio..pos).any(|q| partes[sig[q]].eh_simbolo(simbolos))
        };
        if ["se", "if", "si", "enquanto", "while", "mientras"]
            .contains(&primeira.as_str())
            && !segmento_tem(&["entao", "then", "entonces"])
            && !segmento_tem_simbolo(&[":", ","])
        {
            continue;
        }
        if ["para", "for", "repete", "repetir", "repita", "repeat", "repite",
             "magia", "magic", "tentar", "try"]
            .contains(&primeira.as_str())
            && !segmento_tem_simbolo(&[":"])
            && !segmento_tem(&["entao", "then", "entonces", "faca", "do"])
        {
            continue;
        }
        // pergunta "Qual eh o seu nome?" e guarda em "nome": o e e da frase.
        if (["pergunta", "pergunte", "perguntar", "ask", "pregunta", "preguntar"].contains(&primeira.as_str())
            || candidatos_typo_multi(&primeira, GRUPOS_COMANDO_MULTI)
                .contains(&"pergunta"))
            && ["guarda", "guardar", "guarde", "save", "store"]
                .contains(&seguinte_palavra.as_str())
        {
            continue;
        }
        // Corpo de uma linha so do se/repete/para/enquanto: o segundo
        // comando ficaria fora do bloco, entao o e nao separa aqui. Em
        // bloco de varias linhas, cada linha separa normalmente:
        //   repete 3 vezes
        //     mostra "oi" e mostra "tchau"
        //   fim
        let mut inicio_linha = pos;
        while inicio_linha > 0
            && !tem_quebra_entre_multi(
                partes,
                sig[inicio_linha - 1],
                sig[inicio_linha],
            )
        {
            inicio_linha -= 1;
        }
        let abre_corpo = (inicio_linha..pos).any(|q| {
            partes[sig[q]].eh_palavra(&[
                "se", "if", "si", "enquanto", "while", "mientras", "repete",
                "repetir", "repita", "repeat", "repite", "para", "for",
            ])
        });
        let tem_abertura = (inicio_linha..pos).any(|q| {
            partes[sig[q]].eh_palavra(&["entao", "then", "entonces", "faca", "do"])
                || partes[sig[q]].eh_simbolo(&[":"])
        });
        let tem_fim = (inicio_linha..pos).any(|q| {
            partes[sig[q]].eh_palavra(&["fim", "end", "fin"])
        });
        if abre_corpo && tem_abertura && !tem_fim {
            return Err(ErroUm::novo(
                linha_da_parte_multi(partes, indice),
                "comandos ligados por \"e\" dentro do corpo de uma linha só do se, do enquanto, do repete ou do para cada ainda não são separados pela multiUM",
            )
            .com_dica(
                "escreva o bloco em várias linhas e ligue os comandos dentro dele: repete 2 vezes, na linha seguinte mostra \"oi\" e mostra \"tchau\", e depois fim",
            ));
        }
        partes[indice] = ParteMulti::Simbolo(";".to_string());
    }
    Ok(())
}

/// Virgula ligando comandos: "chae" eh (7), mostra chae. A virgula da
/// condicao do se, da lista de itens e dos ingredientes nao e tocada
/// (profundidade maior que zero, ou segmento que comeca com se, cria,
/// repete, para, magia ou pergunta).
fn separar_comandos_por_virgula_multi(partes: &mut [ParteMulti]) {
    let sig = significativos_multi(partes);
    let profundidades = profundidades_multi(partes);
    for pos in 0..sig.len() {
        let indice = sig[pos];
        if profundidades[indice] > 0
            || !partes[indice].eh_simbolo(&[","])
            || pos == 0
            || pos + 1 >= sig.len()
            || tem_quebra_entre_multi(partes, indice, sig[pos + 1])
        {
            continue;
        }
        if !partes[sig[pos - 1]].termina_valor() {
            continue;
        }
        let seguinte = partes[sig[pos + 1]].palavra_norm().unwrap_or_default();
        if !VERBOS_COMANDO_MULTI.contains(&seguinte.as_str())
            && !SAUDACOES_MULTI.contains(&seguinte.as_str())
            && candidatos_typo_multi(&seguinte, GRUPOS_COMANDO_MULTI).is_empty()
        {
            continue;
        }
        let primeira = primeira_palavra_segmento_multi(partes, &sig, pos)
            .unwrap_or_default();
        if ["se", "if", "si", "enquanto", "while", "mientras", "cria",
             "criar", "crie", "create", "crear", "crea", "repete", "repetir",
             "repita", "para", "for", "magia", "pergunta", "pergunte",
             "adiciona", "adicionar", "adicione", "oi", "oie", "ola", "eae",
             "ei", "opa", "hello", "hi", "hey", "hola", "por", "please",
             "obrigado", "obrigada", "valeu", "thanks", "gracias", "tchau",
             "bye", "adios"]
            .contains(&primeira.as_str())
        {
            continue;
        }
        partes[indice] = ParteMulti::Simbolo(";".to_string());
    }
}

/// Saudacoes e gentilezas: oie/ola/olá/eae/ei/opa viram oi, valeu vira
/// obrigado. Nome definido com a mesma grafia nao e saudacao.
fn canonicalizar_saudacoes_multi(partes: &mut Vec<ParteMulti>, nomes: &HashSet<String>) {
    let sig = significativos_multi(partes);
    let profundidades = profundidades_multi(partes);
    // De tras para frente, para a insercao da virgula nao deslocar indices.
    for pos in (0..sig.len()).rev() {
        let indice = sig[pos];
        let Some(palavra) = partes[indice].palavra_norm() else {
            continue;
        };
        let eh_saudacao = SAUDACOES_MULTI.contains(&palavra.as_str());
        if !eh_saudacao && palavra != "valeu" {
            continue;
        }
        if nomes.contains(&palavra)
            || !eh_inicio_comando_multi(partes, &sig, &profundidades, pos)
        {
            continue;
        }
        // oie eh 7 e atribuicao a caixinha "oie", nao saudacao.
        if let Some(seguinte) = sig.get(pos + 1) {
            if !tem_quebra_entre_multi(partes, indice, *seguinte)
                && (partes[*seguinte].eh_palavra(&["eh", "e", "igual"])
                    || partes[*seguinte].eh_simbolo(&["=", "("]))
            {
                continue;
            }
        }
        partes[indice] = ParteMulti::Palavra(
            if eh_saudacao { "oi" } else { "obrigado" }.to_string(),
        );
        // oie mostra "oi" -> oi, mostrar "oi": a virgula separa a saudacao
        // do comando, como na forma de conversa.
        if eh_saudacao {
            if let Some(seguinte) = sig.get(pos + 1) {
                let seguinte_palavra =
                    partes[*seguinte].palavra_norm().unwrap_or_default();
                if !tem_quebra_entre_multi(partes, indice, *seguinte)
                    && (VERBOS_COMANDO_MULTI.contains(&seguinte_palavra.as_str())
                        || !candidatos_typo_multi(
                            &seguinte_palavra,
                            GRUPOS_COMANDO_MULTI,
                        )
                        .is_empty())
                {
                    partes.insert(indice + 1, ParteMulti::Simbolo(",".to_string()));
                }
            }
        }
    }
}

/// Contexto esperado de cada palavra-chave estrutural. Devolve verdadeiro
/// quando a posicao e a posicao daquela palavra na frase.
fn contexto_estrutural_multi(
    canonica: &str,
    partes: &[ParteMulti],
    sig: &[usize],
    pos: usize,
) -> bool {
    let anterior = if pos > 0 {
        Some(&partes[sig[pos - 1]])
    } else {
        None
    };
    let anterior_palavra = anterior
        .and_then(|p| p.palavra_norm())
        .unwrap_or_default();
    let seguinte = sig.get(pos + 1).map(|i| &partes[*i]);
    let primeira = primeira_palavra_segmento_multi(partes, sig, pos)
        .unwrap_or_default();
    let anterior_eh_ou_typo = |formas: &[&str]| {
        formas.contains(&anterior_palavra.as_str())
            || formas.iter().any(|forma| {
                anterior_palavra.chars().count() >= 5
                    && distancia_edicao_multi(&anterior_palavra, forma) == 1
            })
    };
    match canonica {
        "caixinha" | "fichinha" | "lista" => {
            anterior_eh_ou_typo(&[
                "a", "o", "um", "uma", "na", "no", "da", "do", "de", "em",
                "the", "el", "la", "un", "una",
            ]) || ["cria", "criar", "crie", "adiciona", "adicionar", "adicione",
                  "tira", "para", "apaga"]
                .contains(&primeira.as_str())
                && anterior.is_some()
                && !anterior.map(|p| p.eh_simbolo(&[".", "(", ","])).unwrap_or(false)
        }
        "chamada" => anterior_eh_ou_typo(&[
            "caixinha", "fichinha", "lista", "box", "card", "list", "cajita",
            "ficha",
        ]),
        "valor" => anterior_eh_ou_typo(&[
            "o", "a", "um", "uma", "com", "de", "the", "el", "la",
        ]),
        "igual" => {
            (["eh", "e", "is", "es", "for", "seja", "ou"]
                .contains(&anterior_palavra.as_str())
                || anterior.map(|p| p.termina_valor()).unwrap_or(false))
                && seguinte.map(|p| p.comeca_valor()).unwrap_or(false)
        }
        "então" => {
            ["se", "if", "si", "enquanto", "while", "mientras", "senao"]
                .contains(&primeira.as_str())
                && anterior.map(|p| p.termina_valor()).unwrap_or(false)
        }
        "senão" => false, // tratado na posicao de comando
        "vezes" => {
            anterior
                .map(|p| {
                    matches!(p, ParteMulti::Numero(_))
                        || p.eh_simbolo(&[")"])
                        || matches!(p, ParteMulti::Palavra(_))
                })
                .unwrap_or(false)
                && ["repete", "repetir", "repita", "repeat", "repite"]
                    .contains(&primeira.as_str())
        }
        "existe" => anterior
            .map(|p| matches!(p, ParteMulti::Texto(_) | ParteMulti::Palavra(_)))
            .unwrap_or(false),
        "cada" => ["para", "for"].contains(&anterior_palavra.as_str()),
        _ => false,
    }
}

/// Correcao de digitacao leve e de acento em palavra-chave:
/// - no inicio do comando, mostar/criia/perguta viram mostrar/cria/
///   pergunta; ambiguidade entre dois grupos e erro com as opcoes;
/// - na posicao estrutural da frase, caixina/chamda/valoor/igua/emtao/
///   vezess/existi viram caixinha/chamada/valor/igual/entao/vezes/existe;
/// - acento faltando ou sobrando em palavra-chave conhecida e
///   canonicalizado na mesma posicao (entao/então/êntão, senao/senão,
///   olá, mostrá r, caixinhá), sem tocar em nome definido.
fn corrigir_palavras_chave_multi(
    partes: &mut [ParteMulti],
    nomes: &HashSet<String>,
) -> Result<(), ErroUm> {
    let sig = significativos_multi(partes);
    let profundidades = profundidades_multi(partes);
    for pos in 0..sig.len() {
        let indice = sig[pos];
        let Some(palavra) = partes[indice].palavra_norm() else {
            continue;
        };
        if nomes.contains(&palavra) || palavra.contains('_') {
            continue;
        }
        let seguinte = sig.get(pos + 1).map(|i| &partes[*i]);
        // Nome a esquerda de atribuicao ou chamada de magia nao e
        // palavra-chave: mostar eh 7, mostar() com magia definida ou nao.
        if seguinte
            .map(|p| {
                p.eh_simbolo(&["=", "("])
                    || p.eh_palavra(&["eh", "e", "igual"])
            })
            .unwrap_or(false)
        {
            continue;
        }
        let inicio_comando =
            eh_inicio_comando_multi(partes, &sig, &profundidades, pos);
        if inicio_comando {
            // Acento em palavra de comando conhecida: mostrá r, criá, mudá.
            let canonica_exata = GRUPOS_COMANDO_MULTI.iter().find_map(|(canonica, formas)| {
                if formas.contains(&palavra.as_str()) {
                    Some(*canonica)
                } else {
                    None
                }
            });
            if let Some(canonica) = canonica_exata {
                partes[indice] = ParteMulti::Palavra(canonica.to_string());
                continue;
            }
            let candidatos = candidatos_typo_multi(&palavra, GRUPOS_COMANDO_MULTI);
            if candidatos.len() > 1 {
                return Err(erro_ambiguidade_multi(
                    partes,
                    indice,
                    partes[indice].texto(),
                    &candidatos,
                ));
            }
            if let Some(canonica) = candidatos.first() {
                // Verbo corrigido precisa de argumento, para uma palavra
                // solta parecida com verbo continuar sendo nome solto.
                let precisa_argumento = !["obrigado", "tchau", "então", "senão"]
                    .contains(canonica);
                let tem_argumento = seguinte
                    .map(|p| {
                        !tem_quebra_entre_multi(partes, indice, sig[pos + 1])
                            && !p.eh_simbolo(&[";", ")"])
                            && !p.eh_palavra(&["fim", "end", "fin"])
                    })
                    .unwrap_or(false);
                if !precisa_argumento || tem_argumento {
                    partes[indice] = ParteMulti::Palavra(canonica.to_string());
                    continue;
                }
            }
        }
        // Posicao estrutural, fora de parenteses.
        if profundidades[indice] > 0 {
            continue;
        }
        // Grafia exata conhecida com acento faltando ou sobrando.
        let mut corrigiu = false;
        for (canonica, formas) in GRUPOS_ESTRUTURAIS_MULTI {
            if formas.contains(&palavra.as_str())
                && contexto_estrutural_multi(canonica, partes, &sig, pos)
            {
                if partes[indice].texto() != *canonica {
                    partes[indice] = ParteMulti::Palavra(canonica.to_string());
                }
                corrigiu = true;
                break;
            }
        }
        if corrigiu {
            continue;
        }
        let candidatos: Vec<&str> =
            candidatos_typo_multi(&palavra, GRUPOS_ESTRUTURAIS_MULTI)
                .into_iter()
                .filter(|canonica| {
                    contexto_estrutural_multi(canonica, partes, &sig, pos)
                })
                .collect();
        if candidatos.len() > 1 {
            return Err(erro_ambiguidade_multi(
                partes,
                indice,
                partes[indice].texto(),
                &candidatos,
            ));
        }
        if let Some(canonica) = candidatos.first() {
            partes[indice] = ParteMulti::Palavra(canonica.to_string());
        }
    }
    Ok(())
}

/// Formas verbais no inicio do comando viram a forma canonica:
/// mostra/mostre -> mostrar, cria/crie/criar -> cria, muda/mude/troca/
/// troque/mudar -> muda, guarda/guarde/guardar -> guarda, pergunta/
/// pergunte -> pergunta, repete/repita/repetir -> repete, adiciona/
/// adicione/adicionar -> adiciona. Ingles e espanhol ficam como estao,
/// pois ja sao formas canonicas alternativas da UM.
fn canonicalizar_verbos_multi(partes: &mut [ParteMulti], nomes: &HashSet<String>) {
    let sig = significativos_multi(partes);
    let profundidades = profundidades_multi(partes);
    for pos in 0..sig.len() {
        let indice = sig[pos];
        let Some(palavra) = partes[indice].palavra_norm() else {
            continue;
        };
        if nomes.contains(&palavra) {
            continue;
        }
        let canonica = match palavra.as_str() {
            "mostra" | "mostre" => "mostrar",
            "crie" | "criar" => "cria",
            "mude" | "troca" | "troque" | "mudar" => "muda",
            "guarde" | "guardar" => "guarda",
            "pergunte" => "pergunta",
            // perguntar sem parenteses e a frase de pergunta:
            // perguntar "Qual eh o seu nome?" e guarda em "nome"
            "perguntar"
                if sig
                    .get(pos + 1)
                    .map(|i| matches!(partes[*i], ParteMulti::Texto(_)))
                    .unwrap_or(false) =>
            {
                "pergunta"
            }
            "repita" | "repetir" => "repete",
            "adicione" | "adicionar" => "adiciona",
            _ => continue,
        };
        if !eh_inicio_comando_multi(partes, &sig, &profundidades, pos) {
            // pergunta ... e guarde em "nome": o guarde e da frase.
            let da_frase_pergunta = palavra == "guarde"
                && pos >= 1
                && partes[sig[pos - 1]].eh_palavra(&["e", "and", "y"])
                && ["pergunta", "pergunte", "ask", "pregunta"].contains(
                    &primeira_palavra_segmento_multi(partes, &sig, pos)
                        .unwrap_or_default()
                        .as_str(),
                );
            if !da_frase_pergunta {
                continue;
            }
        }
        // Nome a esquerda de atribuicao ou chamada nao e verbo:
        // mostra eh 7, troca(...) e chamada.
        if let Some(seguinte) = sig.get(pos + 1) {
            if partes[*seguinte].eh_simbolo(&["=", "("])
                || partes[*seguinte].eh_palavra(&["eh", "e", "igual"])
            {
                continue;
            }
        }
        partes[indice] = ParteMulti::Palavra(canonica.to_string());
    }
}

/// cria uma caixinha chamada "x" igual 7 / = 7 / e 7: o operador depois
/// do nome vira eh igual a, que a frase de criacao ja entende.
fn canonicalizar_cria_chamada_multi(partes: &mut [ParteMulti]) {
    let sig = significativos_multi(partes);
    for pos in (0..sig.len()).rev() {
        let indice = sig[pos];
        let eh_operador = partes[indice].eh_palavra(&["igual"])
            || partes[indice].eh_simbolo(&["="]);
        if !eh_operador || pos < 2 {
            continue;
        }
        if !partes[sig[pos - 2]].eh_palavra(&[
            "chamada", "chamado", "called", "llamada", "llamado",
        ]) {
            continue;
        }
        let primeira = primeira_palavra_segmento_multi(partes, &sig, pos)
            .unwrap_or_default();
        if !["cria", "criar", "crie", "create", "crear", "crea"]
            .contains(&primeira.as_str())
        {
            continue;
        }
        partes[indice] = ParteMulti::Palavra("eh igual a".to_string());
        // igual a: o "a" seguinte sai, pois ja esta na forma canonica.
        if let Some(seguinte) = sig.get(pos + 1) {
            if partes[*seguinte].eh_palavra(&["a", "to"]) {
                partes[*seguinte] = ParteMulti::Espaco(String::new());
            }
        }
    }
}

/// Comparacoes: "e"/"é" como "eh" e igual/igual a/eh igual a equivalentes.
/// - nome e igual a valor -> nome eh igual a valor (em qualquer posicao,
///   inclusive dentro de parenteses);
/// - na condicao do se/enquanto, nome eh valor, nome e 7, nome é "texto"
///   e nome = valor viram nome eh igual a valor, sem quebrar o e logico
///   entre duas caixinhas (`se a e b entao` continua logico);
/// - igual sem o "a" depois de eh/for/ou ganha o "a" canonico.
fn canonicalizar_comparacoes_multi(
    partes: &mut Vec<ParteMulti>,
    nomes: &HashSet<String>,
) {
    let sig = significativos_multi(partes);
    let profundidades = profundidades_multi(partes);
    for pos in (0..sig.len()).rev() {
        let indice = sig[pos];
        // Caixinha chamada "a" ou "o" na condicao ou no mostrar nao e
        // artigo: se a e b entao -> se (a) e b entao.
        if partes[indice].eh_palavra(&["a", "o", "the", "el", "la"])
            && nomes.contains(&partes[indice].palavra_norm().unwrap_or_default())
            && pos >= 1
            && partes[sig[pos - 1]].eh_palavra(&[
                "se", "if", "si", "enquanto", "while", "mientras", "mostrar",
                "mostra", "mostre", "show", "muestra",
            ])
            && sig
                .get(pos + 1)
                .map(|i| {
                    partes[*i].eh_palavra(&["e", "ou", "eh", "igual", "and", "y"])
                        || partes[*i].eh_simbolo(&["==", "!="])
                })
                .unwrap_or(false)
        {
            partes.insert(indice + 1, ParteMulti::Simbolo(")".to_string()));
            partes.insert(indice, ParteMulti::Simbolo("(".to_string()));
            continue;
        }
        // e/é igual -> eh igual
        if partes[indice].eh_palavra(&["e"])
            && sig
                .get(pos + 1)
                .map(|i| partes[*i].eh_palavra(&["igual", "equal"]))
                .unwrap_or(false)
        {
            partes[indice] = ParteMulti::Palavra("eh".to_string());
            continue;
        }
        // igual sem a: eh igual 7 -> eh igual a 7
        if partes[indice].eh_palavra(&["igual"])
            && pos >= 1
            && partes[sig[pos - 1]].eh_palavra(&["eh", "for", "seja", "ou"])
            && sig
                .get(pos + 1)
                .map(|i| {
                    !partes[*i].eh_palavra(&["a", "to"]) && partes[*i].comeca_valor()
                })
                .unwrap_or(false)
        {
            partes.insert(
                indice + 1,
                ParteMulti::Palavra("a".to_string()),
            );
            partes.insert(indice + 1, ParteMulti::Espaco(" ".to_string()));
            continue;
        }
        // Condicao do se/enquanto, antes do entao/dois-pontos/virgula.
        if profundidades[indice] > 0 || pos == 0 {
            continue;
        }
        let primeira = primeira_palavra_segmento_multi(partes, &sig, pos)
            .unwrap_or_default();
        if !["se", "if", "si", "enquanto", "while", "mientras"]
            .contains(&primeira.as_str())
        {
            continue;
        }
        let anterior = &partes[sig[pos - 1]];
        if !anterior.termina_valor() {
            continue;
        }
        let seguinte = sig.get(pos + 1).map(|i| &partes[*i]);
        let seguinte_comeca = seguinte.map(|p| p.comeca_valor()).unwrap_or(false);
        if !seguinte_comeca {
            continue;
        }
        if partes[indice].eh_simbolo(&["="]) {
            partes[indice] = ParteMulti::Palavra("eh igual a".to_string());
        } else if partes[indice].eh_palavra(&["eh"])
            && !seguinte
                .map(|p| {
                    p.eh_palavra(&[
                        "igual", "equal", "maior", "menor", "diferente",
                        "greater", "less", "nao", "not",
                    ])
                })
                .unwrap_or(false)
        {
            partes[indice] = ParteMulti::Palavra("eh igual a".to_string());
        } else if partes[indice].eh_palavra(&["e"])
            && (matches!(anterior, ParteMulti::Texto(_))
                || seguinte
                    .map(|p| {
                        matches!(p, ParteMulti::Numero(_) | ParteMulti::Texto(_))
                            || p.eh_simbolo(&["("])
                    })
                    .unwrap_or(false))
        {
            partes[indice] = ParteMulti::Palavra("eh igual a".to_string());
        }
    }
}

/// Fim (exclusivo, em posicoes significativas) do valor de um truque que
/// comeca em `inicio`: quebra de linha, ;, fim, senao, comentario de
/// comando (-- mostrar), outro comando na mesma linha ou outro truque.
fn fim_valor_truque_multi(
    partes: &[ParteMulti],
    sig: &[usize],
    profundidades: &[usize],
    inicio: usize,
) -> usize {
    let mut profundidade_relativa = 0isize;
    let mut pos = inicio;
    while pos < sig.len() {
        let indice = sig[pos];
        if pos > inicio {
            if tem_quebra_entre_multi(partes, sig[pos - 1], indice)
                && profundidade_relativa == 0
            {
                break;
            }
            if profundidade_relativa == 0 && profundidades[indice] == 0 {
                let parte = &partes[indice];
                if parte.eh_simbolo(&[";", "--", ","]) {
                    break;
                }
                if parte.eh_palavra(&[
                    "fim", "end", "fin", "senao", "else", "sino",
                ]) && partes[sig[pos - 1]].termina_valor()
                {
                    break;
                }
                if eh_inicio_comando_multi(partes, sig, profundidades, pos)
                    && partes[sig[pos - 1]].termina_valor()
                {
                    break;
                }
            }
        }
        if partes[indice].eh_simbolo(&["(", "[", "{"]) {
            profundidade_relativa += 1;
        } else if partes[indice].eh_simbolo(&[")", "]", "}"]) {
            profundidade_relativa -= 1;
            if profundidade_relativa < 0 {
                break;
            }
        }
        pos += 1;
    }
    pos
}

/// Operador de truque a partir de uma posicao: eh, e, é, igual, igual a,
/// eh igual, eh igual a, is, es, vale, equals ou =. Devolve quantas
/// posicoes significativas o operador ocupa.
fn operador_truque_multi(
    partes: &[ParteMulti],
    sig: &[usize],
    pos: usize,
) -> Option<usize> {
    let palavra = |q: usize| -> String {
        sig.get(q)
            .and_then(|i| partes[*i].palavra_norm())
            .unwrap_or_default()
    };
    if sig
        .get(pos)
        .map(|i| partes[*i].eh_simbolo(&["="]))
        .unwrap_or(false)
    {
        return Some(1);
    }
    match palavra(pos).as_str() {
        "eh" | "e" | "is" | "es" => {
            if ["igual", "equal"].contains(&palavra(pos + 1).as_str()) {
                if ["a", "to"].contains(&palavra(pos + 2).as_str()) {
                    Some(3)
                } else {
                    Some(2)
                }
            } else {
                Some(1)
            }
        }
        "igual" | "equal" => {
            if ["a", "to"].contains(&palavra(pos + 1).as_str()) {
                Some(2)
            } else {
                Some(1)
            }
        }
        "vale" | "equals" => Some(1),
        _ => None,
    }
}

fn nome_valido_truque_multi(parte: &ParteMulti) -> Option<String> {
    match parte {
        ParteMulti::Texto(_) => {
            let conteudo = conteudo_texto_multi(parte)?;
            if conteudo.trim().is_empty() {
                None
            } else {
                Some(parte.texto().to_string())
            }
        }
        ParteMulti::Palavra(p) => {
            let chave = norm(p);
            if PALAVRAS_CONHECIDAS_MULTI.contains(&chave.as_str())
                || VERBOS_COMANDO_MULTI.contains(&chave.as_str())
                || SAUDACOES_MULTI.contains(&chave.as_str())
            {
                None
            } else {
                Some(format!("\"{}\"", p))
            }
        }
        _ => None,
    }
}

/// Truques de atribuicao, no inicio do comando:
///   "chae" eh (7) / "chae" eh 7 / chae eh 7 / chae = 7 / "chae" = (7) /
///   "chae" e (7) / "chae" é "madoka" / chae igual a 7
///       -> a "chae" eh igual a (valor)   (cria ou atribui a caixinha)
///   a "chae" igual (7) / o chae eh 7 / the "chae" is 7
///       -> a "chae" eh igual a (valor)
///   cria chae igual 7 -> a "chae" eh igual a (7)
///   muda/troca o chae igual 7 -> muda o chae para 7 (a caixinha precisa
///       existir, como no muda classico)
/// O valor e o resto do comando; se ja estiver entre parenteses, os
/// parenteses sao os do valor, sem duplicar.
fn canonicalizar_truques_multi(partes: Vec<ParteMulti>) -> Vec<ParteMulti> {
    let sig = significativos_multi(&partes);
    let profundidades = profundidades_multi(&partes);
    let mut saida: Vec<ParteMulti> = Vec::new();
    let mut cursor = 0usize; // indice em partes ja copiado
    let mut pos = 0usize; // posicao significativa
    while pos < sig.len() {
        let indice = sig[pos];
        if !eh_inicio_comando_multi(&partes, &sig, &profundidades, pos) {
            pos += 1;
            continue;
        }
        let palavra = partes[indice].palavra_norm().unwrap_or_default();
        // Formas reconhecidas: (posicao do nome, posicao do operador,
        // prefixo canonico antes do nome, atribuicao com para?)
        let mut forma: Option<(usize, usize, Vec<ParteMulti>, bool)> = None;
        if ["muda", "mudar", "mude", "troca", "troque", "change", "cambia",
            "cambiar"]
            .contains(&palavra.as_str())
        {
            // muda [artigo] nome operador valor
            let mut nome_pos = pos + 1;
            if sig
                .get(nome_pos)
                .map(|i| {
                    partes[*i].eh_palavra(&[
                        "o", "a", "the", "el", "la", "um", "uma",
                    ])
                })
                .unwrap_or(false)
                && sig
                    .get(nome_pos + 1)
                    .map(|i| {
                        matches!(
                            partes[*i],
                            ParteMulti::Palavra(_) | ParteMulti::Texto(_)
                        )
                    })
                    .unwrap_or(false)
            {
                nome_pos += 1;
            }
            if nome_pos + 1 < sig.len()
                && nome_valido_truque_multi(&partes[sig[nome_pos]]).is_some()
                && (operador_truque_multi(&partes, &sig, nome_pos + 1).is_some()
                    || partes[sig[nome_pos + 1]].eh_palavra(&["por"]))
            {
                forma = Some((nome_pos, nome_pos + 1, Vec::new(), true));
            }
        } else if ["a", "o", "the", "el", "la"].contains(&palavra.as_str())
            || ["cria", "criar", "crie", "create", "crear", "crea"]
                .contains(&palavra.as_str())
        {
            // a nome operador valor / cria nome operador valor
            // (cria uma caixinha chamada ... nao entra: o nome seria "uma")
            if pos + 2 < sig.len()
                && nome_valido_truque_multi(&partes[sig[pos + 1]]).is_some()
                && operador_truque_multi(&partes, &sig, pos + 2).is_some()
            {
                forma = Some((pos + 1, pos + 2, Vec::new(), false));
            }
        } else if nome_valido_truque_multi(&partes[indice]).is_some()
            && pos + 1 < sig.len()
            && operador_truque_multi(&partes, &sig, pos + 1).is_some()
        {
            forma = Some((pos, pos + 1, Vec::new(), false));
        }
        let Some((nome_pos, operador_pos, _prefixo, com_para)) = forma else {
            pos += 1;
            continue;
        };
        let operador_tamanho = if partes[sig[operador_pos]].eh_palavra(&["por"]) {
            1
        } else {
            operador_truque_multi(&partes, &sig, operador_pos).unwrap_or(1)
        };
        let valor_pos = operador_pos + operador_tamanho;
        if valor_pos >= sig.len()
            || tem_quebra_entre_multi(&partes, sig[operador_pos], sig[valor_pos])
            || !partes[sig[valor_pos]].comeca_valor()
            || partes[sig[valor_pos]].eh_palavra(&[
                "fim", "end", "fin", "senao", "else", "sino", "entao",
            ])
        {
            pos += 1;
            continue;
        }
        // Artigo de criacao com existe nao e truque: a "chaerin" existe.
        let fim = fim_valor_truque_multi(&partes, &sig, &profundidades, valor_pos);
        if fim <= valor_pos {
            pos += 1;
            continue;
        }
        // Copia tudo antes do comando e emite a forma canonica.
        saida.extend_from_slice(&partes[cursor..indice]);
        let nome_canonico =
            nome_valido_truque_multi(&partes[sig[nome_pos]]).unwrap_or_default();
        let valor_partes = &partes[sig[valor_pos]..=sig[fim - 1]];
        if com_para {
            // muda [artigo] nome para valor, com o nome como foi escrito.
            saida.push(ParteMulti::Palavra("muda".to_string()));
            saida.push(ParteMulti::Espaco(" ".to_string()));
            if nome_pos > pos + 1 {
                saida.push(partes[sig[pos + 1]].clone());
                saida.push(ParteMulti::Espaco(" ".to_string()));
            }
            saida.push(partes[sig[nome_pos]].clone());
            saida.push(ParteMulti::Espaco(" para ".to_string()));
            saida.extend_from_slice(valor_partes);
        } else {
            saida.push(ParteMulti::Palavra("a".to_string()));
            saida.push(ParteMulti::Espaco(" ".to_string()));
            saida.push(ParteMulti::Texto(nome_canonico));
            saida.push(ParteMulti::Espaco(" eh igual a ".to_string()));
            // Valor ja entre parenteses nao ganha parenteses novos.
            let valor_parentizado = partes[sig[valor_pos]].eh_simbolo(&["("])
                && partes[sig[fim - 1]].eh_simbolo(&[")"])
                && {
                    let mut profundidade = 0isize;
                    let mut fecha_no_fim = true;
                    for q in valor_pos..fim {
                        if partes[sig[q]].eh_simbolo(&["(", "[", "{"]) {
                            profundidade += 1;
                        } else if partes[sig[q]].eh_simbolo(&[")", "]", "}"]) {
                            profundidade -= 1;
                            if profundidade == 0 && q != fim - 1 {
                                fecha_no_fim = false;
                            }
                        }
                    }
                    fecha_no_fim && profundidade == 0
                };
            if !valor_parentizado {
                saida.push(ParteMulti::Simbolo("(".to_string()));
            }
            saida.extend_from_slice(valor_partes);
            if !valor_parentizado {
                saida.push(ParteMulti::Simbolo(")".to_string()));
            }
        }
        cursor = sig[fim - 1] + 1;
        pos = fim;
    }
    saida.extend_from_slice(&partes[cursor..]);
    saida
}

/// Expressao solta mostra o resultado, se nao for ambigua:
/// chae + 1 -> mostrar (chae + 1), no arquivo e no terminal. Chamada de
/// magia solta nao e envolvida (pode ter efeito proprio, como mostrar),
/// nem comando, bloco ou atribuicao.
fn canonicalizar_expressao_solta_multi(
    partes: Vec<ParteMulti>,
    nomes: &HashSet<String>,
) -> Vec<ParteMulti> {
    let sig = significativos_multi(&partes);
    let profundidades = profundidades_multi(&partes);
    // Segmentos separados por quebra de linha, ;, :, entao, senao e fim,
    // sempre na profundidade zero.
    let mut segmentos: Vec<(usize, usize)> = Vec::new();
    let mut inicio = 0usize;
    for pos in 0..sig.len() {
        let indice = sig[pos];
        let separador = profundidades[indice] == 0
            && (partes[indice].eh_simbolo(&[";", ":"])
                || partes[indice].eh_palavra(&[
                    "entao", "then", "entonces", "senao", "else", "sino",
                    "fim", "end", "fin",
                ]));
        if separador {
            if inicio < pos {
                segmentos.push((inicio, pos));
            }
            inicio = pos + 1;
            continue;
        }
        if pos > inicio
            && profundidades[indice] == 0
            && tem_quebra_entre_multi(&partes, sig[pos - 1], indice)
        {
            segmentos.push((inicio, pos));
            inicio = pos;
            continue;
        }
        // Varios comandos na mesma linha: a expressao solta depois de um
        // comando completo e um segmento proprio.
        // importar + "multiUM" "chae" eh (7) mostrar (chae) chae + 1
        if pos > inicio
            && profundidades[indice] == 0
            && partes[sig[pos - 1]].termina_valor()
            && !tem_quebra_entre_multi(&partes, sig[pos - 1], indice)
        {
            let primeira_segmento = partes[sig[inicio]]
                .palavra_norm()
                .unwrap_or_default();
            let segmento_completo = [
                "importar", "mostrar", "mostra", "mostre", "cria", "criar",
                "muda", "mudar", "guarda", "guardar", "adiciona", "adicionar",
                "a", "o", "the", "el", "la", "oi", "oie", "ola", "obrigado",
                "obrigada", "valeu", "tchau", "show", "muestra",
            ]
            .contains(&primeira_segmento.as_str());
            let seguinte_operador = sig
                .get(pos + 1)
                .map(|i| {
                    partes[*i].eh_simbolo(&[
                        "+", "-", "*", "/", "%", "==", "!=", "<", ">", "<=",
                        ">=",
                    ]) || partes[*i].eh_palavra(&["e", "ou", "eh", "igual"])
                })
                .unwrap_or(false);
            let nome_solto = matches!(partes[indice], ParteMulti::Palavra(_))
                && seguinte_operador
                && !VERBOS_COMANDO_MULTI.contains(
                    &partes[indice].palavra_norm().unwrap_or_default().as_str(),
                );
            if segmento_completo
                && (eh_inicio_comando_multi(&partes, &sig, &profundidades, pos)
                    || nome_solto)
            {
                segmentos.push((inicio, pos));
                inicio = pos;
            }
        }
    }
    if inicio < sig.len() {
        segmentos.push((inicio, sig.len()));
    }
    let mut envolver: Vec<(usize, usize)> = Vec::new();
    for (inicio, fim) in segmentos {
        if inicio >= fim {
            continue;
        }
        let primeira = &partes[sig[inicio]];
        let primeira_palavra = primeira.palavra_norm().unwrap_or_default();
        // Nome definido igual a verbo ou saudacao e expressao solta:
        // uma caixinha "oie" com oie + 1 mostra o resultado.
        if !nomes.contains(&primeira_palavra)
            && (VERBOS_COMANDO_MULTI.contains(&primeira_palavra.as_str())
            || SAUDACOES_MULTI.contains(&primeira_palavra.as_str())
            || ["obrigado", "obrigada", "valeu", "tchau", "a", "o", "the",
                "el", "la", "por", "me", "adicionar", "colocar", "apaga",
                "aumenta", "diminui", "tira"]
                .contains(&primeira_palavra.as_str()))
        {
            continue;
        }
        // Chamada solta: tamanho("oi"), mostrar("oi") ficam como estao.
        // Expressao com chamada e operador mostra o resultado:
        // tamanho("oi") + 1 -> mostrar (tamanho("oi") + 1).
        if matches!(primeira, ParteMulti::Palavra(_))
            && sig
                .get(inicio + 1)
                .map(|i| partes[*i].eh_simbolo(&["("]))
                .unwrap_or(false)
        {
            let mut profundidade = 0isize;
            let mut fecha = None;
            for q in inicio + 1..fim {
                if partes[sig[q]].eh_simbolo(&["(", "[", "{"]) {
                    profundidade += 1;
                } else if partes[sig[q]].eh_simbolo(&[")", "]", "}"]) {
                    profundidade -= 1;
                    if profundidade == 0 {
                        fecha = Some(q);
                        break;
                    }
                }
            }
            if fecha == Some(fim - 1) {
                continue;
            }
        }
        let comeca_expressao = matches!(
            primeira,
            ParteMulti::Palavra(_) | ParteMulti::Texto(_) | ParteMulti::Numero(_)
        ) || primeira.eh_simbolo(&["(", "[", "{", "-"]);
        if !comeca_expressao {
            continue;
        }
        let tem_operador = (inicio..fim).any(|q| {
            profundidades[sig[q]] == 0
                && (partes[sig[q]].eh_simbolo(&[
                    "+", "-", "*", "/", "%", "==", "!=", "<", ">", "<=",
                    ">=", ".", "[", "{",
                ]) || partes[sig[q]].eh_palavra(&[
                    "e", "ou", "eh", "igual", "maior", "menor", "de",
                ]))
        });
        if fim - inicio > 1 && !tem_operador {
            continue;
        }
        // Virgula na profundidade zero e ambiguo (lista de itens etc.).
        if (inicio..fim).any(|q| {
            profundidades[sig[q]] == 0 && partes[sig[q]].eh_simbolo(&[","])
        }) {
            continue;
        }
        envolver.push((inicio, fim));
    }
    if envolver.is_empty() {
        return partes;
    }
    let mut saida: Vec<ParteMulti> = Vec::new();
    let mut cursor = 0usize;
    for (inicio, fim) in envolver {
        saida.extend_from_slice(&partes[cursor..sig[inicio]]);
        saida.push(ParteMulti::Palavra("mostrar".to_string()));
        saida.push(ParteMulti::Espaco(" ".to_string()));
        saida.push(ParteMulti::Simbolo("(".to_string()));
        saida.extend_from_slice(&partes[sig[inicio]..=sig[fim - 1]]);
        saida.push(ParteMulti::Simbolo(")".to_string()));
        cursor = sig[fim - 1] + 1;
    }
    saida.extend_from_slice(&partes[cursor..]);
    saida
}

/// Normaliza um programa com a multiUM para a forma canonica da UM, sem
/// executar. Nomes conhecidos da sessao (caixinhas e magias ja definidas)
/// sao protegidos da correcao, alem dos definidos no proprio programa.
pub fn normalizar_multi_um_com_nomes(
    fonte: &str,
    conhecidos: &HashSet<String>,
) -> Result<String, ErroUm> {
    let mut partes = tokenizar_multi(fonte);
    let nomes = nomes_definidos_multi(&partes, conhecidos);
    canonicalizar_import_multi(&mut partes);
    separar_comandos_por_e_multi(&mut partes)?;
    separar_comandos_por_virgula_multi(&mut partes);
    canonicalizar_saudacoes_multi(&mut partes, &nomes);
    corrigir_palavras_chave_multi(&mut partes, &nomes)?;
    canonicalizar_verbos_multi(&mut partes, &nomes);
    canonicalizar_cria_chamada_multi(&mut partes);
    canonicalizar_comparacoes_multi(&mut partes, &nomes);
    let partes = canonicalizar_truques_multi(partes);
    let partes = canonicalizar_expressao_solta_multi(partes, &nomes);
    Ok(reconstruir_multi(&partes))
}

/// Normaliza um programa com a multiUM para a forma canonica da UM, sem
/// executar. E a forma usada por `um multiUM programa.um` e pela magia
/// multiUM_normalizar(texto).
pub fn normalizar_multi_um(fonte: &str) -> Result<String, ErroUm> {
    normalizar_multi_um_com_nomes(fonte, &HashSet::new())
}

/// Sem importar a multiUM, reconhece o truque ou a variacao que so a
/// extensao aceita e devolve o erro que ensina a importar, sem executar.
/// Formas que ja funcionam sem a extensao (chae = 7, mostrar chae,
/// chae eh igual a 7, entao/senao com ou sem acento, por favor,
/// obrigado, tchau, expressao solta no terminal) nao entram aqui.
fn detectar_truque_sem_multi_um(
    fonte: &str,
    conhecidos: &HashSet<String>,
) -> Option<ErroUm> {
    // Programa em outra lingua sem importar a UniSpeakEngine continua
    // com o erro e a orientacao da UniSpeakEngine, nao da multiUM:
    // montre e palavra francesa, nao erro de digitacao de mostra.
    if pontos_unispeak(fonte) >= 7 {
        return None;
    }
    let partes = tokenizar_multi(fonte);
    let sig = significativos_multi(&partes);
    let profundidades = profundidades_multi(&partes);
    let nomes = nomes_definidos_multi(&partes, conhecidos);
    let linhas: Vec<&str> = fonte.lines().collect();
    let erro = |pos: usize, classica: Option<String>| -> ErroUm {
        let linha = linha_da_parte_multi(&partes, sig[pos]);
        let trecho = linhas
            .get(linha - 1)
            .map(|l| l.trim())
            .unwrap_or("")
            .chars()
            .take(80)
            .collect::<String>();
        let mut dica =
            "importe a extensão no início do programa: importar + \"multiUM\""
                .to_string();
        if let Some(classica) = classica {
            dica.push_str(&format!("; sem a extensão, escreva: {}", classica));
        }
        ErroUm::novo(
            linha,
            format!(
                "a forma \"{}\" é um truque da extensão multiUM, que ainda não foi importada",
                trecho
            ),
        )
        .com_dica(dica)
    };
    for pos in 0..sig.len() {
        let indice = sig[pos];
        let palavra = partes[indice].palavra_norm().unwrap_or_default();
        // Importacao quase certa da propria extensao.
        if ["importar", "import", "usar", "use"].contains(&palavra.as_str()) {
            let com_mais = sig
                .get(pos + 1)
                .map(|i| partes[*i].eh_simbolo(&["+"]))
                .unwrap_or(false);
            let nome_pos = if com_mais { pos + 2 } else { pos + 1 };
            if let Some(nome_indice) = sig.get(nome_pos) {
                let nome = match &partes[*nome_indice] {
                    ParteMulti::Palavra(p) => Some(norm(p)),
                    ParteMulti::Texto(_) => {
                        conteudo_texto_multi(&partes[*nome_indice]).map(|t| norm(&t))
                    }
                    _ => None,
                };
                if let Some(nome) = nome {
                    let chave = chave_nome_multi(&nome);
                    if chave == "multium" && !com_mais {
                        return Some(erro(
                            pos,
                            Some("importar + \"multiUM\" (extensão importa com o sinal de mais)".to_string()),
                        ));
                    }
                    if com_mais
                        && chave != "multium"
                        && distancia_edicao_multi(&chave, "multium") == 1
                    {
                        return Some(erro(
                            pos,
                            Some("importar + \"multiUM\"".to_string()),
                        ));
                    }
                }
            }
            continue;
        }
        if !eh_inicio_comando_multi(&partes, &sig, &profundidades, pos) {
            // Condicao com eh/e/= sem igual: se chae eh 7 entao,
            // se chae e 7 entao, se chae = 7 entao.
            let primeira = primeira_palavra_segmento_multi(&partes, &sig, pos)
                .unwrap_or_default();
            if ["se", "if", "si", "enquanto", "while", "mientras"]
                .contains(&primeira.as_str())
                && profundidades[indice] == 0
                && pos >= 1
                && partes[sig[pos - 1]].termina_valor()
                && sig
                    .get(pos + 1)
                    .map(|i| partes[*i].comeca_valor())
                    .unwrap_or(false)
                && (partes[indice].eh_simbolo(&["="])
                    || (partes[indice].eh_palavra(&["eh"])
                        && !partes[sig[pos + 1]].eh_palavra(&[
                            "igual", "maior", "menor", "diferente", "nao",
                        ]))
                    || (partes[indice].eh_palavra(&["e"])
                        && (matches!(partes[sig[pos - 1]], ParteMulti::Texto(_))
                            || matches!(
                                partes[sig[pos + 1]],
                                ParteMulti::Numero(_) | ParteMulti::Texto(_)
                            ))))
            {
                return Some(erro(
                    pos,
                    Some("se chae eh igual a 7 então".to_string()),
                ));
            }
            // cria uma caixinha chamada "x" igual 7 / = 7
            if (partes[indice].eh_palavra(&["igual"])
                || partes[indice].eh_simbolo(&["="]))
                && pos >= 2
                && partes[sig[pos - 2]].eh_palavra(&["chamada", "chamado"])
                && ["cria", "criar", "crie"].contains(
                    &primeira_palavra_segmento_multi(&partes, &sig, pos)
                        .unwrap_or_default()
                        .as_str(),
                )
            {
                return Some(erro(
                    pos,
                    Some("cria uma caixinha chamada \"x\" com o valor 7".to_string()),
                ));
            }
            // Comandos ligados por e: mostra "oi" e mostra "tchau".
            if partes[indice].eh_palavra(&["e", "and", "y"])
                && profundidades[indice] == 0
                && pos >= 1
                && partes[sig[pos - 1]].termina_valor()
                && sig
                    .get(pos + 1)
                    .map(|i| {
                        let seguinte =
                            partes[*i].palavra_norm().unwrap_or_default();
                        (VERBOS_COMANDO_MULTI.contains(&seguinte.as_str())
                            || !candidatos_typo_multi(
                                &seguinte,
                                GRUPOS_COMANDO_MULTI,
                            )
                            .is_empty())
                            && sig
                                .get(pos + 2)
                                .map(|j| {
                                    !tem_quebra_entre_multi(
                                        &partes,
                                        sig[pos + 1],
                                        *j,
                                    )
                                })
                                .unwrap_or(false)
                    })
                    .unwrap_or(false)
                && !["se", "if", "si", "enquanto", "while", "mientras",
                     "para", "for", "repete", "repetir", "repita", "repeat",
                     "repite"]
                    .contains(&primeira.as_str())
                // pergunta ... e mostra sem a extensao mantem o erro
                // atual, que ensina a guardar a resposta.
                && !(["pergunta", "pergunte", "perguntar", "ask",
                      "pregunta", "preguntar"]
                        .contains(&primeira.as_str())
                    || candidatos_typo_multi(&primeira, GRUPOS_COMANDO_MULTI)
                        .contains(&"pergunta"))
            {
                return Some(erro(
                    pos,
                    Some("um comando por linha, ou separados por ponto e vírgula".to_string()),
                ));
            }
            continue;
        }
        // Inicio de comando.
        let seguinte = sig.get(pos + 1).map(|i| &partes[*i]);
        let seguinte_eh_operador = seguinte
            .map(|p| {
                p.eh_simbolo(&["="])
                    || p.eh_palavra(&["eh", "e", "igual"])
            })
            .unwrap_or(false);
        // Saudacao e gentileza da multiUM.
        if ["oie", "eae", "ei", "opa"].contains(&palavra.as_str())
            && !seguinte_eh_operador
            && !nomes.contains(&palavra)
        {
            return Some(erro(pos, Some("oi".to_string())));
        }
        if palavra == "valeu" && !seguinte_eh_operador && !nomes.contains(&palavra) {
            return Some(erro(pos, Some("obrigado".to_string())));
        }
        // Forma verbal da multiUM.
        let classica_verbo = match palavra.as_str() {
            "mostre" => Some("mostrar"),
            "crie" => Some("cria"),
            "mude" | "troca" | "troque" => Some("muda"),
            "guarde" => Some("guarda"),
            "pergunte" => Some("pergunta"),
            "repita" => Some("repete"),
            "adicione" => Some("adiciona"),
            _ => None,
        };
        if let Some(classica) = classica_verbo {
            if !seguinte_eh_operador
                && !seguinte.map(|p| p.eh_simbolo(&["("])).unwrap_or(false)
                && !nomes.contains(&palavra)
            {
                return Some(erro(pos, Some(classica.to_string())));
            }
            continue;
        }
        // Erro de digitacao leve em palavra-chave longa.
        if matches!(partes[indice], ParteMulti::Palavra(_))
            && !seguinte_eh_operador
            && !seguinte.map(|p| p.eh_simbolo(&["("])).unwrap_or(false)
        {
            let candidatos = candidatos_typo_multi(&palavra, GRUPOS_COMANDO_MULTI);
            if !candidatos.is_empty() && !nomes.contains(&palavra) {
                return Some(erro(
                    pos,
                    Some(candidatos.join(" ou ")),
                ));
            }
        }
        // Truque de atribuicao.
        let (nome_pos, operador_pos) =
            if ["a", "o", "the", "el", "la", "cria", "criar", "crie"]
                .contains(&palavra.as_str())
            {
                (pos + 1, pos + 2)
            } else if ["muda", "mudar", "mude"].contains(&palavra.as_str()) {
                let mut nome_pos = pos + 1;
                if sig
                    .get(nome_pos)
                    .map(|i| partes[*i].eh_palavra(&["o", "a", "the", "el", "la"]))
                    .unwrap_or(false)
                {
                    nome_pos += 1;
                }
                (nome_pos, nome_pos + 1)
            } else {
                (pos, pos + 1)
            };
        if nome_pos < sig.len() && operador_pos < sig.len() {
            let nome_parte = &partes[sig[nome_pos]];
            let nome_texto = matches!(nome_parte, ParteMulti::Texto(_));
            let nome_palavra = nome_parte.palavra_norm().unwrap_or_default();
            let operador = &partes[sig[operador_pos]];
            let operador_palavra = operador.palavra_norm().unwrap_or_default();
            // Com artigo ou cria na frente, eh/e/is/es/vale/= ja funcionam
            // sem a extensao (o brilho eh 7, a "x" e (7), cria x eh 7);
            // o truque e o igual: a "x" igual (7), o brilho igual 7.
            let prefixo_classico = [
                "a", "o", "the", "el", "la", "cria", "criar", "crie",
            ]
            .contains(&palavra.as_str());
            let eh_truque = if prefixo_classico {
                operador_palavra == "igual"
            } else if nome_texto {
                // "chae" eh/e/igual/= valor
                ["eh", "e", "igual"].contains(&operador_palavra.as_str())
                    || operador.eh_simbolo(&["="])
            } else if !nome_palavra.is_empty()
                && nome_valido_truque_multi(nome_parte).is_some()
            {
                match operador_palavra.as_str() {
                    // chae eh valor, sem igual: truque. chae eh igual a
                    // valor ja funciona sem a extensao.
                    "eh" => !sig
                        .get(operador_pos + 1)
                        .map(|i| partes[*i].eh_palavra(&["igual", "equal"]))
                        .unwrap_or(false),
                    // chae e 7 / chae é "texto": truque. chae e outro
                    // continua sendo o e logico sem a extensao.
                    "e" => sig
                        .get(operador_pos + 1)
                        .map(|i| {
                            matches!(
                                partes[*i],
                                ParteMulti::Numero(_) | ParteMulti::Texto(_)
                            ) || partes[*i].eh_simbolo(&["("])
                        })
                        .unwrap_or(false),
                    // chae igual valor: comparacao solta de caixinha ja
                    // definida continua valendo sem a extensao.
                    "igual" => !nomes.contains(&nome_palavra)
                        || ["a", "o", "the", "el", "la", "cria", "criar", "crie",
                            "muda", "mudar", "mude"]
                            .contains(&palavra.as_str()),
                    _ => false,
                }
            } else {
                false
            };
            if eh_truque {
                let nome_classico = if nome_texto {
                    nome_parte.texto().to_string()
                } else {
                    format!("\"{}\"", nome_parte.texto())
                };
                return Some(erro(
                    pos,
                    Some(format!("a {} eh igual a (valor)", nome_classico)),
                ));
            }
        }
    }
    None
}

/// Fonte preparada para a analise sintatica, com as extensoes de
/// normalizacao aplicadas: UniSpeakEngine primeiro (outras linguas para
/// portugues canonico) e multiUM depois (variacoes e truques para a forma
/// canonica), cada uma somente quando importada ou ja ativa na sessao.
struct FontePreparada {
    fonte: String,
    unispeak_ativo: bool,
    multi_um_ativo: bool,
}

fn preparar_fonte(
    fonte: &str,
    unispeak_ja_ativo: bool,
    multi_um_ja_ativo: bool,
    nomes_conhecidos: &HashSet<String>,
) -> Result<FontePreparada, ErroUm> {
    let (fonte, unispeak_ativo) =
        preparar_fonte_unispeak(fonte, unispeak_ja_ativo);
    if multi_um_ja_ativo || tem_import_multi_um(&fonte) {
        let fonte = normalizar_multi_um_com_nomes(&fonte, nomes_conhecidos)?;
        Ok(FontePreparada {
            fonte,
            unispeak_ativo,
            multi_um_ativo: true,
        })
    } else if let Some(erro) = detectar_truque_sem_multi_um(&fonte, nomes_conhecidos) {
        Err(erro)
    } else {
        Ok(FontePreparada {
            fonte,
            unispeak_ativo,
            multi_um_ativo: false,
        })
    }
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
    /// Verdadeiro depois de importar + "multiUM" nesta sessao.
    multi_um_ativo: bool,
    /// Filmes da extensao video, por id (o valor na UM e um mapa com
    /// _um_tipo="video" e o id; as operacoes de desenho ficam aqui).
    filmes: HashMap<u64, FilmeVideo>,
    proximo_filme: u64,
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
            multi_um_ativo: false,
            filmes: HashMap::new(),
            proximo_filme: 1,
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

    /// Nomes ja definidos na sessao, normalizados: a multiUM nunca
    /// corrige nem confunde esses nomes com palavra-chave.
    fn nomes_conhecidos(&self) -> HashSet<String> {
        let mut nomes: HashSet<String> = self
            .escopos
            .iter()
            .flat_map(|escopo| escopo.keys().map(|nome| norm(nome)))
            .collect();
        nomes.extend(self.magias.keys().cloned());
        nomes
    }

    pub fn executar_fonte(&mut self, fonte: &str) -> Result<(), Falha> {
        let nomes = self.nomes_conhecidos();
        let preparada = match preparar_fonte(
            fonte,
            self.unispeak_ativo,
            self.multi_um_ativo,
            &nomes,
        ) {
            Ok(preparada) => preparada,
            Err(erro) => return Err(Falha::Erro(erro)),
        };
        let ativo = preparada.unispeak_ativo;
        self.unispeak_ativo = ativo;
        let comandos = match analisar(&preparada.fonte) {
            Ok(comandos) => comandos,
            Err(erro) => {
                // Sem importar a UniSpeak, programa em outra lingua
                // continua erro normal, com a orientacao de importar.
                if !ativo && pontos_unispeak(fonte) >= 7 {
                    let mut erro = erro;
                    let dica = "se o programa estiver em outra lingua (frances, alemao, italiano ou holandes), importe a UniSpeakEngine na primeira linha: importar + \"unispeak\" (na lingua do programa: importer, importieren, importare ou importeer + \"unispeak\")";
                    erro.dica = Some(match erro.dica {
                        Some(atual) => format!("{}. {}", atual, dica),
                        None => dica.to_string(),
                    });
                    return Err(Falha::Erro(erro));
                }
                return Err(Falha::Erro(erro));
            }
        };
        // A multiUM so fica ativa na sessao depois que o programa com a
        // importacao foi aceito pela analise sintatica.
        self.multi_um_ativo = preparada.multi_um_ativo;
        match self.executar_bloco(&comandos) {
            Ok(_) => Ok(()),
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
        // Biblioteca ou extensao propria pode importar a UniSpeakEngine
        // ou a multiUM na propria fonte; a normalizacao vale somente
        // para aquela fonte, e truque sem importar da o erro que ensina
        // a importar, como no programa principal.
        let nomes = self.nomes_conhecidos();
        let preparada = preparar_fonte(fonte, false, false, &nomes)
            .map_err(Falha::Erro)?;
        let comandos = analisar(&preparada.fonte).map_err(Falha::Erro)?;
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
                 extensão oficial, com importar + \"estilo\", importar + \"servidor\", importar + \"unispeak\", importar + \"multiUM\" ou importar + \"video\". \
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

    /// importar + "nome" — extensao. As oficiais (estilo, servidor,
    /// unispeak, multiUM, video) sao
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
                     importar + \"servidor\" (localhost e servidores locais), \
                     importar + \"unispeak\" (outras línguas), \
                     importar + \"multiUM\" (variações de escrita e truques rápidos) e \
                     importar + \"video\" (filmes e animações em MP4). \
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
        "multium" | "multi_um" => Some("multiUM"),
        "video" => Some("video"),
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
        "multium_versao" | "multium_normalizar" => Some("multiUM"),
        "video_novo" | "video_fundo" | "video_ponto" | "video_circulo" | "video_anel"
        | "video_linha" | "video_retangulo" | "video_quadro" | "video_quadros"
        | "video_salvar" => Some("video"),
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
        "sin" => "seno",
        "cos" | "coseno" => "cosseno",
        "tan" => "tangente",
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
        // extensao multiUM (importar + "multiUM")
        "multi_um_versao" | "multium_version" | "multi_um_version" => {
            "multium_versao"
        }
        "multi_um_normalizar" | "multium_normalize" | "multi_um_normalize" => {
            "multium_normalizar"
        }
        // extensao video (importar + "video")
        "video_new" | "nuevo_video" => "video_novo",
        "video_background" | "video_fondo" => "video_fundo",
        "video_dot" | "video_punto" => "video_ponto",
        "video_circle" | "video_circulo" => "video_circulo",
        "video_ring" | "video_anillo" => "video_anel",
        "video_line" | "video_linea" => "video_linha",
        "video_rectangle" | "video_rectangulo" => "video_retangulo",
        "video_frame" | "video_cuadro" => "video_quadro",
        "video_frames" | "video_cuadros" => "video_quadros",
        "video_save" | "guardar_video" => "video_salvar",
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
            // extensao multiUM: versao da extensao e normalizacao de um
            // texto de programa para a forma canonica, sem executar.
            "multium_versao" => Ok(Valor::Texto(MULTI_UM_VERSAO.to_string())),
            "multium_normalizar" => {
                falta(1)?;
                let texto = arg_texto(&args, 0, nome, linha)?;
                normalizar_multi_um(&texto)
                    .map(Valor::Texto)
                    .map_err(Falha::Erro)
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
            // trigonometria em radianos (sempre disponivel, sem extensao)
            "seno" => {
                falta(1)?;
                Ok(Valor::Numero(arg_numero(&args, 0, nome, linha)?.sin()))
            }
            "cosseno" => {
                falta(1)?;
                Ok(Valor::Numero(arg_numero(&args, 0, nome, linha)?.cos()))
            }
            "tangente" => {
                falta(1)?;
                Ok(Valor::Numero(arg_numero(&args, 0, nome, linha)?.tan()))
            }
            "pi" => Ok(Valor::Numero(std::f64::consts::PI)),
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
            // ---- extensao video (importar + "video") ----
            "video_novo" | "video_fundo" | "video_ponto" | "video_circulo"
            | "video_anel" | "video_linha" | "video_retangulo" | "video_quadro"
            | "video_quadros" | "video_salvar" => {
                self.chamar_video(chave, nome, args, linha)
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


// ---------------------------------------------------------------- extensao video
//
// importar + "video": filmes e animacoes quadro a quadro. A pessoa cria o
// filme com video_novo(largura, altura, fps), desenha no quadro atual
// (fundo, ponto, circulo, anel, linha, retangulo), fecha o quadro com
// video_quadro(filme) e salva em MP4 com video_salvar(filme, "nome.mp4").
// O quadro comeca preto e as coordenadas fora do quadro sao cortadas.
//
// Para nao guardar quadros crus na memoria (um filme grande passaria de
// centenas de MB), guardam-se somente as operacoes de desenho de cada
// quadro; a renderizacao acontece na hora de salvar, em fluxo para o
// ffmpeg do sistema, que codifica H.264 (no Termux: pkg install ffmpeg).
// Sem ffmpeg, video_salvar da erro claro em portugues, sem fingir que
// salvou e sem deixar arquivo vazio.

/// Limites da extensao video, sempre com erro em portugues e orientacao.
const VIDEO_DIMENSAO_MINIMA: u32 = 16;
const VIDEO_DIMENSAO_MAXIMA: u32 = 1280;
const VIDEO_FPS_MAXIMO: u32 = 60;
const VIDEO_QUADROS_MAXIMOS: usize = 1800;
const VIDEO_OPERACOES_MAXIMAS: usize = 3_000_000;

/// Cor com canal alfa, para mistura sobre o quadro (alpha blend).
#[derive(Clone, Copy, Debug, PartialEq)]
struct CorRgba {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

/// Uma operacao de desenho guardada para renderizar depois.
#[derive(Clone, Copy, Debug)]
enum OpVideo {
    Fundo(CorRgba),
    Ponto { x: f64, y: f64, cor: CorRgba, tamanho: f64 },
    Circulo { x: f64, y: f64, raio: f64, cor: CorRgba },
    Anel { x: f64, y: f64, raio: f64, cor: CorRgba, grossura: f64 },
    Linha { x1: f64, y1: f64, x2: f64, y2: f64, cor: CorRgba, grossura: f64 },
    Retangulo { x: f64, y: f64, largura: f64, altura: f64, cor: CorRgba },
}

/// O filme guardado no interpretador: dimensoes, quadros ja fechados e o
/// quadro atual em desenho, todos como listas de operacoes.
struct FilmeVideo {
    largura: u32,
    altura: u32,
    fps: u32,
    quadros: Vec<Vec<OpVideo>>,
    atual: Vec<OpVideo>,
    total_operacoes: usize,
}

impl FilmeVideo {
    fn adicionar_operacao(&mut self, operacao: OpVideo, linha: usize) -> Resultado<()> {
        if self.total_operacoes >= VIDEO_OPERACOES_MAXIMAS {
            return Err(Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!(
                        "o filme atingiu o limite de {} operações de desenho",
                        VIDEO_OPERACOES_MAXIMAS
                    ),
                )
                .com_dica(
                    "este limite protege a memória do aparelho; desenhe menos formas por quadro ou divida o filme em partes menores",
                ),
            ));
        }
        self.total_operacoes += 1;
        self.atual.push(operacao);
        Ok(())
    }

    fn fechar_quadro(&mut self, linha: usize) -> Resultado<()> {
        if self.quadros.len() >= VIDEO_QUADROS_MAXIMOS {
            return Err(Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!(
                        "o filme atingiu o limite de {} quadros",
                        VIDEO_QUADROS_MAXIMOS
                    ),
                )
                .com_dica(
                    "este limite protege a memória do aparelho; salve este filme com video_salvar e comece outro com video_novo, ou reduza o fps",
                ),
            ));
        }
        let quadro = std::mem::take(&mut self.atual);
        self.quadros.push(quadro);
        Ok(())
    }
}

/// Cor da extensao video: nomeada em portugues (as mesmas da extensao
/// estilo, com formas em ingles e espanhol), "transparente" (alfa zero) ou
/// hex #rgb, #rrggbb e #rrggbbaa. Cor invalida e erro em portugues.
fn cor_rgba(texto: &str, linha: usize) -> Resultado<CorRgba> {
    let limpo = texto.trim();
    let erro = || {
        Falha::Erro(
            ErroUm::novo(linha, format!("cor não reconhecida: \"{}\"", texto)).com_dica(
                "cores nomeadas: rosa, rosa_claro, rosa_choque, vermelho, azul, azul_claro, \
                 verde, amarelo, roxo, laranja, marrom, dourado, preto, branco, cinza, \
                 transparente; ou escreva o hex: \"#f00\", \"#ff2e88\" ou \"#ff2e8880\" \
                 (o último par é a transparência)",
            ),
        )
    };
    if let Some(hex) = cor_nomeada(limpo) {
        if hex == "transparent" {
            return Ok(CorRgba { r: 0, g: 0, b: 0, a: 0 });
        }
        return cor_rgba(hex, linha);
    }
    let digitos = match limpo.strip_prefix('#') {
        Some(resto)
            if [3, 6, 8].contains(&resto.len())
                && resto.chars().all(|c| c.is_ascii_hexdigit()) =>
        {
            resto
        }
        _ => return Err(erro()),
    };
    let par = |inicio: usize| -> u8 {
        u8::from_str_radix(&digitos[inicio..inicio + 2], 16).unwrap_or(0)
    };
    let dobro = |pos: usize| -> u8 {
        let d = u8::from_str_radix(&digitos[pos..pos + 1], 16).unwrap_or(0);
        d * 16 + d
    };
    Ok(match digitos.len() {
        3 => CorRgba { r: dobro(0), g: dobro(1), b: dobro(2), a: 255 },
        6 => CorRgba { r: par(0), g: par(2), b: par(4), a: 255 },
        _ => CorRgba { r: par(0), g: par(2), b: par(4), a: par(6) },
    })
}

/// Mistura a cor sobre um pixel do quadro (src sobre dst, pelo alfa).
fn pintar_pixel(quadro: &mut [u8], largura: u32, altura: u32, x: i64, y: i64, cor: CorRgba) {
    if cor.a == 0 || x < 0 || y < 0 || x >= largura as i64 || y >= altura as i64 {
        return;
    }
    let pos = ((y as usize) * (largura as usize) + (x as usize)) * 3;
    if cor.a == 255 {
        quadro[pos] = cor.r;
        quadro[pos + 1] = cor.g;
        quadro[pos + 2] = cor.b;
        return;
    }
    let alfa = cor.a as u32;
    let resto = 255 - alfa;
    for (canal, valor) in [(0usize, cor.r), (1, cor.g), (2, cor.b)] {
        let atual = quadro[pos + canal] as u32;
        quadro[pos + canal] = ((valor as u32 * alfa + atual * resto + 127) / 255) as u8;
    }
}

/// Varre a caixa ao redor de um circulo (preenchido ou anel), cortada
/// pelos limites do quadro, pintando os pixels cuja distancia ao centro
/// satisfaz a condicao.
fn pintar_circulo(
    quadro: &mut [u8],
    largura: u32,
    altura: u32,
    x: f64,
    y: f64,
    raio: f64,
    cor: CorRgba,
    anel_grossura: Option<f64>,
) {
    let alcance = raio + anel_grossura.map(|g| g / 2.0).unwrap_or(0.0);
    let x_min = ((x - alcance).floor() as i64).max(0);
    let x_max = ((x + alcance).ceil() as i64).min(largura as i64 - 1);
    let y_min = ((y - alcance).floor() as i64).max(0);
    let y_max = ((y + alcance).ceil() as i64).min(altura as i64 - 1);
    if x_min > x_max || y_min > y_max {
        return;
    }
    // Distancias ao quadrado, sem raiz: o circulo preenchido aceita ate
    // raio^2; o anel aceita a faixa entre (raio-grossura/2)^2 e
    // (raio+grossura/2)^2.
    let (minimo2, maximo2) = match anel_grossura {
        Some(grossura) => {
            let interno = raio - grossura / 2.0;
            (
                if interno > 0.0 { interno * interno } else { 0.0 },
                (raio + grossura / 2.0).powi(2),
            )
        }
        None => (0.0, raio * raio),
    };
    for py in y_min..=y_max {
        let dy2 = (py as f64 - y).powi(2);
        for px in x_min..=x_max {
            let distancia2 = (px as f64 - x).powi(2) + dy2;
            if distancia2 >= minimo2 && distancia2 <= maximo2 {
                pintar_pixel(quadro, largura, altura, px, py, cor);
            }
        }
    }
}

/// Recorta o segmento pela area do quadro (com margem da grossura), para
/// coordenadas muito distantes nao gerarem amostragem sem fim.
fn recortar_segmento(
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    largura: u32,
    altura: u32,
    margem: f64,
) -> Option<(f64, f64, f64, f64)> {
    let (min_x, min_y) = (-margem, -margem);
    let (max_x, max_y) = (largura as f64 - 1.0 + margem, altura as f64 - 1.0 + margem);
    let (dx, dy) = (x2 - x1, y2 - y1);
    let (mut inicio, mut fim) = (0.0f64, 1.0f64);
    // Liang-Barsky: cada borda estreita o trecho visivel do segmento.
    for (p, q) in [
        (-dx, x1 - min_x),
        (dx, max_x - x1),
        (-dy, y1 - min_y),
        (dy, max_y - y1),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                if t > fim {
                    return None;
                }
                inicio = inicio.max(t);
            } else {
                if t < inicio {
                    return None;
                }
                fim = fim.min(t);
            }
        }
    }
    Some((
        x1 + dx * inicio,
        y1 + dy * inicio,
        x1 + dx * fim,
        y1 + dy * fim,
    ))
}

/// Renderiza um quadro (lista de operacoes) no buffer RGB reutilizado.
/// O quadro comeca preto; video_fundo preenche a partir do seu ponto na
/// sequencia de operacoes.
fn renderizar_quadro_video(
    filme: &FilmeVideo,
    operacoes: &[OpVideo],
    quadro: &mut Vec<u8>,
) {
    quadro.clear();
    quadro.resize((filme.largura as usize) * (filme.altura as usize) * 3, 0);
    for operacao in operacoes {
        match *operacao {
            OpVideo::Fundo(cor) => {
                if cor.a == 255 {
                    for pixel in quadro.chunks_exact_mut(3) {
                        pixel[0] = cor.r;
                        pixel[1] = cor.g;
                        pixel[2] = cor.b;
                    }
                } else if cor.a > 0 {
                    for y in 0..filme.altura as i64 {
                        for x in 0..filme.largura as i64 {
                            pintar_pixel(quadro, filme.largura, filme.altura, x, y, cor);
                        }
                    }
                }
            }
            OpVideo::Ponto { x, y, cor, tamanho } => {
                pintar_circulo(quadro, filme.largura, filme.altura, x, y, tamanho / 2.0, cor, None);
            }
            OpVideo::Circulo { x, y, raio, cor } => {
                pintar_circulo(quadro, filme.largura, filme.altura, x, y, raio, cor, None);
            }
            OpVideo::Anel { x, y, raio, cor, grossura } => {
                pintar_circulo(
                    quadro,
                    filme.largura,
                    filme.altura,
                    x,
                    y,
                    raio,
                    cor,
                    Some(grossura),
                );
            }
            OpVideo::Linha { x1, y1, x2, y2, cor, grossura } => {
                let raio = grossura / 2.0;
                if let Some((ax, ay, bx, by)) =
                    recortar_segmento(x1, y1, x2, y2, filme.largura, filme.altura, raio + 1.0)
                {
                    let comprimento = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
                    let passos = (comprimento / 0.25).ceil().max(1.0) as usize;
                    for passo in 0..=passos {
                        let t = passo as f64 / passos as f64;
                        pintar_circulo(
                            quadro,
                            filme.largura,
                            filme.altura,
                            ax + (bx - ax) * t,
                            ay + (by - ay) * t,
                            raio,
                            cor,
                            None,
                        );
                    }
                }
            }
            OpVideo::Retangulo { x, y, largura, altura, cor } => {
                let x_min = (x.ceil() as i64).max(0);
                let x_max = ((x + largura).ceil() as i64 - 1).min(filme.largura as i64 - 1);
                let y_min = (y.ceil() as i64).max(0);
                let y_max = ((y + altura).ceil() as i64 - 1).min(filme.altura as i64 - 1);
                for py in y_min..=y_max {
                    for px in x_min..=x_max {
                        if (px as f64) >= x
                            && (px as f64) < x + largura
                            && (py as f64) >= y
                            && (py as f64) < y + altura
                        {
                            pintar_pixel(quadro, filme.largura, filme.altura, px, py, cor);
                        }
                    }
                }
            }
        }
    }
}

/// Codifica o filme em MP4 H.264 chamando o ffmpeg do sistema, escrevendo
/// os quadros renderizados um a um no stdin dele (rawvideo rgb24). O
/// stderr e drenado por uma linha de execucao separada, para o ffmpeg
/// nunca travar esperando leitura enquanto escrevemos.
fn salvar_mp4_com_ffmpeg(
    programa: &str,
    filme: &FilmeVideo,
    destino: &Path,
    linha: usize,
) -> Resultado<()> {
    let mut comando = std::process::Command::new(programa);
    comando
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24"])
        .arg("-s")
        .arg(format!("{}x{}", filme.largura, filme.altura))
        .arg("-r")
        .arg(filme.fps.to_string())
        .args(["-i", "-"])
        .args(["-an", "-c:v", "libx264", "-pix_fmt", "yuv420p"])
        .arg("-r")
        .arg(filme.fps.to_string())
        .args(["-movflags", "+faststart"])
        .arg(destino)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped());
    let mut filho = comando.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Falha::Erro(
                ErroUm::novo(
                    linha,
                    "para salvar o filme em MP4, a UM requer o ffmpeg, que não está instalado; nenhum arquivo foi salvo",
                )
                .com_dica(
                    "no Termux: pkg install ffmpeg; no Linux: instale o pacote ffmpeg; depois execute o programa novamente",
                ),
            )
        } else {
            Falha::erro(
                linha,
                format!("não foi possível executar o ffmpeg: {}", e),
            )
        }
    })?;
    let mut leitor_erro = filho.stderr.take().map(|mut stderr| {
        std::thread::spawn(move || {
            let mut texto = String::new();
            let _ = stderr.read_to_string(&mut texto);
            texto
        })
    });
    let mut erro_escrita: Option<std::io::Error> = None;
    if let Some(mut entrada) = filho.stdin.take() {
        let mut quadro: Vec<u8> = Vec::new();
        for operacoes in &filme.quadros {
            renderizar_quadro_video(filme, operacoes, &mut quadro);
            if let Err(e) = entrada.write_all(&quadro) {
                erro_escrita = Some(e);
                break;
            }
        }
        // Fecha o stdin para o ffmpeg concluir o arquivo.
        drop(entrada);
    }
    let status = filho.wait();
    let detalhe = leitor_erro
        .take()
        .and_then(|leitor| leitor.join().ok())
        .unwrap_or_default();
    let detalhe = detalhe.trim();
    let falhou = match &status {
        Ok(status) => !status.success(),
        Err(_) => true,
    };
    if falhou || erro_escrita.is_some() {
        // Nao deixa arquivo parcial fingindo ser o filme salvo.
        let _ = std::fs::remove_file(destino);
        let mut mensagem = "o ffmpeg não conseguiu codificar o filme em MP4".to_string();
        if !detalhe.is_empty() {
            mensagem.push_str(&format!(": {}", detalhe));
        } else if let Some(e) = &erro_escrita {
            mensagem.push_str(&format!(": {}", e));
        } else if let Err(e) = &status {
            mensagem.push_str(&format!(": {}", e));
        }
        return Err(Falha::Erro(
            ErroUm::novo(linha, mensagem).com_dica(
                "verifique se o ffmpeg esta instalado e atualizado (no Termux: pkg install ffmpeg) e se a pasta de destino permite gravação",
            ),
        ));
    }
    match std::fs::metadata(destino) {
        Ok(meta) if meta.len() > 0 => Ok(()),
        _ => {
            let _ = std::fs::remove_file(destino);
            Err(Falha::erro(
                linha,
                "o ffmpeg terminou sem gerar o arquivo MP4; nenhum arquivo foi salvo",
            ))
        }
    }
}

impl Interpretador {
    /// Id do filme guardado no mapa da UM, com erro ensinando a criacao.
    fn id_do_filme(&self, valor: &Valor, nome: &str, linha: usize) -> Resultado<u64> {
        if !eh_do_tipo(valor, "video") {
            return Err(Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!("{} requer um filme criado com video_novo(...)", nome),
                )
                .com_dica(
                    "assim: importar + \"video\" e depois a \"filme\" eh igual a (video_novo(720, 720, 30))",
                ),
            ));
        }
        match campo_valor(valor, "id") {
            Some(Valor::Numero(id)) if self.filmes.contains_key(&(id as u64)) => Ok(id as u64),
            _ => Err(Falha::erro(
                linha,
                format!(
                    "{}: este filme não existe mais nesta sessão; crie outro com video_novo(...)",
                    nome
                ),
            )),
        }
    }

    /// Numero finito de um parametro de desenho (coordenada ou medida).
    fn numero_video(
        &self,
        args: &[Valor],
        pos: usize,
        nome: &str,
        linha: usize,
    ) -> Resultado<f64> {
        let numero = arg_numero(args, pos, nome, linha)?;
        if !numero.is_finite() {
            return Err(Falha::erro(
                linha,
                format!(
                    "{} requer números finitos no parâmetro {}; coordenadas fora do quadro são cortadas, mas não podem ser infinitas",
                    nome,
                    pos + 1
                ),
            ));
        }
        Ok(numero)
    }

    /// Medida de desenho (raio, tamanho, grossura, largura do retangulo):
    /// finita e nunca negativa.
    fn medida_video(
        &self,
        args: &[Valor],
        pos: usize,
        nome: &str,
        rotulo: &str,
        linha: usize,
    ) -> Resultado<f64> {
        let medida = self.numero_video(args, pos, nome, linha)?;
        if medida < 0.0 {
            return Err(Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!("{}: {} não pode ser menor que zero ({})", nome, rotulo, fmt_numero(medida)),
                )
                .com_dica(format!(
                    "use zero ou um número positivo para {}; por exemplo, {}",
                    rotulo,
                    match nome {
                        "video_circulo" | "video_anel" => "video_circulo(filme, 100, 100, 40, \"rosa\")",
                        "video_ponto" => "video_ponto(filme, 100, 100, \"rosa\", 6)",
                        "video_linha" => "video_linha(filme, 10, 10, 200, 200, \"azul\", 4)",
                        _ => "video_retangulo(filme, 10, 10, 80, 50, \"verde\")",
                    }
                )),
            ));
        }
        Ok(medida)
    }

    /// Magias da extensao video (importar + "video").
    fn chamar_video(
        &mut self,
        chave: &str,
        nome: &str,
        args: Vec<Valor>,
        linha: usize,
    ) -> Resultado<Valor> {
        let falta = |quantos: usize, exemplo: &str| -> Resultado<()> {
            if args.len() < quantos {
                Err(Falha::Erro(
                    ErroUm::novo(
                        linha,
                        format!("{} espera {} parâmetro(s)", nome, quantos),
                    )
                    .com_dica(format!("assim: {}", exemplo)),
                ))
            } else {
                Ok(())
            }
        };
        match chave {
            "video_novo" => {
                falta(3, "video_novo(720, 720, 30)")?;
                let dimensao = |pos: usize, rotulo: &str| -> Resultado<u32> {
                    let valor = self.numero_video(&args, pos, nome, linha)?;
                    if valor.fract() != 0.0
                        || valor < VIDEO_DIMENSAO_MINIMA as f64
                        || valor > VIDEO_DIMENSAO_MAXIMA as f64
                        || (valor as i64) % 2 != 0
                    {
                        return Err(Falha::Erro(
                            ErroUm::novo(
                                linha,
                                format!(
                                    "video_novo: {} deve ser um número par entre {} e {} (recebido: {})",
                                    rotulo,
                                    VIDEO_DIMENSAO_MINIMA,
                                    VIDEO_DIMENSAO_MAXIMA,
                                    fmt_numero(valor)
                                ),
                            )
                            .com_dica(
                                "o formato MP4 (H.264) exige largura e altura pares; assim: video_novo(720, 720, 30) ou video_novo(1280, 720, 30)",
                            ),
                        ));
                    }
                    Ok(valor as u32)
                };
                let largura = dimensao(0, "a largura")?;
                let altura = dimensao(1, "a altura")?;
                let fps_bruto = self.numero_video(&args, 2, nome, linha)?;
                if fps_bruto.fract() != 0.0 || fps_bruto < 1.0 || fps_bruto > VIDEO_FPS_MAXIMO as f64
                {
                    return Err(Falha::Erro(
                        ErroUm::novo(
                            linha,
                            format!(
                                "video_novo: o fps deve ser um número inteiro entre 1 e {} (recebido: {})",
                                VIDEO_FPS_MAXIMO,
                                fmt_numero(fps_bruto)
                            ),
                        )
                        .com_dica(
                            "fps é a quantidade de quadros por segundo; assim: video_novo(720, 720, 30)",
                        ),
                    ));
                }
                let id = self.proximo_filme;
                self.proximo_filme += 1;
                self.filmes.insert(
                    id,
                    FilmeVideo {
                        largura,
                        altura,
                        fps: fps_bruto as u32,
                        quadros: Vec::new(),
                        atual: Vec::new(),
                        total_operacoes: 0,
                    },
                );
                Ok(mapa_um(
                    "video",
                    vec![
                        ("_um_tipo", Valor::Texto("video".to_string())),
                        ("id", Valor::Numero(id as f64)),
                        ("largura", Valor::Numero(largura as f64)),
                        ("altura", Valor::Numero(altura as f64)),
                        ("fps", Valor::Numero(fps_bruto)),
                        ("quadros", Valor::Numero(0.0)),
                    ],
                ))
            }
            "video_fundo" => {
                falta(2, "video_fundo(filme, \"preto\")")?;
                let id = self.id_do_filme(&args[0], nome, linha)?;
                let cor = cor_rgba(&arg_texto(&args, 1, nome, linha)?, linha)?;
                self.filmes
                    .get_mut(&id)
                    .unwrap()
                    .adicionar_operacao(OpVideo::Fundo(cor), linha)?;
                Ok(args[0].clone())
            }
            "video_ponto" => {
                falta(4, "video_ponto(filme, 100, 100, \"rosa\")")?;
                let id = self.id_do_filme(&args[0], nome, linha)?;
                let x = self.numero_video(&args, 1, nome, linha)?;
                let y = self.numero_video(&args, 2, nome, linha)?;
                let cor = cor_rgba(&arg_texto(&args, 3, nome, linha)?, linha)?;
                let tamanho = if args.len() > 4 {
                    self.medida_video(&args, 4, nome, "o tamanho", linha)?
                } else {
                    2.0
                };
                self.filmes.get_mut(&id).unwrap().adicionar_operacao(
                    OpVideo::Ponto { x, y, cor, tamanho },
                    linha,
                )?;
                Ok(args[0].clone())
            }
            "video_circulo" => {
                falta(5, "video_circulo(filme, 100, 100, 40, \"rosa\")")?;
                let id = self.id_do_filme(&args[0], nome, linha)?;
                let x = self.numero_video(&args, 1, nome, linha)?;
                let y = self.numero_video(&args, 2, nome, linha)?;
                let raio = self.medida_video(&args, 3, nome, "o raio", linha)?;
                let cor = cor_rgba(&arg_texto(&args, 4, nome, linha)?, linha)?;
                self.filmes.get_mut(&id).unwrap().adicionar_operacao(
                    OpVideo::Circulo { x, y, raio, cor },
                    linha,
                )?;
                Ok(args[0].clone())
            }
            "video_anel" => {
                falta(5, "video_anel(filme, 100, 100, 40, \"rosa\")")?;
                let id = self.id_do_filme(&args[0], nome, linha)?;
                let x = self.numero_video(&args, 1, nome, linha)?;
                let y = self.numero_video(&args, 2, nome, linha)?;
                let raio = self.medida_video(&args, 3, nome, "o raio", linha)?;
                let cor = cor_rgba(&arg_texto(&args, 4, nome, linha)?, linha)?;
                let grossura = if args.len() > 5 {
                    self.medida_video(&args, 5, nome, "a grossura", linha)?
                } else {
                    2.0
                };
                self.filmes.get_mut(&id).unwrap().adicionar_operacao(
                    OpVideo::Anel { x, y, raio, cor, grossura },
                    linha,
                )?;
                Ok(args[0].clone())
            }
            "video_linha" => {
                falta(6, "video_linha(filme, 10, 10, 200, 200, \"azul\")")?;
                let id = self.id_do_filme(&args[0], nome, linha)?;
                let x1 = self.numero_video(&args, 1, nome, linha)?;
                let y1 = self.numero_video(&args, 2, nome, linha)?;
                let x2 = self.numero_video(&args, 3, nome, linha)?;
                let y2 = self.numero_video(&args, 4, nome, linha)?;
                let cor = cor_rgba(&arg_texto(&args, 5, nome, linha)?, linha)?;
                let grossura = if args.len() > 6 {
                    self.medida_video(&args, 6, nome, "a grossura", linha)?
                } else {
                    2.0
                };
                self.filmes.get_mut(&id).unwrap().adicionar_operacao(
                    OpVideo::Linha { x1, y1, x2, y2, cor, grossura },
                    linha,
                )?;
                Ok(args[0].clone())
            }
            "video_retangulo" => {
                falta(6, "video_retangulo(filme, 10, 10, 80, 50, \"verde\")")?;
                let id = self.id_do_filme(&args[0], nome, linha)?;
                let x = self.numero_video(&args, 1, nome, linha)?;
                let y = self.numero_video(&args, 2, nome, linha)?;
                let largura = self.medida_video(&args, 3, nome, "a largura", linha)?;
                let altura = self.medida_video(&args, 4, nome, "a altura", linha)?;
                let cor = cor_rgba(&arg_texto(&args, 5, nome, linha)?, linha)?;
                self.filmes.get_mut(&id).unwrap().adicionar_operacao(
                    OpVideo::Retangulo { x, y, largura, altura, cor },
                    linha,
                )?;
                Ok(args[0].clone())
            }
            "video_quadro" => {
                falta(1, "video_quadro(filme)")?;
                let id = self.id_do_filme(&args[0], nome, linha)?;
                let filme = self.filmes.get_mut(&id).unwrap();
                filme.fechar_quadro(linha)?;
                let total = filme.quadros.len();
                definir_campo(&args[0], "quadros", Valor::Numero(total as f64));
                Ok(args[0].clone())
            }
            "video_quadros" => {
                falta(1, "video_quadros(filme)")?;
                let id = self.id_do_filme(&args[0], nome, linha)?;
                Ok(Valor::Numero(self.filmes[&id].quadros.len() as f64))
            }
            "video_salvar" => {
                falta(2, "video_salvar(filme, \"meu-filme.mp4\")")?;
                let id = self.id_do_filme(&args[0], nome, linha)?;
                let caminho_texto = arg_texto(&args, 1, nome, linha)?;
                if !caminho_texto.trim().to_ascii_lowercase().ends_with(".mp4")
                    || caminho_texto.trim().len() <= 4
                {
                    return Err(Falha::Erro(
                        ErroUm::novo(
                            linha,
                            format!(
                                "video_salvar: o nome do arquivo deve terminar com .mp4 (recebido: \"{}\")",
                                caminho_texto
                            ),
                        )
                        .com_dica("assim: video_salvar(filme, \"meu-filme.mp4\")"),
                    ));
                }
                if self.filmes[&id].quadros.is_empty() {
                    return Err(Falha::Erro(
                        ErroUm::novo(
                            linha,
                            "video_salvar: o filme ainda não tem nenhum quadro fechado",
                        )
                        .com_dica(
                            "desenhe no quadro e feche cada quadro com video_quadro(filme) antes de salvar; assim: video_fundo(filme, \"preto\"), video_circulo(filme, 100, 100, 40, \"rosa\"), video_quadro(filme), video_salvar(filme, \"meu-filme.mp4\")",
                        ),
                    ));
                }
                let caminho = {
                    let p = PathBuf::from(caminho_texto.trim());
                    if p.is_absolute() {
                        p
                    } else {
                        self.pasta_base.join(p)
                    }
                };
                if let Some(pasta) = caminho.parent() {
                    if !pasta.as_os_str().is_empty() {
                        std::fs::create_dir_all(pasta).map_err(|e| {
                            Falha::erro(
                                linha,
                                format!(
                                    "não foi possível criar a pasta de \"{}\": {}",
                                    caminho_texto, e
                                ),
                            )
                        })?;
                    }
                }
                let filme = &self.filmes[&id];
                salvar_mp4_com_ffmpeg("ffmpeg", filme, &caminho, linha)?;
                Ok(Valor::Texto(caminho.display().to_string()))
            }
            _ => Err(Falha::erro(
                linha,
                format!("magia ou utilidade não reconhecida: \"{}\"", nome),
            )),
        }
    }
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
  um importar + \"estilo\"  confirma uma extensão oficial (estilo, servidor, unispeak, multiUM, video)
  um unispeak prog.um     imprime o programa traduzido para portugues, sem executar
  um multiUM prog.um      imprime o programa normalizado pela multiUM, sem executar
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
e holandes, traduzindo por contexto para portugues; importar + \"multiUM\"
para validar variacoes de escrita e truques rapidos, como \"chae\" eh (7)
seguido de mostrar (chae), oie como oi, e como eh e erro de digitacao
leve em palavra-chave longa; importar + \"video\" para desenhar filmes e
animacoes quadro a quadro e salvar em MP4 com video_novo, video_circulo,
video_quadro e video_salvar).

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
    // um multiUM programa.um, em qualquer caixa: multiUM, multiUm, MULTIUM.
    if chave_nome_multi(&args[0]) == "multium" {
        if args.len() < 2 {
            eprintln!(
                "Erro: informe o nome do programa. Exemplo: um multiUM programa.um"
            );
            return 1;
        }
        return multi_um_cli(&args[1]);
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

/// um multiUM programa.um: imprime o programa normalizado para a forma
/// canonica da UM, sem executar nada. A normalizacao e aplicada mesmo
/// que o programa ainda nao importe a extensao, para a pessoa ver a
/// forma canonica dos truques e das variacoes antes de importar.
fn multi_um_cli(caminho: &str) -> i32 {
    let fonte = match ler_programa(caminho) {
        Ok(f) => f,
        Err(c) => return c,
    };
    let (fonte, _) = preparar_fonte_unispeak(&fonte, false);
    match normalizar_multi_um(&fonte) {
        Ok(normalizado) => {
            print!("{}", normalizado);
            if !normalizado.ends_with('\n') {
                println!();
            }
            0
        }
        Err(erro) => {
            eprintln!("{}", erro.texto());
            1
        }
    }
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
    let preparada = preparar_fonte(fonte, false, false, &HashSet::new())
        .map_err(|e| e.texto())?;
    let comandos = analisar(&preparada.fonte).map_err(|e| e.texto())?;
    let mut importacoes = Vec::new();
    coletar_usar(&comandos, &mut importacoes);
    for (nome, extensao) in importacoes {
        if extensao {
            if extensao_oficial(&nome).is_some() {
                continue;
            }
            let caminho = encontrar_extensao(&nome, pasta_base).ok_or_else(|| {
                format!(
                    "Erro: extensao não localizada: \"{}\" (extensoes/{}.um). Extensões oficiais: importar + \"estilo\", importar + \"servidor\", importar + \"unispeak\", importar + \"multiUM\", importar + \"video\"",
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
            "Erro: extensao não localizada: \"{}\".\nOrientação: extensões oficiais sao \"estilo\", \"servidor\", \"unispeak\", \"multiUM\" e \"video\" (um importar + \"estilo\"); extensão própria fica em extensoes/{}.um.",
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
    println!(
        "  multiUM — variacoes de escrita e truques rapidos, versao {}",
        MULTI_UM_VERSAO
    );
    println!("  video — filmes e animacoes quadro a quadro, salvos em MP4 (requer o ffmpeg do sistema)");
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
        let nomes = interpretador.nomes_conhecidos();
        let preparada = match preparar_fonte(
            &acumulado,
            interpretador.unispeak_ativo,
            interpretador.multi_um_ativo,
            &nomes,
        ) {
            Ok(preparada) => preparada,
            Err(erro) => {
                println!("{}", erro.texto());
                acumulado.clear();
                continue;
            }
        };
        match analisar(&preparada.fonte) {
            Ok(comandos) => {
                interpretador.unispeak_ativo = preparada.unispeak_ativo;
                interpretador.multi_um_ativo = preparada.multi_um_ativo;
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
    fn multi_um_truque_do_andrew_e_formas_de_importar() {
        // O truque exato pedido por Andrew: "chae" eh (7) e depois
        // mostrar (chae) responde 7.
        let saida = rodar(
            "importar + \"multiUM\"\n\"chae\" eh (7)\nmostrar (chae)",
        );
        assert_eq!(saida, vec!["7"]);
        // Com ou sem aspas, em qualquer caixa, em portugues, ingles e
        // espanhol (importar e a mesma palavra em espanhol).
        for importacao in [
            "importar + \"multiUM\"",
            "importar + multiUM",
            "importar + multiUm",
            "importar + \"MULTIUM\"",
            "import + multiUM",
            "importar + \"multi-um\"",
        ] {
            let saida = rodar(&format!(
                "{}\n\"chae\" eh (7)\nmostrar (chae)",
                importacao
            ));
            assert_eq!(saida, vec!["7"], "{}", importacao);
        }
        // A extensao fica ativa na sessao depois da importacao.
        let mut interpretador = Interpretador::novo();
        interpretador.ecoar = false;
        interpretador
            .executar_fonte("importar + multiUM")
            .unwrap_or_else(|f| panic!("deu erro: {}", f.texto()));
        interpretador
            .executar_fonte("\"chae\" eh (7)\nmostrar (chae)")
            .unwrap_or_else(|f| panic!("deu erro: {}", f.texto()));
        assert_eq!(interpretador.saida, vec!["7"]);
    }

    #[test]
    fn multi_um_truques_de_atribuicao() {
        for programa in [
            "\"chae\" eh (7)\nmostrar (chae)",
            "\"chae\" eh 7\nmostrar chae",
            "chae eh 7\nmostra chae",
            "chae = 7\nmostre chae",
            "\"chae\" = (7)\nmostrar (chae)",
            "\"chae\" e (7)\nmostrar (chae)",
            "chae e 7\nmostrar chae",
            "chae igual 7\nmostrar chae",
            "chae igual a 7\nmostrar chae",
            "a \"chae\" igual (7)\nmostrar chae",
            "o chae igual 7\nmostrar chae",
            "cria chae igual 7\nmostrar chae",
            "cria uma caixinha chamada \"chae\" igual 7\nmostrar chae",
        ] {
            let saida = rodar(&format!("importar + \"multiUM\"\n{}", programa));
            assert_eq!(saida, vec!["7"], "{}", programa);
        }
        let saida = rodar(
            "importar + \"multiUM\"\n\"chae\" é \"madoka\"\nmostrar (chae)",
        );
        assert_eq!(saida, vec!["madoka"]);
        // Truque atribui de novo na mesma caixinha, e o valor pode ser
        // expressao, chamada ou outra caixinha.
        let saida = rodar(
            "importar + \"multiUM\"\n\
             chae eh 7\n\
             chae eh chae + 1\n\
             mostrar chae\n\
             tamanho_chae eh tamanho(\"madoka\")\n\
             mostrar tamanho_chae",
        );
        assert_eq!(saida, vec!["8", "6"]);
        // muda e troca com igual/eh/por exigem a caixinha existente,
        // como o muda classico.
        let saida = rodar(
            "importar + \"multiUM\"\n\
             chae eh 7\n\
             muda chae igual 8\n\
             troca chae eh 9\n\
             troque o chae por 10\n\
             mostrar chae",
        );
        assert_eq!(saida, vec!["10"]);
        let erro = erro_de("importar + \"multiUM\"\nmuda nao_existe igual 7");
        assert!(erro.contains("ainda não existe"), "{}", erro);
    }

    #[test]
    fn multi_um_variacoes_de_escrita() {
        // Saudacoes e gentilezas.
        let saida = rodar(
            "importar + \"multiUM\"\n\
             oie\nola\nolá\neae\nei\nopa, mostra \"x\"\n\
             por favor, mostra \"y\"\nobrigado\nobrigada\nvaleu\ntchau",
        );
        assert_eq!(
            saida,
            vec![
                "Oi! Que bom te ver.",
                "Oi! Que bom te ver.",
                "Oi! Que bom te ver.",
                "Oi! Que bom te ver.",
                "Oi! Que bom te ver.",
                "x",
                "y",
                "De nada!",
                "De nada!",
                "De nada!",
                "Tchau! Ate logo.",
            ]
        );
        // Formas verbais.
        let saida = rodar_com_respostas(
            "importar + \"multiUM\"\n\
             crie uma caixinha chamada \"brilho\" com o valor 7\n\
             mostre o brilho\n\
             mude o brilho para 42\n\
             mostra o brilho\n\
             troca o brilho para 43\n\
             troque o brilho por 44\n\
             guarde 45 em \"brilho\"\n\
             mostrar brilho\n\
             repita 2 vezes: mostra \"oi\"\n\
             cria uma lista chamada \"frutas\" com \"maçã\"\n\
             adicione \"uva\" na lista \"frutas\"\n\
             mostrar (frutas)\n\
             pergunte \"Qual eh o seu nome?\" e guarde em \"nome\"\n\
             mostrar nome",
            &["Andrew"],
        );
        assert_eq!(
            saida,
            vec![
                "7",
                "42",
                "45",
                "oi",
                "oi",
                "[\"maçã\", \"uva\"]",
                "Andrew",
            ]
        );
        // Acento faltando ou sobrando em palavra-chave, e igual nas
        // formas equivalentes, sem quebrar o e logico.
        let saida = rodar(
            "importar + \"multiUM\"\n\
             a \"x\" eh igual a (7)\n\
             se x igual 7 entao mostra \"a\" senao mostra \"b\" fim\n\
             se x igual a 7 então mostra \"c\" senão mostra \"d\" fim\n\
             se x eh igual 7 êntão mostra \"e\" sênão mostra \"f\" fim\n\
             se x e igual a 7 então mostra \"g\" fim\n\
             se x é 7 então mostra \"h\" fim\n\
             se x = 7 então mostra \"i\" fim\n\
             se x eh 7 então mostra \"j\" fim\n\
             a \"sim1\" eh igual a (sim)\n\
             a \"sim2\" eh igual a (sim)\n\
             se sim1 e sim2 então mostra \"logico\" fim\n\
             mostrar (sim1 e sim2)",
        );
        assert_eq!(
            saida,
            vec!["a", "c", "e", "g", "h", "i", "j", "logico", "sim"]
        );
    }

    #[test]
    fn multi_um_erro_de_digitacao_leve() {
        let saida = rodar_com_respostas(
            "importar + \"multiUM\"\n\
             criia uma caixinha chamada \"x\" com o valor 7\n\
             mostar x\n\
             perguta \"Qual eh o seu nome?\" e guarda em \"nome\"\n\
             mostrar nome",
            &["Andrew"],
        );
        assert_eq!(saida, vec!["7", "Andrew"]);
        // Palavra-chave estrutural na posicao esperada da frase.
        let saida = rodar(
            "importar + \"multiUM\"\n\
             cria uma caixina chamada \"x\" com o valoor 7\n\
             mostrar x\n\
             se x emtao mostra \"sim\" fim\n\
             repete 2 vezess: mostra \"oi\"",
        );
        assert_eq!(saida, vec!["7", "sim", "oi", "oi"]);
        // Ambiguo entre duas palavras-chave: erro claro, com as opcoes.
        let erro = erro_de("importar + \"multiUM\"\nsentao mostra \"x\"");
        assert!(erro.contains("sentao"), "{}", erro);
        assert!(erro.contains("então"), "{}", erro);
        assert!(erro.contains("senão"), "{}", erro);
        assert!(erro.contains("Orientação:"), "{}", erro);
        // Nome de caixinha e texto entre aspas nunca sao corrigidos.
        let saida = rodar(
            "importar + \"multiUM\"\n\
             a \"mostar\" eh igual a (7)\n\
             mostrar (mostar)\n\
             mostar + 1\n\
             cria uma caixinha chamada \"oie\" com o valor 3\n\
             mostrar (oie)\n\
             oie + 1\n\
             mostrar \"mostar oie e mostra sentao\"\n\
             # mostar oie \"chae\" eh (99)\n\
             -- comentario mostar oie\n\
             mostrar \"fim\"",
        );
        assert_eq!(
            saida,
            vec!["7", "8", "3", "4", "mostar oie e mostra sentao", "fim"]
        );
        // Magia com nome parecido com palavra-chave continua sendo magia.
        let saida = rodar(
            "importar + \"multiUM\"\n\
             magia mostar()\n  devolver (7)\nfim\n\
             mostrar (mostar())",
        );
        assert_eq!(saida, vec!["7"]);
    }

    #[test]
    fn multi_um_comandos_ligados_e_expressao_solta() {
        let saida = rodar(
            "importar + \"multiUM\"\n\
             mostra \"oi\" e mostra \"tchau\"\n\
             chae eh 7\n\
             chae + 1\n\
             chae\n\
             tamanho(\"oi\") + 1\n\
             mostrar(\"solto\")\n\
             repete 2 vezes\n  mostra \"a\" e mostra \"b\"\nfim\n\
             se sim então\n  mostra \"c\" e mostra \"d\"\nsenão\n  mostra \"e\"\nfim",
        );
        assert_eq!(
            saida,
            vec![
                "oi", "tchau", "8", "7", "3", "solto", "a", "b", "a", "b",
                "c", "d",
            ]
        );
        // Tudo em uma linha so, como no programa colado no terminal.
        let saida = rodar(
            "importar + \"multiUM\" \"chae\" eh (7) mostrar (chae) \
             mostra \"oi\" e mostra \"tchau\" chae + 1",
        );
        assert_eq!(saida, vec!["7", "oi", "tchau", "8"]);
        // Corpo de uma linha so: erro claro ensinando o bloco em
        // varias linhas, em vez de executar o segundo comando fora.
        let erro = erro_de(
            "importar + \"multiUM\"\nrepete 2 vezes: mostra \"oi\" e mostra \"tchau\"",
        );
        assert!(erro.contains("corpo de uma linha só"), "{}", erro);
        assert!(erro.contains("várias linhas"), "{}", erro);
    }

    #[test]
    fn multi_um_sem_importar_ensina_e_nao_executa() {
        // O truque exato sem importar: erro em portugues ensinando a
        // importar, sem executar nada do programa.
        let mut interpretador = Interpretador::novo();
        interpretador.ecoar = false;
        let erro = interpretador
            .executar_fonte("mostrar \"antes\"\n\"chae\" eh (7)\nmostrar (chae)")
            .err()
            .map(|f| f.texto())
            .unwrap_or_default();
        assert!(erro.contains("multiUM"), "{}", erro);
        assert!(erro.contains("importar + \"multiUM\""), "{}", erro);
        assert!(erro.contains("linha 2"), "{}", erro);
        assert_eq!(interpretador.saida, Vec::<String>::new());
        for programa in [
            "oie",
            "valeu",
            "mostre \"oi\"",
            "mostar \"oi\"",
            "mostra \"oi\" e mostra \"tchau\"",
            "chae eh 7",
            "\"chae\" e (7)",
            "importar \"multiUM\"",
            "importar + \"multiun\"",
            "mostrar (multiUM_versao())",
        ] {
            let erro = erro_de(programa);
            assert!(erro.contains("multiUM"), "{}: {}", programa, erro);
            assert!(
                erro.contains("importar + \"multiUM\""),
                "{}: {}",
                programa,
                erro
            );
        }
        // Formas que ja funcionam sem a extensao continuam funcionando.
        let saida = rodar(
            "chae = 7\nmostrar chae\n\
             o brilho eh 8\nmostrar brilho\n\
             chae2 eh igual a 9\nmostrar chae2\n\
             oi, mostra \"oi\"\nobrigado",
        );
        assert_eq!(saida, vec!["7", "8", "9", "oi", "De nada!"]);
        // Verificacao tambem ensina, sem executar.
        let pasta = pasta_temporaria("verificar-multi-um");
        let erro = verificar_fonte(
            "\"chae\" eh (7)",
            &pasta,
            &mut HashSet::new(),
        )
        .unwrap_err();
        assert!(erro.contains("multiUM"), "{}", erro);
        verificar_fonte(
            "importar + \"multiUM\"\n\"chae\" eh (7)\nmostrar (chae)",
            &pasta,
            &mut HashSet::new(),
        )
        .unwrap();
    }

    #[test]
    fn multi_um_normalizacao_canonica_e_magias() {
        let normalizado = normalizar_multi_um(
            "import + multiUm\n\
             \"chae\" eh (7)\n\
             oie, mostar chae e valeu\n\
             chae + 1",
        )
        .unwrap();
        assert_eq!(
            normalizado,
            "importar + \"multiUM\"\n\
             a \"chae\" eh igual a (7)\n\
             oi, mostrar chae ; obrigado\n\
             mostrar (chae + 1)"
        );
        // Ambiguidade tambem e erro na normalizacao, sem executar.
        let erro = normalizar_multi_um("sentao mostra \"x\"")
            .unwrap_err()
            .texto();
        assert!(erro.contains("então"), "{}", erro);
        assert!(erro.contains("senão"), "{}", erro);
        // Magias da extensao, somente depois do import.
        let saida = rodar(
            "importar + \"multiUM\"\n\
             mostrar (multiUM_versao())\n\
             mostrar (multi_um_versao())\n\
             a \"canonico\" eh igual a (multiUM_normalizar(\"\\\"chae\\\" eh (7)\"))\n\
             mostrar (canonico)",
        );
        assert_eq!(
            saida,
            vec!["0.7.0", "0.7.0", "a \"chae\" eh igual a (7)"]
        );
    }

    #[test]
    fn multi_um_regressao_fofura_conversa_e_unispeak() {
        // Programa de referencia com a extensao importada: 1000.
        let saida = rodar(
            "importar + \"multiUM\"\n\
             a \"fofura\" eh igual a (5)\n\
             a \"chaerin\" existe\n\
             adicionar a \"fofura\" a \"chaerin\"\n\
             mudar \"fofura\" a \"1000\"\n\
             -- mostrar (fofura) - de (chaerin)",
        );
        assert_eq!(saida, vec!["1000"]);
        // Conversa natural com a extensao importada.
        let saida = rodar(
            "importar + \"multiUM\"\n\
             oi, cria uma caixinha chamada \"brilho\" com o valor 7\n\
             mostra o brilho\n\
             muda o brilho para 42\n\
             se o brilho for maior que 10, mostra \"brilhou\"\n\
             repete 3 vezes: mostra \"oi\"\n\
             cria uma lista chamada \"frutas\" com \"maçã\", \"banana\"\n\
             adiciona \"uva\" na lista \"frutas\"\n\
             para cada item da lista frutas: mostra o item\n\
             aumenta o brilho em 1\n\
             mostra o brilho\n\
             obrigado",
        );
        assert_eq!(
            saida,
            vec![
                "7", "brilhou", "oi", "oi", "oi", "maçã", "banana", "uva",
                "43", "De nada!",
            ]
        );
        // UniSpeakEngine e multiUM juntas: frances traduzido e truque.
        let saida = rodar(
            "importer + \"unispeak\"\n\
             importar + \"multiUM\"\n\
             bonjour, cree une boite appelee \"fofura\" avec la valeur 5\n\
             cree une fiche appelee \"chaerin\"\n\
             ajoute la \"fofura\" a la \"chaerin\"\n\
             change la \"fofura\" pour \"1000\"\n\
             -- afficher (fofura) - de (chaerin)\n\
             oie\n\
             \"chae\" eh (7)\n\
             mostrar (chae)",
        );
        assert_eq!(saida, vec!["1000", "Oi! Que bom te ver.", "7"]);
        // Ingles e espanhol com a extensao importada.
        let saida = rodar(
            "import + \"multiUM\"\n\
             show \"hi\" and show \"bye\"\n\
             muestra \"hola\" y muestra \"adios\"\n\
             create a box called \"shine\" with value 7\n\
             show the shine\n\
             crea una cajita llamada \"brillo\" con el valor 8\n\
             muestra el brillo",
        );
        assert_eq!(saida, vec!["hi", "bye", "hola", "adios", "7", "8"]);
    }

    // ---- extensao video (v0.7.0) e trigonometria ----

    fn cor_teste(texto: &str) -> CorRgba {
        cor_rgba(texto, 1).unwrap_or_else(|f| panic!("{}", f.texto()))
    }

    fn erro_resultado<T>(resultado: Resultado<T>) -> String {
        match resultado {
            Ok(_) => panic!("era para dar erro"),
            Err(falha) => falha.texto(),
        }
    }

    #[test]
    fn video_sem_importar_da_erro_ensinando() {
        for programa in [
            "mostrar (video_novo(64, 64, 10))",
            "mostrar (video_new(64, 64, 10))",
            "mostrar (nuevo_video(64, 64, 10))",
            "video_quadro(1)",
            "video_salvar(1, \"x.mp4\")",
        ] {
            let erro = erro_de(programa);
            assert!(erro.contains("importar + \"video\""), "{}: {}", programa, erro);
            assert!(erro.contains("extensão \"video\""), "{}: {}", programa, erro);
        }
        // Importar sem o sinal de mais nao destrava a extensao.
        let erro = erro_de("importar \"video\"\nmostrar (video_novo(64, 64, 10))");
        assert!(erro.contains("video"), "{}", erro);
    }

    #[test]
    fn video_importar_sem_aspas_desenha_e_conta_quadros() {
        // Sem aspas, com aspas e em ingles/espanhol: a mesma extensao.
        for importacao in [
            "importar + video",
            "importar + \"video\"",
            "import + \"video\"",
            "import + video",
        ] {
            let saida = rodar(&format!(
                "{}\n\
                 a \"filme\" eh igual a (video_novo(64, 64, 10))\n\
                 video_fundo(filme, \"preto\")\n\
                 video_ponto(filme, 32, 32, \"branco\")\n\
                 video_ponto(filme, 10, 10, \"#ff2e88\", 6)\n\
                 video_circulo(filme, 32, 32, 12, \"rosa\")\n\
                 video_anel(filme, 32, 32, 20, \"azul\")\n\
                 video_anel(filme, 32, 32, 26, \"#ffffff80\", 3)\n\
                 video_linha(filme, 0, 63, 63, 0, \"amarelo\")\n\
                 video_linha(filme, -50, -50, 500, 500, \"verde\", 4)\n\
                 video_retangulo(filme, 4, 4, 10, 8, \"roxo\")\n\
                 video_retangulo(filme, -20, -20, 30, 30, \"transparente\")\n\
                 mostrar (video_quadros(filme))\n\
                 video_quadro(filme)\n\
                 video_fundo(filme, \"azul\")\n\
                 video_quadro(filme)\n\
                 mostrar (video_quadros(filme))",
                importacao
            ));
            assert_eq!(saida, vec!["0", "2"], "{}", importacao);
        }
    }

    #[test]
    fn video_aliases_ingles_e_espanhol() {
        let saida = rodar(
            "import + \"video\"\n\
             a \"movie\" eh igual a (video_new(64, 64, 10))\n\
             video_background(movie, \"black\")\n\
             video_dot(movie, 32, 32, \"white\", 4)\n\
             video_circle(movie, 32, 32, 10, \"pink\")\n\
             video_ring(movie, 32, 32, 16, \"blue\", 2)\n\
             video_line(movie, 0, 0, 63, 63, \"yellow\")\n\
             video_rectangle(movie, 2, 2, 8, 8, \"green\")\n\
             video_frame(movie)\n\
             mostrar (video_frames(movie))",
        );
        assert_eq!(saida, vec!["1"]);
        let saida = rodar(
            "import + \"video\"\n\
             a \"pelicula\" eh igual a (nuevo_video(64, 64, 10))\n\
             video_fondo(pelicula, \"negro\")\n\
             video_punto(pelicula, 32, 32, \"blanco\", 4)\n\
             video_circulo(pelicula, 32, 32, 10, \"rosa\")\n\
             video_anillo(pelicula, 32, 32, 16, \"azul\", 2)\n\
             video_linea(pelicula, 0, 0, 63, 63, \"amarillo\")\n\
             video_rectangulo(pelicula, 2, 2, 8, 8, \"verde\")\n\
             video_cuadro(pelicula)\n\
             video_cuadro(pelicula)\n\
             mostrar (video_cuadros(pelicula))",
        );
        assert_eq!(saida, vec!["2"]);
    }

    #[test]
    fn video_limites_e_erros_em_portugues() {
        // Dimensao impar, pequena demais, grande demais e nao inteira.
        for programa in [
            "importar + \"video\"\nmostrar (video_novo(63, 64, 10))",
            "importar + \"video\"\nmostrar (video_novo(64, 15, 10))",
            "importar + \"video\"\nmostrar (video_novo(8, 64, 10))",
            "importar + \"video\"\nmostrar (video_novo(1282, 64, 10))",
            "importar + \"video\"\nmostrar (video_novo(64.5, 64, 10))",
        ] {
            let erro = erro_de(programa);
            assert!(erro.contains("número par entre 16 e 1280"), "{}: {}", programa, erro);
            assert!(erro.contains("H.264"), "{}: {}", programa, erro);
        }
        // fps fora de 1..60 ou nao inteiro.
        for programa in [
            "importar + \"video\"\nmostrar (video_novo(64, 64, 0))",
            "importar + \"video\"\nmostrar (video_novo(64, 64, 61))",
            "importar + \"video\"\nmostrar (video_novo(64, 64, 29.5))",
        ] {
            let erro = erro_de(programa);
            assert!(erro.contains("fps deve ser um número inteiro entre 1 e 60"), "{}: {}", programa, erro);
        }
        // Salvar sem nenhum quadro fechado ensina video_quadro.
        let erro = erro_de(
            "importar + \"video\"\n\
             a \"filme\" eh igual a (video_novo(64, 64, 10))\n\
             video_fundo(filme, \"preto\")\n\
             mostrar (video_salvar(filme, \"x.mp4\"))",
        );
        assert!(erro.contains("nenhum quadro fechado"), "{}", erro);
        assert!(erro.contains("video_quadro(filme)"), "{}", erro);
        // Salvar sem .mp4.
        let erro = erro_de(
            "importar + \"video\"\n\
             a \"filme\" eh igual a (video_novo(64, 64, 10))\n\
             video_quadro(filme)\n\
             mostrar (video_salvar(filme, \"filme.mov\"))",
        );
        assert!(erro.contains("terminar com .mp4"), "{}", erro);
        // Cor invalida lista as cores e os formatos de hex.
        for cor in ["cor-de-burro-quando-foge", "#12", "#gggggg", "#12345", ""] {
            let erro = erro_de(&format!(
                "importar + \"video\"\n\
                 a \"filme\" eh igual a (video_novo(64, 64, 10))\n\
                 video_fundo(filme, \"{}\")",
                cor
            ));
            assert!(erro.contains("cor não reconhecida"), "{}: {}", cor, erro);
            assert!(erro.contains("rosa_claro"), "{}: {}", cor, erro);
            assert!(erro.contains("#ff2e88"), "{}: {}", cor, erro);
        }
        // Raio, tamanho e grossura negativos.
        for (programa, trecho) in [
            ("video_circulo(filme, 10, 10, -5, \"rosa\")", "o raio não pode ser menor que zero"),
            ("video_anel(filme, 10, 10, -5, \"rosa\")", "o raio não pode ser menor que zero"),
            ("video_anel(filme, 10, 10, 5, \"rosa\", -2)", "a grossura não pode ser menor que zero"),
            ("video_ponto(filme, 10, 10, \"rosa\", -2)", "o tamanho não pode ser menor que zero"),
            ("video_linha(filme, 0, 0, 10, 10, \"rosa\", -2)", "a grossura não pode ser menor que zero"),
            ("video_retangulo(filme, 0, 0, -10, 10, \"rosa\")", "a largura não pode ser menor que zero"),
        ] {
            let erro = erro_de(&format!(
                "importar + \"video\"\na \"filme\" eh igual a (video_novo(64, 64, 10))\n{}",
                programa
            ));
            assert!(erro.contains(trecho), "{}: {}", programa, erro);
        }
        // Filme que nao e filme.
        let erro = erro_de("importar + \"video\"\nvideo_quadro(\"nao-e-filme\")");
        assert!(erro.contains("video_novo"), "{}", erro);
    }

    #[test]
    fn video_limites_de_quadros_e_operacoes() {
        let mut filme = FilmeVideo {
            largura: 64,
            altura: 64,
            fps: 10,
            quadros: vec![Vec::new(); VIDEO_QUADROS_MAXIMOS],
            atual: Vec::new(),
            total_operacoes: 0,
        };
        let erro = erro_resultado(filme.fechar_quadro(1));
        assert!(erro.contains("limite de 1800 quadros"), "{}", erro);

        let mut filme = FilmeVideo {
            largura: 64,
            altura: 64,
            fps: 10,
            quadros: Vec::new(),
            atual: Vec::new(),
            total_operacoes: VIDEO_OPERACOES_MAXIMAS - 1,
        };
        filme
            .adicionar_operacao(OpVideo::Fundo(cor_teste("preto")), 1)
            .unwrap_or_else(|f| panic!("{}", f.texto()));
        let erro = erro_resultado(
            filme.adicionar_operacao(OpVideo::Fundo(cor_teste("preto")), 1),
        );
        assert!(erro.contains("limite de 3000000 operações"), "{}", erro);
    }

    #[test]
    fn video_cores_e_mistura_alfa() {
        assert_eq!(
            cor_teste("#f00"),
            CorRgba { r: 255, g: 0, b: 0, a: 255 }
        );
        assert_eq!(
            cor_teste("#ff2e88"),
            CorRgba { r: 255, g: 46, b: 136, a: 255 }
        );
        assert_eq!(
            cor_teste("#ff2e8880"),
            CorRgba { r: 255, g: 46, b: 136, a: 128 }
        );
        assert_eq!(cor_teste("rosa"), cor_teste("#ff8fab"));
        assert_eq!(cor_teste("transparente").a, 0);

        // Fundo branco com circulo preto semitransparente: o centro fica
        // cinza (mistura alfa), o canto continua branco e o quadro sem
        // fundo comeca preto.
        let filme = FilmeVideo {
            largura: 16,
            altura: 16,
            fps: 10,
            quadros: Vec::new(),
            atual: Vec::new(),
            total_operacoes: 0,
        };
        let mut quadro = Vec::new();
        renderizar_quadro_video(&filme, &[], &mut quadro);
        assert!(quadro.iter().all(|byte| *byte == 0));
        renderizar_quadro_video(
            &filme,
            &[
                OpVideo::Fundo(cor_teste("branco")),
                OpVideo::Circulo {
                    x: 8.0,
                    y: 8.0,
                    raio: 4.0,
                    cor: cor_teste("#00000080"),
                },
                OpVideo::Retangulo {
                    x: 0.0,
                    y: 0.0,
                    largura: 2.0,
                    altura: 2.0,
                    cor: cor_teste("transparente"),
                },
            ],
            &mut quadro,
        );
        fn pixel(quadro: &[u8], x: usize, y: usize) -> (u8, u8, u8) {
            let pos = (y * 16 + x) * 3;
            (quadro[pos], quadro[pos + 1], quadro[pos + 2])
        }
        assert_eq!(pixel(&quadro, 0, 0), (255, 255, 255));
        let (r, g, b) = pixel(&quadro, 8, 8);
        assert!((126..=129).contains(&r) && r == g && g == b, "{:?}", (r, g, b));
        // Anel: o centro nao e pintado, a borda e.
        renderizar_quadro_video(
            &filme,
            &[
                OpVideo::Fundo(cor_teste("preto")),
                OpVideo::Anel {
                    x: 8.0,
                    y: 8.0,
                    raio: 5.0,
                    cor: cor_teste("branco"),
                    grossura: 2.0,
                },
            ],
            &mut quadro,
        );
        // "preto" nomeado e #1a1a1a, nao preto puro.
        assert_eq!(pixel(&quadro, 8, 8), (26, 26, 26));
        assert_eq!(pixel(&quadro, 13, 8), (255, 255, 255));
    }

    #[test]
    fn video_salvar_mp4_de_verdade_com_ffmpeg() {
        if std::process::Command::new("ffmpeg")
            .arg("-version")
            .output()
            .is_err()
        {
            // Sem ffmpeg no ambiente, o teste pula sem falhar; o erro
            // claro da ausencia e coberto em outro teste.
            return;
        }
        let base = pasta_temporaria("video-base");
        let usuario = pasta_temporaria("video-usuario");
        let saida = rodar_em(
            "importar + \"video\"\n\
             a \"filme\" eh igual a (video_novo(64, 64, 10))\n\
             a \"quadro\" eh igual a (0)\n\
             enquanto (quadro menor que 5)\n\
               video_fundo(filme, \"#04040f\")\n\
               video_circulo(filme, 10 + quadro * 10, 32, 8, \"rosa\")\n\
               video_quadro(filme)\n\
               mudar \"quadro\" para (quadro + 1)\n\
             fim\n\
             mostrar (video_quadros(filme))\n\
             mostrar (video_salvar(filme, \"pasta/filme.mp4\"))",
            &base,
            &usuario,
        );
        assert_eq!(saida[0], "5");
        assert!(saida[1].ends_with("pasta/filme.mp4"), "{}", saida[1]);
        let arquivo = base.join("pasta").join("filme.mp4");
        let bytes = std::fs::read(&arquivo).unwrap();
        assert!(!bytes.is_empty());
        assert_eq!(&bytes[4..8], b"ftyp");
    }

    #[test]
    fn video_salvar_sem_ffmpeg_erro_claro_sem_arquivo() {
        let base = pasta_temporaria("video-sem-ffmpeg");
        let destino = base.join("filme.mp4");
        let filme = FilmeVideo {
            largura: 64,
            altura: 64,
            fps: 10,
            quadros: vec![vec![OpVideo::Fundo(cor_teste("preto"))]],
            atual: Vec::new(),
            total_operacoes: 1,
        };
        let erro = erro_resultado(salvar_mp4_com_ffmpeg(
            "ffmpeg-que-nao-existe-na-um",
            &filme,
            &destino,
            7,
        ));
        assert!(erro.contains("pkg install ffmpeg"), "{}", erro);
        assert!(erro.contains("nenhum arquivo foi salvo"), "{}", erro);
        assert!(!destino.exists());
    }

    #[test]
    fn matematica_seno_cosseno_tangente_pi_e_aliases() {
        let saida = rodar(
            "mostrar (arredondar(pi(), 4))\n\
             mostrar (arredondar(seno(pi() / 2), 6))\n\
             mostrar (arredondar(cosseno(0), 6))\n\
             mostrar (arredondar(tangente(0), 6))\n\
             mostrar (arredondar(seno(0), 6))\n\
             mostrar (arredondar(cosseno(pi()), 6))\n\
             mostrar (arredondar(sin(pi() / 2), 6))\n\
             mostrar (arredondar(cos(0), 6))\n\
             mostrar (arredondar(coseno(0), 6))\n\
             mostrar (arredondar(tan(0), 6))\n\
             mostrar (arredondar(tangente(pi() / 4), 6))",
        );
        assert_eq!(
            saida,
            vec![
                "3.1416", "1", "1", "0", "0", "-1", "1", "1", "1", "0", "1"
            ]
        );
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
