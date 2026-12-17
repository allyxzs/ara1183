# ARA 1183 — Apoio de Luto

[English](README.md) · **Português** · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Uma bússola silenciosa para dias difíceis — registros gentis, só na sua máquina.

## O que faz

Registros diários de luto: intensidade, sono e apoio contatado, com tendências e sugestões gentis. Interface em inglês, português e espanhol — seletor na página, preferência salva em localStorage, inglês padrão.

Demonstração determinística offline (dados fictícios, datas de referência fixas):

```bash
./bin/ara1183 demo
./bin/ara1183 analyze exemplo/dados.json
```

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1183 serve   # http://127.0.0.1:11830
./bin/ara1183 --version
make check
```

Language: Rust (standard library only, zero dependencies). Layout: radial compass hero on the left, check-in panel on the right; palette accent `#5eead4` on a dark premium dashboard.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1183","porta":11830}`
- `GET /api/demo`
- `POST /api/analyze` with JSON like `{"entries":[{"day":"2026-12-11","intensity":5,"sleep_hours":7,"support_contacted":true}]}`

## Testes

```bash
make test   # core, server and EN/PT/ES i18n + README link checks
make check  # tests + grafico.svg byte diff + demo + example
```

## Privacidade

Local and private: binds only `127.0.0.1:11830`, no external network, no CDN, no telemetry, no account. Your entries never leave this machine; nothing is stored unless you save it yourself.

## Limites honestos

Limites honestos: isto é um apoio privado de autorreflexão, não é terapia, diagnóstico nem orientação médica, e não substitui profissional qualificado ou serviço de apoio. Se algum dia sentir que pode se machucar, procure imediatamente o serviço de emergência local ou uma pessoa de confiança. Nada sai desta máquina.

## Licença

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
