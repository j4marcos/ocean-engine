# Ocean Engine: demo visual

Mundo de fantasia pintado em tempo real, para explorar a pé ou voando na vassoura. Motor em Rust (GDExtension) com render no Godot 4.8.

```bash
./run.sh          # compila e abre no passeio automático
```

Precisa do Godot 4.8 em `tools/godot/godot` (ou `GODOT=/caminho/godot`) e do Rust 1.94+.

O jogo começa no passeio automático. Qualquer tecla de movimento, o mouse ou um controle assume o comando na hora; T (ou Y) volta ao passeio.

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

## Builds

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
