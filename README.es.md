<p align="center"><img src="assets/demo.gif" alt="ARA 1107 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1107 logo" width="120"></p>

# ARA 1107 — Diario de Alimentación Consciente

**Diario de a bordo de la alimentación consciente: hambre, saciedad, energía, malestar y ritmo en cada comida — tu evolución, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1107/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1107 registra la evolución y los síntomas autorreportados de la alimentación consciente. Cada registro captura una comida — `date`, `meal` (breakfast/lunch/dinner/snack), `hunger` 1–10 antes, `fullness` 1–10 después, `energy` 1–5, `discomfort` 0–5, `minutes` en la mesa y una `note` opcional — y el diario convierte el registro en:

- Cuadrícula semanal clicable (días × comidas), coloreada por el malestar autorreportado
- Medias, días registrados y racha de registro
- Tendencia de la segunda mitad vs la primera (hambre, saciedad, energía, malestar)
- Notas amables de patrones (ej.: malestar frecuente → considera hablar con un profesional) — nunca un diagnóstico
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1107](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, cero crates externas)

```bash
./bin/ara1107 demo
./bin/ara1107 diary exemplo/diario.json
./bin/ara1107 diary exemplo/diario.json --json --lang es
./bin/ara1107 grafico assets/grafico.svg
./bin/ara1107 serve   # http://127.0.0.1:11070
make check
```

## Demo determinista

Semana ficticia fija que termina el 2026-12-17, totalmente sin conexión:

```text
ARA 1107 — Diario de Alimentación Consciente (semana 2026-12-11 → 2026-12-17)
- 2026-12-11  breakfast: full 9 dis 3.0 6min · lunch: full 10 dis 4.0 9min · dinner: full 9 dis 3.0 12min · snack: —
- 2026-12-17  breakfast: full 6 dis 0.0 18min · lunch: full 7 dis 0.0 25min · dinner: full 6 dis 0.0 26min · snack: —
23 entries · 7 days · streak 7 · medias: hunger 5.96 fullness 7.13 energy 3.65 discomfort 1.04 minutes 16.30
tendencia (2ª mitad − 1ª): hunger -1.48 fullness -1.67 energy +1.60 discomfort -1.83
* steady_rhythm: ritmo constante, bajo malestar reportado
```

## Ejemplo de entrada

Mira [`exemplo/diario.json`](exemplo/diario.json) — datos ficticios fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Los registros se validan con errores claros (fechas reales de calendario, nombres de comida, rangos de valores).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1107","porta":11070}` |
| GET | `/api/demo` | análisis de la semana demo determinista |
| POST | `/api/diary` | analiza `{"entries":[...]}` (400 con error claro ante entrada no válida) |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

Las pruebas cubren la cuadrícula semanal, la racha, las tendencias, los patrones amables, la validación, los tres idiomas de la interfaz (mismo conjunto de claves i18n) y los tres READMEs.

## Privacidad

Funciona solo en `127.0.0.1:11070`, sin conexión, sin telemetría, sin CDN y sin nube. Tu diario nunca sale de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Este es un **diario autorreportado**, no una herramienta médica. No sustituye a un profesional de salud o nutrición, **no hace diagnósticos** y **no prescribe dietas**. Las notas de patrones son observaciones amables sobre tu propio registro. Si los síntomas son persistentes o intensos, busca un profesional o servicio de salud.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
