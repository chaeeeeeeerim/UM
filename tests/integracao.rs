//! Testes de integração do executável `um`.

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
.expect("não foi possível executar o um");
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
    // Verifica somente a sintaxe, sem enviar mensagens e sem requerer token.
    let (saida, _, ok) = rodar_com_entrada(&["verificar", "exemplos/discord.um"], "");
    assert!(ok);
    assert!(saida.contains("Verificação concluída:"), "{}", saida);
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
fn conversa_interativa_linha_completa_do_andrew() {
    // A linha exata colada por Andrew no terminal: imprime 1000 sem
    // erro, e o mostrar seguinte, na mesma sessão, dá 1000 de novo.
    let (saida, erro, ok) = rodar_com_entrada(
        &[],
        "a \"fofura\" eh igual a (5) a \"chaerin\" existe adicionar a \"fofura\" a \"chaerin\" mudar \"fofura\" a \"1000\" -- mostrar (fofura) - de (chaerin)\nmostrar (fofura)\nsair\n",
    );
    assert!(ok, "{}", erro);
    assert_eq!(saida.matches("1000").count(), 2, "{}", saida);
    assert!(!saida.contains("Erro"), "{}", saida);
}

#[test]
fn erro_mostra_linha_e_orientacao() {
    let pasta = std::env::temp_dir().join("um-teste-erro");
    std::fs::create_dir_all(&pasta).unwrap();
    let arquivo = pasta.join("errado.um");
    std::fs::write(&arquivo, "a \"x\" eh igual a (1)\nmostrar (nao_existe)\n").unwrap();
    let (_, erro, ok) = rodar_com_entrada(&["rodar", arquivo.to_str().unwrap()], "");
    assert!(!ok);
    assert!(erro.contains("linha 2"), "{}", erro);
    assert!(erro.contains("Orientação:"), "{}", erro);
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
    // Não substitui programa já existente.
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

// ---- importadores, extensao estilo e extensao servidor (v0.4.0) ----

use std::io::{BufRead, BufReader, Read};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

fn pasta_temporaria(nome: &str) -> PathBuf {
    let pasta = std::env::temp_dir().join(format!("um-integracao-{}-{}", nome, std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    pasta
}

/// Sobe um programa servidor, le a URL anunciada e devolve (filho, porta).
fn subir_servidor(pasta: &PathBuf, programa: &str) -> (std::process::Child, u16) {
    let arquivo = pasta.join("servidor.um");
    std::fs::write(&arquivo, programa).unwrap();
    let mut filho = um()
        .args(["rodar", arquivo.to_str().unwrap()])
        .current_dir(pasta)
        .env("UM_HOME", pasta.join("home"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("não foi possível executar o um");
    let stdout = filho.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut leitor = BufReader::new(stdout);
        let mut linha = String::new();
        let _ = leitor.read_line(&mut linha);
        let _ = tx.send(linha);
        // Drena o restante para o processo nao bloquear na escrita.
        let mut resto = String::new();
        let _ = leitor.read_to_string(&mut resto);
    });
    let anuncio = rx
        .recv_timeout(Duration::from_secs(15))
        .expect("o servidor não anunciou a URL");
    let porta: u16 = anuncio
        .split("http://localhost:")
        .nth(1)
        .and_then(|resto| resto.split('/').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("URL não reconhecida no anúncio: {}", anuncio));
    (filho, porta)
}

fn requisitar(porta: u16, caminho: &str) -> (u32, String) {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).expect("ligar no servidor local");
    fluxo
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    write!(
        fluxo,
        "GET {} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        caminho
    )
    .unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    let status: u32 = resposta
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    let corpo = resposta
        .split_once("\r\n\r\n")
        .map(|(_, c)| c.to_string())
        .unwrap_or_default();
    (status, corpo)
}

#[test]
fn importar_discord_com_binario_solto_sem_pasta_bibliotecas() {
    // Pasta vazia, sem bibliotecas/: a oficial embutida instala e reconhece.
    let pasta = pasta_temporaria("solto");
    let programa = pasta.join("prog.um");
    std::fs::write(
        &programa,
        "importar \"discord\"\nimportar \"discord\"\nmostrar (\"discord reconhecido\")\n",
    )
    .unwrap();
    let saida = um()
        .args(["rodar", programa.to_str().unwrap()])
        .current_dir(&pasta)
        .env("UM_HOME", pasta.join("home"))
        .output()
        .unwrap();
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&saida.stdout).trim(),
        "discord reconhecido"
    );
    let instalada = pasta.join("home/bibliotecas/discord.um");
    assert!(instalada.is_file(), "a biblioteca oficial deveria ter sido instalada");
    assert!(std::fs::read_to_string(&instalada)
        .unwrap()
        .contains("magia discord_enviar"));
}

