<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" height="96" alt="Ícone do Renome">
</p>

<h1 align="center">Renome</h1>

<p align="center">
  Organize suas fotos, filmes, séries, músicas, livros, quadrinhos e jogos:
  nomes certos, pastas arrumadas, dados e capas dos melhores catálogos,
  legendas, conversões e cópias repetidas encontradas.<br>
  Você vê tudo antes de qualquer mudança e pode desfazer depois.<br>
  Gratuito e de código aberto, para Linux, Windows e macOS.
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Português (Brasil)</b> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  <a href="https://github.com/rafaellgc/Renome/releases/latest"><b>Baixar</b></a> ·
  <a href="#recursos">Recursos</a> ·
  <a href="#capturas-de-tela">Capturas de tela</a>
</p>

![O Renome arrumando nomes de arquivos: os sublinhados viram espaços, os espaços a mais somem e cada palavra ganha maiúscula, com as alterações destacadas](docs/screenshots/pt-BR/main.png)

## Como funciona

1. **Adicione os arquivos**: arraste arquivos ou pastas para a janela.
2. **Escolha as regras**: há regras para cada tipo de arquivo (Foto, Filme,
   Série, Legenda, Música, Livro, Quadrinho e Jogo), que leem os dados do
   próprio arquivo ou os buscam nos catálogos, e regras para o texto do nome
   (substituir texto, numerar, reorganizar as partes…). As regras se
   empilham: cada uma trabalha sobre o resultado da regra de cima.
3. **Confira a prévia**: os nomes e as pastas novas aparecem enquanto você
   ajusta as regras, com as alterações destacadas. Quando uma busca fica em
   dúvida, você escolhe; problemas, como dois arquivos que ficariam com o
   mesmo nome, são apontados antes de qualquer mudança.
4. **Aplique**: além de renomear e mover, o Renome faz o que você ativou nas
   opções das regras, como salvar capas e `.nfo`, baixar legendas, gravar
   tags e converter formatos. Nada é sobrescrito, e tudo pode ser desfeito
   pelo Histórico, mesmo depois de fechar o programa.

O manual embutido (F1) explica cada regra com exemplos.

## Recursos

### Regras para o nome

- **Substituir texto** e **Expressão regular**.
- **Reorganizar partes**: `Série - Título - S01E01` → `Série - S01E01 - Título`.
- **Nomes de uma lista**: cada linha de um texto vira o nome de um arquivo,
  na ordem da tabela.
- **Maiúsculas / minúsculas**.
- **Inserir** texto, data (inclusive a data em que a foto foi tirada, lida
  do EXIF) ou o nome da pasta.
- **Numerar**, com a opção de recomeçar a contagem em cada pasta.
- **Remover caracteres**, **Remover trecho**, **Caractere em posição** e
  **Extensão**.
- **Converter caracteres**: conserta acentos quebrados (`CoraÃ§Ã£o` →
  `Coração`), passa cirílico e grego para letras latinas, separa palavras
  grudadas (`MinhaViagem` → `Minha Viagem`) e gera nomes seguros para a
  internet.
- Renomeia pastas também, inclusive junto com os arquivos que estão dentro
  delas.
- As buscas de filmes, séries, livros e quadrinhos leem o nome do jeito que
  as regras acima delas o deixaram; assim, um "Substituir texto" pode
  corrigir uma abreviação antes da busca.

### Prévia e lista

- A prévia destaca o que sai e o que entra em cada nome.
- Qualquer nome novo pode ser editado à mão na própria prévia (clique duplo
  ou F2).
- Filtro da lista: só os arquivos visíveis são renomeados. Além do nome, o
  filtro aceita tamanhos (`>40MB`), datas (`=2024`, `<7d`) e pastas
  (`folder:"Season 2"`).
- Ordenação pelo nome novo (padrão) ou por qualquer coluna.
- Exportação da lista (nome atual, nome novo, pasta e situação) para CSV,
  para conferir um lote grande numa planilha.
