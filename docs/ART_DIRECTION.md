# Direção de arte e arquitetura

## O que as 13 referências têm em comum
| Traço | Como é reproduzido |
|---|---|
| Manchas de tinta com borda dura, sem gradiente liso | Atlas de pinceladas gerado em Rust quebra o limiar de luz em todo material |
| Contorno a nanquim fino e irregular | Bordas de profundidade no compute de pós + casco invertido no personagem |
| Cumulus gigantes, topo creme e base azul-acinzentada | Puffs 3D opacos (alpha scissor), 4 tons, dá para voar entre eles |
| Sombra nunca é preta, vai para azul/turquesa | Cor de sombra por paleta, nunca `albedo * 0.x` |
| Distância vira azul saturado e depois clareia | Névoa em dois estágios |
| Figura pequena diante de vista enorme | Mago em terceira pessoa, mapa de 12 km |

## Lugares (cada um vem de uma referência)
Cidade-castelo no platô, vila de telhados vermelhos, pico gêmeo nevado, árvore anciã no
lago-espelho, floresta musgosa, lagoa de lótus, ruínas de cristal, torres de pedra no delta,
farol, templo em arcos.

## Orçamento (RTX 3050 Laptop, 1080p): 60 FPS = 16,6 ms; alvo < 12 ms
- Terreno: CDLOD em Rust, 1 draw call, morph no vertex shader.
- Árvores: malha perto, impostor de atlas longe, tinta no terreno além disso.
- Sombra do relevo: mapa de "teto de sombra" calculado em Rust em outra thread.
- Sombra dinâmica (CSM) só perto da câmera.
- Nuvens opacas: o early-Z evita overdraw de volumétrico.
- Tudo é procedural: nenhum asset de terceiros.
