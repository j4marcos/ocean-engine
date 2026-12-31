<div align="center">

# Ocean Engine

**Um mundo de fantasia que parece pintura, e você voa dentro dele.**

### [⬇ Baixar para Windows](https://github.com/j4marcos/ocean-engine/releases/latest/download/ocean-engine-windows-x86_64.zip) · [⬇ Baixar para macOS](https://github.com/j4marcos/ocean-engine/releases/latest/download/ocean-engine-macos-universal.zip) · [⬇ Baixar para Linux](https://github.com/j4marcos/ocean-engine/releases/latest/download/ocean-engine-linux-x86_64.tar.gz)

**Baixe para jogar de verdade:** a versão baixada usa a placa de vídeo por inteiro e roda com muito mais fps e nitidez.<br>
Só quer espiar? [Abra no navegador](https://j4marcos.github.io/ocean-engine/), mais leve e mais simples. Quer mexer no código? [Código e instalação](docs/TECNICO.md).

![Voo sobre a ponte da cidade-castelo](docs/imagens/voo.webp)

</div>

Você é um velho mago com uma vassoura e um mapa inteiro pela frente. Não há missão nem pressa: o jogo abre em um passeio automático e, ao primeiro toque, o voo é seu.

- **Todo canto é explorável.** Voe até o pico nevado, ande pelas ruas, atravesse a floresta e entre nas casas: mais de 1.600 têm a porta aberta e um cômodo mobiliado.
- **Chame um amigo.** Desenhe o círculo de invocação e mostre o QR code ou envie o link: a pessoa sai do círculo dentro do seu mundo. Sem conta e sem configurar nada.
- **Um galeão para pilotar.** Suba a bordo, pegue o leme e dê o rumo; a tripulação cuida das velas.
- **O mapa inteiro, sempre à vista.** São 12 × 12 km desenhados de uma vez. O mundo é criado ao abrir o jogo e, depois disso, não há pausas para carregar. Do alto dá para ver tudo: a cidade, a vila, as montanhas e o mar.
- **Tudo nasce de código.** 270 mil árvores e 3.300 casas, sem nenhum modelo 3D ou textura importados.

![Lugares do jogo: a cidade-castelo, a noite no litoral, uma taverna, a árvore anciã, a floresta antiga, as ruínas de cristal, uma biblioteca, a lagoa dos lótus, as ruas da cidade, o templo, o litoral e o farol](docs/imagens/colagem.jpg)

<div align="center"><sub>Todas as imagens saíram do próprio jogo, em tempo real.</sub></div>

## Jogar junto

![Um mago atravessa o círculo de invocação, com o QR code do convite gravado no chão](docs/imagens/invocar.jpg)

1. **Quem convida** aperta **I**, aponta para o chão ou uma parede e clica. O círculo fica gravado ali, e o link já vai para a área de transferência.
2. **Quem é convidado** baixa e abre o jogo uma vez. Depois é só abrir o link, ou copiá-lo e apertar **V** no jogo.
3. Cada círculo traz uma pessoa. Para chamar outra, desenhe outro. Se quem convidou se afastar, o círculo se desmancha e o convite deixa de valer.

Com **R** você abre a visão arcana e lê o nome de quem está por perto. O online é novo: por enquanto dá para voar, passear e navegar junto, um no leme e os outros no convés, em Windows, macOS e Linux. A versão do navegador não tem online.

<sub>Os jogadores se conectam direto um ao outro sempre que a rede permite. Quando não dá, a conexão passa cifrada por um servidor intermediário. Em conexão direta, um computador enxerga o endereço IP do outro: convide quem você conhece.</sub>

## Controles

![Teclado, mouse e controle, com a função de cada tecla](docs/imagens/controles.svg)

<sub>No navegador, use Q para descer: Ctrl+W fecha a aba.</sub>

## Bonito e leve

Em uma RTX 3050 de notebook, em Full HD com resolução dinâmica, a média passou de **150 quadros por segundo** nos três trechos medidos do passeio. O que torna isso possível:

| Técnica | O que faz |
|---|---|
| **Níveis de detalhe** | Cada árvore e cada casa tem versões mais simples para longe, e a troca é gradual. O interior das casas só existe de perto. |
| **Impostores** | Ao longe, uma árvore vira uma única imagem pintada; mais longe ainda, só a cor no terreno. |
| **Terreno em um só comando** | O relevo de 144 km² vai para a placa de vídeo em uma única chamada de desenho (CDLOD). |
| **Só desenha o que aparece** | O que está fora da câmera ou atrás do relevo é descartado antes de custar. |
| **Sombra pré-calculada** | A sombra das montanhas vem de um mapa feito em outra thread; a sombra dinâmica fica só perto de você. |
| **Resolução dinâmica** | A resolução interna se ajusta entre 72% e 100% para manter o ritmo. |

O navegador só tem uma parte desses recursos: usa WebGL 2 e um único núcleo do processador, e por isso baixa a resolução. Para ver o jogo como ele é, [baixe a versão completa](https://github.com/j4marcos/ocean-engine/releases/latest): é só extrair e abrir, sem instalar nada.

Números medidos, arquitetura em Rust e Godot 4.8 e como compilar: **[Ocean Engine por dentro](docs/TECNICO.md)**.

## Licença

Código aberto sob a [licença MIT](LICENSE): use, modifique e compartilhe, mantendo o aviso de autoria.