- Conjuntos de regras salvos em JSON.
- Uso pelo teclado: Ctrl+Enter renomeia, Ctrl+Z desfaz a última alteração
  na lista, as setas percorrem a lista, F2 edita um nome e F1 abre o manual.

### Segurança

- Os conflitos são detectados antes de renomear: nomes repetidos, arquivos
  que já existem, nomes inválidos e caracteres que o Windows não aceita.
- Renomeação em duas fases: trocas entre arquivos (a↔b) funcionam e nenhum
  arquivo é sobrescrito. Se o programa ou o computador parar no meio de uma
  renomeação ou de um desfazer, na próxima abertura todos os arquivos voltam
  a ter um nome de verdade.
- Histórico permanente com **desfazer**, mesmo depois de fechar o programa.

### Arquivos repetidos

- Encontra na lista arquivos de conteúdo idêntico, mesmo com nomes
  diferentes, e os mostra agrupados.
- Encontra o mesmo filme, episódio, quadrinho ou livro em vários arquivos
  (um filme em 4K e em 1080p, uma edição em CBR e em CBZ, um livro em EPUB
  e em PDF) e marca o que vale a pena manter.
- Encontra imagens parecidas (a mesma foto redimensionada, recomprimida ou
  levemente editada, e fotos tiradas em sequência) e as mostra agrupadas.
- As imagens dos dois tipos de grupo podem ser comparadas lado a lado
  (tamanho, pixels, data em que foram tiradas, com a maior indicada), e as
  que você marcar só vão para a Lixeira depois que você confirmar.

### Fotos

- Dá nome a fotos, arquivos RAW, edições e vídeos de celular pela data em
  que foram feitos (a data gravada no arquivo ou, na falta dela, a que
  aparece no nome), sem internet.
- Usa chaves como ano, mês, câmera, tamanho e a cidade, o estado e o país
  onde a foto foi tirada. O lugar vem do GPS das fotos e dos vídeos de
  celular, procurado numa lista de lugares do mundo inteiro (GeoNames)
  guardada dentro do programa; nada é enviado para lugar nenhum.
- Pode separar as fotos em pastas `Ano/Ano-Mês`.
- Os arquivos de uma mesma foto (JPEG, RAW, `.xmp` e o vídeo da Live Photo)
  ficam juntos, e as fotos tiradas no mesmo segundo são numeradas.
- Pode ajustar a data de cada arquivo para o momento em que foi tirado
  (desfeito junto com a renomeação). Nada é gravado dentro dos arquivos.

### Filmes e séries

- **Filmes**: dá nome aos arquivos com dados do TMDB
  (`Título (Ano) [tmdbid-12345]`, o formato que o Jellyfin reconhece).
  Escolhe o filme sozinho quando tem certeza e deixa você escolher quando
  não tem.
- Opcionalmente, salva o `.nfo` e o pôster ao lado de cada filme, para
  Jellyfin, Kodi e Emby.
- **Séries**: dá nome aos episódios com dados do TMDB
  (`Série (Ano) - S01E02 - Título`). Entende o número do episódio escrito de
  várias formas (`S01E02`, `1x02`, `T1 E2`, `Season 1 Episode 2`, numeração
  absoluta) e confere esse número com o título que está no nome; quando os
  dois não batem, você decide.
- Uma pasta que mistura várias séries é pesquisada série por série.
- Opcionalmente, organiza os episódios em `Série (Ano) [tmdbid-…]/Season 01`
  e salva `tvshow.nfo`, um `.nfo` por episódio e as imagens, para Jellyfin,
  Kodi e Emby.
- Os episódios já exibidos que faltam nas temporadas que você tem aparecem
  como linhas esmaecidas e podem ser exportados para CSV.
- Animes podem ser pesquisados no AniList, sem chave, com as temporadas
  reunidas numa única série.
- Ao mover para a pasta da biblioteca, um arquivo que a busca não
  identificou fica onde está até você decidir.
