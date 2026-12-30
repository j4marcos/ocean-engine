# Direção de arte

Guia de estilo do Ocean Engine. O quadro de referências está em [BOARD.md](BOARD.md). A avaliação mais recente está em [critica_r5.md](../reports/critica_r5.md).

## A ideia em uma frase
Um velho mago sozinho diante de um mundo imenso, antigo e belo, pintado à mão.

**Gênero: high fantasy, com elementos entre o high e o dark fantasy.** Não é cartoon.
- Proporção real, sem formas infladas, sem miniatura de brinquedo.
- Arquitetura gótica e românica com estrutura e ornamento de verdade: contraforte, arquivolta, rendilhado, capitel, ferro forjado.
- Tudo tem idade: pedra gasta, escorrido, musgo, ferrugem, remendo.
- Escala que diminui a pessoa, mistério nos vãos, sombra funda com poucos acentos fortes de luz.
- As 13 imagens-alvo mandam na cor e no clima. Cena clara continua luminosa: o sombrio está na idade e na escala, não em sujar a cor.

"Poucas pinceladas" é técnica de pintura: valores agrupados e detalhe no ponto de interesse. O projeto de cada peça é completo.

## Roteiro de cor
Cada hora tem uma cor dominante, uma oposta em pouca quantidade e um ponto de luz. Valores em `rust/src/palette.rs`.

| Hora | Luz | Sombra | Céu | Acento | Quadros |
|---|---|---|---|---|---|
| Meio-dia | creme morno | azul-petróleo | azul profundo, cúmulos creme | telhado vermelho, azul do mago | 17-51-27, 18-23-54, 18-33-20, 18-34-32 |
| Tarde dourada | dourado | azul-acinzentado | azul forte, nuvem marfim | tapete e telha | 18-29-45 |
| Pôr do sol | laranja | violeta | azul no alto, lilás, amarelo no horizonte; nuvens partidas cobrem metade | borda de nuvem acesa | 18-33-43, 18-36-34 |
| Noite | luar azul-verde | azul-marinho | estrelas, Via Láctea, nuvem rosada | âmbar dos lampiões, rosa dos lótus e cristais | 18-27-11, 18-36-56, 18-37-17 |
| Esmeralda | amarelo-esverdeado | turquesa escuro | turquesa | limão no musgo; telhado vira areia | 17-54-42, 18-31-10, 18-35-54 |

Regras: o azul do manto não aparece em mais nada grande. Vermelho só em telhado, tapete e flor. No máximo 10% da tela em cor pura.

## Luz
- Três valores por quadro: primeiro plano escuro, meio com o assunto, fundo claro. Na floresta e nos cristais, a claridade fica **atrás** do assunto.
- Sombra de nuvem em manchas largas: o vale é parte sombra, parte clareira. Luz igual em tudo é erro.
- Sombra nunca é preta: vai para petróleo ou violeta. Vão de porta e de contraforte pode chegar perto do escuro.
- Lampião, vela e janela são âmbar, pequenos e contados.
- Ao longe: primeiro azul saturado, depois claro.

## Linha
- Só na figura e em grandes silhuetas próximas. Cor do próprio objeto escurecida, espessura variável, some entre 30 e 170 m.
- Nunca em nuvem, folha, grama ou água.

## Pincel
- Mancha com borda dura e, em alguns trechos, borda perdida. Sem degradê liso.
- Tamanho da pincelada por distância: até 8 m, 5 a 15 cm; até 40 m, 30 a 60 cm; até 150 m, uma cor por plano; depois, uma cor por objeto com luz e sombra.
- Detalhe fino só no ponto de interesse. Telha, tijolo e folha aparecem em grupos perto da borda da luz.
- Pintado à mão, nunca low poly: nenhuma quina visível em curva.

## Composição
- Primeiro plano grande encostado numa borda, assunto num terço, vista funda.
- Horizonte no terço de cima (vista de altura) ou no de baixo (céu como assunto). Nunca no meio.
- O mago fica de costas ou de meio perfil, olhando para o que o quadro mostra.
- Lente: 42 a 52° em paisagem, 17 a 33° para aproximar o fundo, 62° em interior.
- Os 13 quadros estão em `DUPLAS` (`game/main.gd`). Para refazer: `./run.sh duplas=PASTA` ou `./run.sh view=05_templo`.
- No jogo a pé, a câmera mostra o corpo inteiro, com o mago um pouco à esquerda.

## Formas e materiais
| Material | Luz | Sombra | Como envelhece |
|---|---|---|---|
| reboco | `#f0e4ca` | `#8f95a0` | cai junto ao chão e mostra pedra |
| pedra | `#d8c8a8` | `#6d7c86` | quina lascada, escorrido sob cornija |
| telha | `#c9714a` | `#7a4048` | peças trocadas, musgo na borda |
| ardósia | `#6f8c98` | `#34505f` | líquen claro |
| madeira | `#8a6040` | `#46323a` | fenda, prego, topo cinza |
| ferro | `#5a666c` | `#262f3a` | ferrugem no encaixe |
| musgo | `#a8c83a` | `#1f5a38` | lado da sombra e juntas |

Cada peça tem 25% luz, 50% meio-tom e 25% sombra, com o pé mais escuro e frio.

## Som
Tudo sintetizado por `rust/examples/audio.rs`, sem gravação. A mixagem está em `game/audio.gd`.
- **O lugar canta primeiro.** Vento, mar, folhas, grilos e vozes ao longe formam a base. A música entra e sai, com silêncio longo entre as entradas.
- **Música em três camadas** dos mesmos doze compassos: cordas e coro (base solene, em ré menor), harpa e flauta (dia e estrada), celesta com voz grave (noite, floresta antiga, cristais). Termina em acorde maior: o mundo é sombrio, mas não triste.
- **Som do mago:** passo muda com o chão (grama, pedra, tábua, terra, água), a vassoura sopra ao montar e zune com a velocidade, o gato espírito mia baixo ao aparecer.
- **Escala:** sino grave e eco longo perto de pedra grande.
- Ambiente entre -23 e -30 dB, música por volta de -25 dB, passos por cima. Nada passa de -1 dB. Volume em `-` e `=`, mudo em `M`.

---

# Arquitetura e desempenho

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
| passeio, trecho 0 (cidade) | 156 | 121 | 12,0 ms | 85% |
| passeio, trecho 9 (floresta antiga) | 158 | 134 | 10,1 ms | 92% |
| passeio, trecho 20 | 160 | 129 | | 100% |
| passeio, trecho 24 (cristais) | 156 | 136 | 10,2 ms | 72% |
| passeio, trecho 28 (lagos) | 154 | 134 | 11,8 ms | 72% |

Trechos 0, 9 e 28 medidos de novo na v1.0.0; os outros são da v0.3.0. A média e o 1% mais lento passam de 120 em todos.

## Defeitos conhecidos
- Neve e rocha do pico ainda lembram camuflagem de perto.
- Cachoeiras são fitas planas.
- Troncos têm colisão a pé; em voo as copas são atravessáveis.
- Floresta antiga e lagoa usam a menor resolução interna; são as cenas sem folga.
- A hera de perto mostra folhas angulosas.
- No navegador o desempenho depende muito da GPU que ele escolhe; a meta de 120 vale para o desktop.
