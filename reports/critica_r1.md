# Crítica da rodada 1

Máquina: notebook, RTX 3050 6GB, 1920x1080, escala 1.0. Material: 16 vistas, 4 vídeos (`videos/r1_passeio_1..4.mp4`), 6 benchmarks válidos.
Os segundos citados são os do vídeo; os primeiros 2 a 3 s são a tela de carregamento. Referências citadas pela hora do arquivo (ex.: 18-31-10).

## Notas

| Item | Nota | Motivo curto |
|---|---|---|
| Estilo | 6/10 | Paleta, nuvens, cidade e vale já convencem. Floresta, cristais, pilares e mago ainda parecem low-poly, longe de "idêntico". |
| Animação | 4/10 | Capa e água são fluidas, mas a câmera do passeio entra em árvore e montanha e perde o mago. |
| Desempenho | 9/10 | 145 a 174 FPS de média. Uma rodada teve engasgos no ponto 21. |

## Desempenho

| Passeio | FPS médio | 1% low | 0,1% low | Pior quadro | Quadros > 16,67 ms | Onde |
|---|---|---|---|---|---|---|
| tour=0 | 174,5 | 108,2 | 61,3 | 19,8 ms | 4 de 4362 | ponto 2 |
| tour=10 | 144,9 | 125,1 | 114,5 | 9,4 ms | 0 de 3622 | nenhum |
| tour=20 | 151,5 | 47,4 | 26,8 | 44,4 ms | 75 de 3788 | os 40 registrados: 5 no ponto 20, 35 no 21 |
| tour=20, repetição | 168,7 | 82,3 | 62,6 | 18,2 ms | 3 de 4216 | ponto 21 |
| tour=28 | 149,5 | 102,5 | 54,3 | 29,2 ms | 7 de 3737 | pontos 28 e 30 |
| tour=28, repetição | 149,1 | 117,4 | 78,4 | 13,5 ms | 0 de 3729 | nenhum |

GPU mediana de 5,6 a 6,7 ms. Nos engasgos a GPU ficou no máximo em 12,6 ms, então a suspeita é CPU ou streaming.
A diferença entre as duas rodadas de tour=20 pode ser interferência de outro programa: a máquina estava em uso. O ponto 21 aparece nas duas.

## Defeitos (bugs), por impacto

1. **Câmera e mago atravessam a floresta.** r1_passeio_2, 4,5 a 9,5 s: cerca de 5 s de tela tomada por folhas, mago quase sempre invisível. Também 29,5 e 31,5 s, e r1_passeio_1, 12,0 a 13,0 s. Na vista `floresta_musgo` o mago está dentro da forquilha de uma árvore. Mudar: a altura do passeio é medida do solo; medir do topo das copas nos pontos 0 a 1 e 10 a 13, ou abrir um corredor sem árvores em torno da curva. Além disso, esconder com fade as árvores entre a câmera e o mago.
2. **Câmera entra na montanha.** r1_passeio_3, 36,0 a 37,5 s (saída do vale de cristais, pontos 22 a 23): textura esticada em tela cheia e, em 36,5 s, vê-se o mundo por dentro do terreno. Mudar: amostrar o solo ao longo da curva inteira, não só nos pontos, e elevar a curva; puxar a câmera para perto do mago quando houver terreno no caminho.
3. **Mago sai do quadro.** r1_passeio_1, 13,5 s; r1_passeio_2, 4,2 s (some por cima, com a capa virada) e 10,5 a 11,5 s (some por baixo); r1_passeio_3, 23,0 a 26,0 s, várias vezes. A trava da câmera no solo a empurra para cima sem corrigir a mira. Mudar: suavizar essa trava e, depois dela, girar a câmera para manter o mago na área segura; limitar a velocidade vertical do mago.
4. **Árvores ficam pretas na troca de LOD.** r1_passeio_2, 16,8 a 17,5 s à direita; também 12,5 a 19,5 s; na vista `farol`, árvore à direita. O fade pontilhado parece ser lido pelo contorno como borda, e a copa vira uma mancha preta por cerca de meio segundo. Mudar: não desenhar tinta em pixels em fade (máscara) ou apagar o contorno antes de começar o fade.
5. **Serrilhado forte.** Todas as vistas; pior em chapéu, ponte e torres (`mago`, `castelo_golfo`). Os contornos têm degraus de pixel. As referências têm linha limpa. Mudar: AA depois da pintura (SMAA ou FXAA) e linha com borda suave. Há folga de GPU.
6. **Reflexo da água some nas laterais.** r1_passeio_4, 3,0 a 7,0 s: faixas verticais claras à esquerda e à direita do lago. Também em `arvore_ancia`. Contradiz 18-33-43. Mudar: onde faltar reflexo de tela, usar cor de margem/céu coerente, com transição larga e irregular.
7. **Cristais parecem soltos na parede.** `cristais` e r1_passeio_3, 24 a 35 s: base cortada reta, sem rocha nem sombra. Mudar: enterrar a base, alinhar à normal e pôr pedras em volta.
8. **Capitéis dos pilares quebrados.** `pico_gemeo`: as lajes sobre os pilares aparecem como placas finas soltas, com vãos. Mudar: fechar a malha do capitel.
9. **Passeio iniciado no meio usa a hora errada.** r1_passeio_4 começa no lago da árvore com luz de dia, e o ponto 26 pede pôr do sol. O mesmo em r1_passeio_2, em que o ponto 10 pede a hora 4. A hora só muda ao chegar num ponto. Mudar: `start_tour` aplicar a última hora definida até o ponto inicial.