- **Dados dentro do vídeo**: grava o conteúdo do `.nfo` (título, título
  original, data, sinopse, gêneros, classificação indicativa, nota, elenco
  com personagens, direção, roteiro, estúdios, coleção, trailer, série,
  temporada, episódio, pôster e imagem de fundo) dentro de vídeos MKV e MP4,
  em segundos e sem regravar o vídeo.
- Antes disso, pode limpar o que veio de brinde com o arquivo (títulos de
  sites, comentários, capas antigas) e dar nome às faixas de áudio e de
  legenda pelo idioma (`Português (Brasil)`, `English – SDH`), distinguindo
  duas dublagens ou duas legendas do mesmo idioma.
- O desfazer devolve o arquivo idêntico, byte a byte.

### Legendas

- Baixa as legendas de filmes e episódios nos idiomas que você escolher, do
  OpenSubtitles.com, do SubDL e do SubSource (com suas próprias chaves
  gratuitas), dando preferência às que foram feitas para aquele arquivo
  específico.
- Converte ASS/SSA, VTT, SUB e SMI para SRT e regrava em UTF-8 as legendas
  em codificações antigas.
- Remove propagandas, créditos e as marcações para deficientes auditivos.
- Atrasa ou adianta as legendas e corrige o descompasso causado por taxas
  de quadros diferentes.
- Extrai as legendas em texto de vídeos MKV para arquivos ao lado deles.
- Tudo sem internet e desfeito junto com a renomeação.

### Música

- Dá nome às músicas a partir das tags (`01 - Título`, artista, álbum, ano,
  disco…; em coletâneas, o artista também) e, opcionalmente, as organiza em
  pastas `Artista/Álbum (Ano)`, levando junto capas, letras e faixas bônus.
- Opcionalmente, identifica cada álbum no MusicBrainz (pelo número e pela
  duração das faixas, deixando você escolher a edição em caso de dúvida)
  para corrigir títulos e nomes, e salva a capa do álbum.
- Músicas sem tags e álbuns que a busca não encontra são identificados pelo
  som (AcoustID).
- Pode criar uma playlist `.m3u8` para cada álbum e gravar nas próprias
  músicas as tags e a capa do lançamento (com desfazer).

### Livros e audiolivros

- Dá nome a arquivos EPUB, MOBI, AZW3, PDF, FB2 e DjVu com dados do Open
  Library (`Autor - Título (Ano)`), usando o ISBN, o título e o autor
  gravados no arquivo ou presentes no nome.
- Os ISBNs que o Open Library não conhece são procurados no Google Books
  (com sua própria chave gratuita) e na BrasilAPI (edições brasileiras). O
  Google Books também completa e amplia a busca por título.
- Escolhe o livro sozinho quando tem certeza e deixa você escolher quando
  não tem.
- Opcionalmente, organiza os livros em pastas `Autor/Título` e salva
  `cover.jpg` e um `metadata.opf` (lido pelo Audiobookshelf e por
  gerenciadores de e-books).
- Pode gravar os dados dentro de livros EPUB, AZW3, MOBI e FB2, atualizar
  livros EPUB 2 para EPUB 3 e reduzir as imagens grandes, tudo desfeito
  como qualquer renomeação.
- **Audiolivros** (na regra de livros): os arquivos de uma pasta (com as
  subpastas `CD1`, `CD2`…) ou um `.m4b` formam um único livro, pesquisado
  uma só vez pelas tags e pelo nome da pasta. Recebem nome com o número da
  parte e o narrador e são organizados em `Autor/Título` com a capa, do
  jeito que o Audiobookshelf, o Jellyfin e o Plex os leem.

### Conversão de livros

- Depois de renomear, converte arquivos EPUB, MOBI/AZW3, PDF, FB2/FBZ, Word
  (DOCX), LibreOffice (ODT), texto e HTML para EPUB, Kobo KEPUB, AZW3
  (Kindle), FB2, PDF, Word (DOCX), LibreOffice (ODT), Markdown ou texto
  simples, com os dados encontrados ou digitados.
- Títulos, ênfases, listas, tabelas, notas de rodapé (com links de ida e
  volta), imagens e a capa são mantidos.
