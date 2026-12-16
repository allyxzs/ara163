//! Núcleo do ARA 163 — Organização Pessoal.
//!
//! Método simples de esvaziar a caixa de entrada (inspirado no GTD, sem
//! jargão): cada item capturado ganha UM destino — fazer agora (≤2 min),
//! agenda (tem data), aguardando alguém, projeto (vários passos),
//! próxima ação, referência (arquivar), algum dia ou lixo. Também sugere
//! nome de arquivo padronizado (data + slug) para o que for referência.

use crate::json::{self, Valor};
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 1630;
pub const DESTINOS: [&str; 8] = [
    "fazer_agora",
    "agenda",
    "proxima_acao",
    "aguardando",
    "projeto",
    "referencia",
    "algum_dia",
    "lixo",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub titulo: String,
    pub minutos: Option<u32>,
    pub prazo: Option<String>,
    pub aguardando: bool,
    pub projeto: bool,
    pub referencia: bool,
    pub algum_dia: bool,
    pub descartar: bool,
}

impl Item {
    pub fn novo(titulo: &str) -> Self {
        Item {
            titulo: titulo.to_string(),
            minutos: None,
            prazo: None,
            aguardando: false,
            projeto: false,
            referencia: false,
            algum_dia: false,
            descartar: false,
        }
    }
}

pub fn classificar(item: &Item) -> &'static str {
    if item.descartar {
        "lixo"
    } else if item.referencia {
        "referencia"
    } else if item.aguardando {
        "aguardando"
    } else if item.projeto {
        "projeto"
    } else if item.minutos.map(|m| m <= 2).unwrap_or(false) {
        "fazer_agora"
    } else if item.prazo.is_some() {
        "agenda"
    } else if item.algum_dia {
        "algum_dia"
    } else {
        "proxima_acao"
    }
}

/// Slug sem acentos para nome de arquivo: "Reunião c/ Ana!" → "reuniao-c-ana".
pub fn slug(titulo: &str) -> String {
    let mut out = String::new();
    let mut ultimo_hifen = true;
    for c in titulo.chars() {
        let base = match c.to_lowercase().next().unwrap_or(c) {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'û' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outro => outro,
        };
        if base.is_ascii_alphanumeric() {
            out.push(base);
            ultimo_hifen = false;
        } else if !ultimo_hifen {
            out.push('-');
            ultimo_hifen = true;
        }
    }
    let limpo = out.trim_matches('-').to_string();
    if limpo.is_empty() {
        "sem-titulo".to_string()
    } else {
        limpo.chars().take(48).collect::<String>().trim_matches('-').to_string()
    }
}

