# Crítica da rodada 3 (final)

Máquina: notebook, RTX 3050 6GB, 1920x1080, escala 1.0.
Material: 6 clipes (`videos/r3_01` a `r3_06`), 16 vistas paradas e 2 benchmarks válidos de 25 s.
Olhei todos os clipes a 2 quadros por segundo, e a 60 fps os trechos citados. Um detector de saltos cobriu os 6 clipes.
Os segundos são os do vídeo; os primeiros 2,5 a 3 s são a tela de carregamento. Referências citadas pela hora do arquivo.

## Notas

| Item | r1 | r2 | r3 | Motivo curto |
|---|---|---|---|---|
| Estilo | 6 | 6,5 | 7 | Castelo, lagoa e árvore estão no clima certo. Floresta, cristais e mago ainda não são "idênticos". |
| Animação | 4 | 7 | 6 | O passeio sozinho vale 8,5: liso, sem saltos. O voo livre vale 4: atravessa casas e a câmera dá trancos. |
| Desempenho | 9 | 9 | 9,5 | 124 e 147 FPS de média, nenhum quadro acima de 16,67 ms. |

A nota de animação caiu porque o voo livre foi testado pela primeira vez, e é o modo que o usuário pediu para explorar. O passeio melhorou.

## Desempenho

| Ponto | FPS médio | 1% low | Pior quadro | Quadros > 16,67 ms | GPU mediana |
|---|---|---|---|---|---|
| tour=0 (castelo) | 147,4 | 117,2 | 10,3 ms | 0 de 3686 | 6,6 ms |
| tour=11 (floresta) | 124,2 | 106,6 | 11,0 ms | 0 de 3104 | 7,9 ms |

Uso da máquina antes das rodadas: carga média de 4,4 a 4,7 (logo após as gravações), GPU a 0%, programas do usuário abertos com pouco uso de CPU. O reprodutor showtime não estava rodando.
O engasgo intermitente da rodada 2 não apareceu. Duas rodadas são poucas para dizer que sumiu.

## Defeitos da rodada 2

| # | Defeito | Estado | Evidência |
|---|---|---|---|
| 1 | Passeio não visita as melhores cenas | Resolvido | Desce na floresta (r3_02, de 14 s em diante), nos cristais (r3_03, 3 a 10 s) e na lagoa (r3_03, 40 s ao fim). |
| 2 | Névoa turquesa apaga a floresta e pinta a montanha | Parcial | De dentro ficou boa. Do alto a mata ainda é um tapete verde-água chapado: r3_02, 3 a 13 s. A montanha vista do mar (pontos 5 a 9) não foi gravada. |
| 3 | Cidade noturna vira disco branco | Parcial | De perto as luzes agora são pontos (`noite_castelo`). O código mudou para reduzir luzes ao longe, mas não vi a cidade distante à noite. |
| 4 | Contorno preto sobre a névoa | Parcial | Floresta melhorou. Nos cristais, árvores são só linha preta sobre roxo chapado: r3_03, 5 a 7 s. |
| 5 | Câmera dá as costas à árvore anciã | Resolvido | r3_04, 8 a 18 s: árvore inteira, contra o sol, com reflexo. É o melhor enquadramento da demo. |
| 6 | Furos com aro preto nas folhas | Não | r3_05, 12 a 21 s: as copas próximas continuam cheias de "olhos". |
| 7 | Contorno preto em nuvens próximas | Não verificado | Não apareceu nos 6 clipes, mas nenhum passa perto de nuvem. |
| 8 | Faixas no reflexo | Parcial | As faixas nas bordas sumiram. Surgiu outro defeito de reflexo (item 4 abaixo). |
| 9 | Trechos longos sem novidade | Parcial | r3_03, 11 a 37 s: 26 s de desfiladeiro escuro entre cristais e lagoa. |
| 10 | Corredor sem árvores parece pista | Parcial | Mais estreito, mas ainda reto: r3_03, 17 a 35 s; r3_05, 12 a 19 s. |
| 11 | Rochas em cone repetidas | Resolvido | r3_01, 24 a 34 s: silhuetas variadas, com topo quebrado. |
| 12 | Neve e pedra em manchas | Parcial | Pilares melhores em `pico_gemeo`. A neve ainda é ruído: r3_05, 11 a 16 s; `vila_vale`. |
| - | Tranco ao fechar a volta | Resolvido | r3_05 passa pela emenda; o detector não achou salto. |

Resumo: 4 resolvidos, 7 parciais, 1 não e 1 não verificado.

## Defeitos restantes, por impacto