- PDFs são reconstruídos como texto corrido: colunas, cabeçalhos e números
  de página repetidos, palavras quebradas, parágrafos divididos entre
  páginas e marcadores transformados em capítulos. PDFs escaneados viram
  livros de página fixa.
- A saída em PDF usa o componente web do sistema (por enquanto, só no
  Linux).
- O original fica ao lado ou vai para a Lixeira; o desfazer o traz de volta.
- Livros protegidos por DRM nunca são convertidos, e a proteção nunca é
  quebrada.
- Escrito do zero, sem nenhum conversor ou biblioteca nova adicionada.

### Quadrinhos

- Dá nome a arquivos CBZ, CBR, CB7, CBT, PDF, EPUB e MOBI/AZW3 por série e
  número (`Série #012 (2019)`, ou `Série v03` para volumes de mangá), a
  partir do `ComicInfo.xml` que está dentro do arquivo ou do próprio nome
  (números de edição, volumes, tomos, capítulos e anos, ignorando as notas
  do lançamento), sem internet.
- Opcionalmente, pesquisa a série no Grand Comics Database (edições de
  vários países; conta gratuita, com login só durante a sessão), no Metron
  (com seu próprio token; também acha a edição exata pelo código de barras
  gravado no arquivo ou impresso na capa), no Comic Vine (com sua própria
  chave) ou, para mangás, no MangaDex, no AniList e no MangaUpdates (sem
  conta). A capa do arquivo aparece ao lado da capa de cada catálogo, para
  ajudar na escolha.
- Organiza as pastas por série, com modelos prontos para Komga e Kavita.
- As edições que faltam nas suas séries aparecem como linhas esmaecidas e
  podem ser exportadas para CSV.
- Opcionalmente, grava os dados no `ComicInfo.xml` de cada CBZ, sem tocar
  nas páginas.
- Converte para CBZ arquivos CBR (RAR), CB7, CBT e PDF (as imagens são
  extraídas como estão; as demais páginas são desenhadas), quadrinhos em
  EPUB e Kindle (MOBI/AZW3) cujas páginas sejam todas imagens e pastas de
  imagens. O original pode ser mantido ou apagado, e tudo é desfeito como
  qualquer renomeação.
- O CBZ pode ser sem perdas (com a opção de renumerar as páginas de 001 a
  N, achatar as pastas e descartar arquivos inúteis) ou reduzido (páginas
  diminuídas para o tamanho e a qualidade que você escolher, em JPEG, WebP
  ou AVIF).
- Arquivos RAR são lidos com a libarchive, embutida no programa. Com o
  seu WinRAR (Windows) ou o `rar` de linha de comando (Linux, macOS), os
  dados também são gravados em CBR, e um CBR renumerado ou reduzido pode
  continuar CBR; desfazer devolve o arquivo antigo idêntico, byte a byte.
  O Renome não traz um programa RAR.

### Quadrinhos para leitores digitais

- Transforma quadrinhos em livros de página fixa para leitores digitais:
  AZW3 para Kindle, EPUB, Kobo KEPUB, CBZ ajustado (KOReader) ou PDF
  (reMarkable, Kindle Scribe).
- Ajusta as páginas à tela de 127 modelos de leitores Boox, Kindle, Kobo,
  Nook, PocketBook, reMarkable, Supernote, tolino e Xteink, a tablets, a
  celulares ou a qualquer tamanho, oferecendo só os formatos que cada
  leitor abre (todos, se ele tiver o KOReader ou um aplicativo).
- Pode cortar margens vazias e números de página, dividir ou girar páginas
  duplas, reduzir uma capa que dá a volta no livro só à parte da frente,
  cortar tiras de webtoon entre os quadros e ampliar escaneamentos pequenos.
- Para telas de tinta eletrônica, pode realçar os tons, manter só os 16
  tons de cinza que elas exibem e suavizar a retícula nas telas coloridas.
