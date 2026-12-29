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
farol sobre a rebentação, templo em arcos, mirante com hera, terraço de pedra, igreja no morro.

## Caminhos
`rust/src/roads.rs` traça as estradas antes de plantar casas e árvores: busca de menor esforço, com
rampa limitada. A ponte sai de um túnel que atravessa o morro (vala no relevo, abóbada e uma tampa com o
desenho original do morro) e chega ao portão da cidade, de onde uma avenida sobe até o castelo. Casa nenhuma nasce sobre estrada.

## Orçamento (RTX 3050 Laptop, 1080p): 120 FPS = 8,3 ms
- Terreno: CDLOD em Rust, 1 draw call, morph no vertex shader.
- Árvores: malha perto, impostor de atlas longe, tinta no terreno além disso.
- Sombra do relevo: mapa de "teto de sombra" calculado em Rust em outra thread.
- Sombra dinâmica (CSM) só perto da câmera.
- Grama: três anéis de tufos até 420 m, com a cor do chão onde nascem; some por afinamento, não por corte.
- LOD das árvores: a malha cheia encolhe dois terços das cartas até virar a malha média, que se dissolve no impostor.
- Casas: perto têm interior mobiliado; além de 42 m só o casco; além de 130 m poucas pinceladas chapadas.
- Resolução dinâmica no desktop (72 a 100% de 1080p; abaixo disso o cenário distante perdia definição) para manter a GPU abaixo de 7,3 ms.
- Lótus e folhas: malha cheia só até 95 m, depois uma dúzia de pétalas.
- Floresta fechada: sombra dinâmica até 150 m em vez de 300, porque a copa esconde o resto.
- A água copia a tela, então é desligada quando o relevo esconde toda margem.
- Nuvens opacas: o early-Z evita overdraw de volumétrico.
- Tudo é procedural: nenhum asset de terceiros.
- Colisão: caixas e cilindros por construção em grade de 16 m (`rust/src/solids.rs`); o mago desliza e sobe, a câmera encurta ou vai para o alto.

## Medição (RTX 3050 Laptop, janela 1920x1080, vsync desligado, resolução interna dinâmica)
| Cena | Média | 1% low | Pior quadro | Resolução interna no fim |
|---|---|---|---|---|
| passeio, trecho 0 (cidade) | 151 | 125 | 13,9 ms | 92% |
| passeio, trecho 9 (floresta antiga) | 136 | 113 | 12,4 ms | 72% |
| passeio, trecho 20 | 160 | 129 | | 100% |
| passeio, trecho 24 (cristais) | 156 | 136 | 10,2 ms | 72% |
| passeio, trecho 28 (lagos, o mais pesado) | 124 | 112 | | 72% |

A média passa de 120 em todos os trechos medidos, mas o 1% mais lento cai para 112 nos dois mais pesados.

## Defeitos conhecidos
- Neve e rocha do pico ainda lembram camuflagem de perto.
- Cachoeiras são fitas planas.
- Troncos têm colisão a pé; em voo as copas são atravessáveis.
- Floresta antiga e lagoa usam a menor resolução interna; são as cenas sem folga.
- A hera de perto mostra folhas angulosas.
- No navegador o desempenho depende muito da GPU que ele escolhe; a meta de 120 vale para o desktop.
