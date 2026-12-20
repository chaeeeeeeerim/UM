//! Universal Magical (.um) — núcleo da linguagem.
//!
//! Uma linguagem em português simples, tipo uma conversa com o programa.
//! Zero dependências externas: só a biblioteca padrão do Rust, pra compilar
//! leve em qualquer lugar, inclusive no Termux.
//!
//! Regra sagrada: o exemplo do Andrew tem que funcionar pra sempre:
//!   a "fofura" eh igual a (5)
//!   a "chaerin" existe
//!   adicionar a "fofura" a "chaerin"
//!   mudar "fofura" a "1000"
//!   -- mostrar (fofura) - de (chaerin)   =>  1000

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const VERSAO: &str = "0.2.0";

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
            Valor::Numero(n) => *n != 0.0,
            Valor::Texto(t) => !t.is_empty() && norm(t) != "nao" && norm(t) != "false" && norm(t) != "no",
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

/// Tira acentos e deixa minúsculo, pra reconhecer palavras-chave de qualquer jeito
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
    /// Verdadeiro quando o erro é "o programa acabou no meio" (o REPL usa
    /// isso pra esperar a pessoa terminar de digitar o bloco).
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
        let mut s = format!("Ops! Na linha {}: {}", self.linha, self.mensagem);
        if let Some(d) = &self.dica {
            s.push_str(&format!("\nDica: {}", d));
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
                format!("Ops! Na linha {}: {}", linha, mostrar_valor(v))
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

/// Depois de `--`, só esses comandos são enfeite (setinha). Qualquer outra
/// coisa depois de `--` é comentário — assim `-- O primeiro programa`
/// continua sendo comentário, e `-- mostrar (...)` continua funcionando.
const COMANDOS: &[&str] = &["mostrar", "imprimir", "falar", "show", "print", "say"];

fn lex(fonte: &str) -> Result<Vec<Tok>, ErroUm> {
    let chars: Vec<char> = fonte.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0usize;
    let mut linha = 1usize;
    let mut inicio_linha = true;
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
        // comentário com #
        if c == '#' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        // "--" no começo da linha: se depois vem um comando, é só enfeite
        // (setinha), igual no exemplo do Andrew: `-- mostrar (...)`.
        // Se depois vem texto livre, é comentário.
        if c == '-' && i + 1 < chars.len() && chars[i + 1] == '-' && inicio_linha {
            let resto: String = chars[i + 2..]
                .iter()
                .take_while(|ch| **ch != '\n')
                .collect();
            let primeira = resto
                .trim()
                .split(|ch: char| !ch.is_alphabetic() && ch != '_')
                .next()
                .unwrap_or("");
            if COMANDOS.contains(&norm(primeira).as_str()) {
                i += 2;
                continue;
            } else {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
        }
        inicio_linha = false;
        // texto entre aspas
        if c == '"' || c == '\'' {
            let aspas = c;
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
                    "um texto entre aspas nao foi fechado",
                )
                .com_dica("confere se faltou fechar as aspas: \"assim\""));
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
            toks.push(Tok {
                token: Token::Simbolo(c.to_string()),
                linha,
            });
            i += 1;
            continue;
        }
        return Err(ErroUm::novo(
            linha,
            format!("nao entendi esse simbolo: '{}'", c),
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
    Usar(String),
    DarErro(Expr),
    Parar,
    Continuar,
    Expressao(Expr),
}

// ---------------------------------------------------------------- parser

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    /// Quando verdadeiro, "palavra" entre aspas pode ser o nome de uma
    /// caixinha (se "chata" então..., para cada ... em "lista").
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
            Err(e.com_dica(format!("todo {} termina com fim (end / fin tambem valem)", quem)))
        } else {
            Err(ErroUm::novo(
                self.linha(),
                format!("eu esperava 'fim' pra fechar o {} aqui", quem),
            )
            .com_dica("fim, end e fin valem do mesmo jeito".to_string()))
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
                format!("eu esperava a palavra '{}' aqui", palavras[0]),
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
                format!("o programa acabou no meio, faltou fechar com '{}'", s),
            );
            e.incompleto = true;
            Err(e)
        } else {
            Err(ErroUm::novo(
                self.linha(),
                format!("eu esperava '{}' aqui", s),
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
                "sobrou alguma coisa aqui que eu nao entendi",
            )
            .com_dica("talvez um 'fim' a mais? cada se/magia/enquanto precisa de um fim"));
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
                format!("faltou o 'fim' pra fechar o {}", quem),
            );
            e.incompleto = true;
            return Err(e.com_dica(format!(
                "todo {} termina com a palavra fim numa linha sozinha (end / fin tambem valem)",
                quem
            )));
        }
        Ok(cmds)
    }

    fn comando(&mut self) -> Result<Comando, ErroUm> {
        let linha = self.linha();
        let palavra = self.palavra_atual().unwrap_or_default();
        // Portugues eh a lingua principal; ingles e espanhol sao apelidos
        // (aliases) das mesmas palavras. Nome entre aspas nunca eh traduzido.
        let palavra = match palavra.as_str() {
            "the" | "el" | "la" | "los" | "las" | "create" | "crear" => "a",
            "change" | "cambiar" => "mudar",
            "add" | "anadir" | "agregar" | "put" => "adicionar",
            "show" | "print" | "say" => "mostrar",
            "if" | "si" => "se",
            "while" | "mientras" => "enquanto",
            "repeat" => "repetir",
            "for" => "para",
            "magic" => "magia",
            "return" | "regresar" => "devolver",
            "try" | "intentar" => "tentar",
            "use" => "usar",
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
                            format!("depois de a \"{}\" eu esperava 'existe' ou 'eh igual a'", nome),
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
                if self.eh_alguma(&["the", "el", "la", "a", "o"])
                    && matches!(self.espiar(1).token, Token::Texto(_))
                {
                    self.avancar();
                }
                let nome = self.esperar_nome()?;
                if self.eh_alguma(&["de", "from"]) {
                    // mudar "campo" de "fichinha" para (valor)
                    // change "campo" from "fichinha" to (valor)
                    self.avancar();
                    if self.eh_alguma(&["the", "el", "la", "a", "o"])
                        && matches!(self.espiar(1).token, Token::Texto(_))
                    {
                        self.avancar();
                    }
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
                let ligado = (self.eh_alguma(&artigos)
                    && matches!(self.espiar(1).token, Token::Texto(_))
                    && self.espiar_alguma(2, &["a", "to"]))
                    || (matches!(self.atual().token, Token::Texto(_))
                        && self.espiar_alguma(1, &["a", "to"])
                        && (matches!(self.espiar(2).token, Token::Texto(_))
                            || (self.espiar_alguma(2, &artigos)
                                && matches!(self.espiar(3).token, Token::Texto(_)))));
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
                        &["em", "in", "en", "to", "a"],
                        "pra colocar numa lista: adicionar (valor) em \"lista\"",
                    )?;
                    let lista = self.expressao_com_nomes()?;
                    ComandoTipo::AdicionarNaLista(valor, lista)
                }
            }
            "mostrar" | "imprimir" | "falar" => {
                self.avancar();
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
                let cond = self.expressao_com_nomes()?;
                if self.eh_alguma(&["entao", "then", "entonces"]) {
                    self.avancar();
                }
                let corpo = self.bloco_ate_fim(&["senao"], "se")?;
                ramos.push((cond, corpo));
                let mut senao = None;
                loop {
                    self.pular_linhas();
                    if self.eh_senao() {
                        self.consumir_senao();
                        if self.eh_alguma(&["se", "if", "si"]) {
                            self.avancar();
                            let cond = self.expressao_com_nomes()?;
                            if self.eh_alguma(&["entao", "then", "entonces"]) {
                                self.avancar();
                            }
                            let corpo = self.bloco_ate_fim(&["senao"], "se")?;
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
            "enquanto" => {
                self.avancar();
                let cond = self.expressao_com_nomes()?;
                if self.eh_alguma(&["entao", "then", "entonces", "faca", "do", "hacer"]) {
                    self.avancar();
                }
                let corpo = self.bloco_ate_fim(&[], "enquanto")?;
                self.pular_linhas();
                self.esperar_fim("enquanto")?;
                ComandoTipo::Enquanto(cond, corpo)
            }
            "repetir" => {
                self.avancar();
                let vezes = self.expressao()?;
                if self.eh_alguma(&["vezes", "vez", "times", "veces"]) {
                    self.avancar();
                }
                let corpo = self.bloco_ate_fim(&[], "repetir")?;
                self.pular_linhas();
                self.esperar_fim("repetir")?;
                ComandoTipo::Repetir(vezes, corpo)
            }
            "para" => {
                self.avancar();
                self.esperar_alguma(&["cada", "each"], "assim: para cada \"item\" em \"lista\"")?;
                let item = self.esperar_nome()?;
                self.esperar_alguma(&["em", "in", "en"], "assim: para cada \"item\" em \"lista\"")?;
                let lista = self.expressao_com_nomes()?;
                let corpo = self.bloco_ate_fim(&[], "para cada")?;
                self.pular_linhas();
                self.esperar_fim("para cada")?;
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
                let corpo = self.bloco_ate_fim(&["pegar"], "tentar")?;
                self.pular_linhas();
                if self.eh_pegar() {
                    self.avancar();
                } else if matches!(self.atual().token, Token::Fim) {
                    let mut e = ErroUm::novo(self.linha(), "o programa acabou no meio");
                    e.incompleto = true;
                    return Err(e.com_dica(
                        "assim: tentar ... pegar \"erro\" ... fim".to_string(),
                    ));
                } else {
                    return Err(ErroUm::novo(
                        self.linha(),
                        "eu esperava a palavra 'pegar' aqui",
                    )
                    .com_dica("assim: tentar ... pegar \"erro\" ... fim".to_string()));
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
                let socorro = self.bloco_ate_fim(&[], "tentar")?;
                self.pular_linhas();
                self.esperar_fim("tentar")?;
                ComandoTipo::Tentar(corpo, nome_erro, socorro)
            }
            "usar" => {
                self.avancar();
                let nome = self.esperar_nome()?;
                ComandoTipo::Usar(nome)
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

    /// Valor do `mudar`: mudar "fofura" a "1000" vira o número 1000.
    /// Pra mudar pra um texto, usa parênteses: mudar "nome" para ("oi").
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
        // "nao" sozinho eh o valor falso; "nao alguma-coisa" eh o contrario.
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
                "eu nao entendi essa parte",
            )
            .com_dica("confere a linha: nomes entre aspas, valores entre parenteses")),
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
    bibliotecas_carregadas: HashSet<PathBuf>,
    profundidade: usize,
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
            profundidade: 0,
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
        let comandos = analisar(fonte).map_err(Falha::Erro)?;
        self.executar_bloco(&comandos)?;
        Ok(())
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
                            format!("a caixinha \"{}\" ainda nao existe", nome),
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
                            format!("a caixinha \"{}\" ainda nao existe", campo),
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
                            "so da pra adicionar em lista, e isso eh {}",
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
                            ErroUm::novo(linha, "esse enquanto rodou demais e eu parei ele").com_dica("confere se alguma coisa muda dentro do enquanto, senao ele nunca para")));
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
                    Falha::erro(linha, "repetir precisa de um numero de vezes")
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
                                "para cada funciona com lista, texto ou mapa, nao com {}",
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
            ComandoTipo::Usar(nome) => {
                self.carregar_biblioteca(nome, linha)?;
                Ok(Fluxo::Normal)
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
                        "\"{}\" eh {}, nao eh fichinha nem mapa",
                        nome,
                        outro.tipo()
                    ),
                )),
            },
            None => Err(Falha::Erro(
                ErroUm::novo(linha, format!("a fichinha \"{}\" ainda nao existe", nome))
                    .com_dica(format!("cria ela primeiro: a \"{}\" existe", nome)),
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
                        format!("a caixinha \"{}\" ainda nao existe", nome),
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
                                        "nao tem \"{}\" dentro dessa fichinha",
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
                            Falha::erro(linha, "a posicao na lista precisa ser um numero")
                        })? as i64;
                        let l = l.borrow();
                        // Na UM a primeira posicao eh 1, igual contando nos dedos.
                        if pos < 1 || pos as usize > l.len() {
                            return Err(Falha::Erro(
                                ErroUm::novo(
                                    linha,
                                    format!(
                                        "a lista nao tem a posicao {} (ela tem {} itens)",
                                        pos,
                                        l.len()
                                    ),
                                )
                                .com_dica("a primeira posicao eh 1"),
                            ));
                        }
                        Ok(l[(pos - 1) as usize].clone())
                    }
                    (Valor::Texto(t), _) => {
                        let pos = indice.numero().ok_or_else(|| {
                            Falha::erro(linha, "a posicao no texto precisa ser um numero")
                        })? as i64;
                        let letras: Vec<char> = t.chars().collect();
                        if pos < 1 || pos as usize > letras.len() {
                            return Err(Falha::erro(
                                linha,
                                format!("o texto nao tem a posicao {}", pos),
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
                        format!("nao da pra pegar posicao de {}", alvo.tipo()),
                    )),
                }
            }
            ExprTipo::Unaria(op, dentro) => {
                let valor = self.avaliar(dentro)?;
                match op.as_str() {
                    "-" => match valor.numero() {
                        Some(n) => Ok(Valor::Numero(-n)),
                        None => Err(Falha::erro(linha, "so numero tem sinal de menos")),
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
        // e/ou param cedo, igual conversa: se ja deu pra saber, nem olha o resto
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
                        "<=" => o != std::cmp::Ordering::Greater,
                        _ => o != std::cmp::Ordering::Less,
                    })),
                    None => Err(Falha::erro(
                        linha,
                        format!("nao da pra comparar {} com {}", a.tipo(), b.tipo()),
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
                        "conta so funciona com numero, e aqui tem {} e {}",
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
                        ErroUm::novo(linha, "nao da pra dividir por zero").com_dica("confere o numero depois da barra /")));
                }
                x / y
            }
            "%" => {
                if y == 0.0 {
                    return Err(Falha::erro(linha, "nao da pra tirar resto de zero"));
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
        if args.len() != parametros.len() {
            return Err(Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!(
                        "a magia {} espera {} ingrediente(s) e recebeu {}",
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
                ErroUm::novo(linha, "a magia chamou ela mesma vezes demais").com_dica("confere se ela tem uma hora de parar (um se com devolver)")));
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

    fn carregar_biblioteca(&mut self, nome: &str, linha: usize) -> Resultado<()> {
        let caminho = encontrar_biblioteca(nome, &self.pasta_base).ok_or_else(|| {
            Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!("nao achei a biblioteca \"{}\"", nome),
                )
                .com_dica(format!(
                    "ela precisa ser um arquivo bibliotecas/{}.um do lado do programa ou na pasta de bibliotecas da UM",
                    nome
                )),
            )
        })?;
        let canonico = caminho
            .canonicalize()
            .unwrap_or_else(|_| caminho.clone());
        if self.bibliotecas_carregadas.contains(&canonico) {
            return Ok(());
        }
        self.bibliotecas_carregadas.insert(canonico);
        let fonte = std::fs::read_to_string(&caminho).map_err(|e| {
            Falha::erro(
                linha,
                format!("nao consegui ler a biblioteca \"{}\": {}", nome, e),
            )
        })?;
        let comandos = analisar(&fonte).map_err(Falha::Erro)?;
        let pasta_anterior = self.pasta_base.clone();
        if let Some(pasta) = caminho.parent() {
            self.pasta_base = pasta.to_path_buf();
        }
        let resultado = self.executar_bloco(&comandos);
        self.pasta_base = pasta_anterior;
        resultado?;
        Ok(())
    }
}