- Junta as edições de uma série num único volume com sumário e divide
  livros grandes em partes. Mangás ficam da direita para a esquerda.

### Jogos (ROMs e imagens de disco)

- Identifica os jogos pelo conteúdo, e não pelo nome, comparando-os com os
  arquivos DAT dos projetos de preservação (No-Intro, Redump, MAME,
  FinalBurn Neo…), soltos ou dentro de zip, 7z e RAR, mesmo quando a ROM tem
  cabeçalho, foi aparada ou está com os bytes trocados. Depois, dá a eles o
  nome que consta no DAT.
- Compactados com arquivos faltando ou desconhecidos nunca são renomeados
  do jeito que estão. Um jogo compactado junto com arquivos inúteis é
  regravado sem eles, e o original é guardado para o desfazer.
- Relatório por situação (completo, incompleto, faltando) e lista dos jogos
  que faltam.
- Seleção de jogos por tipo, idioma e região, com um jogo por família nos
  DATs com pais e clones, e padrões de pastas.
- **Ferramentas**:
  - reconstruir conjuntos (split, merged, non-merged, standalone) em zip,
    zip com Zstandard, 7z, pastas ou arquivos soltos, com a opção de usar
    links em vez de cópias e uma quarentena para o que não foi usado;
  - converter uma coleção entre tipos de compactado e corrigir os nomes
    dentro dos compactados;
  - imagens CHD: criar, verificar, extrair e recomprimir, com o chdman do
    MAME embutido;
  - patches (IPS, UPS, BPS, PPF, xdelta) aplicados em cópias, com as somas
    de verificação do cabeçalho corrigidas, também em ROMs dentro de zip,
    7z ou rar (o rar usa o seu WinRAR/rar, se houver; senão sai em zip);
  - ajustar ROMs: aparar, desfazer a aparagem, ordem de bytes do N64 e
    cabeçalhos;
  - criar um DAT a partir dos seus arquivos ou do que está faltando e
    comparar dois DATs;
  - playlists `.m3u` para jogos em vários discos.
- Nenhum DAT vem com o programa; o manual explica onde obtê-los.

### Servidores de mídia

- Avisa os servidores Jellyfin, Emby ou Plex para examinar de novo as pastas
  da biblioteca onde houve arquivos renomeados, movidos ou devolvidos. É
  opcional: as pastas são lidas do servidor e associadas às deste
  computador, inclusive em servidores dentro de contêineres, e só o pedido e
  os caminhos das pastas são enviados.

### Interface

- Em inglês, português e espanhol, com tema claro, escuro ou o do sistema.

## Capturas de tela

| | |
|---|---|
| ![Episódios de uma série com nome dado pelo TMDB e organizados em pastas de série e temporada, com os episódios que faltam em linhas esmaecidas](docs/screenshots/pt-BR/tv-missing.png) | ![Escolha entre filmes de mesmo título, com os pôsteres](docs/screenshots/pt-BR/movies.png) |
| Séries: episódios com nome e organizados em `Série (Ano)/Season 01`, com os que faltam à mostra | Filmes: quando vários têm o mesmo título, você escolhe |
| ![Legendas encontradas para um filme, por idioma, com a melhor de cada uma já escolhida](docs/screenshots/pt-BR/subtitles.png) | ![Músicas com nome dado pelas tags e organizadas em pastas de artista e álbum](docs/screenshots/pt-BR/music.png) |
| Legendas: a melhor de cada idioma, do OpenSubtitles, do SubDL e do SubSource | Música: nomes e pastas `Artista/Álbum (Ano)` a partir das tags |
| ![Nomes bagunçados de quadrinhos transformados em série e número, em pastas por série, no tema escuro](docs/screenshots/pt-BR/comics.png) | ![Quadrinhos transformados em livros para Kindle, com o leitor escolhido numa lista de modelos](docs/screenshots/pt-BR/comic-ebook.png) |
| Quadrinhos: série, número e pastas por série, sem internet (tema escuro) | Quadrinhos em e-books, ajustados à tela de 127 leitores |
| ![Fotos do celular com nome dado pela data do nome e organizadas em pastas de ano e mês](docs/screenshots/pt-BR/photos.png) | ![O menu + Regra, com regras por tipo de arquivo e regras para o texto do nome](docs/screenshots/pt-BR/rules-menu.png) |
| Fotos: nome pela data em que foram tiradas, em pastas `Ano/Ano-Mês` | Regras por tipo de arquivo e para o texto do nome |
| ![Manual embutido](docs/screenshots/pt-BR/help.png) | ![Janela Sobre, com as fontes de dados](docs/screenshots/pt-BR/about.png) |
| Manual embutido, em inglês, português e espanhol | Janela Sobre, com as fontes de dados |
| ![Arquivos de jogos com nome dado por um DAT, reconhecidos pelo conteúdo, com os jogos do DAT que faltam em linhas esmaecidas](docs/screenshots/pt-BR/games.png) | ![Filmes com nome dado pelo TMDB, com título, ano e id do TMDB](docs/screenshots/pt-BR/movies-list.png) |
| Jogos: ROMs com nome dado por um DAT, pelo conteúdo, com os que faltam à mostra | Filmes: título, ano e id do TMDB, prontos para Jellyfin, Plex e Kodi |

