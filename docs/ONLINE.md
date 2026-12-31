# Plano do online: invocar fantasmas

Estado em 31/12/2026: etapa 0 pronta no ramo `online`, menos o teste num Windows de verdade (crate `rust/net`, sem tocar no jogo). O resto é proposta.

## O que o jogador vive

1. O mago pousa, solta o feitiço de invocar e um sinal aparece no chão. O link do convite já está copiado.
2. Ele manda o link para quem quiser. O mesmo link serve para vários amigos enquanto o sinal estiver aberto.
3. O amigo clica, o jogo abre e ele surge ao lado do sinal, como fantasma, no mundo de quem chamou.
4. Todos voam, andam e entram nas casas juntos, livres pelo mapa inteiro.
5. Quando o dono fecha o sinal, ninguém novo entra. Quando ele sai do jogo, cada fantasma volta ao próprio mundo, no mesmo lugar do mapa.

## Decisões

| Assunto | Escolha | Motivo |
|---|---|---|
| Quem manda | O computador de quem invocou é o **anfitrião**; os outros se ligam só a ele | Uma única verdade sobre o mundo. É o mesmo papel que um servidor terá no MMO |
| Conexão | Biblioteca **iroh** (Rust, QUIC) | Conecta direto entre os computadores, cifrado, sem abrir porta no roteador. O motor já é em Rust |
| Movimento | Cada um calcula o próprio, o anfitrião confere e repassa | Voo sem atraso nenhum para quem joga. Basta enquanto não há combate |
| Limite | Nenhum fixo. O jogo avisa o anfitrião quando a internet ou o computador dele chega ao teto | Cada um recebe em detalhe só quem está perto, ver a conta abaixo |
| Plataformas | Windows e Linux, jogando entre si | O navegador fica para depois, ver "Riscos" |

### "Sem servidor", com uma ressalva

Os dados do jogo vão direto de um computador ao outro. Mas dois computadores atrás de roteadores precisam de um ponto de encontro para se achar. O iroh chama isso de *relay*:

- Segundo o projeto, cerca de 9 em 10 redes conseguem conexão direta. No resto, o relay repassa os dados, cifrados, sem conseguir lê-los.
- Os relays públicos são gratuitos, têm limite de tráfego e nenhuma garantia. O próprio iroh os indica para desenvolvimento e teste.
- Para lançar ao público, há relay pago de US$ 19 por mês com 100 GB, ou o mesmo programa, aberto, numa máquina nossa. Ele só repassa pacotes, sem calcular o jogo: uma máquina simples basta, e o que conta é a internet dela. Pela conta abaixo, 100 GB dão cerca de 500 horas de sessões de 8 jogadores *inteiramente* repassadas; conexão direta não gasta nada.

### Alternativas descartadas por agora

- **Steam:** rede gratuita, convite pronto e IP escondido, mas exige o jogo publicado lá. Boa opção se ele for para a Steam; por isso a conexão fica atrás de uma interface trocável.
- **WebRTC (matchbox):** funciona também no navegador, mas exige manter um servidor de sinalização nosso.
- **Rede do Godot (ENet):** o anfitrião teria de abrir porta no roteador.
- **Todos ligados a todos:** cada jogador novo pesa para todos, não há quem decida conflitos e nada se aproveita no MMO.

## O que viaja na rede

O mapa é o mesmo para todos, então ele nunca é enviado. Só o que muda:

| Dado | Como vai | Ritmo |
|---|---|---|
| Posição, velocidade, rumo, olhar, montado ou a pé, forma (mago ou bruxa) | pacote rápido, pode se perder | 20 por segundo, cerca de 28 bytes por jogador |
| Entrou, saiu, transmutou, soltou feitiço | canal garantido e em ordem | quando acontece |
| Hora do dia e relógio do mundo | canal garantido | ao entrar e quando muda |

