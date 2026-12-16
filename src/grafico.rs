//! Gráfico SVG determinístico gerado pelo próprio código (demo).

use crate::nucleo::{demo, DESTINOS};

const ROTULOS: [(&str, &str); 8] = [
    ("fazer_agora", "Fazer agora (≤2 min)"),
    ("agenda", "Agenda (tem data)"),
    ("proxima_acao", "Próxima ação"),
    ("aguardando", "Aguardando"),
    ("projeto", "Projeto"),
    ("referencia", "Referência"),
    ("algum_dia", "Algum dia"),
    ("lixo", "Lixo"),
];
const CORES: [&str; 8] = [
    "#a78bfa", "#8b5cf6", "#c084fc", "#7c3aed", "#e879f9", "#6366f1", "#818cf8", "#475569",
];

pub fn grafico_svg() -> String {
    let q = demo();
    let maximo = DESTINOS
        .iter()
        .map(|d| q.por_destino[d].len())
        .max()
        .unwrap_or(1)
        .max(1);
    let mut barras = String::new();
    for (i, (destino, rotulo)) in ROTULOS.iter().enumerate() {
        let valor = q.por_destino[destino].len();
        let y = 96 + i * 40;
        let largura = 460 * valor / maximo;
        barras.push_str(&format!(
            "<text x=\"36\" y=\"{}\" fill=\"#e9e4ff\" font-size=\"15\">{}</text>\
             <rect x=\"270\" y=\"{}\" width=\"460\" height=\"16\" rx=\"8\" fill=\"#241b45\"/>\
             <rect x=\"270\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\" fill=\"{}\"/>\
             <text x=\"{}\" y=\"{}\" fill=\"#f5f3ff\" font-size=\"15\" font-weight=\"bold\">{}</text>",
            y + 14,
            rotulo,
            y,
            y,
            largura,
            CORES[i],
            282 + largura,
            y + 14,
            valor
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"450\" viewBox=\"0 0 820 450\" font-family=\"DejaVu Sans, sans-serif\">\
         <rect width=\"820\" height=\"450\" rx=\"24\" fill=\"#120e26\"/>\
         <text x=\"36\" y=\"48\" fill=\"#f5f3ff\" font-size=\"24\" font-weight=\"bold\">ARA 163 — Organização Pessoal (demo)</text>\
         <text x=\"36\" y=\"74\" fill=\"#a5a3c7\" font-size=\"14\">{} itens da caixa de entrada classificados · referência 2026-12-16</text>\
         {}</svg>\n",
        q.total, barras
    )
}
