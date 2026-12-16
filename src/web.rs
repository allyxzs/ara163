//! Página web (quadro de tarefas índigo/vidro, neon roxo) + roteador testável.

use crate::json;
use crate::nucleo;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 163 — Organização Pessoal</title>
<style>
:root{--fundo:#100c24;--vidro:rgba(167,139,250,.09);--borda:rgba(167,139,250,.28);
--neon:#a78bfa;--texto:#f1edff;--suave:#a5a3c7}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,sans-serif;color:var(--texto);
background:radial-gradient(900px 520px at 90% -10%,#3b1d8f 0,transparent 60%),
radial-gradient(700px 500px at -10% 110%,#241055 0,transparent 55%),var(--fundo);min-height:100vh}
header{display:flex;align-items:center;gap:16px;padding:22px 34px;flex-wrap:wrap}
.logo{width:46px;height:46px;border-radius:14px;background:linear-gradient(145deg,#a78bfa,#6d28d9);
display:grid;place-items:center;font-weight:800;color:#170b38;box-shadow:0 0 24px rgba(167,139,250,.55)}
h1{font-size:22px;margin:0}header p{margin:2px 0 0;color:var(--suave);font-size:13px}
.grande{margin-left:auto;text-align:right}.grande b{font-size:44px;line-height:1;
background:linear-gradient(90deg,#c4b5fd,#a78bfa,#e879f9);-webkit-background-clip:text;
background-clip:text;color:transparent}.grande span{display:block;color:var(--suave);font-size:12px}
main{padding:4px 34px 30px;max-width:1280px;margin:auto}
.entrada{border:1px solid var(--borda);border-radius:22px;padding:18px 20px;background:var(--vidro);
backdrop-filter:blur(12px);display:flex;gap:10px;flex-wrap:wrap;align-items:center}
.entrada input[type=text]{flex:2 1 260px}.entrada input,.entrada select{
background:rgba(10,6,28,.6);border:1px solid var(--borda);border-radius:12px;color:var(--texto);
padding:11px 13px;font:inherit}
label.opcao{font-size:13px;color:var(--suave);display:flex;gap:5px;align-items:center}
button{background:linear-gradient(90deg,#8b5cf6,#6d28d9);border:0;color:#fff;font-weight:700;
padding:11px 22px;border-radius:999px;cursor:pointer;box-shadow:0 0 20px rgba(139,92,246,.5)}
.quadro{display:grid;grid-template-columns:repeat(4,1fr);gap:16px;margin-top:18px}
@media(max-width:980px){.quadro{grid-template-columns:repeat(2,1fr)}}
@media(max-width:560px){.quadro{grid-template-columns:1fr}}
.coluna{border:1px solid var(--borda);border-radius:20px;padding:16px;background:var(--vidro);
backdrop-filter:blur(12px);min-height:150px}
.coluna h2{font-size:13px;letter-spacing:.1em;text-transform:uppercase;margin:0 0 12px;
display:flex;justify-content:space-between}
.coluna h2 b{color:var(--neon);font-size:20px}
.cartao{background:rgba(12,7,34,.65);border:1px solid rgba(167,139,250,.2);border-radius:14px;
padding:11px 13px;margin-bottom:9px;font-size:14px;line-height:1.4}
.cartao small{display:block;color:var(--suave)}
.foco{margin-top:18px;border:1px solid var(--borda);border-radius:20px;padding:16px 20px;
background:linear-gradient(90deg,rgba(139,92,246,.18),rgba(232,121,249,.08))}
footer{padding:0 34px 26px;color:var(--suave);font-size:12px;max-width:1280px;margin:auto}
</style></head><body>
<header><div class="logo">163</div>
<div><h1>Organização Pessoal</h1><p>tarefas, arquivos e tempo sob controle — método simples, 100% local</p></div>
<div class="grande"><b id="total">11</b><span>itens processados</span></div></header>
<main>
<section class="entrada">
<input type="text" id="titulo" placeholder="Capture algo da cabeça: “ligar para…”, “contrato…”, “ideia…”">
<input type="number" id="minutos" placeholder="min" min="0" style="width:84px">
<input type="date" id="prazo">
<label class="opcao"><input type="checkbox" id="aguardando"> aguardando</label>
<label class="opcao"><input type="checkbox" id="projeto"> projeto</label>
<label class="opcao"><input type="checkbox" id="referencia"> referência</label>
<button id="classificar">Classificar</button>
</section>
<section class="quadro" id="quadro"></section>
<section class="foco" id="foco"></section>
</main>
<footer>ARA 163 · 127.0.0.1:1630 · regra dos 2 minutos: se leva menos que isso, faça agora · nada sai da máquina</footer>
<script>
const COLUNAS=[["fazer_agora","Fazer agora"],["agenda","Agenda"],["proxima_acao","Próxima ação"],
["aguardando","Aguardando"],["projeto","Projetos"],["referencia","Referência"],
["algum_dia","Algum dia"],["lixo","Lixo"]];
let itens=[
 {titulo:"Responder e-mail da contabilidade",minutos:2},
 {titulo:"Confirmar presença no almoço de sábado",minutos:1},
 {titulo:"Dentista — revisão",prazo:"2026-12-18"},
 {titulo:"Entregar relatório trimestral",prazo:"2026-12-19",minutos:90},
 {titulo:"Revisar proposta do fornecedor",minutos:30},
 {titulo:"Ligar para a imobiliária",minutos:10},
 {titulo:"Orçamento da reforma (aguardando pedreiro)",aguardando:true},
 {titulo:"Reorganizar o escritório",projeto:true},
 {titulo:"Contrato de aluguel assinado",referencia:true},
 {titulo:"Aprender a tocar violão",algum_dia:true},
 {titulo:"Panfleto antigo da academia",descartar:true}];
async function renderizar(){
 const r=await fetch("/api/organizar",{method:"POST",headers:{"Content-Type":"application/json"},
  body:JSON.stringify({referencia:"2026-12-16",itens})});
 const d=await r.json(); if(!r.ok)return;
 document.getElementById("total").textContent=d.total;
 document.getElementById("quadro").innerHTML=COLUNAS.map(([chave,rotulo])=>
  `<div class="coluna"><h2>${rotulo}<b>${d.contagens[chave]}</b></h2>`+
  d.quadro[chave].map(t=>`<div class="cartao">${t}</div>`).join("")+"</div>").join("");
 document.getElementById("foco").innerHTML=
  `<b>Foco do dia:</b> ${d.foco_do_dia.join(" · ")} &nbsp;|&nbsp; `+
  `fazer agora leva ${d.minutos_fazer_agora} min no total`+
  (d.arquivos_sugeridos.length?` &nbsp;|&nbsp; arquivo: <code>${d.arquivos_sugeridos[0]}</code>`:"");
}
document.getElementById("classificar").onclick=()=>{
 const titulo=document.getElementById("titulo").value.trim(); if(!titulo)return;
 const item={titulo};
 const min=document.getElementById("minutos").value;
 if(min!=="")item.minutos=Number(min);
 const prazo=document.getElementById("prazo").value; if(prazo)item.prazo=prazo;
 for(const id of["aguardando","projeto","referencia"])
  if(document.getElementById(id).checked)item[id]=true;
 itens.push(item);document.getElementById("titulo").value="";renderizar();};
renderizar();
</script></body></html>
"##;

/// Roteador puro (testável sem socket): devolve (status, tipo, corpo).
pub fn responder(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            format!(
                "{{\"ok\":true,\"agente\":\"ara163\",\"porta\":{}}}",
                nucleo::PORTA
            ),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            nucleo::quadro_json(&nucleo::demo()),
        ),
        ("POST", "/api/organizar") => {
            let resultado = json::analisar(corpo)
                .and_then(|v| nucleo::itens_de_json(&v))
                .map(|(itens, referencia)| {
                    nucleo::quadro_json(&nucleo::organizar(&itens, &referencia))
                });
            match resultado {
                Ok(json) => (200, "application/json; charset=utf-8", json),
                Err(e) => (
                    400,
                    "application/json; charset=utf-8",
                    format!("{{\"erro\":{}}}", json::escapar(&e)),
                ),
            }
        }
        _ => (
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}".to_string(),
        ),
    }
}
