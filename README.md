# Bolor

**Deixa o bolor decidir a rota.**

Você solta cidades num mapa. Um bolor simulado cobre o mapa inteiro, sente
por onde o fluxo entre as cidades passa, engrossa os caminhos que valem a
pena e deixa o resto morrer. O que sobra é uma rede de rotas — desenhada
por um organismo sem cérebro, sem ninguém planejar.

- **Demo:** https://thebunnylab.github.io/bolor/
- **Trilha:** 07 — Logística & automação (Hack Brasil 2026)
- **Time:** The Bunny Lab — André de Moraes Barros e Ricardo Glaz

## De onde vem a ideia

Em 2010, pesquisadores japoneses puseram flocos de aveia sobre um mapa da
região de Tóquio, um floco por cidade, e soltaram o bolor limoso *Physarum
polycephalum* no lugar da capital. Em cerca de um dia ele tinha ligado os flocos
com uma rede de tubos comparável à malha ferroviária real de Tóquio em
custo, eficiência e tolerância a falhas. O artigo é:

> Tero, Takagi, Saigusa, Ito, Bebber, Fricker, Yumiki, Kobayashi, Nakagaki.
> *Rules for Biologically Inspired Adaptive Network Design.*
> Science 327, 439–442 (2010).

Junto com o experimento, eles publicaram a matemática que reproduz o
comportamento do bolor. O Bolor é essa matemática rodando ao vivo no seu
navegador, com as suas cidades.

## O problema

Desenhar uma rede — de rotas de entrega, de centros de distribuição, de
fibra, de ciclovias — é escolher entre três coisas que brigam entre si:

| Você quer | Mas isso pede |
|---|---|
| Rede barata (pouco asfalto) | Caminhos longos e nenhuma rota reserva |
| Caminhos diretos | Muita rede |
| Aguentar um trecho interditado | Voltas e redundância, que custam |

As ferramentas que resolvem isso com otimização clássica pedem um
especialista, um modelo e uma função de custo. O bolor acha um bom
equilíbrio sozinho, e um único botão muda o equilíbrio.

## O que dá para fazer na página

A página é uma bancada de laboratório. No meio, uma placa de Petri; nela,
flocos de aveia são cidades (como no experimento de Tóquio) e sal é
barreira (o bolor foge de sal).

- **Aveia**: um clique solta um floco. É comida: o bolor vai atrás.
- **Sal**: arraste para salgar o terreno — uma serra, um rio, uma área
  proibida. A rede dá a volta.
- **Raspa**: passe por cima para tirar aveia ou sal. A rede se reorganiza.
- **Fome do bolor**: magra, média ou gulosa. Com pouca, ele liga todo
  mundo com o mínimo de tubo; com muita, abre atalhos e rotas de reserva.
- **Carregar capitais** põe as 20 capitais nas suas latitudes e
  longitudes; **Jogar aveia** sorteia cidades; **Lavar a placa** limpa.
- **Leitura da placa**, três números que mudam ao vivo:
  - **Tubo gasto** — quanto a rede mede, comparada com a menor árvore que
    liga as cidades em linha reta.
  - **Volta extra** — quanto o caminho de cidade a cidade, pela rede, é
    mais longo que a linha reta.
  - **Aguenta corte** — que parte da rede pode cair sem ilhar ninguém.

## Como funciona

A placa é uma malha fina de tubos (1.118 nós e 3.232 tubos). Cada tubo
tem uma condutividade `D` e um comprimento `L`.

1. Uma cidade bombeia fluido e outra recebe. A pressão em cada nó sai da
   conservação do fluido (lei de Kirchhoff), resolvida por gradiente
   conjugado. Com as pressões, o fluxo em cada tubo é
   `Q = D · (p_a − p_b) / L`.
2. Cada tubo se adapta ao que carregou:
   `dD/dt = f(|Q|) − D`, com `f(Q) = Q^γ / (1 + Q^γ)` e `γ = 1,8`.
   Tubo que carrega fluxo engrossa. Tubo que não carrega afina e morre.
