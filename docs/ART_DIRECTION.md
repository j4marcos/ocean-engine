# Direção de arte e arquitetura

## O que as 13 referências têm em comum
| Traço | Como é reproduzido |
|---|---|
| Manchas de tinta com borda dura, sem gradiente liso | Atlas de pinceladas gerado em Rust quebra o limiar de luz em todo material |
| Contorno raro: figura e grandes silhuetas | Cada material grava seu tipo no stencil (macio, cenário, herói). O pós só traça os dois últimos, com pressão variável, na cor do próprio objeto e sumindo entre 30 e 170 m. Folha, grama, nuvem e água nunca têm traço |
| Cumulus gigantes, topo creme e base azul-acinzentada | Puffs 3D opacos (alpha scissor), 4 tons, dá para voar entre eles |
| Sombra nunca é preta, vai para azul/turquesa | Cor de sombra por paleta, nunca `albedo * 0.x` |
| Distância vira azul saturado e depois clareia | Névoa em dois estágios |
| Figura pequena diante de vista enorme | Mago em terceira pessoa, mapa de 12 km |

## Lugares (cada um vem de uma referência)
Cidade-castelo no platô, vila de telhados vermelhos, pico gêmeo nevado, árvore anciã no
lago-espelho, floresta musgosa, lagoa de lótus, ruínas de cristal, torres de pedra no delta,
farol, templo em arcos.

## Orçamento (RTX 3050 Laptop, 1080p): 120 FPS = 8,3 ms
- Terreno: CDLOD em Rust, 1 draw call, morph no vertex shader.
- Árvores: malha perto, impostor de atlas longe, tinta no terreno além disso.
- Sombra do relevo: mapa de "teto de sombra" calculado em Rust em outra thread.
- Sombra dinâmica (CSM) só perto da câmera.
- Grama: três anéis de tufos até 420 m, com a cor do chão onde nascem; some por afinamento, não por corte.
- LOD das árvores: a malha cheia encolhe dois terços das cartas até virar a malha média, que se dissolve no impostor.
- Casas: perto têm interior mobiliado; além de 42 m só o casco; além de 130 m poucas pinceladas chapadas.
- Resolução dinâmica no desktop (55 a 100% de 1080p) para manter a GPU abaixo de 7,3 ms.
- A água copia a tela, então é desligada quando o relevo esconde toda margem.
- Nuvens opacas: o early-Z evita overdraw de volumétrico.
- Tudo é procedural: nenhum asset de terceiros.
- Colisão: caixas e cilindros por construção em grade de 16 m (`rust/src/solids.rs`); o mago desliza e sobe, a câmera encurta ou vai para o alto.

## Medição (RTX 3050 Laptop, janela 1920x1080, vsync desligado, resolução interna dinâmica)
| Cena | Média | 1% low | Pior quadro | Resolução interna no fim |
|---|---|---|---|---|
| andar na cidade | 150 | 132 | 9,2 ms | 80% |
| andar na vila | 153 | 134 | 9,2 ms | 80% |
| andar na floresta antiga | 148 | 123 | 8,7 ms | 55% |
| passeio voando, 40 s | 156 | 128 | 10,8 ms | 90% |

Os 120 dependem da resolução dinâmica: com 100% fixos a floresta antiga ficou em 104 de média.

## Defeitos conhecidos
- Neve e rocha do pico ainda lembram camuflagem de perto.
- Cachoeiras são fitas planas.
- Troncos têm colisão a pé; em voo as copas são atravessáveis.
- Floresta antiga usa a menor resolução interna; é a cena sem folga.
- No navegador o desempenho depende muito da GPU que ele escolhe; a meta de 120 vale para o desktop.
