# ARA 1611 · Laboratorio de Interferencia de Ondas

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1611 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1611 logo" width="96" align="left">

**Dos ondulaciones se encuentran: mira cuándo suman y cuándo se cancelan.**

Laboratorio de Interferencia de Ondas is a local, private Rust agent (ripple tank waves, accent #f87171). Interfaz trilingüe: inglés por defecto, portugués y español en el selector visible EN/PT/ES, preferencia guardada en `localStorage`.
Everything runs on your machine: no account, no telemetry, no external
network, zero dependencies (standard library only), server bound to
`127.0.0.1:16110`.

<br clear="left">

![Interfaz](assets/print.png)

## Qué hace

Entradas:
- `amplitude1` — Amplitud 1 (cm), demo 3, range 0–100
- `amplitude2` — Amplitud 2 (cm), demo 2, range 0–100
- `phaseDeg` — Diferencia de fase (°), demo 60, range 0–360
- `wavelengthM` — Longitud de onda (m), demo 0.5, range 0.001–100

Salidas:
- `resultant` — Amplitud resultante (cm)
- `maximum` — Máximo constructivo (cm)
- `minimum` — Mínimo destructivo (cm)
- `frequency` — Frecuencia a 343 m/s (Hz)
- `intensityRatio` — Intensidad vs máximo (×)

![Gráfico generado por el agente](assets/grafico.svg)

## Ejemplo real (demo determinística)

```console
$ ./bin/ara1611 demo
ARA 1611 Wave Interference Lab — demo (2026-12-18)
  resultant = 4.3589 cm
  maximum = 5.0000 cm
  minimum = 1.0000 cm
  frequency = 686.0000 Hz
  intensityRatio = 0.7600 ×
```

## Cómo ejecutarlo

```console
./bin/ara1611 demo
./bin/ara1611 calculate exemplo/input.json
./bin/ara1611 grafico assets/grafico.svg
./bin/ara1611 serve   # http://127.0.0.1:16110
./bin/ara1611 --version
```

`--lang en|pt|es` is accepted on the CLI demo heading.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1611","porta":16110}`
- `GET /api/demo` → demo input and values
- `POST /api/calculate` with the JSON inputs above → `{"values":[...]}`

## Pruebas

```console
make check
```

Tests cover the physics core against known values, input validation,
the trilingual page (same i18n key set in EN/PT/ES, selector and saved
preference), the three linked READMEs, and the deterministic chart diff.

## Privacidad

Local-first: inputs never leave the machine, the server listens only on
`127.0.0.1:16110`, and there are no external requests, CDNs or telemetry.

## Límites honestos

Ondas senoidales ideales y estables; los tanques reales tienen reflexiones, amortiguación y dispersión. Educational model, not a substitute for professional
measurement, engineering sign-off or official guidance.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
