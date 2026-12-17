<p align="center"><img src="assets/demo.gif" alt="ARA 1107 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1107 logo" width="120"></p>

# ARA 1107 — Diário de Alimentação Consciente

**Diário de bordo da alimentação consciente: fome, saciedade, energia, desconforto e ritmo em cada refeição — sua evolução, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1107/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1107 registra a evolução e os sintomas autorrelatados da alimentação consciente. Cada registro captura uma refeição — `date`, `meal` (breakfast/lunch/dinner/snack), `hunger` 1–10 antes, `fullness` 1–10 depois, `energy` 1–5, `discomfort` 0–5, `minutes` à mesa e uma `note` opcional — e o diário transforma o registro em:

- Grade semanal clicável (dias × refeições), colorida pelo desconforto autorrelatado
- Médias, dias registrados e sequência de registro
- Tendência da segunda metade vs primeira (fome, saciedade, energia, desconforto)
- Notas gentis de padrão (ex.: desconforto frequente → considere conversar com um profissional) — nunca diagnóstico
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1107](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, zero crates externas)

```bash
./bin/ara1107 demo
./bin/ara1107 diary exemplo/diario.json
./bin/ara1107 diary exemplo/diario.json --json --lang pt
./bin/ara1107 grafico assets/grafico.svg
./bin/ara1107 serve   # http://127.0.0.1:11070
make check
```

## Demo determinística

Semana fictícia fixa terminando em 2026-12-17, totalmente offline:

```text
ARA 1107 — Diário de Alimentação Consciente (semana 2026-12-11 → 2026-12-17)
- 2026-12-11  breakfast: full 9 dis 3.0 6min · lunch: full 10 dis 4.0 9min · dinner: full 9 dis 3.0 12min · snack: —
- 2026-12-17  breakfast: full 6 dis 0.0 18min · lunch: full 7 dis 0.0 25min · dinner: full 6 dis 0.0 26min · snack: —
23 entries · 7 days · streak 7 · médias: hunger 5.96 fullness 7.13 energy 3.65 discomfort 1.04 minutes 16.30
tendência (2ª metade − 1ª): hunger -1.48 fullness -1.67 energy +1.60 discomfort -1.83
* steady_rhythm: ritmo constante, baixo desconforto relatado
```

## Exemplo de entrada

Veja [`exemplo/diario.json`](exemplo/diario.json) — dados fictícios fixos (data de referência 2026-12-17), totalmente offline. Os registros são validados com erros claros (datas reais de calendário, nomes de refeição, intervalos de valores).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1107","porta":11070}` |
| GET | `/api/demo` | análise da semana demo determinística |
| POST | `/api/diary` | analisa `{"entries":[...]}` (400 com erro claro em entrada inválida) |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

Os testes cobrem a grade semanal, sequência, tendências, padrões gentis, validação, os três idiomas da interface (mesmo conjunto de chaves i18n) e os três READMEs.

## Privacidade

Roda só em `127.0.0.1:11070`, offline, sem telemetria, sem CDN e sem nuvem. Seu diário nunca sai da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Este é um **diário autorrelatado**, não uma ferramenta médica. Ele não substitui profissional de saúde ou nutrição, **não faz diagnóstico** e **não prescreve dieta**. As notas de padrão são observações gentis sobre o seu próprio registro. Se os sintomas forem persistentes ou intensos, procure um profissional ou serviço de saúde.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
