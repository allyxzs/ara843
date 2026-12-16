# ARA 843 · Motion Graphics

![Demonstração do ARA 843](assets/demo.gif)

<p align="center"><img src="assets/logo.svg" width="140" alt="Logo do ARA 843"></p>

> **Keyframes com easing virando SVG animado — na mesa de luz, sem sair da sua máquina.**

O ARA 843 é um agente local de motion graphics para marcas, vídeos e
interfaces: você descreve a cena em JSON (elementos + trilhas de
keyframes com easing) e ele gera um **SVG animado em loop** — em SMIL
(`<animate>`/`<animateTransform>`) ou em CSS (`@keyframes` +
cubic-bezier) — além da **especificação da cena** em JSON para handoff
a quem for montar o vídeo ou a interface. Tudo roda localmente, sem
crates externas, sem rede e sem telemetria.

## O que ele faz

- **Timeline de keyframes** por elemento e propriedade (`x`, `y`,
  `opacidade`, `escala`, `rotacao`), com interpolação e clamp fora do
  intervalo.
- **6 curvas de easing** implementadas no núcleo: `linear`, `ease-in`,
  `ease-out`, `ease-in-out`, `back-out` (ultrapassa e assenta) e
  `bounce-out` (quica até parar) — cada uma com o equivalente CSS.
- **SVG animado SMIL e CSS**, determinístico byte a byte para a mesma cena.
- **Validação da cena**: formas, cores `#RRGGBB`, ids únicos, keyframes
  em ordem e dentro da duração — erro claro em vez de SVG quebrado.
- **Especificação exportável**: palco, duração, quadros a 30 fps e cada
  trilha com easing e keyframes, pronta para o próximo passo do fluxo.
- **Mesa de luz de animador** no navegador: folhas de acetato
  translúcidas empilhadas nos pinos de registro, fantasmas de onion
  skin, régua de timeline com losangos de keyframe e playhead andando.

## Exemplo (demo determinística)

```console
$ ./bin/ara843 demo
ARA 843 · Motion Graphics — demo determinística (2026-12-16)
Cena "Vinheta da marca ARA" · 800×450 · 4s em loop · 4 elementos · 10 trilhas · 30 keyframes
  circulo (circulo, #e4572e):
    x          back-out     0s→120  1.2s→300  4s→300
    escala     back-out     0s→0.2  1.2s→1  4s→1
    opacidade  ease-out     0s→0  0.6s→1  4s→1
  barra (barra, #1d7874):
    escala     ease-in-out  0.8s→0  2.4s→1  4s→1
    opacidade  linear       0.8s→0  1.2s→1  4s→1
  titulo (texto, #293241):
    y          ease-out     1s→300  2.2s→240  4s→240
    opacidade  ease-out     1s→0  2s→1  4s→1
  selo (retangulo, #f2b705):
    rotacao    bounce-out   2s→-90  3.6s→12  4s→12
    y          bounce-out   2s→40  3.6s→110  4s→110
    opacidade  linear       2s→0  2.4s→1  4s→1
Amostra em t=2s:
  circulo    x=300 y=225 opacidade=1 escala=1 rotacao=0
  barra      x=400 y=300 opacidade=1 escala=0.9375 rotacao=0
  titulo     x=400 y=240.2778 opacidade=1 escala=1 rotacao=0
  selo       x=660 y=40 opacidade=0 escala=1 rotacao=-90
SVG SMIL: 2056 bytes · SVG CSS: 2834 bytes
```

Gerando a partir da sua cena (veja `exemplo/cena.json`):

```console
$ ./bin/ara843 gerar exemplo/cena.json --svg vinheta.svg --spec vinheta.json
$ ./bin/ara843 gerar exemplo/cena.json --css --svg vinheta-css.svg
```

Uma cena é JSON simples — keyframes como pares `[tempo, valor]`:

```json
{"nome": "Abertura", "largura": 1280, "altura": 720, "duracao": 3,
 "fundo": "#101820",
 "elementos": [{"id": "selo", "forma": "circulo", "cor": "#f2b705",
   "x": 640, "y": 300, "largura": 220, "altura": 220,
   "trilhas": [{"propriedade": "escala", "easing": "back-out",
                "keyframes": [[0, 0.1], [0.9, 1], [3, 1]]}]}]}
```

Formas: `circulo`, `retangulo`, `barra`, `texto` (com `rotulo`).

## A mesa de luz

![Print da mesa de luz do ARA 843](assets/print.png)

```console
$ ./bin/ara843 serve
ARA 843 Motion Graphics em http://127.0.0.1:8430 (Ctrl+C para parar)
```

Troque o easing e a duração, gere no acetato, baixe o SVG animado e
confira a especificação — os fantasmas por baixo são o onion skin dos
quadros anteriores, como numa mesa de luz de verdade.

## Timeline e curvas de easing

![Gráfico da timeline da demo e das curvas de easing](assets/grafico.svg)

## Como rodar

Requer Rust/cargo (sem crates externas — nada é baixado).

```console
$ ./bin/ara843 demo            # vinheta de marca determinística
$ ./bin/ara843 demo --json     # idem, em JSON (com o SVG embutido)
$ ./bin/ara843 gerar exemplo/cena.json --svg saida.svg --spec spec.json
$ ./bin/ara843 grafico assets/grafico.svg
$ ./bin/ara843 serve           # mesa de luz em 127.0.0.1:8430
$ ./bin/ara843 --version
```

Ou pelos atalhos do `Makefile`: `make build`, `make test`, `make demo`,
`make grafico`, `make serve`, `make assets`, `make check`.

## API local

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara843","porta":8430}` |
| `GET /api/demo` | cena da demo: amostras, SVG SMIL e especificação |
| `POST /api/gerar` | cena completa em JSON, ou `{"easing":"bounce-out","duracao":6}` para a variante da demo |

## Testes

```console
$ cargo test
```

13 testes de integração cobrem as curvas de easing (pontas, overshoot
do back-out), interpolação/clamp de trilhas, amostragem da demo,
determinismo, SVG SMIL/CSS, especificação, validação de cenas ruins,
a cena de exemplo, o gráfico e o servidor (health/demo/POST/página).

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1:8430`,
nenhuma cena sai da máquina, sem CDN, sem telemetria e sem dependências
externas. O SVG gerado é um arquivo seu, para usar onde quiser.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
