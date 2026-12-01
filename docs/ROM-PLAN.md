# Plano do módulo de ROMs e discos

Estado (2026-11-30): **fases 1 a 5 feitas, mais o que sobrou delas (§18)** na parte que é segura e cabe
no desenho (o que ficou de fora de cada fase está nas §14 a §17). Fase 1
na §13, janela e `renome-cli rom scan|rename|fixdat|mkdat|diff|rebuild|
verify`; especificação em `SPEC.md` §2.7 e §8.5. Nada aqui está prometido
para uma versão.

Regra de todas as fases, a mesma do restante do projeto: a lógica mora em
`renome-core` / `renome-services`; a janela e o `renome-cli` só chamam. Nada
é duplicado em TypeScript nem no CLI. Um commit por passo; fmt, clippy
`-D warnings` e testes passam antes de cada commit.

## 0. Como este plano foi feito (sala limpa)

- As fontes sobre programas de gerenciamento de ROMs foram duas, ambas
  públicas e lidas como descrição de **comportamento**: a documentação de um
  gerenciador de referência (versão atual, enxuta e voltada a conjuntos de
  arcade) e, depois, um tutorial de usuário de 2003, de terceiros, sobre a
  versão clássica do mesmo tipo de programa (datado, vago em vários pontos
  e sem cobertura de consoles). As notas foram escritas em palavras próprias
  e ficam fora do repositório (uma por fonte). Nenhuma frase, nome de opção, nome interno, estrutura
  ou texto dessa documentação foi copiado, e o programa de referência não é
  citado no código, na interface nem no manual do Renome.
- Os termos "pai", "clone", "dividido", "mesclado", "não mesclado" e "autônomo"
  são vocabulário comum da comunidade de conjuntos de ROMs, não de um
  programa. Os formatos de DAT são abertos e documentados por seus projetos.
- **Nenhum dado de jogos entra no repositório**: nem DATs, nem nomes de
  jogos, nem hashes reais, nem imagens de disco. O programa é genérico; os
  DATs são do usuário. Exemplos no código, na interface e no manual usam
  nomes inventados. Os testes usam DATs e arquivos sintéticos criados na hora
  (ver §9).
- Cada dependência nova segue `renome-dependency-policy`: licença MIT,
  Apache-2.0, BSD, ISC, Zlib ou 0BSD (MPL-2.0 aceitável), mantida e
  amplamente usada, em formato grande em que erro custa caro.

## 1. Objetivo e princípios

Identificar arquivos de ROM e de imagens de disco **por conteúdo** (tamanho
e hash), compará-los com DATs que o usuário fornece, e então renomear,
organizar, reconstruir conjuntos e relatar o que falta, com mais segurança e
clareza do que as ferramentas antigas:

1. **Prévia e desfazer em tudo.** Nada muda sem o usuário ver o plano antes;
   tudo que o programa faz é registrado no Histórico e pode ser desfeito.
   Mover e apagar são exceções que exigem escolha explícita.
2. **Copiar por padrão** ao reconstruir. Mover (remover da origem) é uma
   opção separada, com confirmação que diz quantos arquivos e quantos GB.
   Nada fora das pastas escolhidas é tocado; o que "sobra" vai para uma
   pasta de quarentena que o usuário define, nunca direto para a lixeira
   sem aviso.
3. **Janela e CLI com a mesma lógica**, com as mesmas regras de saída
   (`--json`, códigos de saída) já definidas no SPEC §8.
4. **Hash paralelo, com cache e botão Parar**, pensados desde o começo.
   Cache por caminho enquanto tamanho e data não mudam (já existe para
   duplicados). Parar pode ser pedido a qualquer momento e deixa tudo
   consistente.
5. **Mensagens claras**: cada arquivo desconhecido, ruim ou duplicado diz o
   motivo em palavras de uso comum; a terminologia técnica fica em detalhe.
6. **Identificação por fatos.** Só o conteúdo (tamanho e hash) identifica.
   Nome do arquivo nunca decide sozinho; serve só de pista para ordenar a
   lista. Sem correspondência, o arquivo fica de fora e é relatado.
7. **Nenhuma obra ou jogo real no programa**: os nomes vêm do DAT do
   usuário em tempo de execução.
8. **Mesma política de falhas do projeto**: erro de leitura de um arquivo
   não derruba o lote; o relatório lista o que não pôde ser lido.

## 2. O que o Renome já tem e será reaproveitado

| Necessidade | O que existe | Observação |
|---|---|---|
| Hash de arquivo grande, em estágios, com cache por caminho | `identical.rs` (`HashCache`, `find_identical`, hash parcial e total, progresso, cancelamento) | Usa xxHash3-128, que serve para duplicados mas **não** para DAT: é preciso CRC32, MD5, SHA1 (e SHA256 quando o DAT trouxer). O cache passa a guardar vários algoritmos. |
| CRC32 | `crc32fast` já está na árvore de dependências | Falta SHA1/MD5 (crates `sha1`, `md5`, `sha2` do RustCrypto, MIT/Apache; a confirmar). |
| Ler zip, 7z, rar e outros | `renome-archive` (libarchive) e `sevenz-rust2` | Para ler o conteúdo de compactados, inclusive o CRC32 guardado no cabeçalho do zip, que evita descompactar. |
| Escrever zip | crate `zip` já usada em `convert.rs`, `docx_out.rs` etc. | Falta zip **canônico** (§5, fase 4). |
| Ler XML | `roxmltree` | Já serve para DAT pequeno; DATs grandes (dezenas de MB) pedem um leitor em fluxo (`quick-xml`, MIT) para não carregar tudo. A medir. |
| Modelo de nome (templates) | motor de modelos de `rules.rs`/`plan.rs` e `catalog.rs` | Nomes a partir dos campos do DAT (título, região, idiomas, revisão, marcas). |
| Prévia, aplicar, conflitos, nomes iguais | `plan.rs`, `apply.rs` (`Operation`, `execute_with`, `Hooks`), SPEC §3 e §4 | O módulo gera `Operation`s como as outras regras. |
| Histórico e desfazer | `apply.rs` (`HistoryEntry`, `Recovered`), backups em `tagwrite.rs` | Reconstruir cria muitos arquivos: o desfazer remove o que foi criado e devolve o que foi substituído. |
| Cópia grande, com progresso e Parar | `sync.rs` (`copy_file_range` em pedaços, sincronização por lote) | Reconstrução de coleções de centenas de GB. |
| Varredura de pastas | `scan.rs` (`ScanOptions`, `ScanResult`, itens ignorados) | Com filtros e extensões. |
| Pastas que sobram | tratamento de "arquivos adicionais" e pastas vazias | Para limpar entradas depois de mover. |
| Lixeira do sistema | crate `trash` | Quando o usuário escolher apagar. |
| Segredos, configurações, perfis | `renome-services` (`options.rs`, predefinições) | Perfis (§5, fase 5) reaproveitam as predefinições. |
| CLI | `renome-cli` (SPEC §8) | Subcomandos novos no mesmo padrão. |
| Robustez de parsers | testes de mutação (`robustness.rs`) | Todo leitor novo (DAT, cabeçalhos, CHD) entra nessa bateria. |

Não existe hoje: leitor de DAT, índice de hashes em memória, cálculo de
MD5/SHA1, zip canônico, leitor de cabeçalho de CHD, noção de pai/clone, relatório
de faltantes e a janela do módulo.

## 3. Formatos e convenções de que o plano depende

Fonte: conhecimento geral dos formatos abertos. **Nada abaixo foi verificado
contra os documentos oficiais**; cada item vira uma tarefa de conferência no
início da fase em que é usado.

- **DAT Logiqx (XML)**: raiz `datafile`, `header` (nome, descrição, versão,
  data, autor, URL, e um elemento opcional de preferências de mesclagem,
  de empacotamento e de itens sem dump, que existe em DATs reais e deve ser
  lido e respeitado ou ignorado com segurança), e uma lista de `game`/`machine` com `name`, `cloneof`,
  `romof`, `sampleof`, `description`, `year`, `manufacturer`; dentro, `rom`
  (`name`, `size`, `crc`, `md5`, `sha1`, `sha256`, `status` = `good`,
  `baddump`, `nodump`, `verified`, `merge`, `bios`, `offset`), `disk` (`name`,
  `sha1`, `md5`, `status`, `merge`) e `sample`. **A conferir**: `release`,
  `biosset`, `device_ref`, `archive`, `serial`, `header` por sistema.
- **DAT em formato de texto com chaves**, ainda comum em
  DATs antigos e do TOSEC. **A conferir** a gramática. Entra como segunda
  fase de leitura, depois do XML.
- **Listas de software e saída de listagem de MAME**: variantes do XML acima
  com `softwarelist`/`software`/`part`/`dataarea`/`diskarea`. **A conferir.**
- **Convenções de nomes**: projetos de preservação seguem padrões
  próprios (título, região entre parênteses, idiomas, revisão, marcas de
  dump). Cada projeto tem o seu; o Renome **não** codifica nenhuma delas: o
  nome final vem do DAT. As convenções só importam para dar nome de
  campos ao modelo (região, idiomas, versão) e para o relatório. **A
  conferir** com a documentação de cada projeto no momento de escrever o manual.