Roupa, barba, cabelo e passos **não** viajam: cada computador os calcula a partir do movimento, com o `Rig` que já existe.

O relógio do mundo precisa ser comum porque `swell()`, no ramo `embarcacoes`, usa o tempo do motor. Sem isso, cada um veria o navio numa onda diferente.

**Envio do anfitrião** (estimativa: 28 bytes por jogador mais 70 por pacote). Cada um recebe os 20 mais próximos 20 vezes por segundo e os demais 2 vezes por segundo:

| Jogadores | Tudo para todos | Com proximidade |
|---:|---:|---:|
| 8 | 0,3 Mbps | 0,3 Mbps |
| 32 | 4,7 Mbps | 3,3 Mbps |
| 50 | 12 Mbps | 5,6 Mbps |
| 100 | 47 Mbps | 14 Mbps |

Não há número máximo no código, mas há um teto real: a velocidade de *envio* da internet do anfitrião e o custo de desenhar muitos magos juntos. Quando o envio aperta, o ritmo dos distantes cai primeiro. Para centenas de jogadores, o anfitrião passa a ser um servidor dedicado (etapa 5).

**Suavidade:** cada estado leva a hora em que era verdade, no relógio do anfitrião, e é desenhado um pouco no passado, numa curva que usa posição e velocidade. O atraso se ajusta a cada jogador: cerca de 85 ms com boa conexão, mais para quem está longe. O voo chega a cerca de 210 m/s, ou 10 m entre dois pacotes. Se faltarem pacotes, o mago segue por 300 ms, desacelera e desliza de volta quando chegam notícias.

## O link

`https://j4marcos.github.io/ocean-engine/entrar/#<convite>`

- A página é estática, no `gh-pages` que já existe. Ela tenta abrir o jogo por `ocean-engine://` e mostra o botão de baixar para quem não tem.
- O convite fica depois do `#`, parte que o navegador não envia ao site. São 66 letras: a identidade do anfitrião e uma senha aleatória de 128 bits. Não leva o IP.
- O jogo é um pacote sem instalador, então ele mesmo registra `ocean-engine://` ao abrir: no Windows, no registro do usuário; no Linux, com um arquivo `.desktop`.
- Quem baixar o jogo pela página precisa clicar no link de novo depois. Também haverá "colar convite" dentro do jogo, para quando o sistema bloquear a abertura.
- Se o jogo já estiver aberto, o convite passa para a janela existente, sem abrir outra.

## Como entra no código

```
rust/net/              crate nova, sem Godot, testável sozinha
  protocol.rs          mensagens, convite, limites
  session.rs           o anfitrião: quem entra, quem vê quem
  interp.rs            relógio comum e curva entre pacotes
  link.rs              conexão (iroh) em thread própria
  bin/fantasma.rs      jogadores robôs, sem janela
servidor/              intermediário: configuração, serviço, instalar.sh
rust/src/online.rs     nó do Godot que liga a sessão ao jogo
rust/src/avatar.rs     mago visto de fora: malha, Rig, luz
game/main.gd           tecla do feitiço, avisos, colar convite
```

A rede roda em thread própria e conversa com o jogo por filas; ela nunca segura um quadro.

O que já ajuda:

- `Controls` separa a intenção do jogador do movimento em `walk` e `fly_free`.
- `world.rs`, `walk.rs`, `solids.rs` e o `drive.rs` dos navios não usam o Godot. Um servidor sem janela poderá reaproveitá-los.

O que precisa mudar:

1. **`flight.rs` mistura corpo, câmera e controles.** O corpo (`animate`) sai para `avatar.rs`, usado pelo mago local e pelos fantasmas.
2. **`g_hero` é um valor global de um só mago.** `hero.gdshader` o usa para a sombra do relevo, então um fantasma longe receberia a sombra do lugar errado. Passa a ser valor de cada avatar. Grama e peixes continuam reagindo só ao mago local no começo.
3. **O passeio muda a hora do dia.** Numa sessão, só o anfitrião muda a hora.
4. **O mundo do Linux e o do Windows podem diferir.** O Linux gera o mapa; o Windows lê `world.bin`, com alturas arredondadas em 5 cm, e ainda calcula as árvores na própria máquina. Todos passam a usar `world.bin`, e a entrada compara uma impressão digital do mapa, incluindo casas e árvores.