/// Onde a UM procura `usar "nome"` (arquivo bibliotecas/<nome>.um), nessa ordem:
/// do lado do programa, uma pasta acima, pasta atual, $UM_LIBS, do lado do
/// executavel, ~/.local/share/um, $PREFIX/share/um (Termux) e ~/.um.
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
        pastas.push(PathBuf::from(&home).join(".um/bibliotecas"));
    }
    pastas
}

pub fn encontrar_biblioteca(nome: &str, pasta_base: &Path) -> Option<PathBuf> {
    let arquivo = if nome.ends_with(".um") {
        nome.to_string()
    } else {
        format!("{}.um", nome)
    };
    // caminho direto, tipo usar "minhas-coisas/ajudante"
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

/// Apelidos (aliases) das utilidades prontas: portugues eh o nome
/// principal; ingles e espanhol chamam a mesma utilidade.
/// Nome de magia criada pela pessoa sempre ganha do apelido.
fn alias_utilidade(chave: &str) -> &str {
    match chave {
        "show" | "print" | "say" | "decir" => "mostrar",
        "ask" | "preguntar" => "perguntar",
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
            format!("{} precisa de mais um ingrediente", nome),
        )),
    }
}

fn arg_numero(args: &[Valor], pos: usize, nome: &str, linha: usize) -> Resultado<f64> {
    match args.get(pos).and_then(|v| v.numero()) {
        Some(n) => Ok(n),
        None => Err(Falha::erro(
            linha,
            format!("{} precisa de um numero no ingrediente {}", nome, pos + 1),
        )),
    }
}

