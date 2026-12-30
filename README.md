<div align="center">

# Ocean Engine

**Um mundo de fantasia que parece pintura, e você voa dentro dele.**

[**▶ Jogar no navegador**](https://j4marcos.github.io/ocean-engine/) · [**⬇ Baixar para Linux**](https://github.com/j4marcos/ocean-engine/releases/latest)

![A cidade-castelo sobre o penhasco, vista da colina](docs/imagens/capa.jpg)

</div>

Você é um velho mago com uma vassoura e um mapa inteiro pela frente: uma cidade de pedra sobre o mar, uma vila no vale, florestas antigas, um lago de lótus, ruínas de cristal. Não há missão nem pressa. O jogo abre em um passeio automático; toque em qualquer controle e o voo é seu.

![Voo sobre a ponte da cidade](docs/imagens/voo.webp)

*Todas as imagens desta página saíram do próprio jogo, em tempo real.*

## Lugares

| | |
|:---:|:---:|
| ![](docs/imagens/floresta.jpg)<br>**Floresta antiga** | ![](docs/imagens/noite.jpg)<br>**Noite no litoral** |
| ![](docs/imagens/templo.jpg)<br>**Templo diante do pico gêmeo** | ![](docs/imagens/arvore.jpg)<br>**Árvore anciã no lago** |
| ![](docs/imagens/cristais.jpg)<br>**Ruínas de cristal** | ![](docs/imagens/lotus.jpg)<br>**Lagoa dos lótus** |
| ![](docs/imagens/cidade.jpg)<br>**Cidade-castelo** | ![](docs/imagens/vila.jpg)<br>**Vale da vila** |
| ![](docs/imagens/litoral.jpg)<br>**Litoral** | ![](docs/imagens/mapa.jpg)<br>**O mapa, do alto** |

## O mundo em números

| | |
|---|---|
| Tamanho do mapa | 12 × 12 km, sem telas de carregamento entre os lugares |
| Árvores | cerca de 270 mil |
| Casas | mais de 3.300 |
| Horas do dia | 5: meio-dia, tarde dourada, pôr do sol, noite e esmeralda |
| Modelos 3D ou texturas importados | **nenhum**: tudo é gerado por código |

## Como jogar

O jogo começa no passeio automático. Qualquer comando de movimento ou de câmera, no teclado, no mouse ou em um controle, assume o voo na hora. T (ou Y) volta ao passeio.

| Ação | Teclado e mouse | Controle |
|---|---|---|
| andar | WASD | analógico esquerdo |
| câmera | mouse ou setas | analógico direito |
| decolar e subir / descer | Espaço ou E / Ctrl ou Q | A ou RB / B, LB ou LT |
| montar na vassoura e acelerar | Shift | RT ou L3 |
| zoom | roda ou X / Z | direcional para cima / baixo |
| hora do dia | 1 a 5 | direcional esquerda / direita |
| passeio guiado | T | Y |
| HUD, tela cheia | H, F11 | Select, Start |
| filtro de pintura | P | |
| soltar / capturar o mouse | Esc / clique | |

Qualquer controle serve, inclusive vários ao mesmo tempo. Os que o Godot não conhece usam os eixos na ordem padrão.
No navegador use Q para descer: Ctrl+W fecha a aba.

## Por dentro

O motor é escrito em **Rust** (cerca de 16 mil linhas) e roda como extensão nativa (GDExtension) do **Godot 4.8**, que cuida da janela e do render.

- **Mundo procedural.** Relevo, rios, estradas, cidade, casas, árvores e personagem nascem de código. As estradas são traçadas por busca de menor esforço, com rampa limitada, *antes* de plantar casas e árvores; onde o morro é alto demais, elas viram túnel.
- **Terreno contínuo.** CDLOD com um único *draw call* e transição suave entre níveis no *vertex shader*.
- **Vegetação em escala.** Malha completa perto, impostor de atlas longe e só cor no terreno além disso. A grama vai até 420 m e some por afinamento, não por corte.
- **Pintura em tempo real.** Um passe de *compute shader* transforma o quadro em pinceladas de borda dura, com tamanho que depende da distância.
- **Sombra do relevo.** Um mapa de "teto de sombra", calculado em Rust em outra thread, cobre o mapa inteiro; as sombras dinâmicas ficam só perto da câmera.
- **Resolução dinâmica.** A resolução interna varia entre 72% e 100% para manter o tempo de GPU abaixo de 7,3 ms.
- **Navegador.** O mesmo motor compila para WebAssembly de uma só thread com WebGL 2, então roda em hospedagem estática comum.

### Desempenho

Medido em uma RTX 3050 de notebook, janela de 1920 × 1080, vsync desligado, resolução interna dinâmica, 12 s por trecho do passeio:

| Trecho | Média | 1% mais lento | Pior quadro |
|---|---:|---:|---:|
| Cidade | 156 fps | 121 fps | 12,0 ms |
| Floresta antiga | 158 fps | 134 fps | 10,1 ms |
| Lagos | 154 fps | 134 fps | 11,8 ms |

No navegador o desempenho depende muito da placa de vídeo que ele escolhe.

### Onde está cada coisa

| Caminho | O que tem |
|---|---|
| `rust/src/world.rs`, `roads.rs` | relevo, rios e estradas |
| `rust/src/town.rs`, `reg_*.rs` | cidade, vila e cada região |
| `rust/src/scatter.rs` | onde nascem árvores, pedras e objetos |
| `rust/src/flight.rs`, `tour.rs` | voo, caminhada, câmera e passeio |
| `game/shaders/` | água, céu, grama, pintura |
| [docs/ART_DIRECTION.md](docs/ART_DIRECTION.md) | direção de arte e decisões técnicas |

## Compilar

Precisa do Godot 4.8 em `tools/godot/godot` (ou `GODOT=/caminho/godot`) e do Rust 1.94+.

```bash
./run.sh          # compila e abre
```

### Pacotes


```bash
./build_linux.sh  # build/linux e build/ocean-engine-linux-x86_64.tar.gz (glibc 2.34 ou mais nova)
./build_web.sh    # build/web, arquivos estáticos
```

A versão web usa WebGL 2 e uma só thread, então funciona em hospedagem estática comum, sem cabeçalhos especiais.
O mundo vem pronto em `game/web/world.bin`. Se a geração do mundo ou as texturas mudarem, refaça o arquivo:

```bash
tools/godot/godot --path game -- bake="$PWD/game/web/world.bin"
```

Em GPU fraca ela baixa a resolução sozinha e, por último, corta sombras e parte da grama.
Para testar: `python3 -m http.server -d build/web 8060`. Opções vão no endereço, como `?view=cristais` ou `?tour`.

`shots.sh DIR` renderiza as vistas de referência, `spots.sh` renderiza estudos livres descritos em JSON, `record.sh` grava vídeo em `videos/`.
`bench.sh` mede FPS real, `gpu.sh VISTA` mostra o custo de cada passe e `profile.sh VISTA` o de cada parte da cena.
Caminhadas prontas: `./run.sh walk=cidade` (também `vila`, `casa0` a `casa3`, `tunel`, `avenida`, `degraus`, `carvalho`, `abeto`, `cipreste`, `pinho`, `antiga`, `lago`).
Decisões de arte e técnica: [docs/ART_DIRECTION.md](docs/ART_DIRECTION.md).
