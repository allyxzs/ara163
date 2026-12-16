# ARA 163 — Organização Pessoal

![Demonstração do ARA 163](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: quadro de tarefas índigo com cartões neon roxo">

**Tarefas, arquivos e tempo sob controle — esvazie a cabeça numa caixa de entrada e receba um quadro organizado, sem sair da sua máquina.**

O ARA 163 aplica um método simples de processamento (inspirado no GTD, sem
jargão): cada item capturado ganha **um destino** — fazer agora, agenda,
próxima ação, aguardando, projeto, referência, algum dia ou lixo. É uma
ferramenta local e determinística em Rust (só biblioteca padrão, zero crates).

## O que ele faz

- **Regra dos 2 minutos** — o que leva ≤2 min vira "fazer agora", com o
  total de minutos somado para você despachar de uma vez.
- **Agenda automática** — item com data sai da caixa e entra na agenda,
  ordenado pelo prazo.
- **Aguardando / projeto / algum dia / lixo** — o resto da vida real, cada
  coisa no seu lugar, sem fingir que tudo é tarefa de hoje.
- **Nome de arquivo padronizado** — itens de referência ganham sugestão
  `AAAA-MM-DD_slug-sem-acentos` (ex.: `2026-12-16_contrato-de-aluguel-assinado`).
- **Foco do dia** — até 3 itens: agenda mais próxima primeiro, depois
  próximas ações.
- **Interface web escura premium** — quadro de tarefas índigo/vidro como
  herói, colunas com cartões, neon roxo e caixa de captura no topo.

## Demonstração (valores conferidos)

A demo embutida processa uma caixa de entrada fictícia de **11 itens**
(referência 2026-12-16, simulação local):

```console
$ ./bin/ara163 demo
```

Resultado: **2 fazer agora** (3 minutos no total), **2 na agenda**
(dentista 18/12 e relatório 19/12), **2 próximas ações**, 1 aguardando,
1 projeto, 1 referência (arquivo sugerido
`2026-12-16_contrato-de-aluguel-assinado`), 1 algum dia e 1 lixo.
Foco do dia: *Dentista — revisão · Entregar relatório trimestral ·
Revisar proposta do fornecedor*.

![Interface: quadro de tarefas índigo com neon roxo](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Sem crates externas.

```bash
./bin/ara163 demo                        # demonstração offline
./bin/ara163 organizar exemplo/caixa.json # classifica a sua caixa de entrada
./bin/ara163 grafico                     # regenera assets/grafico.svg
./bin/ara163 serve                       # http://127.0.0.1:1630
./bin/ara163 --version
```

Entrada: `{"referencia": "2026-12-16", "itens": [{"titulo": "...",
"minutos": 30, "prazo": "2026-12-19", "aguardando": false, "projeto": false,
"referencia": false, "algum_dia": false, "descartar": false}]}` — só
`titulo` é obrigatório.

## Interface web

`./bin/ara163 serve` sobe o quadro em **http://127.0.0.1:1630** (somente
local): capture um item na caixa de entrada, informe minutos/prazo/marcas,
clique em **Classificar** e veja o cartão cair na coluna certa, com o foco
do dia atualizado embaixo.

## API JSON (local)

| Rota | Descrição |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ara163", "porta": 1630}` |
| `GET /api/demo` | quadro da demonstração determinística |
| `POST /api/organizar` | corpo `{referencia, itens}` → quadro, contagens, foco, arquivos |

## Testes

```bash
make check   # testes + gráfico byte a byte + demo + exemplo
```

12 testes de integração cobrem o método (2 minutos, agenda, prioridades),
slug/nome de arquivo, demo determinística, JSON inválido e o roteador web
(health, página, demo, POST válido e inválido).

## Privacidade

Tudo roda em `127.0.0.1`, sem rede externa, sem CDN, sem telemetria e sem
conta em serviço nenhum. Sua lista de tarefas é só sua.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