impl Interpretador {
    fn aleatorio(&mut self) -> u64 {
        // xorshift64: simples, leve e suficiente pra sorteio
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
                        format!("{} espera {} ingrediente(s)", nome, quantos),
                    )
                    .com_dica("olha no dicionary.md como usa essa utilidade"),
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
                    Err(e) => Err(Falha::erro(linha, format!("nao consegui ler a resposta: {}", e))),
                }
            }
            "tipo" => {
                falta(1)?;
                Ok(Valor::Texto(args[0].tipo().to_string()))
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
                            format!("tamanho nao funciona com {}", outro.tipo()),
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
                        format!("juntar precisa de uma lista, nao de {}", outro.tipo()),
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
                        format!("inverter nao funciona com {}", outro.tipo()),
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
                        format!("{} precisa de uma lista, nao de {}", nome, outro.tipo()),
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
                        format!("pegar precisa de uma lista, nao de {}", outro.tipo()),
                    )),
                }
            }
            "tirar_ultimo" => {
                falta(1)?;
                match &args[0] {
                    Valor::Lista(l) => Ok(l.borrow_mut().pop().unwrap_or(Valor::Nada)),
                    outro => Err(Falha::erro(
                        linha,
                        format!("tirar_ultimo precisa de uma lista, nao de {}", outro.tipo()),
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
                        format!("ordenar precisa de uma lista, nao de {}", outro.tipo()),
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
                        format!("somar precisa de uma lista, nao de {}", outro.tipo()),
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
                        format!("{} precisa de um mapa ou fichinha, nao de {}", nome, outro.tipo()),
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
                            format!("{} precisa de uma lista, nao de {}", nome, outro.tipo()),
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
                        format!("nao da pra virar {} em numero", mostrar_valor(&args[0])),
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
                        "sortear precisa do menor numero primeiro: sortear(1, 6)",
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
                            return Err(Falha::erro(linha, "a lista esta vazia, nao tem o que escolher"));
                        }
                        let pos = (self.aleatorio() % l.len() as u64) as usize;
                        Ok(l[pos].clone())
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!("escolher precisa de uma lista, nao de {}", outro.tipo()),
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
                        format!("embaralhar precisa de uma lista, nao de {}", outro.tipo()),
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
                                format!("nao consegui ler o arquivo \"{}\": {}", caminho, e),
                            )
                            .com_dica("confere se o arquivo existe com arquivo_existe(\"nome\")"),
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
                            format!("nao consegui escrever \"{}\": {}", caminho, e),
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
                            format!("nao consegui abrir \"{}\": {}", caminho, e),
                        )
                    })?;
                arquivo
                    .write_all(conteudo.as_bytes())
                    .map(|_| Valor::SimNao(true))
                    .map_err(|e| Falha::erro(linha, format!("nao consegui escrever: {}", e)))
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
                            format!("nao consegui apagar \"{}\": {}", caminho, e),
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
                        format!("nao consegui olhar a pasta \"{}\": {}", caminho, e),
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
                    Falha::erro(linha, format!("esse JSON esta estranho: {}", mensagem))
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
                            "colocar_no_mapa precisa de um mapa ou fichinha, nao de {}",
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
                            .retain(|(k, _)| k != &chave_mapa);
                        Ok(args[0].clone())
                    }
                    outro => Err(Falha::erro(
                        linha,
                        format!(
                            "tirar_do_mapa precisa de um mapa ou fichinha, nao de {}",
                            outro.tipo()
                        ),
                    )),
                }
            }
            _ => Err(Falha::Erro(
                ErroUm::novo(
                    linha,
                    format!("nao conheco nenhuma magia nem utilidade chamada \"{}\"", nome),
                )
                .com_dica("confere o nome no dicionary.md, ou cria a sua: magia nome() ... fim"),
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
                ErroUm::novo(linha, "pra usar a internet a UM precisa do curl, e ele nao esta instalado").com_dica("no Termux: pkg install curl  /  no Linux: instala o pacote curl"))
        } else {
            Falha::erro(linha, format!("nao consegui chamar o curl: {}", e))
        }
    })?;
    if let Some(corpo) = corpo {
        if let Some(mut entrada) = filho.stdin.take() {
            let _ = entrada.write_all(corpo.as_bytes());
        }
    }
    let saida = filho
        .wait_with_output()
        .map_err(|e| Falha::erro(linha, format!("a requisicao falhou: {}", e)))?;
    if !saida.status.success() {
        let erro = String::from_utf8_lossy(&saida.stderr).trim().to_string();
        return Err(Falha::erro(
            linha,
            format!("a internet nao respondeu direito: {}", erro),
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
    // Usa o comando `date` do sistema pra pegar a hora local de verdade.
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
    // Algoritmo de Howard Hinnant pra converter dias desde 1970 em data.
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
            "esse valor tem coisa demais dentro dele pra virar JSON (talvez uma fichinha dentro dela mesma)",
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
                if *pos >= chars.len() || chars[*pos] != ':' {
                    return Err("faltou o : depois da chave".to_string());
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
                    return Err("um texto do JSON nao foi fechado".to_string());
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
                return Err(format!("nao entendi esse pedaco: '{}'", chars[*pos]));
            }
            let numero: String = chars[inicio..*pos].iter().collect();
            numero
                .parse::<f64>()
                .map(Valor::Numero)
                .map_err(|_| format!("numero estranho no JSON: {}", numero))
        }
    }
}

