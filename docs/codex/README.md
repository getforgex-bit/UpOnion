# Colaboración con Codex (puente humano)

Codex no tiene acceso directo a esta sesión. El flujo es:

1. Claude deja un prompt autocontenido en `docs/codex/prompts/CX-NN-*.md` y lo sube a la rama
   de integración `ccr-0becd2d1-6ljq2l`.
2. Tú (usuario) abres Codex sobre el repo `getforgex-bit/UpOnion`, partiendo de esa rama, y pegas
   el contenido del prompt **completo**.
3. Codex trabaja y entrega en la rama indicada en el prompt (`codex/cx-NN-…`). Sube esa rama.
4. Avisas a Claude: "CX-NN listo en `codex/cx-NN-…`".
5. Un subagente Haiku revisa el diff contra los criterios del prompt y `docs/CONTRACT.md`;
   Claude integra en `ccr-0becd2d1-6ljq2l`, corre tests y Playwright y te informa.

| Prompt | Tema | Cuándo | Paralelo con |
|---|---|---|---|
| CX-01 | Dirección de arte + renderer del mundo | ✅ Integrado (`codex/cuaderno-artesanal`) | CX-02 |
| CX-02 | UI y pantallas | ✅ Integrado (`codex/cuaderno-artesanal`) | CX-01 |
| CX-03 | Juice: audio, vibración, efectos | ✅ Integrado (`codex/cuaderno-artesanal`) | CX-01, CX-02 |
| CX-04 | Revisión cruzada del core Rust y del balance | **Ya** (`docs/codex/prompts/CX-04-revision-cruzada.md`) | — |

Si Codex necesita algo fuera de sus carpetas (un campo nuevo en el snapshot, un evento…), lo
escribe en `docs/codex/requests.md` en su entrega; Claude lo implementa en Rust.
