<p align="center"><img src="assets/demo.gif" alt="ARA 2031 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2031 logo" width="120"></p>

# ARA 2031 — Planejador de Robô de Entrega em Calçada

**Rampas de meio-fio, travessias e paradas de cortesia — uma rota educada, planejada trecho a trecho.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2031/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 2031 pontua cada trecho de calçada de uma rota de entrega (largura, inclinação, travessias, rampas, fluxo de pedestres), estima o tempo com travessias e paradas de cortesia, o uso de bateria, e sinaliza bloqueios antes de o robô sair.

- Cálculo real do domínio a partir do seu cenário JSON — sem matemática de fachada
- Dashboard escuro premium único (vidro, neon pontual, números grandes) feito para este agent
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 2031](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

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

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2031","porta":20310}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/plan` | rode seu cenário JSON |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Limites honestos: planejador local de rotas a partir de dados de trechos fornecidos por você. Não autoriza operação em calçada e não substitui auditorias de acessibilidade, regras da cidade nem validação de segurança de pedestres.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