3. Repete, 25 vezes por segundo.

Mudar a fome faz o bolor crescer de novo do zero, com o novo apetite.

Nenhum tubo sabe onde estão as cidades. A rede aparece porque um tubo
largo rouba fluxo do vizinho estreito (`γ > 1`) e porque o crescimento
satura: quando há fluido de sobra, dois caminhos sobrevivem lado a lado, e
a rede ganha uma rota reserva.

**Uma diferença para o artigo, dita com clareza:** o artigo sorteia um par
de cidades por passo. Aqui, a cada passo toda cidade troca com uma
parceira sorteada, e o tubo cresce pela soma do que os pares carregaram.
A lei de cada par é a do artigo; a soma faz um trecho que muitos pares
dividem virar um tronco largo, e faz a largura do trecho de uma cidade
não depender de quantas cidades há no mapa.

O modelo está em [`src/application/mold.rs`](src/application/mold.rs), sem dependência nenhuma,
com testes: o fluido se conserva em todo nó; duas cidades terminam com uma
estrada só; mais apetite dá mais rede e mais rotas alternativas; uma
barreira manda a estrada dar a volta; sozinho, o bolor murcha.

## Limites, ditos com clareza

- O terreno é plano e todo trecho custa o mesmo por quilômetro, salvo as
  barreiras que você pinta. Relevo, rios e estradas que já existem não
  entram.
- As cidades pesam igual. Demanda por cidade (população, volume de
  entregas) é o próximo passo natural.
- A rede sai sobre uma malha, então os caminhos têm um leve zigue-zague.
- É um método que acha um bom equilíbrio, não a rede ótima.
- O mapa das capitais usa só latitude e longitude: não há litoral nem
  fronteira desenhados, e o bolor não sabe o que é mar.
- Do desenho ficaram de fora o balanço do adesivo, o halo na cidade de
  origem e os flocos tortos: cada floco é uma elipse reta. No celular, a
  dica de cada ferramenta não aparece.

## Como rodar