Todos os nomes que aparecem nas capturas de tela são inventados.

A especificação funcional está em [SPEC.md](SPEC.md) (em inglês).

## Download

Os instaladores ficam anexados a cada [versão](https://github.com/rafaellgc/Renome/releases):

| Sistema | Arquivos |
|---|---|
| Linux | `.AppImage` (qualquer distribuição), `.flatpak`, `.deb`, `.rpm` |
| Windows | `-setup.exe` ou `.msi` |
| macOS | `.dmg` (Intel e Apple Silicon; macOS 11 Big Sur ou mais recente, com Safari 16.4 ou mais recente) |

Os instaladores não são assinados, por isso o Windows (SmartScreen) e o
macOS (Gatekeeper) mostram um aviso na primeira vez. No macOS, clique com o
botão direito no aplicativo e escolha *Abrir*.

O Flatpak não está no Flathub, mas tem repositório próprio; assim, as
atualizações chegam pelo `flatpak update` ou pela central de programas:

```
flatpak install --user https://rafaellgc.github.io/Renome/io.github.rafaellgc.Renome.flatpakref
```

O arquivo `.flatpak` baixado (clique duplo, ou `flatpak install --user
Renome_<versão>_x86_64.flatpak`) também recebe atualizações desse
repositório. O runtime do GNOME de que ele precisa vem do Flathub.

As versões AppImage, Windows e macOS procuram uma versão nova ao abrir (é
uma opção) e podem baixá-la e instalá-la sozinhas; cada atualização é
conferida com a assinatura do projeto antes de ser instalada. Os pacotes
`.deb` e `.rpm` apenas indicam a página da versão.

## Linha de comando

Tudo o que a janela faz também está no `renome-cli`, um segundo programa
incluído em todos os pacotes. Ele compartilha com a janela as regras, as
buscas, as opções, as chaves, os conjuntos salvos e o Histórico (uma
renomeação feita no terminal pode ser desfeita na janela):

```sh
renome-cli preview ~/Videos/Series -r series           # só olha, nada muda
renome-cli apply ~/Musica/novas -r music --yes         # tags, capas e playlists como na janela
renome-cli apply . -r 'replace:find=_,replace= ' -r case
renome-cli apply ~/Livros --set "Minha biblioteca" --choose auto --json
renome-cli rom scan --dat ~/DATs ~/Jogos/GBA           # quais jogos você tem, pelo hash
renome-cli rom scan ~/Jogos/GBA                        # o DAT escolhido da biblioteca, como na janela
renome-cli rom rebuild --dat ~/DATs ~/Jogos --to ~/Conjuntos --format 7z
renome-cli undo
renome-cli rules number                                # opções e padrões de uma regra
renome-cli manual cli                                  # o capítulo do manual, no terminal
```

O comando se chama `renome-cli` nos pacotes `.deb` e `.rpm` (com páginas de
manual e complementos para bash, zsh e fish), `./Renome.AppImage cli …` no
AppImage, `flatpak run --command=renome-cli io.github.rafaellgc.Renome …` no
Flatpak, `renome-cli.exe` na pasta de instalação do Windows e
`Renome.app/Contents/MacOS/renome-cli` no macOS.

Quando uma busca fica em dúvida, o programa pergunta no terminal
(`--choose ask|auto|skip`, `--pick CAMINHO=ID`). O `--json` e os códigos de
saída (0 concluído, 1 falhou, 2 restaram dúvidas ou conflitos, 3 uso
incorreto, 130 interrompido) servem para scripts. As mensagens seguem o
`--lang pt|en|es`; os nomes dos comandos e das opções são em inglês. Veja o
[SPEC.md §8](SPEC.md) e o capítulo "Linha de comando" do manual.

O programa da janela também aceita caminhos, que entram na lista inicial:

```sh
renome ~/Imagens/viagem arquivo1.txt arquivo2.txt
```

## Estrutura do código

```
crates/renome-core/      núcleo em Rust puro (regras, prévia, aplicação, histórico, ROMs, conversões) + testes
crates/renome-archive/   leitura de RAR com uma cópia embutida da libarchive
crates/renome-services/  o que a janela e a linha de comando compartilham: catálogos, chaves, cache, etapas pós-renomeação
crates/renome-cli/       a linha de comando (renome-cli) + testes de integração
src-tauri/               aplicativo Tauri: comandos que expõem o núcleo à interface
src/                     interface em SvelteKit (SPA)
```

## Desenvolvimento

O núcleo compila e roda os testes em qualquer lugar:

```sh
cargo test -p renome-core
```

O aplicativo precisa do Node 22 e dos
[pré-requisitos do Tauri](https://v2.tauri.app/start/prerequisites/) para o seu sistema.

```sh
npm install
npm run tauri dev      # modo de desenvolvimento
npm run tauri build    # instaladores em target/release/bundle/
```

Em distribuições imutáveis (Fedora Silverblue, Bazzite…), compile dentro de
um distrobox:

```sh
distrobox create --name renome-dev --image registry.fedoraproject.org/fedora-toolbox:44
distrobox enter renome-dev -- sudo dnf install -y webkit2gtk4.1-devel openssl-devel \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel gcc gcc-c++ nodejs npm rpm-build
distrobox enter renome-dev
```

## Compilações e versões

O `.github/workflows/build.yml` compila para os três sistemas no GitHub:

- a cada push na `main`, os instaladores ficam em
  *Actions → execução → Artifacts*;
- enviar uma tag (`git tag v0.2.0 && git push --tags`) cria um rascunho de
  *Release* com todos eles anexados, além de um pacote Flatpak gerado a
  partir de `flatpak/io.github.rafaellgc.Renome.yml` (também gerado quando o
  workflow é executado manualmente). A tag também atualiza o repositório
  Flatpak assinado no branch `gh-pages` (`flatpak/publish-repo.sh`), com a
  chave GPG do secret `FLATPAK_GPG_KEY`;
- as atualizações dos instaladores são assinadas com a chave do secret
  `TAURI_SIGNING_PRIVATE_KEY` (senha em `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`),
  e a versão recebe um `latest.json`, que os programas leem. Um
  `npm run tauri build` local precisa dessas mesmas duas variáveis, ou do
  `-- --no-bundle`.

## Créditos

Criado por Rafael Luciano Gonçalves Correia e desenvolvido com a ajuda do
Claude (Anthropic).

O Renome é e continuará sendo gratuito. Se ele for útil para você e quiser
retribuir, você pode [deixar uma gorjeta no Ko-fi](https://ko-fi.com/rafaellgc).

## Licença

[MIT](LICENSE). As licenças dos componentes de código aberto embutidos no
programa estão na aba Licenças (Ajuda → Licenças), gerada durante a
compilação.
