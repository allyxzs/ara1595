# ARA 1595 — Constructor de Cronología del Caso

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

> Hechos en orden, vacíos a la vista.

## Qué hace

Case Chronology Builder — case timeline ribbon. Local-first, private, zero dependencies, Rust standard library only. Interface complete in English (default), Portuguese and Spanish, with a visible EN/PT/ES selector and saved preference.

## Demo (salida real)

```json
{
  "total": 6,
  "span_days": 157,
  "gap_threshold_days": 30,
  "gap_count": 2,
  "gaps": [
    {
      "from": "2026-02-20",
      "to": "2026-04-15",
      "days": 54
    },
    {
      "from": "2026-05-02",
      "to": "2026-06-18",
      "days": 47
    }
  ],
  "kinds": {
    "document": 3,
    "fact": 1,
    "hearing": 2
  },
  "with_evidence": 6,
  "timeline": [
    {
      "date": "2026-01-12",
      "title": "Contract signed",
      "kind": "document",
      "evidence": "contract.pdf"
    },
    {
      "date": "2026-02-03",
      "title": "First delivery",
      "kind": "fact",
      "evidence": "receipt 1042"
    },
    {
      "date": "2026-02-20",
      "title": "Complaint sent",
      "kind": "document",
      "evidence": "email thread"
    },
    {
      "date": "2026-04-15",
      "title": "Meeting with mediator",
      "kind": "hearing",
      "evidence": "meeting notes"
    },
    {
      "date": "2026-05-02",
      "title": "Expert report filed",
      "kind": "document",
      "evidence": "report v2"
    },
    {
      "date": "2026-06-18",
      "title": "Hearing scheduled",
      "kind": "hearing",
      "evidence": "court notice"
    }
  ]
}
```

## Captura

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutar

```sh
./bin/ara1595 demo
./bin/ara1595 chronology exemplo/dados.json
./bin/ara1595 grafico assets/grafico.svg
./bin/ara1595 serve   # http://127.0.0.1:15950
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1595","porta":15950}`
- `GET /api/demo`
- `POST /api/chronology` with the example JSON shape.

## Pruebas

```sh
make check
```

Tests cover the core logic, the three UI dictionaries (same keys in EN/PT/ES), the language selector, and that the three READMEs exist and link to each other.

## Privacidad

Runs only on `127.0.0.1:15950`. No external network, no CDN, no telemetry, no accounts. Your data stays on your machine.

## Límites honestos

Límite honesto: es solo una herramienta de organización y educación. No brinda asesoramiento jurídico, no crea una relación abogado–cliente y no sustituye a un abogado cualificado, defensoría, tribunal ni fuente oficial. Verifique plazos, fechas y términos de su jurisdicción.

Fictional demo data only; reference dates are fixed for reproducibility. General information may not match your jurisdiction, court, clinic or official calendar.

## Licencia

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
