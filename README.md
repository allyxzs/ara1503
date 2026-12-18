# ARA 1503 — Small Claims Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1503 logo">

> Prepare a small-claims case step by step, documents first.

⚖️ **Honest disclaimer:** educational information only, in plain language. This does **not** replace a lawyer, public defender, Procon, or official court guidance, and it is not legal advice for your specific case. Laws and deadlines change and depend on facts and jurisdiction — confirm with a qualified professional or official source before acting.

## What it does

A courthouse-steps board for Brazilian Juizado Especial (small claims) preparation: checks the claim against the 40-minimum-wage reference ceiling, scores your document checklist (ID, proof of purchase/contract, evidence, prior attempt to settle, witness list), estimates a preparation timeline, and orders the next steps. Planning aid only — filing rules vary by state court.

### Highlights

- Readiness score from your document checklist
- 40-minimum-wage ceiling reference check
- Ordered next steps + preparation timeline

## Demo (deterministic, fictional data, reference date 2026-12-18)

```console
$ ./bin/ara1503 demo
ARA 1503 — Small Claims Planner (demo, 2026-12-18)
- claim R$ 6500.00 = 4.28 minimum wages, readiness 68/100 ...
```

![screenshot](assets/print.png)

![chart](assets/grafico.svg)

## Run it

Rust, standard library only, zero dependencies. The server binds **127.0.0.1:15030** only.

```console
./bin/ara1503 demo
./bin/ara1503 plan exemplo/caso.json
./bin/ara1503 grafico assets/grafico.svg
./bin/ara1503 serve          # http://127.0.0.1:15030/
./bin/ara1503 --version
```

The web interface is fully trilingual (EN/PT/ES selector, preference saved in
`localStorage`, English by default). CLI accepts `--lang en|pt|es` for titles.

## Local API

| Route | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1503","porta":15030}` |
| `GET /api/demo` | deterministic demo result as JSON |
| `POST /api/plan` | your JSON case (see `exemplo/caso.json`) → plain-language result |

## Tests

```console
make check   # tests (incl. EN/PT/ES i18n + README links) + chart diff + demo + example
```

## Privacy

Local-first and private: no account, no telemetry, no CDN, no external network.
Your case data never leaves this machine.

## Honest limits

⚖️ **Honest disclaimer:** educational information only, in plain language. This does **not** replace a lawyer, public defender, Procon, or official court guidance, and it is not legal advice for your specific case. Laws and deadlines change and depend on facts and jurisdiction — confirm with a qualified professional or official source before acting.

Ceiling, fees, forms and hearing practice vary by state and case type; values use a configurable minimum-wage reference, not an official table.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
