# Crítica da rodada 2

Máquina: notebook, RTX 3050 6GB, 1920x1080, escala 1.0.
Material: 16 vistas, 14 clipes de 40 s (`videos/r2_passeio_01..14.mp4`), 21 benchmarks válidos.
Os segundos citados são os do vídeo; os primeiros 2,5 a 3 s são a tela de carregamento. Referências citadas pela hora do arquivo.
Os trechos "Causa" vêm de leitura do código; não foram testados com uma correção.

## Notas

| Item | r1 | r2 | Motivo curto |
|---|---|---|---|
| Estilo | 6 | 6,5 | Dia, vila, castelo e pôr do sol subiram. A névoa turquesa e a cidade noturna estouradas são defeitos novos e grandes. |
| Animação | 4 | 7 | Voo contínuo, mago sempre no quadro, nenhuma colisão vista. Falta interesse: o passeio não desce nas melhores cenas. |
| Desempenho | 9 | 9 | 125 a 206 FPS de média. Engasgo intermitente de até 102 ms em 2 das 16 rodadas do passeio. |

## Cobertura do passeio

O passeio tem 39 pontos e dura cerca de 433 s (estimativa pela curva e pelas velocidades). Os 8 pontos pedidos deixariam buracos, então gravei 14 clipes, com sobreposição estimada em todos.

| Clipe | Início | Clipe | Início | Clipe | Início |
|---|---|---|---|---|---|
| 01 | tour=0 | 06 | tour=18 | 11 | tour=29 |
| 02 | tour=4 | 07 | tour=21 | 12 | tour=32 |
| 03 | tour=7 | 08 | tour=23 | 13 | tour=34 |
| 04 | tour=11 | 09 | tour=25 | 14 | tour=37 (fecha a volta) |
| 05 | tour=14 | 10 | tour=27 | | |

## Os 18 itens da rodada 1

| # | Item | Estado | Evidência |
|---|---|---|---|
| 1 | Câmera e mago atravessam a floresta | Resolvido no passeio | Nenhuma ocorrência nos 14 clipes. Na floresta antiga, porém, isso vem de voar muito acima dela (defeito 1). |
| 2 | Câmera dentro da montanha | Resolvido | 05 de 30 a 40 s, 06 inteiro e 07 de 3 a 27 s passam rente à rocha sem entrar. |
| 3 | Mago sai do quadro | Resolvido | Presente em todos os quadros a 2 por segundo. |
| 4 | Árvores pretas na troca de LOD | Resolvido | 12 de 31,75 a 32,3 s a 60 fps, e vista `farol`: nenhuma árvore preta. |
| 5 | Serrilhado | Parcial | Muito melhor em `mago` e `castelo_golfo`. Ainda há degraus nos contornos de folhas e capim. |
| 6 | Reflexo some nas laterais | Parcial | O reflexo existe, mas com faixa vertical clara nas duas bordas: 10 de 9,5 a 27 s, `arvore_ancia`. |
| 7 | Cristais soltos da parede | Resolvido | `cristais`: saem do chão, com pedras na base. |
| 8 | Capitéis quebrados | Parcial | `pico_gemeo`: capitel fechado, mas o anel abaixo dele e a base têm lascas e degraus na silhueta. |
| 9 | Hora errada ao iniciar no meio | Resolvido | Os clipes 04, 05, 07, 10 e 12 abrem com a mesma luz do fim do clipe anterior. |
| 10 | Floresta diferente de 17-54-42 | Parcial | Há arco, trilha e turquesa. Falta luz verde-limão no musgo, copa fechada e volume. O passeio não a mostra. |
| 11 | Vale dos cristais vazio e verde-azulado | Parcial | Agora roxo, com ruína. Ainda é um gramado aberto, com poucos cristais e sem brilho no chão. O passeio não o mostra. |
| 12 | Mago simples demais | Parcial | Há dobras na capa. O chapéu tem um entalhe na faixa, o cabelo é uma placa, e o corpo segue liso. |
| 13 | Mesma pincelada em tudo | Parcial | Campos e mar melhoraram. Neve, pedra dos pilares e chão de mata ainda parecem camuflagem. |
| 14 | Noite sem luzes, Via Láctea estourada | Parcial | De perto ficou boa (`noite_castelo`). De longe a cidade vira um disco branco (defeito 3). A Via Láctea ainda é uma mancha. |
| 15 | Cidade uniforme em platô plano | Parcial | Telhados e torres variam. O platô continua um disco plano de densidade igual. |
| 16 | Árvore anciã pequena e fechada | Parcial | Maior e com galhos bonitos. A copa segue quase sem furos de luz, e o passeio vira a câmera para longe dela. |
| 17 | Nuvens com anéis de luz e contorno preto | Parcial | Não vi mais os anéis. O contorno preto continua: 05 de 3 a 15 s, 06 de 16 a 19,5 s, `alto`. |
| 18 | Mar com riscos retos e vazio | Parcial | Há navios. Os riscos brancos retos seguem na costa: 01 de 19,5 a 31 s. Mar quase vazio em 02 de 8 a 15 s. |

