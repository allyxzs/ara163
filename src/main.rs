//! ARA 163 — Organização Pessoal (CLI + servidor local 127.0.0.1:1630).

use ara163::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 163 Organização Pessoal — tarefas, arquivos e tempo sob controle.

Uso: ara163 <comando> [opções]

Comandos:
  demo                          demonstração offline (dados fictícios fixos)
  organizar ARQUIVO.json        classifica a caixa de entrada {referencia, itens:[...]}
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             interface web em 127.0.0.1:1630
  --version / --help

Método: fazer agora (≤2 min), agenda, próxima ação, aguardando, projeto,
referência, algum dia ou lixo. Nada sai da máquina.
";

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn atender(mut fluxo: TcpStream) {
    let mut dados = Vec::new();
    let mut buf = [0u8; 4096];
    let mut cabecalho_fim = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match fluxo.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                dados.extend_from_slice(&buf[..n]);
                if cabecalho_fim.is_none() {
                    if let Some(pos) = dados.windows(4).position(|j| j == b"\r\n\r\n") {
                        cabecalho_fim = Some(pos + 4);
                        let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                        for linha in cab.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(fim) = cabecalho_fim {
                    if dados.len() >= fim + tamanho_corpo {
                        break;
                    }
                }
                if dados.len() > 1_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("GET");
    let caminho = linha.next().unwrap_or("/");
    let caminho = caminho.split('?').next().unwrap_or("/");
    let (status, tipo, resposta) = web::responder(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        _ => "Not Found",
    };
    let saida = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resposta}",
        resposta.len()
    );
    let _ = fluxo.write_all(saida.as_bytes());
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui ouvir em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 163 Organização Pessoal em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara163 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::quadro_json(&nucleo::demo()));
            Ok(())
        }
        "organizar" => {
            let caminho = args.get(1).ok_or("informe o arquivo JSON da caixa de entrada")?;
            let conteudo = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))?;
            let valor = json::analisar(&conteudo)?;
            let (itens, referencia) = nucleo::itens_de_json(&valor)?;
            println!(
                "{}",
                nucleo::quadro_json(&nucleo::organizar(&itens, &referencia))
            );
            Ok(())
        }
        "grafico" => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta = opcao(args, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(nucleo::PORTA);
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
