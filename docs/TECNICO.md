# Ocean Engine por dentro

[← Voltar à apresentação](../README.md)

- [Baixar e jogar](#baixar-e-jogar)
- [Compilar](#compilar)
- [Como funciona](#como-funciona)
- [Desempenho](#desempenho)
- [Onde está cada coisa](#onde-está-cada-coisa)

## Baixar e jogar

Baixe o pacote da [versão mais recente](https://github.com/j4marcos/ocean-engine/releases/latest). No Windows e no Linux, precisa de placa de vídeo com Vulkan.

**Windows (64 bits):** extraia o `.zip` inteiro e abra `ocean-engine.exe`. O arquivo `ocean_engine.dll` precisa ficar na mesma pasta. O programa não tem assinatura digital, então o Windows pode avisar na primeira vez: clique em "Mais informações" e em "Executar assim mesmo".

**macOS (Apple Silicon com macOS 13 ou mais novo, ou Intel com macOS 11 ou mais novo):** abra o `.zip` e arraste `Ocean Engine` para Aplicativos. O programa não tem a assinatura paga da Apple, então o macOS bloqueia a primeira abertura: tente abrir uma vez, vá em Ajustes do Sistema → Privacidade e Segurança e clique em "Abrir Mesmo Assim". Pelo Terminal, isto faz o mesmo:

```bash
xattr -dr com.apple.quarantine "/Applications/Ocean Engine.app"
```

**Linux (64 bits, glibc 2.34 ou mais nova):**

```bash
tar xzf ocean-engine-linux-x86_64.tar.gz && ./ocean-engine/ocean-engine.x86_64
```

Qualquer controle serve, inclusive vários ao mesmo tempo. Os que o Godot não conhece usam os eixos na ordem padrão.

## Compilar

Precisa do Godot 4.8 em `tools/godot/godot` (ou `GODOT=/caminho/godot`) e do Rust 1.94+.

```bash
./run.sh          # compila e abre
```

### Pacotes

```bash
./build_linux.sh  # build/linux e build/ocean-engine-linux-x86_64.tar.gz (glibc 2.34 ou mais nova)
./build_web.sh    # build/web, arquivos estáticos
./build_android.sh # build/android/ocean-engine-android.apk (Android 10+, ARM de 64 bits)
cargo build --release --lib --features phone --manifest-path rust/Cargo.toml --target-dir rust/target/phone # o cenário leve do celular no PC, para medir; abrir com --rendering-method gl_compatibility e `-- celular baked`
```

Os pacotes para Windows e macOS são compilados e abertos em máquinas do GitHub Actions, em [windows.yml](../.github/workflows/windows.yml) e [macos.yml](../.github/workflows/macos.yml). Eles também usam o mundo pronto, porque esses sistemas arredondam as contas de outro jeito e fariam um mapa um pouco diferente.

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
Decisões de arte e técnica: [ART_DIRECTION.md](ART_DIRECTION.md).

## Como funciona

O motor é escrito em **Rust** (cerca de 16 mil linhas) e roda como extensão nativa (GDExtension) do **Godot 4.8**, que cuida da janela e do render.

- **Mundo procedural.** Relevo, rios, estradas, cidade, casas, árvores e personagem nascem de código. As estradas são traçadas por busca de menor esforço, com rampa limitada, *antes* de plantar casas e árvores; onde o morro é alto demais, elas viram túnel.
- **Terreno contínuo.** CDLOD com um único *draw call* e transição suave entre níveis no *vertex shader*.
- **Vegetação em escala.** Malha completa perto, impostor de atlas longe e só cor no terreno além disso. A grama vai até 420 m e some por afinamento, não por corte.
- **Pintura em tempo real.** Um passe de *compute shader* transforma o quadro em pinceladas de borda dura, com tamanho que depende da distância.
- **Sombra do relevo.** Um mapa de "teto de sombra", calculado em Rust em outra thread, cobre o mapa inteiro; as sombras dinâmicas ficam só perto da câmera.
- **Resolução dinâmica.** A resolução interna varia entre 72% e 100% para manter o tempo de GPU abaixo de 7,3 ms.
- **Navegador.** O mesmo motor compila para WebAssembly de uma só thread com WebGL 2, então roda em hospedagem estática comum.

## Desempenho

Medido em uma RTX 3050 de notebook, janela de 1920 × 1080, vsync desligado, resolução interna dinâmica, 12 s por trecho do passeio:

| Trecho | Média | 1% mais lento | Pior quadro |
|---|---:|---:|---:|
| Cidade | 156 fps | 121 fps | 12,0 ms |
| Floresta antiga | 158 fps | 134 fps | 10,1 ms |
| Lagos | 154 fps | 134 fps | 11,8 ms |

No navegador o desempenho depende muito da placa de vídeo que ele escolhe.

## Onde está cada coisa

| Caminho | O que tem |
|---|---|
| `rust/src/world.rs`, `roads.rs` | relevo, rios e estradas |
| `rust/src/town.rs`, `reg_*.rs` | cidade, vila e cada região |
| `rust/src/scatter.rs` | onde nascem árvores, pedras e objetos |
| `rust/src/flight.rs`, `tour.rs` | voo, caminhada, câmera e passeio |
| `game/shaders/` | água, céu, grama, pintura |
| [ART_DIRECTION.md](ART_DIRECTION.md) | direção de arte e decisões técnicas |