## Etapas

Cada uma termina em algo que dá para testar.

### 0. Prova de conexão
Programa pequeno, fora do jogo, que troca pacotes entre dois computadores.
**Pronto quando:** conecta Linux e Windows em redes diferentes, uma delas no 4G do celular; mostra se foi direto ou por relay e o atraso; e compila com as exigências atuais (glibc 2.34 e o Windows do GitHub). Se falhar, a escolha do iroh é revista antes de tocar no jogo.

**Já medido em 31/12/2026:**

| Ensaio | Resultado |
|---|---|
| Este PC e a VPS na Finlândia, direto pela internet | 189 ms de ida e volta, nenhum pacote perdido |
| O mesmo, forçado pelo intermediário, já pelas portas públicas | 206 ms, nenhum perdido |
| Casa e 4G, por IPv6 | **direto**, 45 a 63 ms, 1 pacote perdido em 140 |
| Casa e 4G, só IPv4 | não conectou direto em 3 tentativas; pelo intermediário, 460 ms, nenhum perdido |
| 100 jogadores robôs neste PC | anfitrião envia 13,3 Mbps e usa menos de meio núcleo; nenhum perdido |
| Bibliotecas exigidas | glibc 2.34 |

As portas da VPS (TCP 443 e UDP 7842) estão abertas desde 31/12/2026.

No IPv4, a casa e o 4G ficam atrás do roteador da própria operadora (CGNAT), que não deixou passar a conexão direta. O IPv6 resolve isso, e o jogo o escolhe sozinho quando os dois lados têm.

**Falta:** conectar um Windows de verdade a um Linux. No servidor do GitHub, a rede já compila e passa nos testes no Windows.

O intermediário roda numa VPS do projeto como serviço `ocean-relay`, com até 400 MB de memória e um núcleo. Ele fica na Finlândia: dois brasileiros sem conexão direta passam por lá, com cerca de 460 ms de ida e volta. Dá para voar junto, mas não para combate. Antes do combate, é preciso um segundo intermediário no Brasil.

### 1. Ver o outro voando
Sessão, pacotes, suavização e avatar, entrando por convite colado.
**Pronto quando:** dois jogadores voam, andam e entram numa casa juntos, sem trancos com 100 ms de atraso e 5% de perda simulados.

### 2. O feitiço e o link
Tecla `I` para invocar (a pé, como a transmutação), sinal no chão, página, `ocean-engine://`, nome do jogador e aparência de fantasma: o mesmo mago com luz espectral e chegada em névoa, dentro do estilo pintado.
**Pronto quando:** alguém que nunca viu o projeto entra no mundo do amigo só com o link.

### 3. Vários jogadores, sem quebrar
Fechar o sinal, remover alguém, queda e volta da conexão, saída do anfitrião, avisos claros ("atualize o jogo", "o sinal foi fechado"). Avatares longe com roupa mais simples e só as lanternas mais próximas acesas.
Envio por proximidade e aviso de teto ao anfitrião.
**Pronto quando:** 8 jogadores reais ficam uma hora sem queda, com meta de no máximo 1 ms extra por quadro na RTX 3050; e 100 fantasmas robôs mostram onde está o teto de verdade, em rede e em quadros por segundo.

### 4. Junto com os próximos módulos

