# ARA 1503 — Planificador de Pequeñas Causas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1503 logo">

> Prepare una pequeña causa paso a paso, documentos primero.

⚖️ **Aviso honesto:** información educativa en lenguaje sencillo. Esto **no** sustituye a un abogado, defensor público, organismo de consumo ni orientación oficial del tribunal, y no es asesoramiento jurídico para su caso concreto. Las leyes y plazos cambian y dependen de los hechos y la jurisdicción — confirme con un profesional calificado o fuente oficial antes de actuar.

## Qué hace

Un tablero de escalones del juzgado para preparar una acción de pequeñas causas (Juizado Especial): compara el valor con el techo de referencia de 40 salarios mínimos, puntúa su lista de documentos, estima un cronograma de preparación y ordena los próximos pasos. Solo ayuda de planificación — las reglas varían por tribunal estatal.

### Destacados

- Nota de preparación desde la lista de documentos
- Verificación del techo de 40 salarios mínimos
- Próximos pasos ordenados + cronograma de preparación

## Demo (determinista, datos ficticios, fecha de referencia 2026-12-18)

```console
$ ./bin/ara1503 demo
ARA 1503 — Planificador de Pequeñas Causas (demo, 2026-12-18)
- reclamo R$ 6500.00 = 4.28 salarios mínimos, preparación 68/100 ...
```

![screenshot](assets/print.png)

![chart](assets/grafico.svg)

## Cómo ejecutarlo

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

## Pruebas

```console
make check   # tests (incl. EN/PT/ES i18n + README links) + chart diff + demo + example
```

## Privacidad

Local-first and private: no account, no telemetry, no CDN, no external network.
Your case data never leaves this machine.

## Límites honestos

⚖️ **Aviso honesto:** información educativa en lenguaje sencillo. Esto **no** sustituye a un abogado, defensor público, organismo de consumo ni orientación oficial del tribunal, y no es asesoramiento jurídico para su caso concreto. Las leyes y plazos cambian y dependen de los hechos y la jurisdicción — confirme con un profesional calificado o fuente oficial antes de actuar.

Techo, costas, formularios y práctica de audiencia varían por estado y tipo de caso; los valores usan una referencia configurable de salario mínimo, no una tabla oficial.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