pub fn nome_arquivo(titulo: &str, referencia: &str) -> String {
    format!("{}_{}", referencia, slug(titulo))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quadro {
    pub referencia: String,
    pub total: usize,
    pub por_destino: BTreeMap<&'static str, Vec<String>>,
    pub minutos_fazer_agora: u32,
    pub arquivos_sugeridos: Vec<String>,
    pub foco_do_dia: Vec<String>,
}

pub fn organizar(itens: &[Item], referencia: &str) -> Quadro {
    let mut por_destino: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    for d in DESTINOS {
        por_destino.insert(d, Vec::new());
    }
    let mut minutos_fazer_agora = 0u32;
    let mut arquivos = Vec::new();
    let mut agenda: Vec<(&String, &String)> = Vec::new();
    for item in itens {
        let destino = classificar(item);
        por_destino.get_mut(destino).unwrap().push(item.titulo.clone());
        match destino {
            "fazer_agora" => minutos_fazer_agora += item.minutos.unwrap_or(2),
            "referencia" => arquivos.push(nome_arquivo(&item.titulo, referencia)),
            "agenda" => agenda.push((item.prazo.as_ref().unwrap(), &item.titulo)),
            _ => {}
        }
    }
    agenda.sort();
    // Foco do dia: agenda mais próxima primeiro, depois próximas ações (máx. 3).
    let mut foco: Vec<String> = agenda.iter().map(|(_, t)| (*t).clone()).collect();
    foco.extend(por_destino["proxima_acao"].iter().cloned());
    foco.truncate(3);
    Quadro {
        referencia: referencia.to_string(),
        total: itens.len(),
        por_destino,
        minutos_fazer_agora,
        arquivos_sugeridos: arquivos,
        foco_do_dia: foco,
    }
}

pub fn quadro_json(q: &Quadro) -> String {
    let destinos: Vec<String> = DESTINOS
        .iter()
        .map(|d| {
            let itens: Vec<String> = q.por_destino[d].iter().map(|t| json::escapar(t)).collect();
            format!("{}:[{}]", json::escapar(d), itens.join(","))
        })
        .collect();
    let contagens: Vec<String> = DESTINOS
        .iter()
        .map(|d| format!("{}:{}", json::escapar(d), q.por_destino[d].len()))
        .collect();
    let lista = |v: &[String]| {
        v.iter()
            .map(|t| json::escapar(t))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "{{\"agente\":\"ara163\",\"referencia\":{},\"total\":{},\"contagens\":{{{}}},\"quadro\":{{{}}},\"minutos_fazer_agora\":{},\"arquivos_sugeridos\":[{}],\"foco_do_dia\":[{}]}}",
        json::escapar(&q.referencia),
        q.total,
        contagens.join(","),
        destinos.join(","),
        q.minutos_fazer_agora,
        lista(&q.arquivos_sugeridos),
        lista(&q.foco_do_dia),
    )
}

pub fn itens_de_json(valor: &Valor) -> Result<(Vec<Item>, String), String> {
    let (lista, referencia) = match valor {
        Valor::Lista(l) => (l.clone(), "2026-12-16".to_string()),
        Valor::Objeto(_) => {
            let l = valor
                .get("itens")
                .and_then(|v| v.lista())
                .ok_or("o JSON precisa ter uma lista \"itens\"")?
                .clone();
            let r = valor
                .get("referencia")
                .and_then(|v| v.texto())
                .unwrap_or("2026-12-16")
                .to_string();
            (l, r)
        }
        _ => return Err("esperava um objeto {itens:[...]} ou uma lista".into()),
    };
    let mut itens = Vec::new();
    for (i, v) in lista.iter().enumerate() {
        let titulo = v
            .get("titulo")
            .and_then(|t| t.texto())
            .filter(|t| !t.trim().is_empty())
            .ok_or_else(|| format!("item {} sem \"titulo\"", i + 1))?;
        let mut item = Item::novo(titulo);
        item.minutos = v
            .get("minutos")
            .and_then(|n| n.numero())
            .map(|n| n.max(0.0) as u32);
        item.prazo = v
            .get("prazo")
            .and_then(|t| t.texto())
            .filter(|t| !t.is_empty())
            .map(|t| t.to_string());
        item.aguardando = v.get("aguardando").map(|b| b.bool()).unwrap_or(false);
        item.projeto = v.get("projeto").map(|b| b.bool()).unwrap_or(false);
        item.referencia = v.get("referencia").map(|b| b.bool()).unwrap_or(false);
        item.algum_dia = v.get("algum_dia").map(|b| b.bool()).unwrap_or(false);
        item.descartar = v.get("descartar").map(|b| b.bool()).unwrap_or(false);
        itens.push(item);
    }
    if itens.is_empty() {
        return Err("a caixa de entrada está vazia — capture algo primeiro".into());
    }
    Ok((itens, referencia))
}

pub fn itens_demo() -> Vec<Item> {
    let mut v = Vec::new();
    let mut add = |titulo: &str, f: &dyn Fn(&mut Item)| {
        let mut item = Item::novo(titulo);
        f(&mut item);
        v.push(item);
    };
    add("Responder e-mail da contabilidade", &|i| i.minutos = Some(2));
    add("Confirmar presença no almoço de sábado", &|i| i.minutos = Some(1));
    add("Dentista — revisão", &|i| i.prazo = Some("2026-12-18".into()));
    add("Entregar relatório trimestral", &|i| {
        i.prazo = Some("2026-12-19".into());
        i.minutos = Some(90);
    });
    add("Revisar proposta do fornecedor", &|i| i.minutos = Some(30));
    add("Ligar para a imobiliária", &|i| i.minutos = Some(10));
    add("Orçamento da reforma (aguardando pedreiro)", &|i| i.aguardando = true);
    add("Reorganizar o escritório", &|i| i.projeto = true);
    add("Contrato de aluguel assinado", &|i| i.referencia = true);
    add("Aprender a tocar violão", &|i| i.algum_dia = true);
    add("Panfleto antigo da academia", &|i| i.descartar = true);
    v
}

pub fn demo() -> Quadro {
    organizar(&itens_demo(), "2026-12-16")
}