- **Cabeçalhos de ROM**: alguns sistemas têm cabeçalho de copiador ou de
  formato que os DATs ignoram no hash (ex.: o formato iNES; cabeçalhos de
  dispositivos de cópia). A convenção é a existência de regras por sistema que
  dizem quantos bytes pular e como reconhecer o cabeçalho. **A conferir**
  quais sistemas e como as regras vêm descritas (no DAT, em arquivo à parte).
- **CHD**: contêiner de imagem de disco com cabeçalho que guarda hashes
  (SHA1 do conteúdo, do bruto e dos metadados; versões diferentes
  guardam coisas diferentes). Ler o cabeçalho **sem** descompactar o conteúdo
  permite casar por hash. **A conferir** a estrutura por versão. Escrever
  CHD está fora de escopo (§10).
- **Imagens de disco em várias faixas** (arquivo de folha de faixas mais
  vários arquivos de dados): a identidade é do **conjunto**; cada faixa tem o
  seu hash no DAT. Renomear o conjunto exige mudar também as referências
  dentro do arquivo de folha de faixas. **A conferir** a sintaxe das folhas
  (cue e variantes).
- **zip canônico** (para que o mesmo conjunto produza sempre o mesmo zip):
  ordem fixa dos arquivos, datas fixas, sem campos extras, nível fixo.
  **A conferir** o que as comunidades consideram o padrão.
- **Pontos datados ou vagos do segundo material** (todos **a conferir**
  antes de virarem requisito): (a) uma verificação que conta como ruim um
  CRC "invertido" (provavelmente um erro conhecido de ferramentas antigas
  de cópia); (b) uma diretiva em DATs antigos que manda reconstruir para
  um destino próprio; (c) DATs de itens que **não são ROM** (cartazes,
  manuais, painéis), em que o tamanho pode faltar ou ser ignorado;
  (d) itens de hash zero ou sem dump, tratados em algumas ferramentas pela
  criação de arquivos de enchimento do tamanho certo (§10, questão 14);
  (e) exportar o DAT para o formato de outros gerenciadores, que usa texto
  (ligado ao item de formato de texto acima).

## 4. Modelo de dados

Tudo em `renome-core`, serializável com `serde` e com versão, para ser
guardado entre execuções. Nomes provisórios:

- `Dat` — cabeçalho (nome, versão, data, autor, URL, sistema, convenções de
  mesclagem declaradas) e `Vec<Entry>`.
- `Entry` — um jogo ou máquina: `name`, `description`, `year`, `maker`,
  `parent` (pai), `bios_of`, `sample_of`, lista de `Item` e metadados livres
  (região, idiomas, revisão) que viram campos do modelo de nome.
- `Item` — um arquivo esperado: tipo (`Rom`, `Disk`, `Sample`), `name`,
  `size`, hashes presentes (`crc32`, `md5`, `sha1`, `sha256`), `status`
  (boa, ruim, sem dump, verificada), `merge` (nome no pai), `bios`,
  `offset`.
- `DatIndex` — índices em memória: por (tamanho, CRC32), por SHA1, por MD5,
  por SHA256, e `Entry` por nome e por pai. Construído uma vez por DAT,
  cacheado em disco quando grande.
- `Found` — um arquivo de entrada identificado: caminho, onde está (solto ou
  dentro de compactado: caminho do compactado + caminho interno), tamanho,
  hashes calculados, quais `Item`s ele satisfaz (pode ser mais de um, de
  jogos diferentes) e o cabeçalho pulado.
- `Verdict` por `Entry`: `Completa`, `Parcial` (com lista de itens
  faltando, com nome errado ou sobrando), `Ausente`, `Vazia`.
- `Plan` — lista de operações do módulo: renomear, mover, copiar, criar
  compactado, recompactar, e itens do relatório. É convertido em
  `Operation`s do `apply.rs`, para reaproveitar prévia, conflitos,
  Histórico e desfazer.
- `Profile` — configuração nomeada do módulo (DAT, pastas, modo de
  mesclagem, compactação, modelo de nome, filtros). Guardada como as
  predefinições atuais.

Cache em disco (pasta de dados do programa, não nas pastas do usuário): hash
por caminho com tamanho e data, e índice do DAT por (caminho, tamanho, data).

## 5. Fases

Cada fase termina com testes, manual em pt/en/es, SPEC, CHANGELOG, janela e
CLI funcionando e verificação em Linux, Windows e macOS. Uma fase só
começa depois da anterior estar aprovada pelo usuário.

### Fase 1 — Identificar, renomear e relatar

Menor módulo útil e base de tudo.

- **Entrada**: DAT (XML Logiqx) ou pasta de DATs; pastas de ROMs; opção de
  recursivo; filtro por extensão.
- **Identificação**: varre os arquivos, calcula tamanho e CRC32 (e SHA1 sob
  demanda ou quando o DAT só tem SHA1); casa com o `DatIndex`; confirma por
  um segundo hash quando houver ambiguidade (mesmo CRC32 com tamanhos ou SHA1
  diferentes). Arquivos dentro de zip, 7z e rar são lidos (o CRC32 do
  cabeçalho do zip evita descompactar; para os outros, lê-se o fluxo).
- **Renomear**: o arquivo recebe o nome que o DAT dá ao item; um compactado
  que contém um conjunto completo recebe o nome do jogo; um arquivo solto
  recebe o nome do item. Modelo de nome configurável para a parte que o DAT
  não fixa (por exemplo, para onde vai a região). Colisões seguem a política
  atual de conflitos (SPEC §3).
- **Relatório** (tela e arquivo, com `--json` no CLI): identificados;
  desconhecidos (sem correspondência); duplicados (mesmo conteúdo em mais de
  um lugar); com nome certo e lugar errado; nomes que só diferem em
  maiúsculas; dumps ruins e sem dump (por `status`); itens do DAT que não
  foram encontrados (faltantes).