#[test]
fn cli_importar_e_bibliotecas() {
    let pasta = pasta_temporaria("cli-importar");
    for (args, esperado) in [
        (vec!["importar", "discord"], "instalada e reconhecida"),
        (vec!["importar", "+", "estilo"], "importar + \"estilo\""),
        (vec!["import", "+", "style"], "estilo"),
        (vec!["bibliotecas"], "servidor"),
        (vec!["libraries"], "discord"),
    ] {
        let saida = um()
            .args(&args)
            .current_dir(&pasta)
            .env("UM_HOME", pasta.join("home"))
            .output()
            .unwrap();
        assert!(
            saida.status.success(),
            "{:?}: {}",
            args,
            String::from_utf8_lossy(&saida.stderr)
        );
        assert!(
            String::from_utf8_lossy(&saida.stdout).contains(esperado),
            "{:?}",
            args
        );
    }
}

#[test]
fn exemplo_pagina_estilo_gera_um_unico_html() {
    let pasta = pasta_temporaria("pagina-estilo");
    let fonte = std::fs::read_to_string("exemplos/pagina-estilo.um").unwrap();
    let programa = pasta.join("pagina-estilo.um");
    std::fs::write(&programa, fonte).unwrap();
    let saida = um()
        .args(["rodar", programa.to_str().unwrap()])
        .current_dir(&pasta)
        .env("UM_HOME", pasta.join("home"))
        .output()
        .unwrap();
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(String::from_utf8_lossy(&saida.stdout).contains("minha-pagina.html"));
    let html = std::fs::read_to_string(pasta.join("minha-pagina.html")).unwrap();
    assert!(html.contains("<title>Minha página</title>"), "{}", html);
    assert!(html.contains("<style>"), "{}", html);
    assert!(html.contains("background-color: #ffd6e0"), "{}", html);
    assert!(html.contains("src=\"foto.png\""), "{}", html);
    assert!(html.contains("Dentro da caixa"), "{}", html);
}

#[test]
fn verificar_exemplos_novos_sem_token_nem_rede() {
    for exemplo in [
        "exemplos/pagina-estilo.um",
        "exemplos/servidor-local.um",
        "exemplos/discord.um",
    ] {
        let (saida, _, ok) = rodar_com_entrada(&["verificar", exemplo], "");
        assert!(ok, "{}", exemplo);
        assert!(saida.contains("Verificação concluída:"), "{}", saida);
    }
    // Importar de URL e extensao oficial tambem verificam sem rede/token.
    let pasta = pasta_temporaria("verificar-url");
    let programa = pasta.join("prog.um");
    std::fs::write(
        &programa,
        "importar \"https://exemplo.com/minha-lib.um\"\nimportar + \"estilo\"\nimportar + \"servidor\"\nmostrar (\"oi\")\n",
    )
    .unwrap();
    let saida = um()
        .args(["verificar", programa.to_str().unwrap()])
        .current_dir(&pasta)
        .env("UM_HOME", pasta.join("home"))
        .output()
        .unwrap();
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
}

