//! Testes de integração: rodam o binário `um` de verdade, igual uma pessoa.

use std::io::Write;
use std::process::{Command, Stdio};

fn um() -> Command {
    Command::new(env!("CARGO_BIN_EXE_um"))
}

fn rodar_com_entrada(args: &[&str], entrada: &str) -> (String, String, bool) {
    let mut filho = um()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("nao consegui abrir o um");
    filho
        .stdin
        .take()
        .unwrap()
        .write_all(entrada.as_bytes())
        .unwrap();
    let saida = filho.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&saida.stdout).to_string(),
        String::from_utf8_lossy(&saida.stderr).to_string(),
        saida.status.success(),
    )
}

#[test]
fn exemplo_fofura_responde_1000() {
    let (saida, _, ok) = rodar_com_entrada(&["rodar", "exemplos/fofura.um"], "");
    assert!(ok);
    assert_eq!(saida.trim(), "1000");
}

#[test]
fn exemplo_conversa_pergunta_e_responde() {
    let (saida, _, ok) = rodar_com_entrada(&["rodar", "exemplos/conversa.um"], "Andrew\nsim\n");
    assert!(ok);
    assert!(saida.contains("Oi, Andrew!"), "{}", saida);
    assert!(saida.contains("Eu sabia!"), "{}", saida);
}

#[test]
fn exemplo_magia_fatorial_120() {
    let (saida, _, ok) = rodar_com_entrada(&["rodar", "exemplos/magia.um"], "");
    assert!(ok);
    assert!(saida.lines().next() == Some("120"), "{}", saida);
}

#[test]
fn verificar_discord_sem_token() {
    // Só confere a escrita: não manda nada e não precisa de token.
    let (saida, _, ok) = rodar_com_entrada(&["verificar", "exemplos/discord.um"], "");
    assert!(ok);
    assert!(saida.contains("Tudo certo!"), "{}", saida);
}

#[test]
fn conversa_interativa_lembra_das_caixinhas() {
    let (saida, _, ok) = rodar_com_entrada(
        &[],
        "a \"brilho\" eh igual a (7)\nmostrar (brilho)\nbrilho + 1\ncaixinhas\nsair\n",
    );
    assert!(ok);
    assert!(saida.contains("7"), "{}", saida);
    assert!(saida.contains("=> 8"), "{}", saida);
    assert!(saida.contains("brilho = 7"), "{}", saida);
}

#[test]
fn erro_mostra_linha_e_dica() {
    let pasta = std::env::temp_dir().join("um-teste-erro");
    std::fs::create_dir_all(&pasta).unwrap();
    let arquivo = pasta.join("errado.um");
    std::fs::write(&arquivo, "a \"x\" eh igual a (1)\nmostrar (nao_existe)\n").unwrap();
    let (_, erro, ok) = rodar_com_entrada(&["rodar", arquivo.to_str().unwrap()], "");
    assert!(!ok);
    assert!(erro.contains("linha 2"), "{}", erro);
    assert!(erro.contains("Dica:"), "{}", erro);
}

#[test]
fn novo_cria_programa_que_roda() {
    let pasta = std::env::temp_dir().join("um-teste-novo");
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    let nome = pasta.join("meu-programa");
    let (_, _, ok) = rodar_com_entrada(&["novo", nome.to_str().unwrap()], "");
    assert!(ok);
    let criado = pasta.join("meu-programa.um");
    assert!(criado.is_file());
    let (saida, _, ok) = rodar_com_entrada(
        &["rodar", criado.to_str().unwrap()],
        "Andrew\n",
    );
    assert!(ok);
    assert!(saida.contains("1000"), "{}", saida);
    assert!(saida.contains("Oi, Andrew!"), "{}", saida);
    // Não apaga programa que já existe
    let (_, _, ok) = rodar_com_entrada(&["novo", nome.to_str().unwrap()], "");
    assert!(!ok);
}

#[test]
fn exemplo_multilingue_da_1000_nas_tres_linguas() {
    let (saida, _, ok) = rodar_com_entrada(&["rodar", "exemplos/multilingue.um"], "");
    assert!(ok);
    let linhas: Vec<&str> = saida.lines().collect();
    assert_eq!(
        linhas,
        vec![
            "1000",
            "1000",
            "1000",
            "brilho em ingles: 7",
            "brillo en espanol: 7"
        ]
    );
}