Resumo: 6 resolvidos, 12 parciais, nenhum sem mudança.

## Defeitos novos ou restantes, por impacto

1. **O passeio não visita as três melhores cenas.** Ele passa muito acima da floresta antiga (04, 3 a 40 s), do vale dos cristais (07, 3 a 20 s: só a parede rosa) e da lagoa de lótus (07 de 28 s até 08 aos 24 s). Causa provável: em `tour.rs`, `build` espalha cada pico para os dois lados com rampa de 0,30; um pico de 750 m levanta a rota por cerca de 2,5 km. Mudar: rampa de 0,8 a 1,0 na descida, picos mais baixos nos pontos 17 a 20, e um teste que exija altura máxima sobre o solo nos pontos 11 a 13, 22 e 24 a 25.
2. **Névoa turquesa pinta a montanha e apaga a floresta.** A montanha fica verde-água sob céu azul (02 de 35 s ao fim, 03 de 5 a 33 s). Depois a mata vira cor chapada com riscos pretos (03, 34 a 38 s) e a névoa some em cerca de 1 s (38,5 a 39,5 s). Causa: `zone()` mede a distância com `mix(cam.xz, wp.xz, 0.35)`, então pontos distantes entram na zona. Mudar: limitar também pela distância de `wp` ao centro, teto de opacidade perto de 0,6, e transição mais longa na altura.
3. **Cidade noturna vira um disco branco.** 08 de 22,5 a 40 s e 09 de 3 a 16 s. Causa: em `mote.gdshader` o tamanho mínimo da luz cresce com a distância (`d * 0.022`) e as luzes somam. Mudar: multiplicar o brilho por (tamanho real / tamanho usado)² e reduzir a quantidade de luzes ao longe.
4. **Contorno preto sobre a névoa.** `floresta_musgo` e 03 de 35 a 38 s parecem desenho de linha sobre fundo chapado; em 17-54-42 o fundo não tem traço. Causa: a passada de tinta usa só profundidade. Mudar: enfraquecer a tinta conforme a névoa, ou tingi-la com a cor da névoa.
5. **A árvore anciã sai de quadro na hora principal.** 10 de 9,5 a 30 s mostra 20 s de margem comum. Mudar: inverter ou zerar a órbita nos pontos 27 e 28, para a câmera apontar para a árvore contra o sol.
6. **Furos com aro preto nas folhas.** `farol`, `mago`, `arvore_ancia`: pinheiros e copas parecem ter olhos. Mudar: fechar os furos pequenos na textura da folha e não desenhar tinta dentro da copa.
7. **Contorno preto nas nuvens próximas.** 05 de 3 a 15 s; em 06 aos 18 s a nuvem é uma placa cinza lisa. Mudar: excluir nuvens da tinta e dar 2 a 3 tons à parte em sombra.
8. **Faixas claras no reflexo.** 10 de 9,5 a 27 s, perto das bordas esquerda e direita. Mudar: misturar o reflexo de tela com o do mapa de altura usando a mesma cor de margem, numa faixa mais larga.
9. **Trechos longos sem novidade.** 04 fica quase parado por 37 s; a montanha nevada ocupa 05 de 13 s até 06 aos 18 s; mar em 01 de 28 s até 02 aos 15 s. Mudar: aproximar a rota do relevo e variar zoom e lado do mago, que está fixo no terço esquerdo.
10. **Corredor sem árvores parece pista.** 03 de 15 a 20 s, 12 de 27 a 33 s, 14 de 8 a 14 s. Mudar: largura irregular, arbustos e copas baixas dentro da faixa.
11. **Rochas em cone repetidas.** 02 de 20 a 36 s e `delta_torres`: a mesma forma lisa no mar e em terra. Mudar: 3 ou 4 silhuetas, com topo quebrado e estratos.
12. **Neve e pedra em manchas.** `vila_vale`, `nuvens`, `pico_gemeo`. Em 18-29-45 a neve tem planos grandes. Mudar: pincelada 3 a 4 vezes maior na neve e baixo contraste na pedra.

