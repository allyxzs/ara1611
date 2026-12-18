# ARA 1611 · Laboratório de Interferência de Ondas

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1611 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1611 logo" width="96" align="left">

**Duas ondulações se encontram: veja quando somam e quando se cancelam.**

Laboratório de Interferência de Ondas is a local, private Rust agent (ripple tank waves, accent #f87171). Interface trilíngue: inglês padrão, português e espanhol no seletor visível EN/PT/ES, preferência salva em `localStorage`.
Everything runs on your machine: no account, no telemetry, no external
network, zero dependencies (standard library only), server bound to
`127.0.0.1:16110`.

<br clear="left">

![Interface](assets/print.png)

## O que faz

Entradas:
- `amplitude1` — Amplitude 1 (cm), demo 3, range 0–100
- `amplitude2` — Amplitude 2 (cm), demo 2, range 0–100
- `phaseDeg` — Diferença de fase (°), demo 60, range 0–360
- `wavelengthM` — Comprimento de onda (m), demo 0.5, range 0.001–100

Saídas:
- `resultant` — Amplitude resultante (cm)
- `maximum` — Máximo construtivo (cm)
- `minimum` — Mínimo destrutivo (cm)
- `frequency` — Frequência a 343 m/s (Hz)
- `intensityRatio` — Intensidade vs máximo (×)

![Gráfico gerado pelo agente](assets/grafico.svg)

## Exemplo real (demo determinística)

```console
$ ./bin/ara1611 demo
ARA 1611 Wave Interference Lab — demo (2026-12-18)
  resultant = 4.3589 cm
  maximum = 5.0000 cm
  minimum = 1.0000 cm
  frequency = 686.0000 Hz
  intensityRatio = 0.7600 ×
```

## Como rodar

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

## Testes

```console
make check
```

Tests cover the physics core against known values, input validation,
the trilingual page (same i18n key set in EN/PT/ES, selector and saved
preference), the three linked READMEs, and the deterministic chart diff.

## Privacidade

Local-first: inputs never leave the machine, the server listens only on
`127.0.0.1:16110`, and there are no external requests, CDNs or telemetry.

## Limites honestos

Ondas senoidais ideais e estáveis; tanques reais têm reflexões, amortecimento e dispersão. Educational model, not a substitute for professional
measurement, engineering sign-off or official guidance.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
