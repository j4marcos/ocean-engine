Mundo de fantasia pintado em tempo real, para andar e voar. Motor em Rust, render no Godot 4.8.

**Novidades**
- Estradas com sentido: um túnel atravessa o morro até a ponte, que chega ao portão da cidade e à avenida do castelo.
- Novas construções: castelo gótico, farol sobre o mar, mirante com hera, terraço, igreja e escadaria dos cristais.
- Casas de porta fechada e outras com interior medieval simples.
- Água mais densa, com esteira e respingos ao voar rente.
- Mago com chapéu ajustado, cabeça mais suave e capaz de subir degraus. O gato só aparece com ele parado no chão.
- Cenário distante mais nítido.
- Desempenho em uma RTX 3050 de notebook, 1080p com resolução dinâmica: média de 124 a 160 fps nos trechos medidos; nos mais pesados o 1% mais lento cai para cerca de 112.

**Como abrir:** extraia e rode `ocean-engine.x86_64`. O arquivo `libocean_engine.so` precisa ficar na mesma pasta.

```bash
tar xzf ocean-engine-linux-x86_64.tar.gz && ./ocean-engine/ocean-engine.x86_64
```

**Precisa de:** Linux 64 bits, glibc 2.34 ou mais nova e placa de vídeo com Vulkan.

| Ação | Teclado e mouse | Controle |
|---|---|---|
| andar | WASD | analógico esquerdo |
| câmera | mouse ou setas | analógico direito |
| decolar e subir / descer | Espaço ou E / Ctrl ou Q | A ou RB / B, LB ou LT |
| montar na vassoura e acelerar | Shift | RT ou L3 |
| hora do dia | 1 a 5 | direcional esquerda / direita |
| passeio guiado | T | Y |
| tela cheia | F11 | Start |

Versão para navegador: https://j4marcos.github.io/ocean-engine/
