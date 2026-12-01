# Bolor — direção de design (handoff)

Referência visual: `design/mockup-desktop.html` (mockup HTML da tela inteira; abre direto no navegador,
snapshot com fome "Média" e ferramenta "Aveia". Os `.dc.html` em `design/canvas-src/` são a fonte do canvas de design e só renderizam lá). Este arquivo é a
especificação para portar o visual e o texto para o app em bunny-ui
(`src/views.rs`, `src/field.rs`, `src/model.rs`).

## Conceito

O app é um experimento de laboratório, não um painel de logística.
O mapa é uma **placa de Petri**: ágar escuro, bolor amarelo
(a cor real do *Physarum*), cidades como **flocos de aveia** (como no
experimento de Tóquio de 2010), barreiras como **sal** (o bolor foge de
sal). Tom de voz: atrevido, curto, falando a língua do experimento.

## Cores

| Token | Hex | Uso |
|---|---|---|
| AGAR | `#0B0F0A` | fundo da página |
| PLATE | `#111810` | fundo dentro da placa |
| PANEL | `#161E14` | fundo de botões/controles inativos |
| LINE | `#2A3326` | bordas, divisórias tracejadas |
| LINE_2 | `#3B4734` | aro da placa, marcações, bordas de botões secundários |
| CREAM | `#EFE6CC` | texto principal, flocos de aveia |
| SOFT | `#B9C0AC` | texto de apoio |
| MUTED | `#9AA48E` | rótulos, notas, cabeçalho |
| MOLD | `#F5D90A` | bolor, título, seleção, números |
| FLOW | `#FFF6C2` | traço animado de fluxo nos troncos |
| DEAD | `#5E6B2A` a 35% | tubos morrendo (malha de fundo) |
| SALT | `#FFFFFF` hachurado 35° | barreira |

Substitui: `INK`, `MUTED`, `PAPER`, `CARD` em `views.rs` e `NIGHT`,
`DUST`, `ROCK`, `OAT` em `field.rs`. Cidades deixam de ser laranja
(`OAT #FF8A3D`) e passam a creme. `vein()` deve usar MOLD com alfa pela
condutividade.

## Tipografia

- Títulos e texto: **Bricolage Grotesque** (700–800, tracking negativo).
- Rótulos, dados, números: **JetBrains Mono** (400/600).
- Wordmark "bolor": minúsculo, 148 px, 800, tracking −0,06em,
  quebrado em duas linhas ("bo" / "lor"), cor MOLD, entrelinha 0,82.
- Se o bunny-ui não carregar fontes custom, usar o mais próximo:
  sans pesada para títulos, mono para dados.

## Layout (desktop, ~1440 px)

Cabeçalho fino (mono, caixa alta, MUTED, borda inferior tracejada):
esquerda "Espécime nº 07 · *Physarum polycephalum*", direita
"Hack Brasil 2026 · Trilha 07 · Logística & automação".

Três colunas:

1. **Esquerda (~300 px):** wordmark, título, texto de apoio, adesivo,
   história de origem + citação.
2. **Centro (até 720 px, quadrado):** a placa de Petri.
3. **Direita (~320 px):** Na sua mão → Fome do bolor → botões →
   Leitura da placa.

### A placa

- Círculo com aro duplo (LINE 2 px e LINE_2 1 px tracejado) e 72
  marcações radiais no aro (uma longa a cada 6), como vidraria.
- Campo recortado no círculo. Fora do círculo não se desenha nada.
- Malha de fundo: tubos finos que morreram (DEAD).
- Veias: MOLD, largura pela condutividade, "respirando" (opacidade
  0,92 ↔ 0,62, ciclo ~3,4 s).
- Troncos (tubos mais largos): traço tracejado FLOW por cima,
  correndo no sentido do fluxo (~1,1 s por ciclo).
- Cidades: elipse creme 18×12 com contorno AGAR, rotação variada (cada
  floco torto), nome em mono 12 px creme ao lado.
- Halo pulsante (raio 14↔22) na cidade de onde o bolor nasceu.
- Sal: faixa larga hachurada branca + rótulo "SAL" em mono.
- Etiqueta colada no canto superior direito, girada 8°, fundo CREAM,
  texto AGAR mono: "PLACA 01 · BRASIL" / "14 flocos · 1 serra de sal"
  (contagens ao vivo).
- Embaixo da placa, em mono MUTED: "crescendo há 14h22 ·
  1.500 nós · 4.500 tubos · roda no seu aparelho, sem servidor".

## Componentes

- **Ferramentas:** três botões grandes lado a lado (≥88 px de altura),
  cantos assimétricos (14/4/14/4). Inativo: PANEL + borda LINE + texto
  CREAM. Ativo: preenchido MOLD, texto AGAR. Nome em 26 px 800, função
  em mono 11 px.