| Módulo | Quem calcula |
|---|---|
| Navios | O anfitrião. O timoneiro envia as ordens (`Orders`); quem está a bordo tem posição relativa ao convés |
| Montarias | O próprio cavaleiro, como o voo |
| Inimigos | O anfitrião |
| Combate entre amigos | Quem ataca acusa o golpe, quem defende decide se esquivou, o anfitrião aplica o dano |
| Poderes que mudam o mundo | O anfitrião, como evento com hora marcada |

**Regra para os módulos desde já:** separar a intenção do jogador, o cálculo e o desenho, como `drive.rs` faz. Isso evita refazer combate e montarias para o online.

### 5. Caminho para o MMO

1. O papel de anfitrião vira um programa sem janela: um servidor dedicado, com o mesmo protocolo.
2. O servidor passa a calcular o movimento; o jogador envia intenções e o jogo dele prevê o resultado.
3. O envio por proximidade passa a usar quadrantes do mapa, e quem está longe deixa de ser enviado.
4. Entram contas, banco de dados e vários servidores por região.

**Aproveita-se:** protocolo, sessão, suavização, avatares e módulos. **Não se aproveita:** a confiança no computador do jogador. Num MMO, P2P permitiria trapaça e o mundo sumiria quando o anfitrião saísse. O feitiço de invocar continua, como grupo dentro do servidor.

## Segurança

- Todo pacote recebido é tratado como suspeito: tamanho limitado, valores conferidos (posição no mapa, velocidade possível), ritmo máximo, e nenhum erro de leitura derruba o jogo.
- `main.gd` aceita opções de linha de comando, e `bake=` grava arquivos. Aberto por link, o jogo ignora tudo que não for o convite.
- Na conexão direta, os jogadores podem descobrir o IP uns dos outros. É próprio do P2P; o aviso é convidar só quem se conhece.

## Riscos

| Risco | O que fazer |
|---|---|
| **Navegador:** o iroh para web usa outro formato de compilação (`wasm-bindgen`) que o do Godot (`emscripten`), e lá só conecta por relay | Fora da primeira versão. Depois, um módulo à parte chamado por JavaScript |
| **Conflito em `flight.rs`:** embarcações e personagens também mexem nele | O online anda sozinho, a partir do `main`, e toca nele o mínimo. A junção é feita quando cada módulo entrar no `main` |
| **Testar exige vários jogadores** | "Fantasmas robôs" sem janela entram na sessão e voam em círculos; os testes usam um jogo só |
| **iroh aumenta a compilação e o pacote** | Medir na etapa 0 |

## Fora da primeira versão

Conversa por texto ou voz, invasores, lista pública de sessões, progresso salvo e troca de anfitrião no meio da sessão.

## Fontes

