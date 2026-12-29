# Crítica da rodada 4

Commit avaliado: b9b1c9c, com a biblioteca já compilada (não recompilei). Máquina: RTX 3050 de notebook, na tomada, janela de 1920x1080.

Os tempos são do arquivo de vídeo. Os 3 a 4 s iniciais de cada clipe são a tela de carregamento e o clareamento.

**Medido** quer dizer número do `bench.sh` ou contagem de quadros. O resto é julgamento a olho, sobre quadros extraídos; não assisti aos clipes em tempo real.

## Notas

| # | Ponto | Nota | Evidência |
|---|---|---|---|
| 1 | Troca de LOD invisível | 8 | Medido: comparei quadros vizinhos (blocos de 60 px) e não achei salto de objeto nos trechos com mundo visível de r5_01, r5_04 e r5_07. A olho, árvores e casas a cada 0,2 s crescem sem troca aparente (r5_07, 8 a 9 s; r5_09, 10 a 11 s). O detector não vê saltos pequenos. Perde pontos pelo pontilhado em tronco e galho próximos. |
| 2 | Poucos contornos, pintado à mão | 6,5 | Nenhum contorno nas nuvens e na grama que vi. Restam linhas pretas em **folhas**: r5_04 em 14,5 s, floresta de cipreste e r5_03 em 15,5 s. |
| 3 | Mago | 6 | Modelo quase completo: barba, óculos, bolsas, botas, cajado, lanterna, vassoura, montaria de lado e gato. Perde muito pelo manto virado sobre a cabeça e pelo cabelo quadriculado. |
| 4 | Escala, cidade, casas e florestas | 6,5 | Cidade, vila e interiores são muito bons. Mas o terreno invade 2 das 7 salas vistas, e a floresta de abeto é ruim de andar. |
| 5 | Peixes | 5 | Existem e formam cardume rosa. No clipe do lago (r5_06) não vi nenhum peixe; só os achei indo direto ao cardume. |
| 6 | 120 fps | 7 | Medido: média de 141 a 168 fps. O 1% mais lento fica entre 121 e 138. O preço é baixar a resolução interna para 60 a 80%. |
| 7 | Estilo das referências | 6,5 | Voo, vila e floresta antiga estão próximos. Abeto, paredes à noite e telhados não. |
| 8 | Grama | 7,5 | Boa variação de cor, transição suave e sem círculo visível em volta do mago. Falta altura e variedade no campo aberto. |

Média simples: 6,6.

## Desempenho (medido, 12 s cada, sem vsync)

| Cena | Média | 1% pior | 0,1% pior | Pior quadro | GPU mediana | Resolução interna no fim |
|---|---|---|---|---|---|---|
| carvalho | 151 | 135 | 120 | 8,4 ms | 6,2 ms | 70% |
| abeto | 156 | 128 | 120 | 8,9 ms | 6,1 ms | 80% |
| cipreste | 162 | 138 | 120 | 8,7 ms | 5,9 ms | 70% |
| pinho | 161 | 129 | 92 | 13,7 ms | 6,0 ms | 80% |
| antiga | 141 | 121 | 116 | 8,7 ms | 6,8 ms | 60% |
| cidade | 162 | 135 | 117 | 9,3 ms | 5,9 ms | 70% |
| vila | 168 | 134 | 113 | 16,6 ms | 5,6 ms | 70% |
| vila à noite | 145 | 128 | 111 | 9,5 ms | 6,5 ms | 80% |
| passeio (tour=0) | 155 | 127 | 119 | 8,6 ms | 6,2 ms | 70% |
| voo livre | 159 | 133 | 112 | 10,5 ms | 6,1 ms | 80% |
| **antiga a 100%** | **104** | **85** | **76** | 13,5 ms | 9,5 ms | 100% (fixa) |

- Nenhum quadro passou de 16,67 ms.
- A meta é cumprida na média e no 1% pior, mas não em resolução cheia. A floresta antiga já está no menor degrau (60%), sem folga.
- `bench.sh` mede também um salto da câmera em relação ao mago num só quadro: 2,6 m em carvalho, 1,7 m em abeto e 1,7 m em pinho. Nas outras cenas fica entre 0 e 0,1 m.

## Defeitos, do que mais dói ao que menos dói

1. **O manto vira do avesso e cobre a cabeça do mago ao decolar da água.**
   - Onde: r5_06, 9,0 a 9,8 s. O mago salta para cima em cerca de 2 quadros, a saia sobe, as pernas ficam nuas e o forro marrom engole o chapéu.
   - No campo não acontece (r5_09, 4 s).
   - Causa provável: em `flight.rs`, ao passar de `raw < -0.6`, `mounted` liga e a posição sobe de uma vez. O tecido em `hero.rs` guarda os pontos antigos e recebe o salto como velocidade.
   - Correção: subir com rampa de uns 0,4 s. Se a base andar mais que a velocidade explica, somar o mesmo deslocamento a `pos` e `old` do tecido. Limitar também a altura da barra à cintura.