## Diferenças de estilo, por impacto

10. **Floresta não é a da referência.** `floresta_musgo` contra 17-54-42: gramado aberto com árvores finas e copas de folhas gigantes. Faltam galhos em arco com musgo, fundo turquesa luminoso, samambaias e trilha de pedra. Mudar: troncos grossos retorcidos, folhas 3 a 4 vezes menores, névoa turquesa clara ao fundo e manchas de sol.
11. **Vale de cristais vazio.** `cristais` contra 18-37-17: tudo azul-esverdeado, gramado liso, cristais de cor chapada. Faltam ruínas, escadaria, colunas, cipós, roxo no ambiente e luz dos cristais nas pedras. Mudar: ambiente roxo, luz rosada em volta de cada grupo, facetas com linha e brilho interno, e o cenário de ruínas.
12. **Mago simples demais.** `mago` contra 18-31-10 e 17-51-27: capa é uma placa azul, cabelo um bloco, chapéu facetado, botas em cápsula. Mudar: dobras desenhadas em tinta, mechas no cabelo, chapéu amassado com mais polígonos, luz quente de recorte.
13. **Pinceladas iguais em tudo.** `pico_gemeo`, `lagoa_lotus`: pedra, pilar e penhasco recebem as mesmas manchas, que parecem camuflagem. As referências usam planos grandes e detalhe só em alguns pontos (18-29-45). Mudar: manchas maiores e menos contraste em áreas calmas; no pilar, ornamentos e juntas.
14. **Noite sem luzes.** `noite_castelo` contra 18-27-11: só o castelo brilha; a cidade tem pontos brancos fracos e a costa está apagada. A Via Láctea é uma mancha branca estourada. Mudar: janelas e ruas âmbar, luzes no vale, e Via Láctea com menos brilho e mais estrelas.
15. **Cidade uniforme.** `cidade_ponte` e `castelo_golfo` contra 18-31-10: tapete de telhados iguais num platô plano. Mudar: variar altura e tom dos telhados, mais torres, árvores entre bairros, ruas e terraços; bordas do penhasco com casas, vegetação e quedas-d'água.
16. **Árvore anciã pequena e fechada.** `arvore_ancia` contra 18-33-43: copa em tufos sólidos, com colinas atrás. Mudar: árvore cerca de 2 vezes maior, copa com furos de luz, horizonte baixo, amarelo forte atrás do tronco e nuvens com borda dourada.
17. **Nuvens com círculos visíveis.** r1_passeio_1, 19,5 a 32 s à esquerda: na sombra surgem anéis claros, revelando as esferas. Em `alto`, no canto superior esquerdo, há contorno preto na nuvem. Mudar: tirar a borda clara no lado de sombra e nunca aplicar tinta em nuvem.
18. **Mar com riscos soltos.** `castelo_golfo`, r1_passeio_1, 28 a 37 s: traços brancos retos e grandes, sem forma de onda; o trecho tem quase 10 s de mar vazio. Contradiz 18-35-54. Mudar: espuma em rede junto às pedras, traços menores e curvos ao longe, e barcos, ilhas ou gaivotas na rota.

## O que está bom e não deve mudar

- Vale com vila, campos e rio (`vila_vale`, r1_passeio_4 de 24 a 37 s): o melhor trecho, próximo de 18-34-32.
- Composição do castelo no golfo, com ponte e baía.
- Formas e cores das nuvens de dia, fora os anéis.
- Paleta de dia e a transição de dia para noite.
- Pinceladas presas ao mundo: nos quadros consecutivos que olhei (montanha e chão da floresta) não deslizam nem piscam.
- Movimento da capa: contínuo, sem saltos. Em r1_passeio_4 não achei salto entre quadros vizinhos.
- Gato e lanterna no cajado.
- Folga de GPU: dá para gastar em AA e folhagem.

## Problemas nas ferramentas

- `record.sh` falha nesta máquina: falta o elemento `h264parse` do GStreamer, e o AVI é apagado junto. Gravei com uma cópia no meu scratchpad, sem esse elemento (`x264enc ! "video/x-h264,stream-format=avc,alignment=au" ! mp4mux`).
- Sem `--disable-vsync` uma gravação caiu para cerca de 5 quadros por segundo; com a opção, terminou em 2 min. A causa provável é a janela coberta.
- Com quantizer 20 os vídeos ficaram com 535 a 878 MB cada. Recomprimi os quatro com quantizer 28.

## O que não testei

- Voo livre com teclado e mouse, e o turbo com Shift.
- Trechos do passeio que os quatro vídeos não alcançam: 5 a 9, 14 a 19, 23 a 27 e 33 a 38, aproximadamente.
- Floresta na hora 4 e árvore ao pôr do sol em movimento: só em imagem parada.
- O PC desktop da tailnet.
- Quadros a 60 fps dos vídeos 1 e 3: neles olhei 2 quadros por segundo. A busca automática de saltos foi só no vídeo 4.
