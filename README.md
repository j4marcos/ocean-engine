# Ocean Engine: demo visual

Mundo de fantasia voável, pintado em tempo real. Motor em Rust (GDExtension) com render no Godot 4.8.

```bash
./run.sh          # compila e abre
./run.sh tour     # passeio guiado
```

Precisa do Godot 4.8 em `tools/godot/godot` (ou `GODOT=/caminho/godot`) e do Rust 1.94+.

| Tecla | Ação |
|---|---|
| clique | captura o mouse |
| WASD, Espaço/Ctrl | voar, subir/descer |
| Shift | acelerar |
| 1 a 5 | meio-dia, tarde dourada, pôr do sol, noite, esmeralda |
| T | liga/desliga o passeio |
| roda do mouse | distância da câmera |
| H, P, F11 | HUD, filtro de pintura, tela cheia |

`shots.sh DIR` renderiza as vistas de referência, `record.sh` grava vídeo em `videos/`, `bench.sh` mede desempenho real.
Decisões de arte e técnica: [docs/ART_DIRECTION.md](docs/ART_DIRECTION.md).