2. **A câmera pula para dentro do mago, e ele some.**
   - Onde: r5_03, 13,37 a 13,98 s, com o mago fora do quadro por cerca de 0,6 s. r5_05, 10,88 s, com zoom instantâneo na mochila.
   - Causa provável: a última linha de proteção de `chase()` corta a distância direto para `free(d).max(least)`, sem suavizar, quando um tronco entra entre a câmera e o mago.
   - Correção: a pé, tronco fino não deve encurtar a câmera; basta esmaecê-lo. Para paredes, testar com antecedência e limitar a velocidade. Distância mínima de 1,6 m, desviando para o lado.
3. **Terreno e grama entram nas casas.**
   - Onde: casas tipo 1 e 3 mais próximas de (-2300, 900), na cidade. Um morro verde cobre o baú numa e o chão sob a mesa na outra. Continua após 8 s parado, então não é carregamento. Numa casa tipo 2 da vila há capim atrás da mesa.
   - Causa provável: `level()` em `world.rs` grava o plano de cada casa em sequência, com malha de 4 m; na ladeira, o lote vizinho mais alto sobrescreve.
   - Correção: usar a menor altura entre lotes sobrepostos, recortar o terreno sob o piso e excluir a grama pela planta da casa. Um teste pode varrer todas as casas.
4. **A floresta de abeto não dá para passear.**
   - Onde: r5_05, 8 s ao fim. O mago atravessa galhos, a tela vira verde-escuro chapado e ele some em 15 s. O pontilhado aparece em grande área em 8,3 s.
   - Correção: retirar os galhos abaixo de 3 m perto de trilhas, abrir trilha, clarear a sombra e colocar feixes de luz. Esmaecer por árvore inteira.
5. **Placa marrom piscando na parede.**
   - Onde: r5_02, 6,5 s ao fim, à direita. A forma muda de quadro a quadro com a câmera quase parada. Há placas parecidas nas casas 1, 2 e 3.
   - Causa provável: duas superfícies quase no mesmo plano perto da janela.
   - Correção: afastar a peça 3 cm da parede, ou retirá-la do lado de dentro.
6. **Tronco cortado no ar na floresta antiga.**
   - Onde: r5_04, 10 a 15 s, à direita. O arco termina num corte reto acima do chão.
   - Correção: levar a ponta até abaixo do terreno, com raízes ou arbusto na base.
7. **Peixes raros e fundo do mar anguloso.**
   - Onde: r5_06 inteiro, sem peixe visível. Perto de (-1934, 1505) o fundo raso tem borda reta, de polígono.
   - Correção: pôr um cardume a menos de 15 m da praia do passeio, com cor mais clara e saltos ocasionais. Suavizar a borda do fundo por profundidade e ruído.
8. **Linhas pretas em folhas.**
   - Onde: r5_04, 14,5 s, copa ao centro; floresta de cipreste, canto superior direito.
   - Correção: marcar folhagem para não receber contorno, inclusive quando a borda vem do fundo atrás dela.
9. **Pontilhado no tronco próximo.** r5_03, 8 a 12 s: buraco preto granulado no tronco, bem no centro. Usar transição com borda de pincelada, ou esmaecer o tronco todo.
10. **Cabelo do mago em blocos.** Todos os clipes: a nuca parece parede de tijolos claros. Trocar por mechas longas no sentido do fio. É a parte do mago mais vista.
11. **Paredes camufladas à noite.** r5_08 inteiro: manchas grandes e contrastadas em todas as casas, e parede clara demais longe das luzes. Reduzir o contraste pela metade e escurecer com a distância até a lanterna. Os globos dos postes são discos brancos: puxar para âmbar.
12. **Casas enterradas na ladeira.** r5_01, 9 a 15 s: a grama cobre janelas do térreo. Usar muro de arrimo.
13. **Pés fora do quadro.** r5_01 e r5_02: as botas quase nunca aparecem. Subir a mira ou afastar a câmera uns 15% a pé.
14. **Telhados iguais.** r5_01: laranja saturado e uniforme. Variar matiz e valor por casa, como em 18-34-32.
15. **Cachoeira ainda é retângulo com manchas.** r5_07, 25 a 27 s.

## O que ficou bom

- r5_04: a floresta mais próxima da referência 17-54-42, com arcos, feixes de luz e fundo turquesa.
- r5_07: castelo, falésia e mar.
- Interiores: livraria, taverna, casa e laboratório têm identidade própria.
- r5_08: a vila parece habitada, com janelas acesas e interior visível.
- r5_09: subir na vassoura em terra é limpo.

## O que não verifiquei

- Escorregamento dos pés: a barra do manto e o corte do quadro escondem as botas.
- Reação de folhas e grama à passagem: não isolei com e sem o mago. Na água há uma onda em arco depois da decolagem (r5_06, 10 a 12 s).
- Tremor fino da imagem em tempo real, nuvens a poucos metros, som, teclado e controle.
- Cipreste e pinho só em imagem parada e no teste de fps, sem clipe.
- As causas marcadas como prováveis vêm de leitura do código, sem teste.
- Só vi 7 salas; não sei quantas casas da cidade têm terreno dentro.

## Clipes

r5_01_cidade, r5_02_casas, r5_03_floresta_carvalho, r5_04_floresta_antiga, r5_05_floresta_abeto, r5_06_lago_peixes, r5_07_voo, r5_08_noite e r5_09_decolagem (extra, voo livre com piloto automático). Todos em `videos/`, em mp4.
