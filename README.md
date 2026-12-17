# ARA 1183 — Grief Support

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> A quiet compass for hard days — gentle check-ins, kept only on your machine.

## What it does

Daily grief check-ins: intensity, sleep and support contacted, with gentle trends and suggestions. Interface in English, Portuguese and Spanish — selector in the page, preference saved in localStorage, English by default.

Deterministic offline demo (fictional data, fixed reference dates):

```bash
./bin/ara1183 demo
./bin/ara1183 analyze exemplo/dados.json
```

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Run it

```bash
./bin/ara1183 serve   # http://127.0.0.1:11830
./bin/ara1183 --version
make check
```

Language: Rust (standard library only, zero dependencies). Layout: radial compass hero on the left, check-in panel on the right; palette accent `#5eead4` on a dark premium dashboard.

## Local API

- `GET /api/health` → `{"ok":true,"agente":"ara1183","porta":11830}`
- `GET /api/demo`
- `POST /api/analyze` with JSON like `{"entries":[{"day":"2026-12-11","intensity":5,"sleep_hours":7,"support_contacted":true}]}`

## Tests

```bash
make test   # core, server and EN/PT/ES i18n + README link checks
make check  # tests + grafico.svg byte diff + demo + example
```

## Privacy

Local and private: binds only `127.0.0.1:11830`, no external network, no CDN, no telemetry, no account. Your entries never leave this machine; nothing is stored unless you save it yourself.

## Honest limits

Honest limits: this is a private self-reflection aid, not therapy, diagnosis or medical advice, and it does not replace a qualified professional or support service. If you ever feel you might harm yourself, please contact local emergency services or a trusted person right away. Nothing leaves this machine.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