Menor: ao fechar a volta há um pequeno tranco (14, 24,30 a 24,35 s; diferença entre quadros 1,4 vez a vizinhança). Quase não se nota.

## Desempenho

### No passeio, 20 s por ponto

| Ponto | FPS médio | 1% low | Pior quadro | Quadros > 16,67 ms |
|---|---|---|---|---|
| tour=0 | 125,2 | 37,7 | 102,3 ms | 63 de 2503 |
| tour=0, repetição 1 | 145,8 | 117,3 | 10,3 ms | 0 |
| tour=0, repetição 2 | 143,4 | 117,2 | 9,8 ms | 0 |
| tour=6 | 129,3 | 88,6 | 26,3 ms | 1 |
| tour=6, repetição | 130,5 | 101,1 | 12,5 ms | 0 |
| tour=11 | 164,8 | 127,4 | 17,0 ms | 3 |
| tour=11, repetição 1 | 161,6 | 45,4 | 88,4 ms | 33 de 3233 |
| tour=11, repetição 2 | 153,1 | 113,9 | 10,1 ms | 0 |
| tour=11, repetição 3 | 170,5 | 135,7 | 10,0 ms | 0 |
| tour=16 | 206,4 | 131,9 | 20,0 ms | 4 |
| tour=16, repetição | 204,8 | 176,3 | 7,2 ms | 0 |
| tour=21 | 165,8 | 136,7 | 12,7 ms | 0 |
| tour=26 | 127,6 | 111,9 | 10,9 ms | 0 |
| tour=31 | 136,8 | 110,4 | 27,1 ms | 4 |
| tour=31, repetição | 136,7 | 103,9 | 15,9 ms | 0 |
| tour=35 | 150,8 | 128,5 | 9,5 ms | 0 |

**Engasgo intermitente, causa não encontrada.** Apareceu em 2 das 16 rodadas do passeio: tour=0 (63 quadros, entre 2,1 e 6,0 s) e tour=11 (33 quadros seguidos de 22 a 88 ms no ponto 12, entre 17,8 e 18,7 s).
Nos dois casos o processo na CPU chegou a 80 a 94 ms, com a GPU em no máximo 11,2 ms. As outras rodadas dos mesmos pontos ficaram sem nenhum quadro acima de 17 ms.
Pode ser outro programa da máquina, que estava em uso, ou trabalho do próprio motor. Para separar: registrar no benchmark o tempo de cada etapa (relight, streaming, física) nos quadros acima de 16,67 ms.
No ponto 0 a média caiu de 174 (r1) para cerca de 144 FPS: a imagem ficou mais cara, ainda com folga.

### Parado, nas cenas que o passeio não visita de perto

| Vista | FPS médio | 1% low | Pior quadro | Quadros > 16,67 ms |
|---|---|---|---|---|
| floresta_musgo | 130,2 | 106,4 | 13,8 ms | 0 |
| cristais | 154,5 | 119,2 | 14,6 ms | 0 |
| lagoa_lotus | 132,1 | 106,3 | 11,5 ms | 0 |
| arvore_ancia | 125,5 | 103,0 | 11,3 ms | 0 |
| cidade_perto | 161,1 | 113,1 | 14,5 ms | 0 |

## O que ficou bom e não deve regredir

- Vila e vale de dia (11, 20 a 33 s): o trecho mais próximo das referências.
- Abertura com castelo e ponte (01, 5 a 17 s), agora com navios.
- Pôr do sol sobre a serra (06, 20 a 40 s) e as transições de hora.
- Enquadramento estável do mago; capa, gato e lanterna em movimento.

## Não testado

- Voo livre com teclado e mouse, inclusive colisão e o sumiço das folhas entre câmera e mago.
- Desempenho em movimento dentro da floresta, dos cristais e da lagoa: o passeio não entra lá.
- Benchmark dos trechos entre os 8 pontos, e o PC de mesa.
- A 60 fps, olhei quadros só de dois trechos (12 e 14). O detector automático de saltos cobriu os 14 clipes inteiros e só apontou o tranco do clipe 14.