- [iroh: relays](https://docs.iroh.computer/concepts/relays) e [relays compartilhados](https://docs.iroh.computer/iroh-services/relays/shared)
- [iroh no navegador](https://docs.iroh.computer/languages/wasm-browser)
- [iroh: conexão e datagramas](https://docs.rs/iroh/latest/iroh/endpoint/struct.Connection.html)
- [matchbox](https://docs.rs/matchbox_socket)
- [Rede da Steam](https://partner.steamgames.com/doc/features/multiplayer/steamdatagramrelay)

## Andamento da etapa 1
Feito:
- `rust/src/avatar.rs` (o outro mago), `rust/src/online.rs` (sessão, céu compartilhado). Teclas I (invocar), V (entrar com o convite copiado), L (sair ou fechar).
- Entrar como visitante, testado com um robô de anfitrião: o jogo aparece ao lado dele e a hora do dia passa a ser a dele.

### Visão arcana (R, ou apertar o analógico direito)
Os nomes só aparecem nesta visão. Ela se abre como uma onda que corre pelo mundo (`paint_post.glsl`): a matéria vira sombra azul, os contornos viram luz, veios de energia correm pelo chão, e magos e chamas mantêm a cor.

O círculo de magia só aparece em quem se olha direto (`rust/src/aura.rs`, `aura.gdshader`). Mantendo o olhar, ele se completa em 4,5 s, camada por camada, de dentro para fora: pentagrama, varinhas, anel grosso, dados da pessoa, arcos, verso, arcos de fora. O nome vem por último: primeiro sinais que mudam sem parar, depois as letras. Desviar o olhar desfaz tudo. É plano, de uma cor só, e as camadas giram umas contra as outras. Versões descartadas pelo usuário: anéis em 3D e auréola dourada.

Em chinês, na faixa de dentro: 此界之主 senhor deste mundo ou 异界来客 visitante de outro mundo, o que está fazendo, altitude, velocidade e distância em metros, 灯火长明 se a lanterna está acesa. Na de fora, um verso taoista antigo.

Os sinais são uma imagem gerada por `rust/src/aura/glifos.py` a partir dos textos de `aura.rs`; ao mudar um texto, rode o script. Não depende de fonte instalada.

### Invocar um aliado (I, ou X no controle)
`rust/src/ritual.rs` e `spell.gdshader`. A pé: I mira, I ou clique grava o círculo no chão, na água ou na parede (até 14 m), Esc desiste. A malha do círculo acompanha o relevo e a grama some embaixo dele (`g_seal`). A câmera e o mago ficam livres. O centro mostra um QR code com o link, que também vai para a área de transferência.
- A 14 m do mago o círculo começa a falhar; a 22 m se desmancha, e só aí a senha do convite é apagada. Apertar I de novo também o desfaz. Quem já está no mundo fica.
- O QR code é transparente: quadrados claros como vidro aceso, escuros como queimado, uma casa de margem. O filtro de pintura não pode tocar nele, senão fica ilegível: `spell.gdshader` grava essas cores 2 abaixo do valor e `paint_post.glsl` as devolve (`exact`).

**Chegada.** Quem aceita sai do círculo em 4,4 s, em três puxões: sobe do chão ou caminha para fora da parede. O caminho é um só para todos (`Gate::cross` em `protocol.rs`). O QR code continua no centro (o poço de luz foi descartado pelo usuário; visitantes veem um código falso, que não convida ninguém), a parte do corpo que ainda não passou fica escondida (`gate` em `hero.gdshader`), e na linha de corte há brilho, riscos, faíscas, ondas e raios. Todos os presentes veem o círculo e a travessia. Depois o círculo se desfaz; cada círculo traz uma pessoa.

O link é `https://j4marcos.github.io/ocean-engine/entrar/#CONVITE` (`site/entrar/index.html`, ainda **não publicada**). A página abre `ocean-engine://entrar/CONVITE`; o convite fica depois do `#` e não é enviado a servidor nenhum. O jogo exportado se registra para esse endereço ao abrir (`_own_links` em `main.gd`).

Os outros círculos das referências do usuário são para outras magias posicionadas em superfícies; ainda não definidas.

### O intermediário vai dentro do jogo
Decisão do usuário em 31/12/2026: todos usam a VPS dele. `game/relay.conf` (endereço, senha de acesso e certificado público) está no repositório e nos pacotes de Linux e Windows. A senha, portanto, é pública: só serve para usar o intermediário e só barra quem procura intermediários abertos ao acaso. O que protege a máquina são os limites de `servidor/`: 20 Mbps por jogador, 400 MB de memória, um núcleo. As chaves dos certificados continuam fora do git.
- Um `relay.conf` ao lado do jogo ou em `~/.config/ocean-engine/` vale no lugar do embutido.
- Trocar endereço, senha ou certificado exige lançar outra versão: as antigas deixam de conectar.

No controle: L3 abre a visão arcana e X, com ela aberta, invoca (fora dela X é do navio). A bordo não se desenha círculo, porque o convés se move.

### A página sabe se o convite ainda vale
O `porteiro` (`rust/net/src/bin/porteiro.rs`) roda na VPS, ao lado do intermediário. A página manda o convite; ele bate no mundo do anfitrião com a senha certa e o mapa de número 0, que não existe. "Outro mundo" quer dizer convite bom; "fechado", convite morto. Ninguém entra, o convite não é gasto e o anfitrião não percebe. Funciona com a v1.1.0.
- Respostas: `aberto`, `fechado`, `ausente` (ninguém responde) e `incerto`. A página pergunta de novo a cada 5 s, até `fechado`.
- Não guarda registro; lembra as respostas por até 10 minutos, na memória. Só fala pelo intermediário, sem ver o IP do anfitrião.
- Num computador que está no Tailscale do dono, o endereço vira privado e o Chrome só deixa a página consultar depois de permitir o acesso à rede local; sem isso ela diz que não deu para conferir. Quem está fora não passa por isso.
- Precisa de um endereço com certificado que o navegador aceite, e o do intermediário é nosso. Quem dá isso é o Tailscale Funnel.
- Endereço: `https://hermes-server.bittern-ionian.ts.net/`, escrito em `site/entrar/index.html`. Instalar: `servidor/instalar-porteiro.sh`; abrir: `tailscale funnel --bg --https=443 http://127.0.0.1:3350`; fechar: `tailscale funnel --https=443 off`.

Falta:
- Publicar a página no ramo `gh-pages` e lançar uma versão com o online; até lá o link do QR não abre nada.
- O navio é um só para todos: o do anfitrião. O jogo dele calcula o movimento e o envia 20 vezes por segundo; o navio do visitante espera parado no próprio mundo e volta quando ele sai.
- Quem está a bordo envia a posição em relação ao convés, e cada tela o coloca sobre o navio que está vendo. Assim os pés não escorregam, mesmo com atraso.
- Um piloto por vez. O leme é pedido ao anfitrião; com ele ocupado aparece "Fulano está no leme". Se o piloto sai do convés ou cai da rede, o leme fica livre. Qualquer pessoa na proa pode mexer na âncora.
- Esta mudança é a versão 3 do protocolo: quem tem a v1.1.0 (versão 2) não entra em mundos novos, nem o contrário. O porteiro novo entende as duas.
- Testar o registro do endereço `ocean-engine://` num jogo exportado, no Linux e no Windows.
- Se o jogo já está aberto, o link abre outro.
- Ler o QR com um celular de verdade.
- Ver com jogadores reais pela internet, e com os magos a pé.
- Ver se o número do mapa é igual no Linux e no Windows; se não for, usar `world.bin` nos dois.
- Avisos "Vector3 cannot be normalized" ao abrir: ver se já existiam no `main`.
- `godot --import` abortou uma vez neste ramo e funcionou na seguinte; causa não investigada.

Teste: `tools/jogo_teste.sh -- invocar tod=0 foto=PREFIXO` mostra o mundo e o convite e tira três fotos (antes, abrindo e com a visão aberta) com o custo; depois `fantasma join CONVITE n=3 relay=ARQUIVO world=MUNDO escort` (ou `posa`, parados à sua frente). A magia: `-- ritual` ou `-- ritual=parede`, com `quebrar` para se afastar no fim; robô com `portal` sai do círculo. Chegada: `fantasma host gate=...` (números impressos por `-- ritual`) e o jogo com `-- entrar=CONVITE chegada foto=PREFIXO`. Navio: `-- navio=junto papel=passeio invocar` com `fantasma join CONVITE world=MUNDO piloto`, ou `papel=piloto` com `passeia`; como visitante, `fantasma host navio piloto` (ou `passeia`) e `-- navio=junto papel=... entrar=CONVITE`; `navio=abandono` testa o piloto que some e a volta para casa a bordo. O navio do robô é simplificado e atravessa a terra. Para visitar: `fantasma host tod=3 world=MUNDO` e `tools/jogo_teste.sh -- entrar=CONVITE foto=PREFIXO`.