- **Fome do bolor:** controle segmentado em pílula (fundo PANEL, borda
  LINE) com Magra / Média / Gulosa; o ativo fica MOLD. No app pode
  continuar sendo o slider (0,2–5,0), com esses três nomes como marcas
  e o texto de humor mudando por faixa.
- **Botões secundários:** pílula transparente, borda LINE_2, ≥44 px.
- **Leituras:** linhas separadas por traço; nome 16 px 700 + nota 13 px
  MUTED à esquerda, valor em mono 34 px MOLD à direita.
- **Adesivo:** bloco MOLD com texto AGAR 20 px 800, cantos irregulares
  (4/18/6/22), girado −4°, balançando de leve.
- Respeitar "reduzir movimento": parar todas as animações.

## Texto (substitui o atual)

### Coluna esquerda

- Título: **O melhor planejador de rotas não tem cérebro.**
- Apoio: Solte suas cidades na placa. O bolor cresce entre elas, engorda
  os caminhos que valem a pena e deixa o resto morrer de fome. O que
  sobra é a sua malha.
- Adesivo: nenhum neurônio / foi usado nesta / rota.
- Origem: Em 2010, com flocos de aveia num mapa, ele redesenhou a
  ferrovia de Tóquio. Tão boa quanto a de verdade. Agora é o seu mapa.
- Citação: Tero et al., *Science* 327, 439–442 (2010).

Remove: "Deixa o bolor decidir a rota." e "Cada ponto laranja é uma
cidade…".

### Na sua mão (`Tool` e `hint()`)

| Ferramenta | Antes | Nome | Função | Dica |
|---|---|---|---|---|
| `Tool::City` | Cidade | Aveia | vira cidade | Clique e solte um floco. É comida: o bolor vai atrás. |
| `Tool::Barrier` | Barreira | Sal | vira barreira | Arraste pra salgar o terreno. Serra, rio, área proibida: ele odeia sal e dá a volta. |
| `Tool::Eraser` | Borracha | Raspa | apaga | Passe por cima pra raspar aveia ou sal. A rede se reorganiza sozinha. |

### Fome do bolor (antes "Apetite do bolor"; `character()`)

- Extremos do slider: "magra" / "gulosa" (antes "rede barata" /
  "rede robusta").
- Magra: Faminto e pão-duro: liga todo mundo com o mínimo de tubo.
  Caiu um trecho, alguém fica ilhado.
- Média: Já sobra energia pra uns atalhos e as primeiras rotas de
  reserva.
- Gulosa: Banquete. Atalho pra todo lado: mais tubo, viagem mais curta,
  e nenhum corte isola ninguém.

### Botões

Capitais → **Carregar capitais** · Sortear → **Jogar aveia** ·
Limpar → **Lavar a placa**

### Leitura da placa (antes o `heading()` das figuras)

| Antes | Nome | Nota |
|---|---|---|
| Extensão | Tubo gasto | comparado com o mínimo possível em linha reta |
| Desvio médio | Volta extra | quanto a viagem é mais longa que a linha reta |
| Com rota alternativa | Aguenta corte | da rede pode cair sem ilhar nenhuma cidade |

Os valores do mockup (1,19× etc.) são ilustrativos; no app continuam
vindo de `measure`.

## Celular (~390 px)

Referência: `design/mockup-mobile.html`. Uma coluna só, sem rolagem
numa tela típica, nesta ordem:

1. **Topo:** "bolor" numa linha (44 px, 800, MOLD) + "espécime nº 07"
   em mono MUTED; à direita, botão redondo de info (44 px) que abre a
   história de origem e a citação (saem da tela principal).
2. **Título:** "O melhor planejador de rotas não tem cérebro." (23 px,
   700). O texto de apoio sai da tela principal e vai para o info.
3. **Placa:** largura total (358 px). Sem nomes de cidade (só os
   flocos, maiores: elipse 24×16); traços engrossados ~1,3× para ler no
   tamanho pequeno. Adesivo menor (13 px) no canto inferior esquerdo,
   sobrepondo a borda; etiqueta "PLACA 01 · 14 flocos · 1 sal" no canto
   superior direito.
4. **Leituras:** três cartões lado a lado (borda tracejada LINE), valor
   em mono 22 px MOLD + nome em 12 px. Sem as notas.
5. **Fome:** pílula segmentada com rótulo "FOME" embutido à esquerda;
   texto de humor logo abaixo (13 px, SOFT).
6. **Ferramentas:** três botões de 64 px (nome 20 px + função mono
   10 px), mesmos estados do desktop. A dica de cada ferramenta pode
   virar um aviso curto sobre a placa ao trocar de ferramenta.
7. **Ações:** Capitais · Jogar aveia · Lavar placa, pílulas iguais
   dividindo a largura, ≥44 px.

Ferramentas e fome ficam no terço de baixo, ao alcance do polegar.

## Fora de escopo deste handoff

O mapa do mockup tem 14 capitais posicionadas à mão só para ilustrar;
o app usa as coordenadas reais de `CAPITALS`. Não mudar o modelo
(`src/mold.rs`).