- **Verificações ligáveis uma a uma**: faltando, nome, maiúsculas e
  minúsculas do nome, tamanho, hash (quais algoritmos) e arquivos
  desnecessários. Cada uma tem dois estados independentes: **verificar**
  (só relatar) e **corrigir** (entra no plano). O padrão é só verificar; o
  plano de correção sempre passa pela prévia (substitui a pergunta "confirmar
  antes de corrigir" das ferramentas antigas).
- **Varredura completa e rápida**: a rápida reexamina só os conjuntos que
  tinham problema na última varredura, enquanto o DAT e a configuração não
  mudarem. Duas saídas curtas, "lista dos presentes" e "lista dos faltantes",
  com descrição opcional.
- **Itens ruins e sem dump**: o relatório oferece mostrar, ocultar ou mostrar
  só os faltantes entre os itens sem dump (eles não podem ser achados).
- **Desnecessários**: filtro por extensão e por nome para ignorar o que não
  pertence ao conjunto (textos, miniaturas, créditos) sem tratá-lo como erro.
- **Filtro por sistema**: varrer só um sistema de uma coleção com vários
  (o sistema vem do DAT ou da pasta). Detecção automática de pastas por
  sistema (separadas ou todas juntas).
- **Resultado**: árvore com "conjunto ausente" e "conjunto com problema",
  expansível até o item, estatísticas finais e arquivo de log; a janela
  guarda o resultado da última varredura enquanto o perfil não mudar.
- **Segurança**: só renomeia dentro da pasta de origem, ou envia para o destino
  escolhido (copiar ou mover); nunca apaga. Desconhecidos ficam onde estão.
- **Hash**: pool de threads com número escolhido pelo tipo de mídia
  (poucos para arquivos soltos grandes, mais para compactados, onde só se lê
  o cabeçalho). Progresso por bytes. Parar. Cache.
- Critério de pronto: pasta sintética de 10 mil arquivos identificada e
  renomeada, desfeita e refeita com resultado idêntico; relatório igual na
  janela e no CLI.

### Fase 2 — Faltantes, DATs novos e atualização

- **DAT de faltantes**: gera um DAT só com o que não foi achado, para o
  usuário buscar em outras fontes e para reusar no próprio programa.
- **DAT a partir de pasta**: lê uma pasta (recursiva ou não) e escreve um
  DAT com nomes, tamanhos e hashes (CRC32, MD5, SHA1 opcionais); modos para
  compactados (conteúdo ou arquivo inteiro), pasta como jogo, arquivo solto
  como jogo, cabeçalho preenchível, reaproveitar descrição/ano/fabricante de um
  DAT existente.
- **DAT de pasta, opções extras** (a partir do segundo material): nomes em
  minúsculas; "arquivo único" (cada arquivo solto vira o seu próprio conjunto,
  em vez de agrupar por pasta); deduzir pai e clone pela hierarquia de pastas
  (clones em subpastas do pai); ignorar o tamanho para itens que não são
  ROM; campos do cabeçalho (nome, descrição, versão, autor) preenchidos na
  hora; lista de fabricante e ano vazios ou herdados de um DAT existente.
  O DAT gerado deve sair **pronto para usar**, e não "bruto, para retocar
  à mão" como nas ferramentas antigas.
- **DATs de itens que não são ROM**: aceitar itens sem tamanho ou com tamanho
  ignorado (arte, manuais), guardados em um arquivo compactado único.
- **Exportar o DAT** também em um formato de texto de outros gerenciadores
  (**a conferir** a gramática; ligado à questão 6).
- **Importar e atualizar DATs**: carregar vários DATs, ver versão e data,
  trocar um DAT por uma versão nova e mostrar **o que mudou na coleção**:
  jogos renomeados no DAT (o programa reconhece pelo hash e propõe renomear
  os arquivos), jogos novos, removidos, itens com hash corrigido.
  Ao trocar um DAT, o perfil **herda as configurações** do anterior (pastas,
  modo, compactação, filtros), com a escolha de começar do zero ou da
  configuração padrão do usuário (§5, fase 5).
- **Varredura incremental**: depois da primeira varredura, só reexaminar o que
  mudou (cache por caminho, tamanho e data) e os jogos que tinham problema.
- **Filtros**: por nome (texto e expressão regular), por região, por
  idiomas, por status, por lista em arquivo e "só o que existe na coleção".
- Critério de pronto: atualizar um DAT sintético com jogos renomeados,
  removidos e acrescentados produz o plano esperado, e desfaz.

### Fase 3 — Reconstrutor e modos de conjunto

A parte de maior risco: copia ou move muito dado.

- **Reconstrução**: lê as pastas de entrada (inclusive o conteúdo dos
  compactados e compactados dentro de compactados, com pasta temporária
  configurável), identifica cada arquivo e o coloca no destino com o nome e o
  conjunto certos. Um arquivo pode servir a vários conjuntos; um conjunto
  pode vir de vários lugares. Se o destino já tem o arquivo certo, não
  duplica; se tem um arquivo de mesmo nome e hash errado, o antigo vai para a
  pasta de substituídos (nada se perde). Compactados inteiros que já batem
  são copiados direto, sem recompactar.
- **Modos de conjunto** (cada um é uma "visão" calculada a partir do DAT):
  - *dividido*: o clone guarda só o que difere do pai; o compartilhado fica
    no pai; clone idêntico ao pai não existe;
  - *mesclado*: o pai guarda tudo, com o clone em subpasta dentro dele
    (no destino sem compactar, a estrutura é plana);
  - *autônomo*: cada conjunto traz tudo o que precisa, inclusive BIOS e
    dispositivos, em subpastas;
  - *não mesclado*: cada conjunto traz todos os seus itens, sem depender do pai
    nem de BIOS.
  Colisão de nomes com hash diferente dentro de um mesmo pai: o
  programa avisa e não escolhe sozinho no modo mesclado (§10).
- **Converter uma coleção existente entre modos** (de não mesclado para
  dividido, de dividido para mesclado e assim por diante): é uma
  reconstrução cuja origem é a própria coleção. Por segurança o programa
  grava numa **pasta nova**, confere o resultado contra o DAT e só então
  oferece (com prévia do volume) enviar a coleção antiga à quarentena. As
  ferramentas antigas convertiam no lugar e usavam uma passagem por "não
  mesclado" seguida de limpeza; aqui a limpeza é uma etapa separada e
  desfazível.
- **Pasta de saída por sistema**: destino diferente por sistema, com a
  detecção automática das pastas já existentes e a opção de "pasta única".
- **Fontes extras**: pastas adicionais lidas como origem (nunca apagadas, a
  menos que o usuário peça "mover") e a pasta de sobras do próprio programa
  como origem opcional de faltantes.
- **Sem dump e hash zero**: itens que o DAT marca como sem dump não podem
  ser reconstruídos; o relatório os separa dos faltantes de verdade. Criar
  arquivos de enchimento para eles é opcional e desligado por padrão
  (questão 14).
- **BIOS**: opção de separar os BIOS em conjuntos próprios; sem ela, cada
  jogo leva os seus (ou não leva, no modo dividido, conforme o DAT).
- **Padrões de pasta de saída** por campo do DAT (primeira letra, ano,
  fabricante, sistema, tipo, BIOS). Mesma sintaxe de chaves dos modelos de
  nome do Renome, sem inventar outra.
- **Copiar por padrão**; mover e criar links físicos ou simbólicos como
  opções explícitas. A prévia mostra o volume total (arquivos e GB), o espaço
  livre no destino e o aviso de cópia no mesmo disco. Saída nunca dentro
  da entrada quando recursivo.
- **Parar e retomar**: a reconstrução se interrompe a qualquer momento e,
  ao repetir, continua de onde estava (arquivos já corretos são pulados).
- **Relatório da reconstrução**: por jogo, completo, parcial ou ausente, e
  o que foi criado, pulado ou substituído.
- Critério de pronto: coleção sintética com pais, clones, BIOS e
  dispositivos reconstruída nos quatro modos, com a mesma lista de itens
  que um cálculo independente (teste) espera, e desfeita sem restos.

### Fase 4 — Compactados, cabeçalhos e CHD

- **Escrever zip** com compressão deflate (e, opcionalmente, zstd quando os
  leitores comuns o suportarem; **a conferir**) e 7z (se houver crate que
  escreva com licença aceitável; hoje só lemos). Níveis: armazenar, rápido,
  normal, máximo.
- **Zip canônico**: saída determinística para o mesmo conjunto (§3).
- **Recompactar** coleções existentes para outro formato (soltos, zip, 7z),
  com o desfazer guardando o original até o usuário limpar. Escolhas: nível,
  "regravar sempre" ou só quando o conteúdo mudar, e **conservar datas e
  horas** dos arquivos e dos compactados.
- **Integridade e limpeza de zip**: verificação completa opcional (lenta),
  remoção de pastas internas inúteis dentro do zip, e detecção de zip
  com entradas fora de ordem, duplicadas ou com nomes de caminho suspeitos.
- **Cabeçalhos**: tabela de regras por sistema (reconhecer cabeçalho e
  quantos bytes pular), editável pelo usuário e incluída como dado genérico
  (sem nomes de jogos), para identificar ROMs com e sem cabeçalho. Renomear
  nunca altera o conteúdo; remover cabeçalho é uma operação à parte, com
  prévia e cópia de segurança.
- **CHD**: ler o cabeçalho (versões suportadas), casar por SHA1 sem
  descompactar, avisar versão antiga ou não suportada. Escrever ou
  converter CHD fica fora (§10).
- **Imagens em várias faixas**: tratar o conjunto como um jogo; renomear
  as faixas e atualizar a folha de faixas junto, com prévia.
- Critério de pronto: ida e volta (soltos → zip canônico → soltos) mantém os
  hashes; dois zips do mesmo conjunto são idênticos byte a byte.

### Fase 5 — Perfis, lote e segurança dos dados

- **Perfis** por DAT/sistema, com todas as escolhas da §4 guardadas e
  reutilizáveis na janela e no CLI (`--profile`). Copiar opções entre a
  verificação e a reconstrução. Cada perfil tem as suas pastas (ROMs,
  amostras, adicionais, desnecessários, destino), sistema(s) e modo.
- **Configuração padrão do usuário**: salvar e restaurar um conjunto de
  escolhas que novos perfis usam ao começar; perfil novo vindo de uma
  atualização de DAT herda do anterior (fase 2).
- **Uso de CPU e disco**: número de threads e uma prioridade baixa
  ("modo suave") para não pesar no resto do computador.
- **Registro por operação**: arquivo de log e estatísticas finais (contagens
  e volume) por varredura, reconstrução e conversão, ao lado do Histórico.
- **Lote**: rodar vários perfis em sequência (CLI e janela), com relatório
  final único e códigos de saída (SPEC §8).
- **Backup e quarentena**: pasta de substituídos e de sobras, com limite de
  espaço e limpeza assistida; relatório do que está lá e de onde veio.
- **Arquivo de configuração** do CLI (já previsto no SPEC §8).
- **Verificação de integridade** periódica (bit rot): compara a coleção com
  o último hash conhecido e avisa de mudanças inesperadas.
- Critério de pronto: um perfil roda igual na janela e no CLI e repete o
  mesmo resultado.

## 6. Janela e linha de comando

- Novo módulo na janela (aba/regra) com: DATs carregados, pastas, escolhas de
  modo e compactação, botão de prévia, árvore de resultado filtrável
  (mostrar completos, parciais, ausentes), e a mesma área de relatório do CLI.
  Segue as convenções da interface (SPEC §5).
- CLI: subcomandos novos no padrão atual (`renome rom scan|rename|rebuild|dat|
  fixdat|profile`), `--json`, `--dry-run` por padrão para operações de
  reconstrução e de movimentação, `--yes` para confirmar, Ctrl+C como o
  restante. Nomes finais ficam para a especificação.
- Mensagens dos dois lados vêm da mesma tabela de textos (`i18n`).

## 7. Dependências a avaliar (nada adicionado ainda)

| Uso | Candidatos | Observação |
|---|---|---|
| SHA1, MD5, SHA256 | `sha1`, `md5`, `sha2` (RustCrypto, MIT/Apache) | Pequenos e maduros. |
| CRC32 | `crc32fast` (já presente) | |
| DAT grande, em fluxo | `quick-xml` (MIT) | Comparar com `roxmltree` em tempo e memória. |
| Zip | `zip` (já presente) | Zip canônico exige controle fino de datas e campos extras; verificar se a API permite. |
| 7z escrita | `sevenz-rust2` escreve? | **A conferir**; se não, só ler 7z e escrever zip. |
| zstd | `zstd` (MIT/Apache, usa C) | Só se o zip com zstd for realmente desejado; custo de compilar C nos 3 sistemas. |
| Threads | `rayon` (MIT/Apache) | Hoje o projeto usa threads próprias; decidir na fase 1. |
| CHD (leitura de cabeçalho) | escrever o leitor do cabeçalho; avaliar crates | Formato pequeno no cabeçalho; ler o conteúdo é outro problema. |

Seguir a política: propor o crate e pedir confirmação antes de adicionar
quando mudar muito.

## 8. Riscos

| Risco | Efeito | Mitigação |
|---|---|---|
| Reconstruir ou mover apaga ou corrompe coleção grande | Perda de dados do usuário | Copiar por padrão; pasta de substituídos; prévia com volume e espaço livre; desfazer; testes com falhas injetadas (disco cheio, Parar no meio). |
| Hash de muitos GB lento | Programa parece travado | Cache; estágios; paralelismo ajustado por mídia; progresso por bytes; Parar. |
| DAT enorme (centenas de MB) | Memória alta | Leitor em fluxo; índice compacto; medir antes de decidir o formato do cache. |
| Colisões (mesmo CRC32, SHA1 diferente) | Identificação errada | Confirmar com segundo hash quando o DAT tiver; relatar ambiguidades. |
| Cabeçalhos mal tratados | ROM boa vista como desconhecida | Tabela de regras por sistema; testes com cabeçalhos sintéticos. |
| Zips não canônicos | Coleções divergentes entre pessoas | Zip canônico; teste de igualdade byte a byte. |
| Nomes inválidos no sistema de arquivos | Falha em Windows/macOS | Reaproveitar a limpeza de nomes e o tratamento de caracteres proibidos já existentes; caminhos longos no Windows. |
| Folhas de faixas quebradas ao renomear | Imagem de disco não abre | Atualizar as referências junto; prévia mostra a mudança; teste. |
| Escopo (conjuntos de máquinas de arcade) | Fase 3 vira projeto à parte | Entregar primeiro DATs simples (sem BIOS/dispositivos); modos completos em etapas. |
| Apagar a origem depois de reconstruir (ferramentas antigas apagam de vez, sem backup) | Perda de arquivos que ainda serviriam | Nunca apagar direto: "remover da origem" envia à quarentena com limite e limpeza assistida; confirmação com volume. |
| Converter coleção no lugar | Coleção inteira num estado intermediário se falhar no meio | Sempre gravar numa pasta nova, conferir contra o DAT e só então oferecer limpar a antiga. |
| Arquivos de enchimento para itens sem dump | Coleção com arquivos falsos tomados por verdadeiros | Desligado por padrão; marcar claramente (nome e relatório) e nunca contar como "completo". |
| Material de referência datado (2003) | Requisitos que já não valem | Cada ponto vindo dele fica "a conferir" (§3) e só vira requisito na especificação, depois de confirmado. |
| Uso para pirataria | Percepção e responsabilidade | O programa não traz DAT nem ROM; só organiza arquivos que o usuário já possui. O manual diz isso. |
| Cópia das ideias de outro programa | Questão de licença | Sala limpa (§0). |

## 9. Testes (sem obras reais)

- **DATs sintéticos** gerados por funções de teste: poucos jogos com nomes
  inventados, pais e clones, BIOS, itens ruins e sem dump, hashes calculados
  sobre bytes gerados (aleatórios com semente fixa).
- **Arquivos sintéticos**: soltos, em zip, 7z, rar (dentro de compactado),
  com e sem cabeçalho, truncados, corrompidos, com nomes de maiúsculas
  trocadas.
- **Cabeçalho de CHD sintético** com hashes conhecidos, por versão.
- Propriedades: renomear → desfazer devolve a árvore original; reconstruir é
  idempotente (segunda execução não muda nada); os quatro modos produzem
  exatamente a lista de itens esperada (calculada por um segundo método no
  próprio teste); Parar em qualquer ponto deixa a coleção consistente.
- Robustez: DAT, cabeçalhos e CHD entram na bateria de mutação
  (`robustness.rs`): erro, nunca pânico.
- CLI pelo binário real, no mesmo molde dos testes atuais; asserções sem
  depender de mensagens de erro do sistema operacional (falhou no CI do
  Windows uma vez).
- Cobertura mantida acima do piso do CI.
- Desempenho: benchmark com pasta sintética grande (muitos arquivos
  pequenos e poucos arquivos de vários GB) registrado em `PERFORMANCE.md`.

## 10. Questões em aberto

1. **Escopo de MAME**: incluir conjuntos de máquinas com BIOS e
   dispositivos desde a fase 3, ou só jogos simples e deixar MAME para depois?
2. **Colisão de nomes no modo mesclado**: o programa deve escolher uma
   regra (ex.: prefixar com o nome do clone) ou sempre pedir ao usuário?
3. **Escrita de CHD** (compactar, recompactar, converter versão): fica fora?
   Hoje não há crate madura e licença aceitável conhecida.
4. **Escrever 7z e zstd**: vale a dependência, ou só zip deflate?
5. **Onde guardar o cache de hashes e DATs** e como invalidar: por
   (caminho, tamanho, data) como em duplicados, ou também por inode?
6. **DATs no formato de texto com chaves**: ler também ou só XML?
7. **Pasta de substituídos e de sobras**: padrão (dentro da coleção ou na
   pasta de dados), política de limpeza, e se a lixeira do sistema pode ser
   usada.
8. **Verificação de integridade periódica**: automática ou só sob pedido?
9. **Nomes na interface**: "ROM" e "DAT" são termos próprios da comunidade;
   usar assim, com ajuda curta, ou adotar palavras mais gerais?
10. **Uma ou várias regras**: o módulo é uma regra "ROMs" dentro do
    pipeline atual (lista → regra → prévia) ou uma tela própria, já que
    reconstruir organiza muitos arquivos entre pastas (como "Enviar para
    outra pasta")?
11. **Licença dos dados de regras de cabeçalho** que formos incluir:
    escritas por nós, a partir da descrição pública dos formatos.
12. **Herança de configurações ao trocar de DAT**: sempre herdar, perguntar,
    ou deixar uma opção por perfil?
13. **DAT gerado pelo próprio emulador**: algumas ferramentas montam o DAT a
    partir da listagem de um emulador instalado. Vale suportar (só como
    leitura da saída em XML, sem executar o emulador), ou o usuário sempre
    traz o DAT pronto?
14. **Arquivos de enchimento para itens sem dump**: oferecer ou não? Ajuda
    quem exige "todos os arquivos presentes" para o emulador abrir, mas cria
    arquivos falsos. Minha inclinação é não oferecer na primeira entrega.
15. **Converter coleção entre modos**: só por reconstrução em pasta nova
    (mais seguro, usa mais espaço), ou também no lugar quando o usuário
    escolher explicitamente?
16. **Sistemas**: de onde vem o "sistema" usado nos filtros e nas pastas por
    sistema (campo do DAT, nome da pasta, escolha do usuário)?
17. **Verificações ligáveis uma a uma**: manter todas na interface, ou um
    modo simples (tudo ligado) e um avançado (liga e desliga)?

## 11. Lacunas: o que a documentação lida ainda não cobriu

Duas fontes foram lidas: a documentação de um gerenciador de referência
(versão atual, enxuta, focada em conjuntos de arcade) e um tutorial de
usuário de 2003 sobre a versão clássica. O segundo preencheu bastante da
parte de **uso** (veja §5), mas é curto, datado e vago em vários pontos.

**O que o tutorial acrescentou ao plano:** perfis por DAT com configurações
herdadas ao atualizar e uma configuração padrão salvável; verificações
ligáveis uma a uma, com "verificar" separado de "corrigir"; varredura
completa e rápida, listas de presentes e de faltantes, tratamento de itens
sem dump, filtro e pastas por sistema; conversão de conjuntos existentes
entre os modos; opções do DAT de pasta; conservar datas; log e estatísticas;
e os avisos sobre perda de dados que justificam copiar por padrão e
quarentena.

**O que continua sem cobertura (para o manual antigo e mais completo, ou
para as fontes oficiais de cada formato):**

- **Projetos de preservação de consoles e discos**: convenções de nomes,
  como tratam região, idiomas, revisões, versões e marcas de dump; formato
  de DAT por projeto; cabeçalhos; folhas de faixas.
- **Cabeçalhos de ROM**: regras, sistemas e como isso aparece nos DATs.
  Nenhuma das duas fontes fala disso.
- **Renomeação sem reorganizar conjuntos**: o caso mais comum para jogos de
  consoles (um arquivo = um jogo) não é tratado por nenhuma delas.
- **Atualização de DAT com detecção de renomeados**: o tutorial só fala em
  reaproveitar configurações; a comparação entre versões é ideia nossa.
- **Desfazer**: não existe nas duas; aqui é requisito.
- **Zip canônico e compatibilidade entre leitores** de zip e 7z.
- **CHD em detalhe**: versões, o que cada hash do cabeçalho cobre.
- **Formato de DAT em texto com chaves** (a gramática) e as preferências de
  mesclagem forçada do cabeçalho; o formato exportado para outros
  gerenciadores.
- **Casos de borda dos modos**: BIOS compartilhada por vários jogos,
  dispositivos, amostras, itens sem dump, colisão de nomes no mesclado. O
  tutorial os descreve só em frases curtas.
- **Significado exato de opções vagas** do tutorial: CRC "invertido", a
  diretiva de reconstrução de DATs antigos, "verificação mais funda para
  corrigíveis", "otimizar caminho". Ficam fora até esclarecer.
- **Fluxo de primeiro uso** moderno (como o usuário monta DATs e pastas).

O manual antigo e mais completo, que o usuário pretende obter, deve ser lido
da mesma forma (comportamento, em palavras próprias) para preencher
principalmente: casos de borda dos modos, formato de texto de DAT, regras de
cabeçalho, opções de limpeza e backup, e o significado das opções vagas
acima. Este plano será revisado depois dessa leitura.

## 12. Ordem sugerida e próximo passo

1. Revisar este plano com o usuário (questões da §10).
2. Ler o manual antigo (quando disponível) e atualizar §3, §5 e §11; resolver as questões 12 a 17 da §10 junto com o usuário.
3. Escrever a especificação (SPEC, novo capítulo) com telas, comandos e
   mensagens, e obter aprovação.
4. Verificar os formatos da §3 em fontes oficiais; escolher dependências (§7).
5. Fase 1, com a primeira entrega testável no AppImage.
6. Cada fase seguinte só depois de o usuário testar a anterior.

## 13. Fase 1: o que foi feito e as decisões tomadas

**Feito** (`crates/renome-core/src/rom/`): leitor de DAT em XML (`dat.rs`),
leitura e hash de arquivos soltos e de zip, 7z e RAR, em paralelo, com
cache em disco, progresso e Parar (`hash.rs`), e o casamento, o relatório
e o plano de renomeações (`scan.rs`). A janela (a regra Jogo e o relatório,
`RomReport.svelte`) e o CLI (a regra `rom`, `rom scan` e `rom rename`) só
chamam esse módulo. O plano sai como
`Operation`s de `apply.rs`: Histórico e desfazer são os de sempre.
Verificado com uma pasta sintética de 10 mil arquivos, renomeada, desfeita
e renomeada de novo com o mesmo resultado (`tests/rom.rs`), arquivos 7z e
RAR de teste e a bateria de robustez.

**Decisões** (para revisão; todas seguem a sugestão do plano ou a opção mais
conservadora):

| Questão | Decisão na fase 1 |
|---|---|
| Q5 cache | Por caminho, tamanho e data de modificação, em `roms/hashes.json` na pasta de cache; sem inode. "Ler tudo de novo" ignora o guardado. |
| Q6 DAT em texto | Só XML nesta fase. |
| Q9 nomes | "ROM" e "DAT" ficam como na comunidade, com explicação curta no manual. |
| Q10 uma regra ou tela | **Revista pelo usuário (2026-11-29):** é uma **regra do pipeline** ("Jogo"), não uma tela à parte: os arquivos entram na lista principal como quaisquer outros, o card da regra guarda os DATs, as verificações, os filtros, os nomes e a opção de pasta por DAT; o botão Examinar lê os arquivos (progresso e Parar) e a prévia mostra o novo nome e a etiqueta de cada arquivo; Renomear, Histórico e desfazer são os de sempre; o destino é o "Mover/Copiar para outra pasta" de sempre, e um arquivo não identificado fica onde está até a pessoa mandar (como nos filmes). O relatório completo é o botão "Ver relatório" do card. No CLI a regra `rom` funciona em `preview` e `apply`; `rom scan` (relatório) e `rom rename` continuam, chamando o mesmo código. A primeira versão (botão na barra e janela própria, commit 497e41d) foi trocada por esta. |
| Q16 sistema | O nome do DAT (cabeçalho, ou o do arquivo quando falta); o filtro "sistema" é um texto contido nesse nome. |
| Q17 verificações | **Revista pelo usuário (2026-11-29):** as seis verificações (faltando, nome, maiúsculas, tamanho, conteúdo, desnecessários) **saem da interface e do CLI**: tudo fica sempre ligado, e a prévia é o único controle. Nomes e maiúsculas são corrigidos no plano; o resto só informa. Regras salvas com os campos antigos continuam carregando (ignorados). |
| Estado por jogo e padrão seguro | **Pedido pelo usuário (2026-11-29):** cada arquivo mostra, além do DAT, o estado do jogo (completo / *incompleto: faltam N* / *com sobras: N*), calculado em `renome-core` (`FileResult.missing`, `extra`, `Fate::Partial` e `Fate::Extras`). Um compactado incompleto ou com sobras **nunca é renomeado** e, com destino, fica onde está até a pessoa clicar na etiqueta (CLI: fica, avisa mesmo com `--yes`, `--move-unidentified` envia). A confirmação conta os compactados retidos e os jogos incompletos da lista. Os itens faltantes de jogos sem arquivo na lista vão para o relatório. |
| Relatório | **Revisto (2026-11-29):** um jogo por bloco (nome, situação, pasta uma vez, itens presentes / faltando com tamanho e hashes esperados / sobrando); desconhecidos, repetidos e outros **agrupados por pasta**; resumo no alto; **exportação** em TXT, CSV (uma linha por arquivo, pasta em coluna) e JSON, no mesmo código da janela e do CLI (`rom::export`; `rom scan --format … -o`). |
| Empacotar em zip | **Pedido pelo usuário (2026-11-29), feito de forma enxuta:** opção `pack` da regra: depois das renomeações, cada jogo com todos os arquivos na lista vira um zip (`archiveName`), na pasta do primeiro arquivo; só jogos completos. Zip determinístico (ordem fixa, uma data fixa, deflate 9, sem extras, `large_file` quando preciso), escrito em arquivo parcial, **relido por inteiro e comparado** antes de entrar no lugar; o Histórico guarda o registro (`packs`) **antes** de os originais saírem, e o desfazer devolve cada arquivo (com a data) e só então apaga o zip; zip alterado ou lugar ocupado: nada é mexido e o erro é dito. **Não é possível garantir** com a crate `zip` o zip canônico bit a bit das ferramentas de cena (o cabeçalho e os campos que a crate escreve não são controláveis); fica para a fase 4. |
| Lista de DATs no card | **Pedido pelo usuário (2026-11-29):** altura máxima com rolagem, busca por nome, total, botão por linha e *Remover todos*; pasta adicionada entra arquivo a arquivo (o aviso diz quantos); caminho inexistente marcado *não encontrado*; só o nome na linha (caminho na dica). Lógica em `rom::inspect` (com cache por tamanho e data). |
| Varredura rápida | O cache de hash faz o papel: só se relê o que mudou (tamanho ou data). Os conjuntos com problema não são guardados à parte. |
| Itens sem dump | Nunca contam como faltantes; aparecem numa categoria própria, que dá para ocultar. (O plano falava em "mostrar só os faltantes entre eles": como não têm hash, nenhum pode ser achado.) |
| "Nome certo, lugar errado" | Só existe com destino: arquivo com o nome certo que não está no destino é listado como fora do lugar. |
| Desnecessários | Lista de nomes (com `*` e `?`) e de extensões que ficam fora e são contados; nunca são apagados nem erro. |
| Cópias idênticas | Só a primeira recebe o nome; as outras são listadas como repetidas e ficam como estão. |
| Nome de compactado | Só quando ele guarda todos os itens de um jogo e nada que os DATs não conheçam; entre clones, o que tem menos arquivos é o jogo. Os nomes **dentro** do compactado só são verificados (reescrever zip é a fase 4). |
| Arquivo em vários jogos | Se nenhum nome decide, não é renomeado e aparece como ambíguo. |
| Pastas ocultas | Não são percorridas. Links simbólicos não são seguidos. |
| Threads | Até 4 arquivos lidos ao mesmo tempo (`--threads` muda); ainda sem escolha por tipo de mídia. |
| DAT grande | `roxmltree` (carrega a árvore) com limite de 700 MB; o leitor em fluxo e o índice em disco ficam para quando houver medida. |
| Dependências | `crc32fast` (já na árvore), `sha1` e `md-5` (RustCrypto, MIT/Apache). |

**Ficou para as próximas fases**: cabeçalhos de ROM, CHD, escrever zip e
7z, reconstrução e modos de conjunto, DAT de faltantes e de pasta,
atualização de DATs, perfis e lote. **A conferir ainda**: as convenções de
cada projeto de preservação (nenhuma é codificada: o nome vem do DAT), o
significado de campos raros do DAT (`release`, `biosset`, `device_ref`) e o
comportamento com DATs gigantes de arcade.

### 13.1 Relatório com muitos DATs (2026-11-29)

Um relatório de um exame contra 258 DATs (um deles com 394 jogos completos,
os outros sem nenhum arquivo na lista; ~212 mil jogos "ausentes") travou a
janela e o computador por alguns segundos. **Causa medida** (150 DATs de
3.000 jogos, 10 arquivos em cada): cada clique num filtro refazia o
relatório inteiro (cópia de todos os jogos, e o texto de quem falta), a
resposta chegava com **60 mil jogos e 30 MB de JSON** e a janela desenhava
dezenas de milhares de blocos; o comando rodava na thread principal do
aplicativo; o processo guardava **~1,1 GB** (DATs lidos, índice com um
vetor por chave, jogos de todos os DATs).

Decisões:

| Ponto | Decisão |
|---|---|
| DATs sem arquivo | `idle`: não entram na lista nem nas contagens de jogos (só `idle_dats` e `idle_games`); uma linha diz quantos são. Pedido do usuário. |
| Jogos ausentes | Só nome, descrição e número de arquivos ficam (os itens de um jogo que não tem nada não são guardados); o tamanho e os códigos para procurar aparecem nos faltantes dos jogos **incompletos**. O Fixdat (fase 2) relê o DAT quando precisar de todos. |
| Respostas | `overview` (pequena), `games_page` e `list_page` (no máximo 200 por chamada); a janela abre um DAT por vez, 100 jogos por página, até 500 na tela, com busca. |
| Filtros | Padrão: Completos e Incompletos ligados, Ausentes desligado; mudar um filtro refaz só a página do DAT aberto, depois de 250 ms sem cliques, e descarta resposta velha. A mensagem de "nenhum jogo" diz o que há em cada categoria. |
| Comandos | Todos assíncronos, em thread de trabalho (comandos síncronos do Tauri rodam na thread principal). |
| Exportação | Sempre completa e por DAT, escrita em arquivo aos poucos (`export_to`), com andamento; a linha de comando mostra 500 jogos na tela e avisa (`-o ARQUIVO` grava todos). |
| Memória | Índice por vetores ordenados (sem um vetor por chave), dicas de nome calculadas só para os desconhecidos, `malloc_trim` depois do exame. |

Medições (build de release; `cargo test --release -p renome-core --test
rom_perf -- --ignored --nocapture`):

| Cenário | Antes | Depois |
|---|---|---|
| 150 DATs x 3.000 jogos, 10 arquivos em cada: memória guardada após o exame | ~1.089 MB | ~105 MB |
| o mesmo: resposta da janela por clique (com Ausentes) | 0,84 s, 30 MB de JSON, 60.000 jogos | 2 ms, 32 KB (visão geral + 1 página) |
| 258 DATs (um com 458 arquivos), memória após o exame | (não medido; ~1,7 GB relatado) | ~10 MB; 0,14 s de exame |
| exportar o relatório (TXT / CSV / JSON), 450.000 jogos | uma única string na memória | 70 ms / 77 ms / ~1 s, escrita aos poucos |
| janela real (Xvfb), 27 cliques seguidos nos filtros | travava | sem travar; processo `renome` 176 → 192 MB |


## 14. Fase 2: o que foi feito (2026-11-30)

Feito em `renome_core::rom` (`dattext.rs`, `filter.rs`, `datmake.rs`), no
CLI (`rom fixdat`, `rom mkdat`, `rom diff`, `--filter`) e na janela (campo
*Jogos a olhar* e as *Ferramentas de DAT* no card). Especificação em
SPEC §2.7 (Phase 2) e §8.5.

| Item do plano | Decisão |
|---|---|
| Q6 DAT em texto | **Lido** (texto com parênteses, também o das coleções de DOS, e o XML das listas de portáteis), a partir dos DATs reais da pasta `DATS` do usuário (libretro, TDC, ADVANsCEne). Escrever nesses formatos fica de fora: o DAT gerado é Logiqx XML. |
| DAT de faltantes | Um por DAT com falta, `fix_<nome>`; só os arquivos não achados; sem dump nunca entra. |
| DAT de pasta | Três modos (`auto`, `folders`, `whole`), MD5/SHA-1 opcionais, minúsculas, clones pela pasta, cabeçalho e herança de descrição/ano/fabricante. "Ignorar o tamanho de itens que não são ROM" e "arquivo único" ficam de fora (o modo `whole` cobre o segundo). |
| Atualizar DAT | `rom diff`: novos, removidos, renomeados (mesmo conteúdo), alterados. Trocar o DAT da regra e examinar já renomeia os arquivos pelo conteúdo; o perfil herdado fica para a fase 5. |
| Filtros | Texto, expressão, região e exclusão num campo de linhas. Por idioma, por status e por lista em arquivo ficam de fora. |
| Varredura incremental | Já coberta pelo cache de hash (fase 1). |

**Medido com os DATs reais**: todos os DATs da pasta `DATS` abrem (os
libretro, os do TDC de 300 a 400 MB e os do ADVANsCEne, que antes davam
erro). **Conhecido**: nomes de jogo com `\` (TDC) ficam com `_` no lugar da barra
(a regra de nome limpa o caractere); a pasta do nome não vira subpasta.

## 15. Fase 3: o que foi feito (2026-11-30)

`renome_core::rom::rebuild`, `rom rebuild` e o botão *Reconstruir
conjuntos…* (SPEC §2.7, "Phase 3"). Decisões:

| Item do plano | Decisão |
|---|---|
| Modos | Quatro arranjos calculados dos campos `merge`, `cloneof` e `romof` do próprio DAT. Em DAT sem eles (consoles) são iguais. Dispositivos de arcade **não** são seguidos (o DAT lido não os guarda). Um DAT já "dividido" não vira "não mesclado". |
| Colisão no mesclado (Q2) | Avisa e **não escolhe**: o arquivo do clone que colide fica de fora do conjunto. |
| Copiar por padrão | Sim; mover = mandar à **quarentena** (pasta escolhida), nunca à lixeira; compactados só quando tudo neles foi usado. |
| Substituídos | `_replaced` no destino (ou a pasta escolhida), dentro do Histórico. |
| Já certo | O que está no lugar e tem todos os itens não é refeito. |
| Converter coleção entre modos | É uma reconstrução cuja origem é a coleção, para uma pasta **nova** (o destino não pode estar nas origens); a limpeza da antiga é a quarentena, desfazível. |
| Parar e retomar | Parar vale até as movimentações; repetir pula o que já está certo. |
| Sem dump / CHD | Itens sem dump nunca são pedidos; CHD fica para a fase 4 (contado no plano). |
| Origem em 7z/RAR | Extraída para uma pasta temporária no destino antes de montar (só o necessário). |
| Links físicos/simbólicos, pasta temporária configurável, padrões de pasta por campo do DAT, "remover da origem sem quarentena" | Fora, por segurança ou por ora. |

## 16. Fase 4: o que foi feito (2026-11-30)

Feito: **cabeçalhos** (`rom::headers`, só para identificar/renomear; tabela
fixa a partir das descrições públicas dos formatos) e **leitura do cabeçalho
de CHD** v3–v5 (`rom::chd`; identifica por SHA-1 sem ler o conteúdo, e o
nome ganha `.chd`). A reconstrução ainda **não monta CHD** (conta quantos há
no plano) nem tira cabeçalho (operação à parte, com prévia e cópia de
segurança, como o plano diz).

**Não feito, de propósito**: escrever 7z e zstd (nenhuma crate madura com
licença aceita que escreva 7z; zstd traria compilar C nos três sistemas e
nem todo leitor abre), zip canônico bit a bit das ferramentas de cena (a
crate `zip` não dá o controle; o zip do Renome é determinístico e só),
limpeza e verificação funda de zip, recompactar no lugar (a reconstrução
para uma pasta nova faz o papel, com o Histórico), folhas de faixas, e
escrever/converter CHD (Q3: fora).

## 17. Fase 5: o que foi feito (2026-11-30)

Feito: a **verificação de integridade** (`rom::integrity`, `rom verify`):
usa o cache de hashes (que já guarda o último hash conhecido de cada
arquivo, com tamanho e data) para achar arquivos que mudaram sem mudar de
tamanho nem de data. Sob pedido (Q8), não automática. Os **perfis** são as
predefinições de regras que a janela e o CLI já têm (a regra Jogo guarda
DATs, opções e filtro).

Não feito: lote de perfis em sequência, configuração padrão para perfis
novos, modo "suave" de CPU/disco, arquivo de configuração do CLI, limite de
espaço e limpeza assistida das pastas de substituídos e de quarentena
(são pastas comuns, que o usuário vê e apaga), e botão na janela para a
verificação (só linha de comando).

## 18. O que tinha ficado de fora, feito depois (2026-11-30)

A pedido do usuário ("faça tudo menos o torrentzip"), foi feito o que as
§14 a §17 tinham deixado de fora, exceto o zip bit a bit das ferramentas de
cena:

- **7z** na saída da reconstrução: um arquivo por jogo, LZMA2 **não
  sólido** (um bloco por arquivo, para tirar um sem abrir os outros), com
  `sevenz-rust2` (a mesma crate que já lia 7z; só ligou o recurso
  `compress`). O que a §16 dizia ("nenhuma crate madura que escreva 7z")
  estava errado: a crate escreve. Lido de volta e conferido (nome,
  tamanho, CRC) antes de entrar no lugar.
- **zip com zstd**: o mesmo escritor de zip, método 93, nível 15; o recurso
  `zstd` da crate `zip` compila C (como o `turbojpeg` já faz).
- **CHD na reconstrução**: só copiar o `.chd` achado pelo SHA-1 do
  cabeçalho (nunca criar). Ao lado do zip/7z numa pasta com o nome do
  jogo, ou dentro da pasta do jogo na saída em pasta. Conferência por
  tamanho e pelo SHA-1 do cabeçalho da cópia; "já no lugar" também, sem ler
  o arquivo inteiro.
- **Tirar o cabeçalho**: o arquivo achado pelos hashes sem cabeçalho é
  gravado sem ele, a partir de uma cópia em área de preparo; o original
  nunca é tocado.
- **Tabela de cabeçalhos editável**: regras `sig HEX TAMANHO` e
  `size MÓDULO RESTO TAMANHO` na regra e em `--header-rule`; o cache
  guarda a impressão digital das regras, e o que foi lido com outras é lido
  de novo. (Primeira versão com estado global dava corrida entre testes e
  entre operações: virou valor passado em `Reading`.)
- **Dispositivos de arcade e cadeia de BIOS** no arranjo autônomo; a
  listagem `<mame>` é lida como DAT.
- **Modo suave** (`gentle`): um arquivo por vez e prioridade baixa da
  thread (`setpriority`; no Windows só a thread única).
- **Botão Verificar integridade** na janela.
- **Limpar a quarentena**: `rom empty-quarantine` (para a Lixeira;
  `--older-than`, `--dry-run`); o desfazer da reconstrução não devolve o
  que foi limpo.
- **Lote de perfis e arquivo de configuração do CLI**: `rom batch
  ARQUIVO.json`, uma lista de perfis `{action, name, opções…, paths}` que
  roda cada um como o comando `rom` equivalente (`--only`,
  `--stop-on-error`). Um perfil faz o papel do arquivo de configuração.

**Continua fora, de propósito**: o zip bit a bit das ferramentas de cena
(exige reproduzir a saída exata de uma versão do zlib), criar ou converter
CHD, recompactar zips no lugar, folhas de faixas, limite de espaço.

## 19. Folhas de faixas e converter coleção (2026-11-30)

A pedido ("ignorar a criação de CHD e fazer os outros"):

- **Folhas de faixas (.cue/.gdi)** na reconstrução (`rom::sheets`): se o
  DAT lista a folha e nenhuma fonte tem exatamente ela, pega-se uma folha
  solta da pessoa, trocam-se os nomes das faixas pelos do DAT e o
  resultado só vale se tiver o tamanho e os códigos do item do DAT. Nunca
  se inventa conteúdo. O Escanear não reescreve folhas (uma folha da
  pessoa que não é a do DAT continua desconhecida).
- **Converter coleção** (`rom::convert`, `rom convert`, janela): o plano é
  feito a partir dos compactados de uma pasta e a execução é a da
  reconstrução; "no lugar" = grava ao lado, confere, move o antigo para
  `_replaced` (ou pasta escolhida), troca. Um item do Histórico.

Continua fora: zip bit a bit (torrentzip).

## 20. CHD: criar, conferir, desmontar, recomprimir (2026-11-30)

Decisão do usuário: **empacotar o chdman** em vez de chamar um programa de
fora. Verificado no código do MAME 0.289: `chdman.cpp`, `chd.cpp`, todo
`src/lib/util` e o núcleo `src/osd` que ele liga são BSD-3-Clause (ou MIT /
domínio público); as bibliotecas (zlib, zstd BSD, FLAC BSD, expat e
utf8proc MIT, LZMA SDK domínio público, AES-256-CBC MIT) são permissivas. O
MAME como um todo é GPL-2, mas os arquivos GPL (vídeo, shaders) não entram
no chdman. Os avisos vão em `THIRD-PARTY-NOTICES.md`.

- Três cópias no repositório (`crates/renome-core/assets/chdman/`): Windows
  x64 (o `chdman.exe` do lançamento oficial, SHA-256 conferido), Linux x64
  (`tools/chdman/build.py` num contêiner Ubuntu 22.04: pede no máximo
  glibc 2.34) e macOS universal (compilado na VM, uma vez por arquitetura e
  unido com `lipo`; só a fatia Intel foi executada na VM, a Apple Silicon
  será exercitada pelo teste da CI no macOS).
- `build.rs` põe a cópia do sistema de destino dentro do executável; nada a
  instalar, funciona sem internet. Sem cópia (outras arquiteturas), as
  ações dizem `chdUnavailable`.
- Achado: o chdman trava (laço, 100% de CPU) ao conferir uma imagem de CD
  danificada em certos pontos; o Renome encerra o processo após 60 s sem
  saída.
- Fora: laserdisc, ARM no Windows/Linux, baixar DATs (o manual só lista os
  endereços dos projetos).

## 21. Revisão do modelo do card Jogo (2026-11-30) — especificação

Nada desta seção está feito. Ela registra as decisões tomadas com o usuário
depois de ele apontar que o card, as janelas e os textos não correspondiam ao
modo como coleções de ROMs são mantidas. A base foi a documentação pública e
as capturas de tela de um gerenciador de referência e de dois tutoriais,
lidas como descrição de comportamento (§0); as notas ficam fora do
repositório.

### 21.1 O que está errado hoje (verificado)

- **Todos os DATs valem ao mesmo tempo.** Com uma pasta de centenas de DATs,
  dois DATs do mesmo sistema (um com pai/clone e um comum) disputam os mesmos
  arquivos, o nome dado depende de qual "ganhou", os faltantes de DATs sem
  nenhum arquivo viram ruído e opções que só fazem sentido para um DAT (1G1R,
  regiões, arranjo) não têm dono.
- **Não existe "coleção".** A lista é ao mesmo tempo a coleção e a origem de
  arquivos novos; "sobra" não tem sentido claro e o Reconstruir pede um
  destino solto.
- **O exame conta itens achados em qualquer lugar, não sets.** Testado com
  um DAT sintético (pai e clone): um zip mesclado correto sai com os arquivos
  do clone como "sobrando" e com "repetidos"; uma coleção não mesclada
  correta sai com "repetidos". O exame não pergunta como a coleção está
  guardada.
- **O 1G1R está escondido** em linhas de texto (`single`, `prefer:`) no campo
  "Jogos a olhar": sem lista ordenável; sem `prefer:` vence o primeiro jogo
  na ordem do DAT; "World" e jogos sem região valem zero; a escolha olha só o
  DAT (quem tem só a versão de um país vê o seu arquivo virar "desconhecido"
  se preferir outro país); jogos sem pai/clone são agrupados por adivinhação
  do título.
- **Textos que enganam**: "Sistema (parte do nome do DAT)", "Arquivo solto",
  "Compactado com um jogo inteiro", "Arranjo" só no Reconstruir,
  "identificados/não identificados" em vez de "tenho/falta".

### 21.2 Conceitos

- **Biblioteca de DATs**: todos os DATs que a pessoa adicionou (arquivos ou
  pastas, quantos quiser). Lida e indexada uma vez; não é usada inteira para
  dar nomes.
- **Coleção**: um sistema, **um DAT em uso**, a pasta onde a coleção mora e
  as escolhas dela (seleção de jogos, arranjo, nomes, pastas). Um sistema com
  mais de um DAT legítimo (por exemplo uma variante cifrada e uma decifrada,
  ou um DAT só de BIOS) vira **coleções separadas**; uma coleção não junta
  DATs.
- **Pasta da coleção** (fixa, guardada com a coleção) e **origens**: os
  arquivos da lista que estão dentro da pasta da coleção são a coleção (são
  examinados e consertados no lugar); os que estão fora são origens (só
  entram pela ação "completar a partir de outras pastas"). Sem pasta
  definida, o card sugere a pasta comum dos arquivos da lista.
- **Triagem** (ferramenta separada): uma pasta misturada passa pela
  biblioteca inteira só para dizer de que sistema é cada arquivo e mandá-lo
  para a pasta da coleção daquele sistema. Não aplica 1G1R, não audita, não
  conta faltantes.

### 21.3 Biblioteca de DATs

- De cada DAT: nome do cabeçalho, **sistema** (o nome sem sufixos como
  "(Parent-Clone)", versão e data), projeto (do cabeçalho, do autor ou do
  endereço), versão, data, número de jogos, se tem **pai/clone** (algum
  `cloneof`) e se o arranjo importa (§21.6).
- Avisos: **dois DATs do mesmo sistema** e **um DAT mais novo que outro**
  do mesmo sistema e projeto.
- Guardada nas opções do programa (caminhos e o índice); um DAT que mudou de
  data ou tamanho é lido de novo; um que sumiu aparece como não encontrado.
- Janela própria: busca, agrupada por sistema; cada DAT mostra projeto, tipo
  (com ou sem pai/clone), versão, data e **quantos arquivos da lista atual
  ele reconhece**. Os que reconhecem vêm primeiro; os que não reconhecem
  nada ficam em "Mostrar todos".

### 21.4 DAT em uso e sugestão automática

- O que cada DAT reconhece é medido pelo conteúdo: o CRC32 que zip e 7z
  guardam no cabeçalho (sem descompactar) e, para arquivos soltos, os
  códigos calculados em segundo plano com o cache que já existe. Pasta e
  extensão só ordenam a busca; nunca decidem.
- Estados no card (cor **sempre** com ícone e texto):

  | Situação | Cor | Card |
  |---|---|---|
  | um DAT reconhece | verde | "Em uso: … · reconhece N de M", escolhido sozinho |
  | vários DATs do mesmo sistema | âmbar | "Escolha um", com as diferenças (pai/clone ou não, data, quantos reconhece) |
  | sistemas misturados | azul | "A lista tem jogos de K sistemas", oferece a Triagem ou ficar com os de um sistema |
  | nenhum | cinza | "Nenhum DAT da biblioteca reconhece", com Adicionar DATs |

- **Nada muda sozinho** depois de escolhido: a sugestão automática só age
  quando não há DAT em uso; se a lista mudar e o DAT em uso reconhecer
  poucos arquivos, o card avisa e a troca é da pessoa.
- Preferência por sistema (opcional): "neste sistema, use sempre o DAT com
  pai/clone"; com ela, o desempate passa a ser automático.
- **Sem DAT em uso, o card fica inativo**: só o quadro do DAT funciona, com
  uma linha dizendo por quê. As ferramentas que não dependem de DAT (CHD,
  patches, converter compactados avulsos) saem do card (§21.8).

### 21.5 Seleção de jogos (um por jogo, 1G1R)

- **Só com DAT com pai/clone.** Sem ele, a opção aparece desligada com o
  motivo. Nenhuma família é adivinhada pelo título.
- **Modos**: todos os jogos, ou um por jogo. Para ligar o um por jogo, a
  única lista obrigatória é a de **regiões**; a de idiomas é opcional.
- **Tipos de versão em três estados**, cada um: *aceitar*, *só se não houver
  outra* (entra apenas quando a família não tem versão melhor desse ponto de
  vista) ou *nunca*. Tipos: beta, protótipo, demo, amostra, sem licença,
  pirata, aftermarket/homebrew, programa, BIOS, dump ruim, relançamentos e
  coletâneas (etiquetas de relançamento digital, coletânea, edição mini).
- **Critérios em ordem, comparados um a um** (o primeiro que diferencia duas
  versões decide). Ordem padrão, que a pessoa pode reordenar:
  1. dump bom antes de dump ruim;
  2. oficial antes de sem licença/aftermarket, antes de beta, antes de
     protótipo, antes de demo;
  3. **região**, pela lista ordenada da pessoa. A lista é **lida do DAT**
     (todas as regiões que aparecem nos nomes, em ordem alfabética, porque
     cada projeto tem o seu padrão): a pessoa tira as que não quer e sobe ou
     desce as que ficam. Uma versão de várias regiões vale pela melhor
     delas; "World" é uma entrada como as outras. Uma família que só tem
     versões de regiões tiradas da lista fica de fora, a menos que a pessoa
     ligue "aceitar, por último, jogos que só existem em regiões fora da
     lista";
  4. **idioma**, **opcional**: a lista também é **lida do DAT** (os
     códigos de idioma das etiquetas), com **todos desmarcados**; a pessoa
     marca só os que quer e os ordena. Nenhum marcado = o critério é pulado
     (muitos DATs nem trazem essa informação). Os idiomas de uma versão:
     a **etiqueta explícita** vale sempre (`(Japan) (En)` conta como
     inglês); sem ela, o idioma vem da região quando a região tem um idioma
     só (`(USA)` inglês, `(Japan)` japonês, `(Brazil)` português; tabela
     própria a partir das convenções públicas de nomes); uma região de
     vários idiomas sem etiqueta (`(Europe)`) fica sem idioma conhecido e
     não ganha nem perde neste critério;
  5. revisão mais alta (Rev, v1.x);
  6. lançamento original antes de relançamento ou coletânea;
  7. verificado pelo DAT antes de não verificado;
  8. o pai antes do clone;
  9. a ordem do DAT (para a escolha ser sempre a mesma).
- **Por quê**: cada família guarda o critério que decidiu ("Região: 1ª da
  sua lista", "Rev 1 é mais nova"), mostrado no relatório e na dica da
  linha.
- **Pelo que você tem**, sem esconder o melhor: para cada família, a versão
  **ideal** (a melhor do DAT) e a melhor **que você tem**:
  - tem a ideal → completo;
  - tem uma pior → ela fica, marcada **"existe versão melhor"**, e entra na
    lista de **melhorias possíveis** (exportável como DAT do que falta);
  - não tem nenhuma → falta a ideal;
  - versões a mais da mesma família → **fora do 1G1R**, continuam
    conhecidas (não viram sobra); podem ir para a pasta de backup se a
    pessoa pedir.
- O filtro em texto continua como "avançado" (é o `--filter` do CLI); as
  linhas antigas `single` e `prefer:` são convertidas para a seleção nova ao
  abrir uma regra salva.

### 21.6 Arranjo só onde faz sentido; exame por set

- O campo pai/clone serve a duas coisas: em consoles, "outra versão do mesmo
  jogo" (cada arquivo é completo e funciona sozinho; serve só ao 1G1R); em
  arcade, "este set usa arquivos do pai ou de uma BIOS" (aí o arranjo
  importa).
- **O arranjo importa num DAT** quando algum item tem `merge`, algum jogo
  depende de outro (`romof`, BIOS, dispositivos) ou o mesmo conteúdo aparece
  em mais de um jogo da família. Decidido por DAT, sem perguntar. Fora
  disso, a opção nem aparece e cada arquivo (ou compactado) é um set
  completo.
- Onde importa, a coleção diz **como os sets estão guardados** (não
  mesclado, dividido, mesclado) e o exame passa a ser **por set**: o set é o
  compactado ou pasta com o nome do jogo e deve ter exatamente o que o
  arranjo pede.
- Estados de set: completo; incompleto; faltando; nome errado; só
  maiúsculas; **sobra** (arquivo que o set não pede); **fora do lugar**
  (arquivo do clone no pai, ou o contrário, para o arranjo declarado); set
  repetido (o mesmo set em dois lugares). Arquivos compartilhados de
  propósito no arranjo não mesclado não são "repetidos".

### 21.7 Na lista: estado e faltantes

- Depois do exame, cada linha tem um ícone com texto: completo (✓ verde),
  incompleto (◐ âmbar, "faltam N"), nome errado (✎, a prévia já mostra o
  nome novo), existe versão melhor (↑), fora do 1G1R (○), sobra (+),
  desconhecido para este DAT (?).
- **Jogos faltantes aparecem na lista como linhas apagadas**, pelo mesmo
  mecanismo dos episódios faltantes das séries. Com 1G1R, só a versão ideal
  de cada jogo. É uma opção ("Mostrar faltantes na lista"), respeita os
  filtros da lista (só incompletos, só faltantes, busca) e a contagem fica na
  barra de baixo; a lista precisa continuar rápida com dezenas de milhares de
  faltantes.

### 21.8 O card, nesta ordem

1. **DAT em uso** (uma linha: nome, cor, quantos reconhece, **Trocar…**).
   Sem ele, o resto fica inativo.
2. **Coleção**: pasta; como os sets estão guardados (só se o arranjo
   importa); formato (zip, 7z, pasta).
3. **Seleção de jogos** (§21.5).
4. **Examinar**, e os consertos do resultado: renomear (prévia na lista,
   Renomear e Histórico, como hoje); tirar sobras e versões fora do 1G1R
   para a **pasta de backup** (substitui quarentena e `_replaced`, um nome
   só); corrigir nomes dentro dos compactados; **completar a partir de
   outras pastas** (o Reconstruir apontado para a coleção); DAT do que falta,
   das melhorias e listas tenho/falta.
5. **Nomes e pastas**: modelos de nome, pastas e modelo de frontend,
   empacotar em zip, playlists `.m3u` para jogos de vários discos (como a
   regra de música cria playlists).
6. **Ferramentas da coleção**: converter a coleção (arranjo e formato juntos,
   no lugar); conferir corrupção silenciosa como opção do exame (ler tudo e
   comparar).
7. **Avançado** (recolhido): cabeçalhos de outros sistemas, ler tudo de
   novo, poupar o computador.

Os utilitários que não dependem de DAT (imagens CHD, patches, converter
compactados avulsos) ficam num menu **Utilitários ▾** no próprio card,
sempre ativo, mesmo sem DAT em uso: escolher um abre a janela dele, com as
suas opções (ninguém usa dois ao mesmo tempo). Criar DAT de uma pasta e comparar
DATs ficam na janela da biblioteca.

### 21.9 Perfis ("Minhas coleções") e DAT novo — por último

- Uma tela com as coleções da pessoa (DAT, pasta, escolhas e o estado do
  último exame: "tenho N de M", data), para abrir, examinar de novo e ver o
  que falta.
- **DAT novo do mesmo sistema**: o Renome reconhece a atualização, mantém as
  escolhas, mostra o que mudou (a comparação de DATs que já existe: jogos
  novos, removidos, renomeados) e oferece renomear a coleção para os nomes
  novos, com prévia e desfazer.

### 21.10 Textos

Um glossário único em pt, en e es com os termos da comunidade (set, pai,
clone, não mesclado, dividido, mesclado, tenho/falta, sobra, fora do lugar,
DAT do que falta) e revisão de cada rótulo do card, das janelas e do manual,
que é reescrito pela ordem do ciclo, com as limitações ditas com clareza.

### 21.11 Linha de comando

Mesma lógica no núcleo. A escolher na implementação: a coleção como perfil
salvo (`rom --collection NOME`) ao lado do `--dat` atual; a seleção de jogos
em opções próprias (`--1g1r`, `--region`, `--lang`, `--prefer`, tipos em
três estados) além do `--filter`; `rom triage` para a triagem; `--arrangement`
só aceito para DATs em que o arranjo importa.

### 21.12 Ordem de implementação

1. Biblioteca de DATs, coleção com um DAT em uso, sugestão automática e card
   inativo sem DAT.
2. Motor do 1G1R (§21.5), com testes sintéticos.
3. Exame por set com arranjo (§21.6), com testes sintéticos nos três arranjos.
4. Card refeito (§21.8), ícones e faltantes na lista (§21.7).
5. Triagem.
6. Textos e manual (§21.10).
7. Perfis e DAT novo (§21.9).
8. Validação com a pasta de teste do usuário (consoles com pai/clone, arcade
   nos três arranjos, discos com CHD) antes de qualquer commit.

### 21.13 Decididas depois (2026-11-30)

- Utilitários: menu **Utilitários ▾** no card (§21.8).
- Regiões e idiomas lidos do DAT, ordenáveis; idiomas opcionais (§21.5).
- Regras salvas com vários DATs: todos vão para a biblioteca e o DAT em uso
  passa a ser o que a sugestão automática escolher (ou a pessoa, quando houver
  mais de um candidato); **um único DAT ativo** por coleção é a regra.
