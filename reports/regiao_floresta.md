# Região floresta

Código em `rust/src/reg_floresta.rs`. Folhas de imagem na pasta da equipe: `folhas/floresta_*_v2.jpg`, `floresta_ref_02.jpg` e `floresta_ref_08.jpg` (lado a lado com a referência), `floresta_lod_carvalho.jpg`.

## Peças e triângulos
| Peça | Perto | Longe |
|---|---|---|
| arco musgoso (3), só madeira | 13,2 a 13,7 mil | 1,8 mil |
| árvore anciã, só madeira (peça única) | cerca de 20 mil, medido na v1 | igual; a copa cai para um terço das cartas aos 300 m |
| pinheiro e carvalho de penhasco, só madeira | 7,5 e 6,5 mil | malha com menos anéis |
| espécies comuns (carvalho, abeto, cipreste, pinho), só madeira | 1,3 a 2,3 mil | cerca de 330 (carvalho), depois carta pintada |
| cogumelos (3) | 588 a 756 | somem |
| monte de musgo, muda, tronco | 734, 316, 998 | somem |
| toco | 2,3 mil (acima dos 800 do orçamento) | some |

Também: samambaia, ervas, laje e marco do caminho antigo.

## Dado ao kit
`Bole` (casca, musgo, líquen, versão longe), `spline`, `reach`, `roots`, `mound`, `slab`, `waymark`, `cliff_tree`. Árvore de moldura em outra região: `l.frames.push(...)` em `scatter.rs`.

## Antes e depois
- 02: arco em S com musgo limão fecha o quadro, luz forte atrás do mago, caminho com lajes.
- 08: cúpula em massas com vãos de céu, tronco grosso, raízes na ilhota.
- 06 e 09: pinheiro e carvalho de moldura. 01: dois abetos à esquerda.
- Folha sem contorno em qualquer distância; tronco e galho sem tinta de perto, traço leve ao longe.
- Defeito antigo corrigido: feixes de luz e vaga-lumes marcavam o retângulo inteiro como cenário, e o pós riscava as folhas atrás deles.

## Mudanças fora da região (quem integrar precisa saber)
- `paint_post.glsl`, `main.gd` e `mark_leaf.gdshader`: marca própria para folha. Rodar `--import` depois da mescla.
- `common.gdshaderinc` e `terrain.gdshaderinc`: luz e cor do caminho, só dentro da floresta antiga.
- `prop.gdshader`: brilho do musgo na floresta antiga.
- `shaft.gdshader` e `mote.gdshader`: mesma cor, alfa mínimo.
- `water.gdshader` não foi tocado. A floresta antiga não tem água (ponto mais baixo a 59 m). Onde vaga-lumes passam na frente da água, somem os riscos que o defeito acima causava.
- `game/web/world.bin` guarda a textura de folha antiga: gerar de novo.

## Custo: acima da cota
Quadro 02, três pares alternados com a versão base, placa dividida com outros agentes: mediana 10,2 ms antes e 11,4 ms depois, **cerca de +1,2 ms; a cota é 0,40 ms**. O excesso está na madeira e nas folhas dos arcos de perto. 06, 08 e 09 ficaram dentro do ruído da medida.
Depois disso reduzi a malha dos arcos (de 17 para 13 mil) e as folhas deles. **Essa redução não foi medida**: a medição foi interrompida com um só par (10,1 e 13,4 ms), que não serve de prova.

## Não feito
- Trazer o custo do 02 para a cota e medir a última redução.
- Troca de malha dos arcos: resta um pontilhado fino entre 72 e 83 m, visível em imagem parada.
- Borda quente da anciã: saiu como manchas douradas dentro da copa, não como contorno de luz. A copa ainda é mais lisa que a da referência.
- 09: falta a rocha da direita (testei uma, ficou ruim e tirei; cabem as lajes do litoral). 03: nada feito por esta região.
- Copa comum vista de cima ainda mostra cartas grandes perto da câmera; há pontilhado na passagem para a carta pintada.
- Marco com a estrela nova de oito pontas: feito, mas não conferido de perto em imagem.
- Folhas do chão da mata comum ao meio-dia (item 5 da revisão).
- `demo-visual-modelos` (kit e mago novos) ainda não foi mesclado aqui.
- Reação das folhas ao mago: o código é o mesmo de antes e a planta pequena usa a mesma função, mas não provei com imagem isolada.

## Testes
Caminhadas: antiga, carvalho, abeto, cipreste, pinho e lago chegaram a 0,5 m do alvo, antes dos últimos ajustes (malha dos arcos, tom das folhas, posição dos abetos do prado). O abeto para até 5 s numa subida; a versão base para no mesmo ponto.