// ---------------------------------------------------------------- CLI

const AJUDA: &str = "\
Universal Magical (.um) — uma linguagem simples e poderosa,
tipo uma conversa com o programa. 🩷

Como usar:
  um                      conversa com a UM (terminal interativo)
  um rodar programa.um    roda um programa
  um programa.um          roda um programa (jeito curto)
  um verificar prog.um    so confere se esta tudo escrito certo, sem rodar
  um novo nome            cria um programinha novo chamado nome.um
  um --ajuda              mostra essa ajuda
  um --versao             mostra a versao

Primeiro programa:
  a \"fofura\" eh igual a (5)
  a \"chaerin\" existe
  adicionar a \"fofura\" a \"chaerin\"
  mudar \"fofura\" a \"1000\"
  -- mostrar (fofura) - de (chaerin)

Isso responde: 1000

A UM tambem entende ingles e espanhol (portugues eh a lingua principal):
  the \"chaerin\" is equal a (5)
  la \"chaerin\" es igual a (5)

Pra aprender tudo, le o dicionary.md — ele explica cada palavra
da linguagem do jeito mais simples possivel.";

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
            println!("Universal Magical (um) versao {}", VERSAO);
            0
        }
        "rodar" | "run" | "ejecutar" | "correr" => {
            if args.len() < 2 {
                eprintln!("Ops! Faltou o nome do programa: um rodar programa.um");
                return 1;
            }
            rodar_arquivo(&args[1], &args[2..])
        }
        "verificar" | "check" | "comprobar" => {
            if args.len() < 2 {
                eprintln!("Ops! Faltou o nome do programa: um verificar programa.um");
                return 1;
            }
            verificar_arquivo(&args[1])
        }
        "novo" | "new" | "nuevo" => {
            if args.len() < 2 {
                eprintln!("Ops! Faltou o nome: um novo meu-programa");
                return 1;
            }
            novo_programa(&args[1])
        }
        arquivo if arquivo.ends_with(".um") => rodar_arquivo(arquivo, &args[1..]),
        outro => {
            eprintln!(
                "Ops! Nao conheco o comando \"{}\".\nDica: um --ajuda mostra tudo que eu sei fazer",
                outro
            );
            1
        }
    }
}