1. **O voo livre atravessa casas e a câmera entra nas paredes.**
   - Onde: r3_06, 11 a 20 s. A tela inteira vira parede em 14,98 s e 19,0 s; o mago afunda dentro de uma casa de 15,0 a 15,2 s.
   - Causa: em `flight.rs` só há teste contra a altura do terreno (`e.ground`). Casas, torres e árvores não contam.
   - Correção: mapa de altura dos telhados somado ao terreno, usado pelo mago e pela câmera. No mínimo, altura mínima de voo sobre a cidade.
2. **A câmera salta na borda do penhasco e perde o mago.**
   - Onde: r3_06, 10,87 a 11,40 s. O mago some pelo alto da tela em cerca de 0,07 s, e em 11,33 s a câmera fica dentro do chão. O detector marcou 54 saltos no clipe; os 40 que ele lista vão de 10,92 a 17,82 s.
   - Causa provável: `chase()` força `cam_pos.y` para `g - 0.6` num quadro só. Num penhasco, `g` sobe dezenas de metros de uma vez.
   - Correção: antecipar a borda, aproximar a câmera do mago em vez de subir, e limitar a velocidade vertical.
3. **A floresta ainda não é a de 17-54-42.**
   - Onde: r3_02, 14 a 32 s. São árvores redondas e isoladas num gramado, com céu aberto e trilha reta. A referência é um túnel fechado, com troncos grossos, samambaias altas e luz verde-limão.
   - Correção: copas que se tocam sobre a trilha, 3 vezes mais árvores perto dela, trilha em curva e raios de luz.
4. **O reflexo da árvore se desfaz quando ela sai do quadro.**
   - Onde: r3_04, 16 a 21 s. O reflexo é cortado, com borda granulada, enquanto a árvore ainda aparece. Na lagoa há placas cinza de borda dura: r3_03, 42 a 50 s.
   - Correção: refletir a árvore anciã por um cartão próprio, e suavizar o reflexo das nuvens.
5. **Os cristais não emitem luz.**
   - Onde: r3_03, 3 a 10 s. São lisos, quase todos de pé, e projetam sombra escura no chão. Em 18-37-17 eles são facetados e iluminam a pedra. A cena dura só 7 s, e a ruína não aparece no clipe.
   - Correção: tirar a sombra dos cristais, somar brilho rosa no chão em volta, riscar facetas, inclinar os grupos e reduzir a velocidade ali.
6. **A cachoeira é uma fita plana.** r3_01, 26 a 28 s e 33 a 34 s; r3_06, 10,7 a 11,3 s. Retângulo com manchas ciano, sem espuma na base. Usar fios verticais longos, borda irregular e névoa embaixo.
7. **Olhos pretos nas copas.** r3_05, 12 a 21 s. Fechar furos pequenos na textura da folha.
8. **Vaga-lumes viram uma barra branca no horizonte.** r3_03, 28 a 45 s; r3_04, 8 a 25 s. Pontos brancos do mesmo tamanho. Reduzir ao longe, variar o tamanho e puxar para âmbar.
9. **De perto a cidade se desmonta.** r3_06, 12 a 19 s: vigas soltas da parede, caixas suspensas, janelas lisas, capim gigante no lugar de ruas. Só importa se o voo livre continuar permitindo descer ali.
10. **Desfiladeiro escuro e longo.** r3_03, 11 a 37 s. Encurtar, ou pôr cristais, ruínas e luzes no caminho.
11. **Mago simples e sempre de costas.** Todos os clipes. Pernas em tubo e capa com ponta serrilhada. Em r3_06, 6 a 9 s e 24 a 26 s, manchas escuras de sombra aparecem na capa.
12. **Neve em ruído.** r3_05, 11 a 16 s. Planos grandes de luz e sombra, como em 18-29-45.

## O que ficou bom

- r3_01 inteiro: castelo, penhasco, ponte e mar formam a cena mais próxima das referências.
- r3_04, 8 a 18 s: árvore contra o sol.
- r3_03, 40 s ao fim: lagoa com lótus, lanterna e estrelas.
- Passeio sem nenhum salto nos 5 clipes, com o mago sempre no quadro.

## Não testado

- Voo livre com uma pessoa no teclado e mouse: r3_06 usa o piloto automático do projeto, que envia as mesmas teclas.
- Desempenho do voo livre dentro da cidade, e dos cristais e da lagoa em movimento.
- Os trechos do passeio fora dos 5 clipes, entre eles a costa, a montanha nevada e a vila.
- A cidade distante à noite, nuvens de perto e o PC de mesa.