#[test]
fn servidor_local_responde_rotas_e_desliga_sozinho() {
    let pasta = pasta_temporaria("servidor-rotas");
    let (mut filho, porta) = subir_servidor(
        &pasta,
        "importar + \"servidor\"\n\
         servidor_ligar(0, {\"/\": \"Oi do localhost!\", \"/sobre\": \"<h1>Sobre</h1>\"}, 3)\n",
    );
    let (status, corpo) = requisitar(porta, "/");
    assert_eq!(status, 200);
    assert_eq!(corpo, "Oi do localhost!");
    let (status, corpo) = requisitar(porta, "/sobre");
    assert_eq!(status, 200);
    assert!(corpo.contains("<h1>Sobre</h1>"), "{}", corpo);
    let (status, corpo) = requisitar(porta, "/nada");
    assert_eq!(status, 404);
    assert!(corpo.contains("rota não encontrada"), "{}", corpo);
    // Depois das 3 visitas o processo termina sozinho.
    let saida = filho.wait().unwrap();
    assert!(saida.success());
}

#[test]
fn servidor_pagina_do_estilo_no_localhost() {
    let pasta = pasta_temporaria("servidor-pagina");
    let (mut filho, porta) = subir_servidor(
        &pasta,
        "importar + \"estilo\"\n\
         importar + \"servidor\"\n\
         a \"pagina\" eh igual a (pagina_nova(\"Oi do localhost!\"))\n\
         pagina_cor(pagina, \"fundo\", \"rosa_claro\")\n\
         pagina_adicionar(pagina, elemento(\"titulo\", \"Oi do localhost!\"))\n\
         servidor_pagina(0, pagina, 1)\n",
    );
    let (status, corpo) = requisitar(porta, "/");
    assert_eq!(status, 200);
    assert!(corpo.contains("<title>Oi do localhost!</title>"), "{}", corpo);
    assert!(corpo.contains("background-color: #ffd6e0"), "{}", corpo);
    assert!(filho.wait().unwrap().success());
}

#[test]
fn servidor_arquivos_serve_index_e_recusa_fora_da_pasta() {
    let pasta = pasta_temporaria("servidor-arquivos");
    let site = pasta.join("site");
    std::fs::create_dir_all(&site).unwrap();
    std::fs::write(site.join("index.html"), "<h1>Meu site</h1>").unwrap();
    std::fs::write(pasta.join("segredo.txt"), "segredo").unwrap();
    let (mut filho, porta) = subir_servidor(
        &pasta,
        "importar + \"servidor\"\nservidor_arquivos(0, \"site\", 2)\n",
    );
    let (status, corpo) = requisitar(porta, "/");
    assert_eq!(status, 200);
    assert!(corpo.contains("Meu site"), "{}", corpo);
    let (status, corpo) = requisitar(porta, "/../segredo.txt");
    assert!(status == 403 || status == 404, "status {}", status);
    assert!(!corpo.contains("segredo"), "{}", corpo);
    assert!(filho.wait().unwrap().success());
}

#[test]
fn servidor_buscar_e_localhost_buscar() {
    // Um programa liga o servidor; outro busca nele com a propria UM.
    let pasta = pasta_temporaria("servidor-buscar");
    let (mut filho, porta) = subir_servidor(
        &pasta,
        "importar + \"servidor\"\nservidor_ligar(0, \"resposta do localhost\", 1)\n",
    );
    let programa = pasta.join("cliente.um");
    std::fs::write(
        &programa,
        format!(
            "importar + \"servidor\"\n\
             a \"resposta\" eh igual a (localhost_buscar({}, \"/\"))\n\
             mostrar ((status) - de (resposta))\n\
             mostrar ((corpo) - de (resposta))\n",
            porta
        ),
    )
    .unwrap();
    let saida = um()
        .args(["rodar", programa.to_str().unwrap()])
        .current_dir(&pasta)
        .env("UM_HOME", pasta.join("home"))
        .output()
        .unwrap();
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&saida.stdout),
        "200\nresposta do localhost\n"
    );
    assert!(filho.wait().unwrap().success());
}