O Bolor é escrito em Rust com o [bunny-ui](https://github.com/thebunnylab/bunny_ui),
um framework de interface que desenha a mesma tela no navegador (WebGL2),
no macOS, no Windows, no Linux, no iOS e no Android.

```bash
cargo install --git https://github.com/thebunnylab/bunny_ui bunny-cli
bunny run -d web       # no navegador, em http://localhost:8080
bunny run              # como app nativo neste computador
bunny build web        # o site pronto para publicar, em build/web
cargo test             # os testes do modelo e dos textos
```

O `Cargo.toml` fixa o bunny-ui no último commit da `main` dele, e a página
usa o que há de mais novo no framework:

- **`#[derive(Component)]`**: cada parte da página é uma struct com um
  `body`, e o derive escreve a função que a cria e um método por campo.
- **Campos como construtor**: `figure().name("Extensão").amount("1,24×")`,
  sem tipo de builder e sem `.build()`.
- **View model com `#[observable]`**: o modelo da página é uma struct
  comum, com métodos em Rust simples; uma view que mostra um campo não
  roda quando outro campo muda. O campo do bolor se repinta 25 vezes por
  segundo e os números do painel só quando uma medição nova chega.

A demo publicada é a pasta `build/web` no GitHub Pages: um arquivo wasm de
1,3 MB e a cola em JavaScript do framework. As duas fontes (Bricolage
Grotesque e JetBrains Mono) vêm do Google Fonts. Não há servidor: o bolor vive
no seu aparelho.

## Onde está cada coisa

O código está em inglês. Os textos que o visitante lê estão em português
e em inglês, num arquivo só.

| Arquivo | O que tem |
|---|---|
| [`src/application/mold.rs`](src/application/mold.rs) | O modelo do bolor e as medidas da rede. Não depende do framework |
| [`src/application/mold_tests.rs`](src/application/mold_tests.rs) | Os cinco fatos que o modelo tem que cumprir |
| [`src/application/culture.rs`](src/application/culture.rs) | A cultura: o bolor na placa, a aveia, o sal, a fome e o relógio |
| [`src/presentation/bench.rs`](src/presentation/bench.rs) | As views: a bancada de mesa, a coluna de celular e os componentes que as duas dividem |
| [`src/presentation/bench_vm.rs`](src/presentation/bench_vm.rs) | O view model (`#[observable]`): o que a página mostra e os comandos |
| [`src/presentation/plate.rs`](src/presentation/plate.rs) | A placa de Petri: pinta o vidro, o bolor, a aveia e o sal, e recebe o toque |
| [`src/presentation/ground.rs`](src/presentation/ground.rs) | O fundo da página, que também mede a janela |
| [`src/presentation/strings.rs`](src/presentation/strings.rs) | Todos os textos da página, em português e em inglês, e o jeito de cada idioma escrever números, com testes |
| [`src/lib.rs`](src/lib.rs) | A raiz: cria o view model e entrega à página |
| [`web/index.html`](web/index.html) | A página que hospeda o app no navegador; carrega as fontes antes do app |
| [`design/DESIGN.md`](design/DESIGN.md) | A direção de design: cores, tipografia, a placa, os textos, mesa e celular |
| [`design/mockup-desktop.html`](design/mockup-desktop.html), [`mockup-mobile.html`](design/mockup-mobile.html) | Os dois mockups, em HTML estático |
| [`design/page.html`](design/page.html) | O mockup de mesa achatado, a primeira entrada do conversor |

## Mesa e celular

É uma página só. O fundo da página mede a janela, e a página escolhe a
composição que cabe:

- **1.100 px ou mais:** a bancada em três colunas — a história, a placa,
  os controles.
- **Menos que isso:** uma coluna, na ordem do polegar — nome, placa em
  largura total, as três leituras em cartões, a fome, as ferramentas e
  os comandos. A história fica atrás do botão **i**.

As duas usam os mesmos componentes: `dish(vm).small(true)`,
`tool_key(vm, Tool::Oat).small(true)`. A placa pequena tira os nomes das
cidades, aumenta os flocos e engrossa as veias.

## Português e inglês

A página abre no idioma que o visitante pediu ao sistema dele: inglês se
o inglês vem antes na lista do navegador, português nos outros casos. A
tecla **PT / EN** no topo troca na hora.

Os textos usam o `catalog` do bunny-ui: uma chave por texto e uma tabela
por idioma, escolhida pelo `Locale`. Uma macro escreve as chaves e as
duas tabelas a partir de uma lista só, então um texto e a tradução dele
não se desencontram, e um teste garante que nenhum está vazio. Os números
seguem o idioma: `1,32×` e `1.118 nós` em português, `1.32×` e
`1,118 nodes` em inglês.

## Do desenho ao código

O visual foi desenhado como uma página HTML e trazido para o bunny-ui
pelo conversor do próprio framework:

```bash
bunny import html design/page.html --out page.rs
bunny import html design/mockup-mobile.html --out mobile.rs
```

Ele abre a página num Chrome sem janela, lê cada caixa e o estilo
calculado dela, e escreve um módulo com `pub fn view() -> impl View`:
fontes, tamanhos, cores, cantos, bordas e rotações já como modificadores.
O `src/presentation/bench.rs` são esses módulos com nome nos componentes,
larguras flexíveis no lugar das fixas, e os controles ligados ao view
model. A placa não passa pelo conversor: ela é pintada à mão em
`src/presentation/plate.rs`, quadro a quadro.

## Sobre o código

Todo o código deste repositório foi escrito durante o Hack Brasil 2026. A
única dependência direta é o `bunny-ui`, o framework de código aberto do
próprio time, que é público e entra aqui só como dependência.

## Próximos passos

- Peso por cidade: demanda real de cada ponto.
- Terreno: custo por trecho a partir de relevo e de estradas existentes.
- Importar pontos de uma planilha (clientes, lojas, centros de distribuição).
- Exportar a rede para um arquivo de mapa.
- App nativo para Android e iOS a partir do mesmo código.

## Licença

MIT — veja [`LICENSE`](LICENSE).
