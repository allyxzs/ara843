# Changelog

## 1.0.0 — 2026-12-16

- Primeira versão do ARA 843 Motion Graphics (família 8xx Criação & Mídia).
- Timeline de keyframes por elemento/propriedade (x, y, opacidade,
  escala, rotação) com 6 easings: linear, ease-in, ease-out,
  ease-in-out, back-out e bounce-out.
- Geração de SVG animado em SMIL (`<animate>`/`<animateTransform>`) e
  em CSS (`@keyframes` + cubic-bezier), sempre em loop.
- Cena descrita em JSON (parser próprio, sem crates), validação de
  formas/cores/keyframes e exportação da especificação para handoff.
- Mesa de luz de animador em 127.0.0.1:8430: acetatos empilhados nos
  pinos de registro, onion skin, régua de timeline com playhead.