#[test]
fn exemplo_conversa_natural_responde() {
    let (saida, _, ok) =
        rodar_com_entrada(&["rodar", "exemplos/conversa-natural.um"], "Andrew\n");
    assert!(ok, "{}", saida);
    assert!(saida.contains("7\nbrilhou\noi\noi\noi"), "{}", saida);
    assert!(saida.contains("Oi, Andrew"), "{}", saida);
    assert!(saida.contains("43"), "{}", saida);
}

#[test]
fn exemplos_unispeak_frances_e_alemao_dao_1000() {
    for exemplo in [
        "exemplos/unispeak-frances.um",
        "exemplos/unispeak-alemao.um",
    ] {
        let (saida, erro, ok) = rodar_com_entrada(&["rodar", exemplo], "");
        assert!(ok, "{}: {}", exemplo, erro);
        assert_eq!(saida.lines().next(), Some("1000"), "{}", saida);
        let (saida, _, ok) = rodar_com_entrada(&["verificar", exemplo], "");
        assert!(ok);
        assert!(saida.contains("Verificação concluída:"), "{}", saida);
    }
}

#[test]
fn cli_unispeak_traduz_sem_executar() {
    let (saida, erro, ok) =
        rodar_com_entrada(&["unispeak", "exemplos/unispeak-frances.um"], "");
    assert!(ok, "{}", erro);
    assert!(saida.contains("importar + \"unispeak\""), "{}", saida);
    assert!(
        saida.contains("cria uma caixinha chamada \"fofura\" com o valor 5"),
        "{}",
        saida
    );
    assert!(saida.contains("mostrar (fofura) - de (chaerin)"), "{}", saida);
    // Traduzir nao executa: a saida 1000 do programa nao aparece sozinha.
    assert!(!saida.lines().any(|linha| linha == "1000"), "{}", saida);
    let (saida, _, ok) =
        rodar_com_entrada(&["unispeak", "exemplos/unispeak-alemao.um"], "");
    assert!(ok);
    assert!(saida.contains("cria um caixinha chamada \"fofura\""), "{}", saida);
}


// ---- extensao multiUM (v0.6.0) ----

#[test]
fn exemplo_multi_um_responde_o_documentado() {
    let (saida, erro, ok) = rodar_com_entrada(&["rodar", "exemplos/multi-um.um"], "");
    assert!(ok, "{}", erro);
    assert_eq!(
        saida,
        "7\nOi! Que bom te ver.\noi\ntchau\nmadoka\n7\nbrilhou\n8\nDe nada!\n0.7.0\n"
    );
    let (saida, _, ok) = rodar_com_entrada(&["verificar", "exemplos/multi-um.um"], "");
    assert!(ok);
    assert!(saida.contains("Verificação concluída:"), "{}", saida);
}

#[test]
fn cli_multi_um_normaliza_sem_executar_em_qualquer_caixa() {
    for comando in ["multiUM", "multiUm", "MULTIUM"] {
        let (saida, erro, ok) =
            rodar_com_entrada(&[comando, "exemplos/multi-um.um"], "");
        assert!(ok, "{}: {}", comando, erro);
        assert!(saida.contains("importar + \"multiUM\""), "{}", saida);
        assert!(
            saida.contains("a \"chae\" eh igual a (7)"),
            "{}",
            saida
        );
        assert!(saida.contains("mostrar (chae + 1)"), "{}", saida);
        // Normalizar nao executa: nenhuma linha e somente a saida 7.
        assert!(!saida.lines().any(|linha| linha == "7"), "{}", saida);
    }
    // Importar e listar a extensao pela interface de linha de comando.
    let pasta = pasta_temporaria("cli-multi-um");
    for (args, esperado) in [
        (vec!["importar", "+", "multiUM"], "importar + \"multiUM\""),
        (vec!["import", "+", "multiUm"], "multiUM"),
        (vec!["bibliotecas"], "multiUM"),
        (vec!["--versao"], "0.7.0"),
    ] {
        let saida = um()
            .args(&args)
            .current_dir(&pasta)
            .env("UM_HOME", pasta.join("home"))
            .output()
            .unwrap();
        assert!(
            saida.status.success(),
            "{:?}: {}",
            args,
            String::from_utf8_lossy(&saida.stderr)
        );
        assert!(
            String::from_utf8_lossy(&saida.stdout).contains(esperado),
            "{:?}",
            args
        );
    }
}