fn ler_programa(caminho: &str) -> Result<String, i32> {
    std::fs::read_to_string(caminho).map_err(|e| {
        eprintln!(
            "Ops! Nao consegui abrir \"{}\": {}\nDica: confere se o arquivo existe e se o nome termina com .um",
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

fn verificar_arquivo(caminho: &str) -> i32 {
    let fonte = match ler_programa(caminho) {
        Ok(f) => f,
        Err(c) => return c,
    };
    let pasta = Path::new(caminho)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let mut visitadas = HashSet::new();
    match verificar_fonte(&fonte, &pasta, &mut visitadas) {
        Ok(()) => {
            println!("Tudo certo! {} esta escrito direitinho. ✦", caminho);
            0
        }
        Err(mensagem) => {
            eprintln!("{}", mensagem);
            1
        }
    }
}

/// Confere a sintaxe do programa e das bibliotecas que ele usa, sem rodar nada.
fn verificar_fonte(
    fonte: &str,
    pasta_base: &Path,
    visitadas: &mut HashSet<PathBuf>,
) -> Result<(), String> {
    let comandos = analisar(fonte).map_err(|e| e.texto())?;
    let mut bibliotecas = Vec::new();
    coletar_usar(&comandos, &mut bibliotecas);
    for nome in bibliotecas {
        let caminho = encontrar_biblioteca(&nome, pasta_base).ok_or_else(|| {
            format!(
                "Ops! Nao achei a biblioteca \"{}\" (bibliotecas/{}.um)",
                nome, nome
            )
        })?;
        let canonico = caminho.canonicalize().unwrap_or_else(|_| caminho.clone());
        if !visitadas.insert(canonico) {
            continue;
        }
        let fonte_lib = std::fs::read_to_string(&caminho)
            .map_err(|e| format!("Ops! Nao consegui ler a biblioteca \"{}\": {}", nome, e))?;
        let pasta_lib = caminho
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| pasta_base.to_path_buf());
        verificar_fonte(&fonte_lib, &pasta_lib, visitadas)?;
    }
    Ok(())
}

fn coletar_usar(comandos: &[Comando], saida: &mut Vec<String>) {
    for comando in comandos {
        match &comando.tipo {
            ComandoTipo::Usar(nome) => saida.push(nome.clone()),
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

fn novo_programa(nome: &str) -> i32 {
    let arquivo = if nome.ends_with(".um") {
        nome.to_string()
    } else {
        format!("{}.um", nome)
    };
    if Path::new(&arquivo).exists() {
        eprintln!(
            "Ops! Ja existe um arquivo chamado \"{}\", nao vou apagar ele.",
            arquivo
        );
        return 1;
    }
    let conteudo = "\
-- Meu primeiro programa em Universal Magical (.um) 🩷
-- Roda ele assim: um rodar NOME.um

a \"fofura\" eh igual a (5)
a \"chaerin\" existe
adicionar a \"fofura\" a \"chaerin\"
mudar \"fofura\" a \"1000\"
-- mostrar (fofura) - de (chaerin)

-- Agora conversa com o programa:
a \"nome\" eh igual a (perguntar(\"Qual eh o seu nome?\"))
mostrar (\"Oi, \" + nome + \"! Que bom te ver aqui.\")
"
    .replace("NOME.um", &arquivo);
    match std::fs::write(&arquivo, conteudo) {
        Ok(()) => {
            println!(
                "Criei o {} pra voce. ✦\nRoda ele assim: um rodar {}",
                arquivo, arquivo
            );
            0
        }
        Err(e) => {
            eprintln!("Ops! Nao consegui criar \"{}\": {}", arquivo, e);
            1
        }
    }
}

/// Terminal interativo: conversa com a UM, ela lembra das caixinhas.
fn conversa() -> i32 {
    println!("Universal Magical (.um) versao {} 🩷", VERSAO);
    println!("Conversa comigo: escreve um comando e aperta Enter.");
    println!("Escreve ajuda pra ver exemplos, caixinhas pra ver suas caixinhas, sair pra ir embora. (help / boxes / exit e ayuda / cajitas / salir tambem valem)");
    let mut interpretador = Interpretador::novo();
    let entrada = std::io::stdin();
    let mut linhas = entrada.lock().lines();
    let mut acumulado = String::new();
    loop {
        if acumulado.is_empty() {
            print!("✦ ");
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
                    println!("Tchau! Ate a proxima conversa. 🩷");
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
                        println!("(nenhuma caixinha ainda)");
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
        match analisar(&acumulado) {
            Ok(comandos) => {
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
             mostrar (contem(\"universal magical\", \"magical\"))\n\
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
            vec!["peguei: deu ruim", "nao da pra dividir por zero"]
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
        assert!(texto.contains("Dica:"), "{}", texto);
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
        // Caixinha chamada "the", "show" e "si": o nome fica do jeitinho.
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

}
