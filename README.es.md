<p align="center"><img src="assets/demo.gif" alt="ARA 2031 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2031 logo" width="120"></p>

# ARA 2031 — Planificador de Robot de Entrega en Acera

**Rampas de bordillo, cruces y cesiones de cortesía — una ruta educada, planificada tramo a tramo.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2031/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 2031 puntúa cada tramo de acera de una ruta de entrega (ancho, pendiente, cruces, rampas, flujo peatonal), estima el tiempo con cruces y cesiones de cortesía, el uso de batería, y marca bloqueos antes de que el robot salga.

- Cálculo real del dominio a partir de tu escenario JSON — sin matemáticas de fachada
- Panel oscuro premium único (vidrio, neón puntual, números grandes) hecho para este agente
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinística sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 2031](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Rust, standard library only — zero dependencies.

```bash
./bin/ara2031 demo
./bin/ara2031 plan exemplo/route.json
./bin/ara2031 grafico assets/grafico.svg
./bin/ara2031 serve   # http://127.0.0.1:20310
make check
```

## Demo determinística

```text
ARA 2031 — Sidewalk Delivery Robot Planner (demo, 2026-12-18)
- Old stairs corner            score   8.00  critical 120 m · width 0.9 m · slope 9% · 1 crossing(s), ramp no · 1 courtesy yield(s) · 1.9 min · narrow 0.9 m, steep 9%, crossing without curb ramp (BLOCKER)
- Market front                 score  74.00  good     260 m · width 1.4 m · slope 3% · 2 crossing(s), ramp yes · 4 courtesy yield(s) · 4.2 min · tight 1.4 m, crowded
- Bakery block                 score 100.00  good     180 m · width 2.4 m · slope 2% · 1 crossing(s), ramp yes · 1 courtesy yield(s) · 2.5 min
- Park edge                    score 100.00  good     340 m · width 3.0 m · slope 1% · 0 crossing(s), ramp yes · 1 courtesy yield(s) · 3.8 min
- Clinic door                  score 100.00  good     150 m · width 1.8 m · slope 4% · 1 crossing(s), ramp yes · 2 courtesy yield(s) · 2.3 min
metrics: distance_m=1050.00 · eta_min=14.74 · battery_after_pct=81.44 · courtesy_stops=9.00 · blockers=1.00 · route_score=83.05
note: Battery use 6.6 points for 1050 m with 9 kg payload.
note: ETA adds 25 s per crossing and 8 s per courtesy yield; segment data is yours to verify on site.
```

## Ejemplo de entrada

Consulta [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2031","porta":20310}` |
| GET | `/api/demo` | resumen de la demo determinística |
| POST | `/api/plan` | ejecuta tu escenario JSON |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Límites honestos: planificador local de rutas a partir de datos de tramos que aportas. No autoriza operar en la acera y no sustituye auditorías de accesibilidad, normas de la ciudad ni validación de seguridad peatonal.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