#[test]
fn multi_um_sem_importar_erro_ensina_e_nao_executa() {
    let pasta = pasta_temporaria("multi-um-sem-importar");
    let programa = pasta.join("truque.um");
    std::fs::write(
        &programa,
        "mostrar \"antes\"\n\"chae\" eh (7)\nmostrar (chae)\n",
    )
    .unwrap();
    let saida = um()
        .args(["rodar", programa.to_str().unwrap()])
        .current_dir(&pasta)
        .env("UM_HOME", pasta.join("home"))
        .output()
        .unwrap();
    assert!(!saida.status.success());
    assert_eq!(String::from_utf8_lossy(&saida.stdout), "");
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(erro.contains("multiUM"), "{}", erro);
    assert!(erro.contains("importar + \"multiUM\""), "{}", erro);
}

#[test]
fn conversa_interativa_multi_um_persiste_na_sessao() {
    // Sem importar, o truque ensina; depois de importar, o truque exato
    // de Andrew e a expressao solta funcionam na mesma sessao.
    let (saida, erro, ok) = rodar_com_entrada(
        &[],
        "\"chae\" eh (7)\nimportar + multiUM\n\"chae\" eh (7)\nmostrar (chae)\nchae + 1\noie\nsair\n",
    );
    assert!(ok, "{}", erro);
    assert!(saida.contains("importar + \"multiUM\""), "{}", saida);
    assert!(saida.contains("> 7\n"), "{}", saida);
    assert!(saida.contains("> 8\n"), "{}", saida);
    assert!(saida.contains("Oi! Que bom te ver."), "{}", saida);
}


// ---- extensao video (v0.7.0) ----

#[test]
fn video_sem_importar_erro_ensina_e_com_importar_salva_mp4() {
    let pasta = pasta_temporaria("video");
    // Sem importar, a magia da extensao da erro ensinando a importar.
    let sem_importar = pasta.join("sem-importar.um");
    std::fs::write(&sem_importar, "mostrar (video_novo(64, 64, 10))\n").unwrap();
    let saida = um()
        .args(["rodar", sem_importar.to_str().unwrap()])
        .current_dir(&pasta)
        .env("UM_HOME", pasta.join("home"))
        .output()
        .unwrap();
    assert!(!saida.status.success());
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(erro.contains("importar + \"video\""), "{}", erro);

    // Com importar (sem aspas), desenha e conta os quadros; salvar em
    // MP4 de verdade somente quando o ffmpeg esta presente.
    let programa = pasta.join("filme.um");
    std::fs::write(
        &programa,
        "importar + video\n\
         a \"filme\" eh igual a (video_novo(64, 64, 10))\n\
         a \"quadro\" eh igual a (0)\n\
         enquanto (quadro menor que 5)\n\
           video_fundo(filme, \"#04040f\")\n\
           video_circulo(filme, 10 + quadro * 10, 32, 8, \"rosa\")\n\
           video_anel(filme, 32, 32, 20, \"#ffffff80\", 2)\n\
           video_linha(filme, 0, 63, 63, 0, \"amarelo\")\n\
           video_retangulo(filme, 4, 4, 10, 8, \"verde\")\n\
           video_ponto(filme, 32, 32, \"branco\", 4)\n\
           video_quadro(filme)\n\
           mudar \"quadro\" para (quadro + 1)\n\
         fim\n\
         mostrar (video_quadros(filme))\n\
         mostrar (video_salvar(filme, \"filme.mp4\"))\n",
    )
    .unwrap();
    // verificar reconhece a extensao oficial sem executar.
    let (saida, erro, ok) =
        rodar_com_entrada(&["verificar", programa.to_str().unwrap()], "");
    assert!(ok, "{}", erro);
    assert!(saida.contains("Verificação concluída:"), "{}", saida);

    if Command::new("ffmpeg").arg("-version").output().is_err() {
        // Sem ffmpeg, o programa deve falhar com o erro que ensina a
        // instalar, sem deixar arquivo vazio.
        let saida = um()
            .args(["rodar", programa.to_str().unwrap()])
            .current_dir(&pasta)
            .env("UM_HOME", pasta.join("home"))
            .output()
            .unwrap();
        assert!(!saida.status.success());
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(erro.contains("pkg install ffmpeg"), "{}", erro);
        assert!(!pasta.join("filme.mp4").exists());
        return;
    }
    let saida = um()
        .args(["rodar", programa.to_str().unwrap()])
        .current_dir(&pasta)
        .env("UM_HOME", pasta.join("home"))
        .output()
        .unwrap();
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let texto = String::from_utf8_lossy(&saida.stdout);
    assert!(texto.lines().next() == Some("5"), "{}", texto);
    assert!(texto.contains("filme.mp4"), "{}", texto);
    let bytes = std::fs::read(pasta.join("filme.mp4")).unwrap();
    assert!(!bytes.is_empty());
    assert_eq!(&bytes[4..8], b"ftyp");
    // Quando o ffprobe esta presente, ele confirma o H.264 e os quadros.
    if let Ok(probe) = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_name,width,height,nb_frames",
            "-of",
            "default=noprint_wrappers=1",
        ])
        .arg(pasta.join("filme.mp4"))
        .output()
    {
        if probe.status.success() {
            let info = String::from_utf8_lossy(&probe.stdout);
            assert!(info.contains("codec_name=h264"), "{}", info);
            assert!(info.contains("width=64"), "{}", info);
            assert!(info.contains("height=64"), "{}", info);
            assert!(info.contains("nb_frames=5"), "{}", info);
        }
    }
}

