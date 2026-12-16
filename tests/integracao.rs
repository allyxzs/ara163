use ara163::{grafico, json, nucleo, web};

fn item(titulo: &str) -> nucleo::Item {
    nucleo::Item::novo(titulo)
}

#[test]
fn regra_dos_dois_minutos() {
    let mut i = item("Responder e-mail");
    i.minutos = Some(2);
    assert_eq!(nucleo::classificar(&i), "fazer_agora");
    i.minutos = Some(3);
    assert_eq!(nucleo::classificar(&i), "proxima_acao");
}

#[test]
fn prazo_vira_agenda() {
    let mut i = item("Dentista");
    i.prazo = Some("2026-12-18".into());
    i.minutos = Some(60);
    assert_eq!(nucleo::classificar(&i), "agenda");
}

#[test]
fn prioridades_do_metodo() {
    let mut i = item("Contrato");
    i.referencia = true;
    i.minutos = Some(1);
    assert_eq!(nucleo::classificar(&i), "referencia");
    i.descartar = true;
    assert_eq!(nucleo::classificar(&i), "lixo");
    let mut j = item("Reforma");
    j.projeto = true;
    j.prazo = Some("2027-01-10".into());
    assert_eq!(nucleo::classificar(&j), "projeto");
}

#[test]
fn slug_remove_acentos() {
    assert_eq!(nucleo::slug("Reunião c/ Ana — atas!"), "reuniao-c-ana-atas");
    assert_eq!(nucleo::slug("!!!"), "sem-titulo");
    assert_eq!(
        nucleo::nome_arquivo("Contrato de aluguel", "2026-12-16"),
        "2026-12-16_contrato-de-aluguel"
    );
}

#[test]
fn demo_contagens() {
    let q = nucleo::demo();
    assert_eq!(q.total, 11);
    assert_eq!(q.por_destino["fazer_agora"].len(), 2);
    assert_eq!(q.por_destino["agenda"].len(), 2);
    assert_eq!(q.por_destino["proxima_acao"].len(), 2);
    assert_eq!(q.minutos_fazer_agora, 3);
    assert_eq!(q.foco_do_dia.len(), 3);
    assert_eq!(q.foco_do_dia[0], "Dentista — revisão");
    assert_eq!(
        q.arquivos_sugeridos,
        vec!["2026-12-16_contrato-de-aluguel-assinado"]
    );
}

#[test]
fn demo_deterministica_e_json() {
    let a = nucleo::quadro_json(&nucleo::demo());
    assert_eq!(a, nucleo::quadro_json(&nucleo::demo()));
    let v = json::analisar(&a).unwrap();
    assert_eq!(v.get("agente").and_then(|x| x.texto()), Some("ara163"));
    assert_eq!(v.get("total").and_then(|x| x.numero()), Some(11.0));
}

#[test]
fn itens_de_json_objeto_e_lista() {
    let v = json::analisar(
        r#"{"referencia":"2026-12-16","itens":[{"titulo":"Ligar","minutos":5}]}"#,
    )
    .unwrap();
    let (itens, referencia) = nucleo::itens_de_json(&v).unwrap();
    assert_eq!(itens.len(), 1);
    assert_eq!(referencia, "2026-12-16");
    let v2 = json::analisar(r#"[{"titulo":"Guardar nota","referencia":true}]"#).unwrap();
    let (itens2, _) = nucleo::itens_de_json(&v2).unwrap();
    assert!(itens2[0].referencia);
}

#[test]
fn itens_invalidos() {
    let v = json::analisar(r#"{"itens":[]}"#).unwrap();
    assert!(nucleo::itens_de_json(&v).is_err());
    let v = json::analisar(r#"{"itens":[{"minutos":5}]}"#).unwrap();
    assert!(nucleo::itens_de_json(&v).is_err());
    assert!(json::analisar("{quebrado").is_err());
}

#[test]
fn grafico_deterministico() {
    let svg = grafico::grafico_svg();
    assert_eq!(svg, grafico::grafico_svg());
    assert!(svg.contains("ARA 163"));
}

#[test]
fn servidor_health() {
    let (status, _, corpo) = web::responder("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara163\",\"porta\":1630}");
}

#[test]
fn servidor_pagina_e_demo() {
    let (status, tipo, corpo) = web::responder("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.starts_with("text/html"));
    assert!(corpo.contains("Organização Pessoal"));
    let (status, _, corpo) = web::responder("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"total\":11"));
}

#[test]
fn servidor_post_organizar() {
    let (status, _, corpo) = web::responder(
        "POST",
        "/api/organizar",
        r#"{"itens":[{"titulo":"Pagar boleto","minutos":2},{"titulo":"Viagem","algum_dia":true}]}"#,
    );
    assert_eq!(status, 200);
    assert!(corpo.contains("\"fazer_agora\":1"));
    let (status, _, _) = web::responder("POST", "/api/organizar", "{}");
    assert_eq!(status, 400);
    let (status, _, _) = web::responder("GET", "/nada", "");
    assert_eq!(status, 404);
}
