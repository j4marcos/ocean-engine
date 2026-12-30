# Região: cidade do castelo

Ramo `demo-visual-cidade`. Peças em `rust/src/reg_cidade.rs`. Imagens na pasta da equipe, `folhas/`: `cidade_ar_rua_noite_v1.jpg`, `cidade_correcoes_v2.jpg`, `cidade_antes_depois_v2.jpg`.

## O que mudou
- **Traçado:** platô em degraus até o castelo, com muros de arrimo de arcos cegos (alguns com escada). Casas parede com parede ao longo das ruas, menos casas perto da borda, muralha na beira do penhasco. Torres só na muralha e em prédios. A vila não mudou.
- **Marcos:** castelo gótico novo (uma torre dominante e duas médias), portão, ponte, bocas do túnel, igrejas e casas de guilda.
- **Entre as casas:** 216 casarões, 314 casas-torre e 35 pátios fechados, vistos só por fora. 3.097 casas da cidade continuam com porta e interior.
- **Rua:** avenida arborizada, praça com feira, fonte e cruzeiro, varais, hortas. À noite, janelas em grupos âmbar e ruas escuras.

## Triângulos (perto / médio / longe)
| Peça | Perto | Médio | Longe |
|---|---|---|---|
| castelo | 44.774 | - | 9.602 |
| portão | 9.932 | - | sem versão leve |
| ponte | 4.174 | - | sem versão leve |
| igreja / guilda | 7.818 / 6.482 | 2.286 / 2.100 | 776 / 500 |
| casarão / casa-torre / pátio | 5.983 / 3.636 / 14.326 | 1.423 / 1.008 / 3.026 | 186 / 298 / 576 |
| muralha (14 m) | 766 | 148 | 72 |
| torre da muralha (quadrada / redonda) | 1.396 / 2.218 | 180 / 580 | 100 / 580 |
| arrimo (liso / hera / escada) | 378 / 1.018 / 698 | 124 / 280 / 304 | 18 / 18 / 88 |

O castelo passa da cota (40 mil perto, 8 mil longe).

## Custo de GPU, original contra novo, no medidor do jogo
| Vista | Original | Novo |
|---|---|---|
| alto (longe) | 8,77 ms | 8,50 ms |
| cidade_ponte | 9,19 ms | 8,63 ms |
| cidade_perto (voo baixo, duas leituras) | 10,12 e 9,99 ms | 10,85 e 10,60 ms |

De longe ficou mais barato. **No voo baixo custa uns 0,7 ms a mais; a cota é 0,40.** É uma rodada só de cada versão, com a GPU dividida; uma leitura anterior dessa vista deu 14,6 ms e não se repetiu. Triângulos no contador, draw calls e VRAM não foram medidos.

## Testes e caminhadas
- `cargo test --release`: 9 de 9. O compilador caiu (SIGSEGV) algumas vezes nesta máquina; repetir a compilação resolveu.
- Versão final: `cidade`, `avenida`, `tunel` e `casa0` passam.
- `casa1` entra na casa, mas para a 0,9 m do fim por 5 s: o último ponto do roteiro cai em cima de um móvel da sala. Móvel e roteiro são anteriores a este trabalho; não rodei a versão original para confirmar.
- `casa2` e `casa3` passaram numa versão anterior desta rodada; não foram repetidas na final.

## Arquivos comuns alterados
`prop.gdshader` (telhados areia, noite por quarteirão, manchas), `mote.gdshader`, `common.gdshaderinc`, `terrain.gdshaderinc` (chão da cidade), `paint_post.glsl` (contorno de vigas mais fraco com a distância: **vale para o jogo todo**; a versão web não recebeu). Casas a mais de 230 m usam um modelo leve, **na vila também**.

## Para o kit
`tower`, `portal`, `archivolt`, `lancet`, `hall_roof`, `terrace_wall`.

## Falta
- Correções da revisão v1 foram aplicadas, mas ainda não revistas. As fachadas em sombra seguem um pouco cinzentas.
- Baixar o custo do voo baixo; aliviar o castelo; versões leves de portão e ponte.
- As escadas dos arrimos e a colisão nova do castelo não foram testadas andando.
- Moradores (adiados a pedido).
- Gerar de novo o mundo pronto da versão web, porque o terreno mudou.
