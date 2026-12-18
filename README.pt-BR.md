# ARA 1503 — Planejador de Pequenas Causas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1503 logo">

> Prepare uma pequena causa passo a passo, documentos primeiro.

⚖️ **Ressalva honesta:** informação educativa em linguagem simples. Isto **não** substitui advogado, defensoria pública, Procon ou orientação oficial do tribunal, e não é aconselhamento jurídico para o seu caso concreto. Leis e prazos mudam e dependem dos fatos e da jurisdição — confirme com profissional qualificado ou fonte oficial antes de agir.

## O que faz

Um quadro de degraus do fórum para preparar uma ação no Juizado Especial: confere o valor contra o teto de referência de 40 salários mínimos, pontua seu checklist de documentos (documento de identidade, comprovante/contrato, provas, tentativa prévia de acordo, testemunhas), estima um cronograma de preparação e ordena os próximos passos. Só ajuda de planejamento — regras de protocolo variam por tribunal estadual.

### Destaques

- Nota de prontidão a partir do checklist de documentos
- Conferência do teto de 40 salários mínimos
- Próximos passos ordenados + cronograma de preparação

## Demo (determinística, dados fictícios, data de referência 2026-12-18)

```console
$ ./bin/ara1503 demo
ARA 1503 — Planejador de Pequenas Causas (demo, 2026-12-18)
- pedido R$ 6500.00 = 4.28 salários mínimos, prontidão 68/100 ...
```

![screenshot](assets/print.png)

![chart](assets/grafico.svg)

## Como rodar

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

## API local

| Route | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1503","porta":15030}` |
| `GET /api/demo` | deterministic demo result as JSON |
| `POST /api/plan` | your JSON case (see `exemplo/caso.json`) → plain-language result |

## Testes

```console
make check   # tests (incl. EN/PT/ES i18n + README links) + chart diff + demo + example
```

## Privacidade

Local-first and private: no account, no telemetry, no CDN, no external network.
Your case data never leaves this machine.

## Limites honestos

⚖️ **Ressalva honesta:** informação educativa em linguagem simples. Isto **não** substitui advogado, defensoria pública, Procon ou orientação oficial do tribunal, e não é aconselhamento jurídico para o seu caso concreto. Leis e prazos mudam e dependem dos fatos e da jurisdição — confirme com profissional qualificado ou fonte oficial antes de agir.

Teto, custas, formulários e prática de audiência variam por estado e tipo de caso; valores usam referência configurável de salário mínimo, não tabela oficial.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