#[test]
fn cli_lista_e_confirma_extensao_video() {
    let pasta = pasta_temporaria("cli-video");
    for (args, esperado) in [
        (vec!["importar", "+", "video"], "importar + \"video\""),
        (vec!["import", "+", "video"], "video"),
        (vec!["bibliotecas"], "video"),
        (vec!["--ajuda"], "video"),
    ] {
        let saida = um()
            .args(&args)
            .current_dir(&pasta)
            .env("UM_HOME", pasta.join("home"))
            .output()
            .unwrap();
        assert!(
            saida.status.success(),
            "{:?}: {}",
            args,
            String::from_utf8_lossy(&saida.stderr)
        );
        assert!(
            String::from_utf8_lossy(&saida.stdout).contains(esperado),
            "{:?}",
            args
        );
    }
}

#[test]
fn manifesto_univerdroid_e_catalogo_presentes() {
    let manifesto = std::fs::read_to_string("univerdroid.json").unwrap();
    assert!(manifesto.contains("\"versao_um\": \"0.7.0\""), "{}", manifesto);
    assert!(manifesto.contains("\"nucleo_minimo\": \"0.7.0\""));
    assert!(manifesto.contains(
        "https://github.com/chaeeeeeeerim/UM/releases/download/v0.7.0/Univerdroid.apk"
    ));
    assert!(manifesto.contains(
        "https://raw.githubusercontent.com/chaeeeeeeerim/UM/main/dicionary.md"
    ));
    assert!(manifesto.contains("\"unispeak\""));
    assert!(manifesto.contains("\"multiUM\""), "{}", manifesto);
    assert!(manifesto.contains("\"video\""), "{}", manifesto);
    assert!(manifesto.contains("frases_conversa"));
    let catalogo = std::fs::read_to_string("catalogo.json").unwrap();
    for nome in ["discord", "telegram", "banco"] {
        assert!(catalogo.contains(nome), "{}", catalogo);
        assert!(manifesto.contains(nome), "{}", manifesto);
    }
    let mapa = std::fs::read_to_string("unispeak.json").unwrap();
    for lingua in ["frances", "alemao", "italiano", "holandes"] {
        assert!(mapa.contains(lingua), "{}", lingua);
    }
}
