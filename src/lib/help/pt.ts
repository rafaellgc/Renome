import { cmd, ex, type Section } from "./types";

export const pt: Section[] = [
  {
    id: "start",
    title: "Primeiros passos",
    html: `
<p>O Renome renomeia muitos arquivos de uma só vez. O trabalho tem três etapas:</p>
<ol>
  <li><b>Adicione os arquivos</b>: arraste arquivos ou pastas para a janela, ou use o botão <b>+ Adicionar</b>.</li>
  <li><b>Monte as regras</b>: em <b>+ Regra</b>, escolha o que fazer com os nomes (substituir um texto, numerar, inserir uma data…). A coluna <b>Novo nome</b> mostra o resultado na mesma hora, antes de qualquer mudança no disco.</li>
  <li><b>Renomeie</b>: clique em <b>Renomear</b> (ou pressione <kbd>Ctrl</kbd>+<kbd>Enter</kbd>). Se algo sair errado, você pode desfazer tudo pelo <b>Histórico</b>.</li>
</ol>
<p>Nada muda no disco até você clicar em Renomear, então fique à vontade para experimentar.</p>`,
  },
  {
    id: "files",
    title: "Lista de arquivos",
    html: `
<h4>Adicionar</h4>
<p>O botão <b>+ Adicionar</b> tem três opções:</p>
<ul>
  <li><b>Arquivos…</b>: escolha um ou vários arquivos.</li>
  <li><b>Pastas (com subpastas)…</b>: adiciona todos os arquivos que estão dentro das pastas escolhidas, inclusive nas subpastas.</li>
  <li><b>Pastas (renomear as próprias pastas)…</b>: adiciona as pastas em si, para mudar o nome delas. Elas aparecem na lista com um ícone de pasta.</li>
</ul>
<p>Arrastar itens para a janela tem o mesmo efeito de "Arquivos" e de "Pastas (com subpastas)". Arquivos que já estão na lista não são adicionados de novo, e os que acabaram de entrar ficam selecionados.</p>
<p>Ao adicionar pastas, os arquivos ocultos ficam de fora: os que começam com ponto, como <code>.config</code>, e, no Windows, os marcados como ocultos ou de sistema, como <code>desktop.ini</code> e <code>Thumbs.db</code>. Para incluí-los, ligue a opção correspondente nas Opções. Uma pasta oculta que você mesmo adiciona entra com tudo o que tem dentro.</p>
<p>Também é possível abrir o programa já com arquivos na lista: <code>renome foto1.jpg foto2.jpg pasta/</code>.</p>

<h4>Filtrar</h4>
<p>O campo <b>Filtrar</b> mostra apenas os arquivos que combinam com o que você digitar. <b>Só os arquivos visíveis são renomeados</b>, e a numeração também conta apenas eles.</p>
<ul>
  <li>Termos separados por vírgula ou espaço: <code>jpg, férias</code> mostra os nomes que contêm "jpg" <i>ou</i> "férias".</li>
  <li><code>*</code> e <code>?</code> são curingas: <code>*.png</code> pega os nomes que terminam em .png, e <code>IMG_????.jpg</code> aceita quatro caracteres quaisquer no lugar dos pontos de interrogação.</li>
  <li>Entre aspas, a busca é pela frase inteira: <code>"breaking bad"</code>.</li>
  <li>Com <code>-</code> na frente, o termo esconde o que combina com ele: <code>-*.srt</code> esconde as legendas, e <code>*.mkv -sample</code> mostra os .mkv, menos as amostras.</li>
  <li>Maiúsculas e acentos não fazem diferença: <code>ferias</code> encontra "Férias".</li>
  <li><b>Tamanho</b>: <code>&gt;700MB</code> mostra os arquivos maiores que 700 MB, e <code>&lt;100MB</code>, os menores que 100 MB. As unidades são B, KB, MB, GB e TB, as mesmas da coluna Tamanho. Para casas decimais, use ponto: <code>&lt;1.5GB</code>. Espaços não atrapalham: <code>&gt; 40 MB</code> funciona do mesmo jeito.</li>
  <li><b>Data de modificação</b> (a da coluna Modificado), dada como ano, mês ou dia, sempre com o ano primeiro: <code>=2024</code> (modificados em 2024), <code>&gt;=2024-06</code> (de junho de 2024 em diante), <code>&lt;2024-05-12</code> (antes de 12 de maio de 2024). Note que <code>&gt;2024</code> significa "de 2025 em diante".</li>
  <li><b>Há quanto tempo</b> o arquivo foi modificado: <code>&lt;7d</code> (nos últimos 7 dias), <code>&gt;3mes</code> (há mais de 3 meses), <code>&gt;1a</code> (há mais de um ano). As unidades são <code>d</code> (dias), <code>sem</code> (semanas), <code>mes</code> (meses) e <code>a</code> (anos), e também podem ser escritas por extenso: <code>&lt; 2 semanas</code>.</li>
  <li><b>Pasta</b>: com <code>pasta:</code> antes do texto, a busca é feita no nome das pastas em que o arquivo está, a partir da pasta que você adicionou. Exemplos: <code>pasta:"Temporada 2"</code> (com aspas quando o nome tem espaço), <code>-pasta:extras</code> (esconde o que está numa pasta Extras) e <code>pasta:S0?</code> (com curinga). Com vários termos de pasta, basta um deles combinar.</li>
  <li>Os termos de tamanho e de data se somam aos demais, e todos precisam ser atendidos: <code>*.mkv &gt;1GB</code> mostra só os .mkv acima de 1 GB, e <code>&gt;=2024-01 &lt;2024-07</code>, os arquivos do primeiro semestre de 2024. Com <code>-</code> na frente, o sentido se inverte: <code>-&lt;100MB</code> esconde os arquivos pequenos.</li>
  <li>Pastas na lista não têm tamanho, por isso qualquer filtro de tamanho as esconde. A data usada é a de modificação do arquivo, não a data em que uma foto foi tirada.</li>
</ul>

<h4>Ordenar e organizar</h4>
<ul>
  <li>Clique no título de uma coluna para ordenar a lista por ela; clique de novo para inverter a ordem.</li>
  <li>Para ler nomes compridos, arraste a borda direita do título das colunas <b>Nome atual</b>, <b>Novo nome</b> ou <b>Pasta</b> e alargue a coluna (se ela não couber, a lista rola para o lado). A coluna não fica mais estreita do que o normal, e um duplo clique na borda a devolve à largura padrão. A largura vale até você limpar a lista ou fechar o programa; ela não fica salva.</li>
  <li>A ordem padrão é pelo <b>Novo nome</b>, de modo que a lista se reorganiza enquanto você mexe nas regras.</li>
  <li>Para selecionar, use o clique, <kbd>Ctrl</kbd>+clique (para escolher vários) e <kbd>Shift</kbd>+clique (para escolher um intervalo).</li>
  <li>Os botões <b>⤒ ⤓</b> movem os itens selecionados para cima ou para baixo, o que ajuda a acertar a numeração. Eles não funcionam quando a lista está ordenada pelo Novo nome.</li>
  <li><b>Remover</b> (ou a tecla <kbd>Delete</kbd>) tira os itens selecionados da lista, e <b>Limpar</b> esvazia a lista inteira. Os arquivos no disco não são tocados. O que as buscas na internet encontraram para esses arquivos também é descartado, e um arquivo adicionado de novo começa do zero (<kbd>Ctrl</kbd>+<kbd>Z</kbd> traz tudo de volta).</li>
  <li><kbd>Ctrl</kbd>+<kbd>Z</kbd> desfaz a última alteração feita na lista.</li>
</ul>

<h4>Colunas de informações</h4>
<p>O botão <b>☰</b>, no canto esquerdo do cabeçalho da lista, aparece de acordo com as regras em uso e liga colunas com informações guardadas nos próprios arquivos. Com a regra de música, há <b>Artista</b>, <b>Álbum</b>, <b>Título</b>, <b>Faixa</b>, <b>Ano</b>, <b>Gênero</b>, <b>Duração</b> e <b>Formato</b> (como <code>MP3 · 320 kbps</code> ou <code>FLAC · 24/96</code>); com a de filme ou de série, <b>Resolução</b> e <b>Codec</b>; com a regra Inserir usando a data em que a foto foi tirada, <b>Data da foto</b>. Sem nenhuma dessas regras, o botão não aparece. A sua escolha fica salva e volta junto com a regra. Clique no título de uma dessas colunas para ordenar a lista por ela: ao ordenar por artista ou por ano, as faixas de cada álbum ficam na ordem de disco e faixa. Arquivos sem a informação vão para o fim. O <b>Exportar lista</b> inclui também as colunas ligadas.</p>
<p><b>Limitações:</b> as informações são lidas do próprio arquivo, e só quando a coluna está ligada. Em pastas grandes ou discos lentos, a primeira ordenação por uma dessas colunas demora um pouco, porque cada arquivo precisa ser lido. A resolução e o codec só são obtidos dos formatos de vídeo que o Renome sabe ler (MKV, WebM, MP4, MOV, AVI, MPEG e FLV), e a data da foto só vem de fotos com dados EXIF. Com muitas colunas ligadas numa janela estreita, a lista rola para os lados.</p>`,
  },
  {
    id: "rules",
    title: "Como as regras funcionam",
    html: `
<p>As regras são aplicadas <b>de cima para baixo</b>, e cada uma age sobre o resultado da anterior. Por isso a ordem importa: numerar e depois mudar as maiúsculas não dá o mesmo resultado que fazer o contrário.</p>
<ul>
  <li>A <b>caixa de seleção</b> no título do card liga e desliga a regra sem apagá-la. Enquanto está desligada, a regra fica travada: para mudar as opções dela ou fazer uma busca, ligue-a primeiro.</li>
  <li>As setas para cima e para baixo mudam a posição da regra, e o <b>×</b> a remove. Clicar no título recolhe o card, que passa a mostrar um resumo do que a regra faz (o texto trocado, o modelo usado, quantos itens foram encontrados).</li>
  <li>As regras mais longas (filme, série, música, livro, quadrinho, foto e legenda) são divididas em blocos com títulos, como <b>Nome</b>, <b>Busca</b>, <b>Arquivos ao lado</b> e <b>Dentro do arquivo</b>. Uma explicação comprida mostra só as duas primeiras linhas; clique nela para ler o resto.</li>
  <li>Uma regra com erro (uma expressão inválida, por exemplo) fica com a borda vermelha e é ignorada até ser corrigida.</li>
  <li><b>Uma regra por tipo de arquivo de cada vez</b>: as regras de filme, série, música, livro, quadrinho e foto não podem ser usadas juntas, porque cada uma monta o nome inteiro (a de foto também renomeia vídeos pela data) e uma desfaria o trabalho da outra. A regra de legenda só pode entrar uma vez e só funciona com a de filme ou a de série (ou sozinha, para acertar legendas avulsas); junto com música, livro, quadrinho ou foto, ela fica desativada. Enquanto uma dessas regras estiver na lista, as incompatíveis ficam indisponíveis no menu <b>+ Regra</b>, até que ela seja removida (não basta desligá-la). As demais regras (substituir, numerar, inserir…) funcionam com qualquer uma. Um conjunto salvo antes desta restrição, com mais de uma dessas regras, abre só com a primeira, e um aviso diz quais ficaram de fora. Para uma pasta com filmes e séries misturados, renomeie em duas etapas.</li>
  <li>Uma busca na internet (filme, série, música, livro ou quadrinho) pode ser interrompida com o botão <b>Parar</b>, no quadro de progresso. O que já foi encontrado é mantido, e uma nova busca continua de onde parou. A consulta que estava em andamento termina antes de parar, o que pode levar alguns segundos.</li>
  <li><b>Colar um link</b>: quando a busca pelo nome não encontra o item certo, cole o link da página dele no catálogo no campo de busca da janela de escolha, e o Renome traz exatamente aquele item. Para filme, vale o link do TMDB ou do IMDb, ou o código <code>tt…</code>; para série, o ID ou o link do TMDB, o link do IMDb, ou o ID ou link do AniList; para livro, um ISBN ou o link do Open Library; para álbum (no campo do álbum), o link do lançamento no MusicBrainz ou no Discogs; para quadrinho, o link da série no catálogo escolhido na regra (Comic Vine, que também aceita o link de uma edição, GCD, MangaDex, AniList ou MangaUpdates). Limitações: no Metron, só serve o endereço com o número da série (o endereço com o nome, não); um link de um catálogo diferente do escolhido na regra é recusado; e um número sozinho é tratado como título (só na regra de série ele vale como ID).</li>
</ul>
<h4>Só nos arquivos</h4>
<p>No fim de cada regra de texto (substituir, numerar, maiúsculas, lista…) há o campo <b>Só nos arquivos</b>. Vazio, a regra vale para todos os arquivos. Preenchido da mesma forma que o filtro da lista (<code>srt</code>, <code>*.mkv</code>, <code>férias</code>, <code>-trailer</code>, <code>&gt;700MB</code>, <code>&gt;=2024</code>), ele faz a regra agir só nos arquivos que combinam; os outros passam por ela sem mudança. Por exemplo, para pôr em maiúsculas apenas as legendas, escreva <code>srt</code>. As regras de um tipo de arquivo (filme, série, música…) não têm esse campo, porque já escolhem sozinhas os arquivos com que trabalham.</p>
<h4>Aplicar em</h4>
<p>Várias regras perguntam em que parte do nome devem agir:</p>
<ul>
  <li><b>Nome (sem extensão)</b>: o padrão. Em <code>foto.jpg</code>, age só sobre <code>foto</code>.</li>
  <li><b>Extensão</b>: age só sobre <code>jpg</code>.</li>
  <li><b>Nome completo</b>: age sobre <code>foto.jpg</code> inteiro.</li>
</ul>
<p>Pastas não têm extensão: em <code>Série.2020</code>, o <code>.2020</code> faz parte do nome.</p>
<h4>Salvar e abrir regras</h4>
<p>O botão <b>Conjuntos</b>, ao lado de <b>+ Regra</b>, guarda conjuntos de regras com um nome, dentro do próprio programa. <b>Salvar as regras atuais…</b> pede um nome e salva o conjunto. Os conjuntos salvos aparecem na lista em ordem alfabética, com o número de regras de cada um, e clicar num deles o abre no lugar das regras atuais. O lápis renomeia um conjunto, e a lixeira o exclui (excluir não mexe nas regras que estão abertas). Ao salvar com o nome de um conjunto que já existe, o programa pergunta antes de substituí-lo. Para levar um conjunto para outro computador, use <b>Exportar para um arquivo…</b> e <b>Importar de um arquivo…</b> (arquivos <code>.json</code>). Por padrão, o programa também se lembra das regras quando é fechado.</p>
<h4>Posições</h4>
<p>Quando uma regra pede uma posição, a contagem é feita em caracteres visíveis, a partir de 1. Letras acentuadas e emojis contam como um caractere cada.</p>`,
  },
  {
    id: "r-replace",
    title: "Substituir texto",
    sub: true,
    html: `
<p>Troca um texto por outro.</p>
${ex("foto_de_ferias.jpg", "foto de ferias.jpg")}
<ul>
  <li><b>Localizar</b> e <b>Substituir por</b>: para apagar o texto, deixe "Substituir por" vazio. O texto digitado é encontrado em qualquer forma em que esteja gravado no nome: <code>?</code> encontra <code>？</code> e as outras formas largas ou parecidas que alguns programas usam no lugar dos sinais que o Windows não aceita; <code>ção</code> encontra também as letras gravadas com o acento separado (como faz o macOS); <code>fi</code> encontra a ligadura <code>ﬁ</code>; <code>'</code> e <code>-</code> encontram <code>’</code> e <code>–</code>; e caracteres invisíveis no meio do texto não atrapalham. Se você digitar uma dessas formas especiais (<code>？</code>, <code>–</code>), só ela mesma é encontrada. Já a regra Expressão regular procura exatamente o que está escrito.</li>
  <li><b>Diferenciar maiúsculas</b>: com esta opção desmarcada, "Foto" também encontra "foto" e "FOTO".</li>
  <li><b>Só a 1ª ocorrência em cada nome</b>: troca apenas a primeira vez que o texto aparece <i>em cada nome</i>. Em <code>a_b_c</code>, trocar <code>_</code> por espaço dá <code>a b_c</code>. Se o texto aparece uma vez só, o resultado é o mesmo com ou sem a opção.</li>
</ul>`,
  },
  {
    id: "r-regex",
    title: "Expressão regular",
    sub: true,
    html: `
<p>Serve para padrões que o "Substituir texto" não alcança. Os grupos entre parênteses podem ser reaproveitados na substituição com <code>$1</code>, <code>$2</code>…</p>
${ex("01 - Abertura.mp3", "Abertura (01).mp3")}
<p>Expressão <code>(\\d+) - (.*)</code>, substituída por <code>$2 ($1)</code>.</p>
<table>
  <tr><td><code>.</code></td><td>qualquer caractere</td></tr>
  <tr><td><code>\\d</code> <code>\\s</code> <code>\\w</code></td><td>um dígito; um espaço; uma letra, um dígito ou _</td></tr>
  <tr><td><code>*</code> <code>+</code> <code>?</code></td><td>zero ou mais vezes; uma ou mais vezes; opcional</td></tr>
  <tr><td><code>{2}</code> <code>{1,3}</code></td><td>exatamente 2 vezes; de 1 a 3 vezes</td></tr>
  <tr><td><code>[abc]</code> <code>[^abc]</code></td><td>um desses caracteres; qualquer caractere, menos esses</td></tr>
  <tr><td><code>^</code> <code>$</code></td><td>o início e o fim do texto</td></tr>
  <tr><td><code>( )</code></td><td>um grupo, reaproveitado como <code>$1</code>, <code>$2</code>…</td></tr>
  <tr><td><code>\\.</code> <code>\\(</code></td><td>o próprio ponto; o próprio parêntese</td></tr>
</table>
<p class="tip">Se um grupo for seguido de letras ou dígitos, use chaves: <code>\${1}a</code>. Escrito <code>$1a</code>, o programa procura um grupo chamado "1a", que não existe.</p>
<p>Grupos com nome também funcionam: <code>(?P&lt;ano&gt;\\d{4})</code> e, na substituição, <code>\${ano}</code>.</p>`,
  },
  {
    id: "r-rearrange",
    title: "Reorganizar partes",
    sub: true,
    html: `
<p>Divide o nome a cada separador e monta as partes de novo em outra ordem, sem precisar de expressões regulares.</p>
${ex("Série - Episódio - S01E02.mkv", "Série - S01E02 - Episódio.mkv")}
<ul>
  <li><b>Separador</b>: o texto que divide as partes (no exemplo, <code> - </code>). Os espaços em volta de cada parte são removidos, e as partes vazias são descartadas.</li>
  <li>O card mostra, numeradas, as partes do primeiro arquivo da lista. <b>Clique numa parte</b> para acrescentá-la à nova ordem.</li>
  <li><b>Nova ordem</b>: os números representam as partes, e todo o resto é mantido como texto. No exemplo, a ordem é <code>1 - 3 - 2</code>.</li>
  <li>As partes que não aparecem na ordem são removidas. A ordem <code>2 (1)</code> aplicada a <code>Silva - Ana</code> dá <code>Ana (Silva)</code>.</li>
  <li>Um nome com menos partes do que a ordem pede fica como está.</li>
</ul>`,
  },
  {
    id: "r-list",
    title: "Nomes de uma lista",
    sub: true,
    html: `
<p>Dá a cada arquivo um nome tirado de uma lista que você digita ou cola. É útil quando nenhuma base de dados tem a obra, ou quando a que tem está errada: copie de um site a lista de episódios ou de faixas e aplique tudo de uma vez.</p>
<ul>
  <li>Um nome por linha: a 1ª linha vai para o 1º arquivo da tabela, a 2ª para o 2º, e assim por diante. Vale a ordem atual da tabela (ajuste-a antes, clicando nos títulos das colunas ou movendo os arquivos), e só contam os arquivos visíveis com o filtro. Linhas em branco são ignoradas.</li>
  <li><b>Mesmo nome com outra extensão conta como um só</b> (ligado nas regras novas): um vídeo e as suas legendas, ou uma foto e o seu RAW, ocupam uma única linha e recebem o mesmo nome. Cada arquivo mantém a sua extensão, a legenda mantém o idioma (<code>Nome.pt-BR.srt</code>) e o arquivo de edição mantém a extensão da foto (<code>Nome.CR2.xmp</code>).</li>
  <li><b>Preencher com os nomes atuais</b> (aparece quando a caixa está vazia): copia para a caixa os nomes que estão na tabela, na ordem dela. Depois, basta editar os que devem mudar; os que ficarem iguais não mudam.</li>
</ul>
${ex("Arquivo 01.mkv", "Primeiro Episódio.mkv")}
<p>Cada arquivo mantém a sua extensão. Se a linha terminar com a mesma extensão do arquivo (<code>Primeiro Episódio.mkv</code>), ela não é repetida. Abaixo do card aparece quantos nomes há para quantos arquivos; se houver menos nomes, os últimos arquivos ficam como estão.</p>
<p>Com <b>Só nos arquivos</b> preenchido, a ordem conta apenas os arquivos que combinam. Nesse caso, o botão de preencher desaparece e o card mostra só quantos nomes há.</p>
<p><b>Limitações</b>: um arquivo a mais ou a menos na tabela desloca todos os nomes seguintes, por isso confira a prévia antes de renomear. Com legendas ao lado dos vídeos, ligue <b>Mesmo nome com outra extensão conta como um só</b> ou escreva <code>mkv</code> em <b>Só nos arquivos</b>.</p>`,
  },
  {
    id: "r-case",
    title: "Maiúsculas / minúsculas",
    sub: true,
    html: `
<ul>
  <li><b>minúsculas</b>: <code>Foto De Férias</code> → <code>foto de férias</code></li>
  <li><b>MAIÚSCULAS</b>: → <code>FOTO DE FÉRIAS</code></li>
  <li><b>Primeira letra maiúscula</b>: → <code>Foto de férias</code></li>
  <li><b>Cada Palavra Maiúscula</b>: → <code>Foto De Férias</code></li>
  <li><b>Cada Palavra, exceto de/da/e/of…</b>: → <code>Foto de Férias</code>. As palavras curtas de ligação (de, da, do, e, em, para, of, the, and, del, la, y…) ficam em minúsculas, a não ser que estejam no início do nome ou de uma parte dele (depois de <code> - </code>, <code>:</code> ou <code>(</code>).</li>
</ul>
<p>Nos dois modos "Cada Palavra", os algarismos romanos ficam em maiúsculas (<code>Fase III</code>, <code>Parte II</code>), e as palavras com maiúsculas no meio ficam como estão (<code>iPhone</code>, <code>McDonald's</code>).</p>
<p><b>Manter como escrito</b> (vale em qualquer modo): palavras, separadas por vírgula, que ficam exatamente como estão no nome. Você pode digitá-las com maiúsculas ou minúsculas: com <code>swat</code>, o modo <b>minúsculas</b> transforma <code>SWAT Kats - S01E01</code> em <code>SWAT kats - s01e01</code>. Só a palavra inteira conta (<code>swa</code> não pega <code>SWAT</code>). O campo começa vazio.</p>
<p>Para mudar só a extensão, use "Aplicar em: Extensão".</p>`,
  },
  {
    id: "r-insert",
    title: "Inserir",
    sub: true,
    html: `
<p>Acrescenta algo ao nome.</p>
<h4>O quê</h4>
<ul>
  <li><b>Texto</b>: um texto fixo.</li>
  <li><b>Data atual</b>: a data de hoje.</li>
  <li><b>Data de modificação do arquivo</b>.</li>
  <li><b>Data em que a foto foi tirada</b>: lida dos dados EXIF da foto (JPEG, HEIC, PNG, WebP, TIFF e formatos RAW). As fotos sem essa data ficam como estão, a não ser que a opção <b>"Sem essa data, usar a de modificação"</b> esteja marcada. Vídeos ainda não são lidos.</li>
  <li><b>Nome da pasta</b>: o nome da pasta em que o arquivo está.</li>
</ul>
${ex("IMG_1234.jpg", "2024-07-15 IMG_1234.jpg")}
<h4>Formato da data</h4>
<table>
  <tr><td><code>%Y</code> <code>%y</code></td><td>o ano com 4 ou 2 dígitos (2024, 24)</td></tr>
  <tr><td><code>%m</code> <code>%d</code></td><td>o mês e o dia (07, 15)</td></tr>
  <tr><td><code>%H</code> <code>%M</code> <code>%S</code></td><td>a hora, os minutos e os segundos</td></tr>
  <tr><td><code>%j</code></td><td>o dia do ano (001–366)</td></tr>
</table>
<p>Por exemplo, <code>%Y-%m-%d %H.%M.%S</code> dá <code>2024-07-15 14.32.10</code>. Uma <code>/</code> no formato vira <code>-</code>, porque nomes de arquivo não podem ter barras.</p>
<h4>Onde</h4>
<ul>
  <li><b>No início</b> ou <b>No fim</b> do nome (antes da extensão).</li>
  <li><b>Na posição</b> N: antes do N-ésimo caractere (1 = no início).</li>
  <li><b>Na posição (contar do fim)</b> N: N caracteres antes do fim (0 = no fim; 1 = antes do último caractere).</li>
</ul>`,
  },
  {
    id: "r-number",
    title: "Numerar",
    sub: true,
    html: `
<p>Numera os arquivos na ordem da lista.</p>
${ex("praia.jpg", "Viagem 01.jpg")}
<ul>
  <li><b>Modelo</b>: o novo nome, que pode usar estas variáveis:
    <ul>
      <li><code>{n}</code>: o número;</li>
      <li><code>{nome}</code>: o nome atual (sem a extensão);</li>
      <li><code>{pasta}</code>: o nome da pasta em que o arquivo está.</li>
    </ul>
    Exemplos: <code>Viagem {n}</code>, <code>{nome} - {n}</code>, <code>{pasta} {n}</code>.</li>
  <li><b>Início</b> e <b>Passo</b>: 1 e 1 dão 1, 2, 3…; 10 e 10 dão 10, 20, 30…; um passo negativo conta para trás.</li>
  <li><b>Dígitos</b>: completa o número com zeros à esquerda (com 2 dígitos: 01, 02… 10).</li>
  <li><b>Recomeçar a numeração em cada pasta</b>: a contagem volta ao início em cada pasta.</li>
  <li><b>Mesmo nome com outra extensão conta como um só</b> (ligado nas regras novas): na mesma pasta, <code>filme.mkv</code> e as suas legendas (<code>filme.srt</code>, <code>filme.pt-BR.srt</code>), ou uma foto com o seu RAW e as suas edições (<code>IMG_1.jpg</code>, <code>IMG_1.CR2</code>, <code>IMG_1.CR2.xmp</code>), recebem o mesmo número. Também acompanham o vídeo o <code>.nfo</code> e as imagens que o Jellyfin, o Plex e o Kodi guardam ao lado dele (<code>filme-thumb.jpg</code>, <code>-poster</code>, <code>-fanart</code>…). A legenda mantém o idioma, a imagem mantém o <code>-thumb</code> e o arquivo de edição mantém a extensão da foto.</li>
</ul>
<p>A numeração segue a ordem da lista e conta só os arquivos visíveis com o filtro. Quando a lista está ordenada pelo Novo nome, a numeração segue a ordem dos nomes atuais. Para controlar a ordem, ordene por outra coluna ou use os botões ⤒ ⤓.</p>`,
  },
  {
    id: "r-remove",
    title: "Remover caracteres",
    sub: true,
    html: `
<ul>
  <li><b>Espaços repetidos e nas pontas</b>: <code>  foto   de  férias </code> → <code>foto de férias</code>. Também tira os caracteres invisíveis (espaço de largura zero, hífen invisível, marcas de direção do texto).</li>
  <li><b>Todos os espaços</b>: → <code>fotodeférias</code></li>
  <li><b>Acentos</b>: <code>Canção</code> → <code>Cancao</code>. Vale também para letras especiais, como em <code>Ørsted</code> → <code>Orsted</code>, <code>Straße</code> → <code>Strasse</code> e <code>Łódź</code> → <code>Lodz</code>.</li>
  <li><b>Dígitos</b>: <code>foto123</code> → <code>foto</code></li>
  <li><b>Número no início</b>: tira o número de faixa do começo do nome e o separador que vem depois dele: <code>01 - Música</code>, <code>01. Música</code> e <code>1-05 Música</code> viram <code>Música</code>. Só números de até três dígitos são retirados, então anos (<code>1999 Viagem</code>) e datas (<code>2024-07-15 Praia</code>) ficam, assim como um nome que é só o número.</li>
  <li><b>Caracteres</b>: cada caractere digitado é removido onde aparecer; <code>_#</code> remove todos os <code>_</code> e <code>#</code>. Cada um remove também as suas outras formas, como em Substituir texto (<code>?</code> remove <code>？</code>, e <code>ç</code> remove o ç gravado com o acento separado).</li>
  <li><b>Limitar a</b> N caracteres: corta o nome (sem a extensão) depois de N caracteres e tira os espaços e traços que sobrarem no fim. É útil para som de carro, pendrives e programas antigos que não aceitam nomes longos. Com 0, não há limite. Atenção: dois nomes longos que só diferem no fim podem ficar iguais, e o conflito aparece na lista.</li>
</ul>`,
  },
  {
    id: "r-convert",
    title: "Converter caracteres",
    sub: true,
    html: `
<p>Troca caracteres por outros, sem apagar nada.</p>
<ul>
  <li><b>Consertar acentos quebrados</b>: nomes criados num sistema e lidos com outra codificação ficam com os acentos trocados por pares de símbolos, como <code>CoraÃ§Ã£o</code>, <code>SÃ£o JoÃ£o</code> e <code>donâ€™t</code>. Esta opção devolve o texto certo: <code>Coração</code>, <code>São João</code>, <code>don’t</code>. Um nome que já está certo fica como está.</li>
  <li><b>Outros alfabetos em letras latinas</b>: o cirílico (russo, ucraniano, sérvio…) e o grego viram letras latinas, de acordo com a pronúncia: <code>Кино</code> → <code>Kino</code>, <code>Щедрик</code> → <code>Shchedrik</code>, <code>Ελλάδα</code> → <code>Ellada</code>. O resto do nome não muda. Japonês, chinês, árabe e outros sistemas de escrita não são convertidos.</li>
  <li><b>Separar palavras grudadas</b>: põe um espaço antes de cada maiúscula que começa uma palavra nova: <code>MinhaViagemDeFerias</code> → <code>Minha Viagem De Ferias</code>, <code>HTMLParaIniciantes</code> → <code>HTML Para Iniciantes</code>. Os números continuam junto da palavra (<code>S01E02</code> não muda). Nomes com maiúsculas no meio de propósito também são separados (<code>McDonald</code> → <code>Mc Donald</code>, <code>iPhone</code> → <code>i Phone</code>), por isso confira a prévia.</li>
  <li><b>Nome seguro para internet</b>: deixa só letras sem acento, números e pontos, com <code>-</code> ou <code>_</code> entre as palavras: <code>Férias em São Paulo (2024)</code> → <code>Ferias-em-Sao-Paulo-2024</code>. Serve para enviar arquivos a sites, servidores FTP e aparelhos antigos. Também converte cirílico e grego; letras de outros sistemas de escrita são retiradas. Se não sobrar nada, o nome fica vazio e a lista mostra o erro.</li>
</ul>
<p><b>Limitações</b>: só o defeito mais comum é consertado (texto em UTF-8 lido como Latin-1 ou Windows-1252). Nomes em que os acentos viraram <code>?</code> ou <code>�</code> perderam a letra de vez e não têm conserto. Um nome que mistura letras certas e quebradas na mesma palavra pode ficar como está.</p>
<p>Para consertar nomes que vieram das tags, ponha esta regra abaixo da regra Música.</p>`,
  },
  {
    id: "r-removeRange",
    title: "Remover trecho",
    sub: true,
    html: `
<p>Apaga um trecho do nome, definido por onde ele começa e por onde termina.</p>
<ul>
  <li><b>De</b>: o início do nome, uma posição ou a primeira vez que um texto aparece.</li>
  <li><b>Até</b>: o fim do nome, uma posição ou um texto (procurado depois do ponto de início).</li>
  <li><b>Remover também os textos delimitadores</b>: define se os próprios textos de início e de fim também são apagados.</li>
</ul>
${ex("Filme [1080p] (2020).mkv", "Filme  (2020).mkv")}
<p>No exemplo: do texto <code>[</code> até o texto <code>]</code>, removendo os delimitadores. Os textos diferenciam maiúsculas de minúsculas. Se um deles não aparecer no nome, o nome fica como está.</p>`,
  },
  {
    id: "r-charAt",
    title: "Caractere em posição",
    sub: true,
    html: `
<p>Troca ou apaga o caractere que está numa posição.</p>
<ul>
  <li><b>Posição</b>: contada a partir de 1. Com <b>Contar do fim</b>, 1 é o último caractere.</li>
  <li><b>Só se for</b>: o nome só muda se o caractere naquela posição for este (vazio = qualquer caractere). Maiúsculas e minúsculas são tratadas como iguais, a não ser que <b>Diferenciar maiúsculas</b> esteja marcado.</li>
  <li><b>Trocar por</b>: o novo caractere. Vazio, o caractere é apagado.</li>
</ul>
${ex("_foto.jpg", "foto.jpg")}
<p>No exemplo: posição 1, só se for <code>_</code>, trocar por nada.</p>`,
  },
  {
    id: "r-extension",
    title: "Extensão",
    sub: true,
    html: `
<ul>
  <li><b>minúsculas</b> / <b>MAIÚSCULAS</b>: <code>foto.JPG</code> → <code>foto.jpg</code></li>
  <li><b>Definir</b>: troca a extensão por outra (<code>jpeg</code> → <code>jpg</code>). O arquivo não é convertido; só o nome muda.</li>
  <li><b>Remover</b>: tira a extensão.</li>
  <li><b>Pelo conteúdo</b>: examina os primeiros bytes de cada arquivo e dá a ele a extensão do que ele realmente é. Um <code>.jpg</code> que na verdade é PNG vira <code>.png</code>; um <code>.cbz</code> que é RAR vira <code>.cbr</code> (e um <code>.rar</code> só com imagens vira <code>.cbz</code> quando é zip); um arquivo sem extensão ganha uma. Extensões que já servem para aquele conteúdo são mantidas: um RAW de câmera (<code>.nef</code>, <code>.cr2</code>) é TIFF por dentro, mas não vira <code>.tif</code>; um <code>.m4b</code> não vira <code>.m4a</code>; e o que está em MAIÚSCULAS continua em MAIÚSCULAS. Num nome como <code>programa_1.0_x86[0]</code>, o que vem depois do último ponto não é uma extensão, então a nova extensão é acrescentada no fim. Quando o nome já traz, antes da extensão errada, outra que serve para o conteúdo, a errada é apenas retirada: <code>filme.nfo.pdf</code> que é texto vira <code>filme.nfo</code>, e <code>foto.png.jpg</code> que é PNG vira <code>foto.png</code>. A extensão de dentro só fica se o arquivo for mesmo daquele tipo: <code>dados.json.pdf</code> só vira <code>dados.json</code> se o conteúdo for um JSON válido, e o mesmo vale para XML, HTML, legendas e listas de reprodução; formatos de texto livre (<code>.txt</code>, <code>.nfo</code>, <code>.csv</code>, <code>.log</code>) aceitam qualquer texto.</li>
</ul>
<p>Arquivos de texto têm um tratamento à parte: só mudam quando o nome diz que eles são de um formato que não é texto (<code>.pdf</code>, <code>.jpg</code>, <code>.mp3</code>…). Nesse caso, viram <code>.txt</code>, ou <code>.html</code>, <code>.xml</code>, <code>.svg</code>, <code>.json</code>, <code>.srt</code>, <code>.vtt</code>, <code>.ass</code> ou <code>.m3u8</code> quando o começo do arquivo indica qual deles é. Um <code>.csv</code>, um <code>.md</code>, um <code>.log</code> ou um arquivo de texto sem extensão (<code>README</code>) fica como está.</p>
<p><b>Limitações:</b> o Renome reconhece imagens, áudio, vídeo, PDF, livros (EPUB, MOBI, FB2, DjVu), arquivos compactados, documentos do Office e do LibreOffice, fontes e texto. Documentos antigos do Office (<code>.doc</code>, <code>.xls</code>), programas e bancos de dados não são reconhecidos e ficam como estão. Entre os arquivos de texto, só os tipos citados acima são distinguidos: um CSV com o nome <code>.pdf</code> vira <code>.txt</code>. Nada é convertido: a regra só corrige o nome.</p>
<p>Esta regra não afeta pastas.</p>`,
  },
  {
    id: "r-movie",
    title: "Filme (TMDB)",
    sub: true,
    html: `
<p>Dá a cada filme o nome oficial do <b>TMDB</b> (themoviedb.org), no formato que o Jellyfin reconhece. Precisa de uma <b>chave da API do TMDB</b>, gratuita, informada nas Opções.</p>
${ex("Nome.do.Filme.2001.1080p.BluRay.x264.mkv", "Nome do Filme (2001) [tmdbid-12345].mkv")}
<div class="notice">
<p><b>Antes de usar: o nome dos arquivos importa</b></p>
<p>O filme é procurado pelo <b>título</b> e pelo <b>ano</b> que estão no nome do arquivo. Nomes cheios de marcas de lançamento (<code>Nome.do.Filme.2001.1080p.BluRay</code>) funcionam bem, porque as marcas são descartadas. Já um nome sem o título (<code>filme1.mkv</code>), só com siglas ou abreviações, ou com o título noutra língua que não a do TMDB, não é achado ou vai para a revisão; sem o ano, filmes com o mesmo nome se confundem.</p>
<p>Se os seus arquivos estão longe disso, ponha acima desta regra, na lista, as regras que acertam o nome (<b>Substituir texto</b>, <b>Remover trecho</b>, <b>Expressão regular</b>): a busca lê o nome como ele sai delas, e a coluna <b>Novo nome</b> mostra o resultado antes de renomear.</p>
</div>
<ol>
  <li>Adicione a regra e clique em <b>Buscar no TMDB</b>. O programa tira o título e o ano do nome de cada arquivo (pontos viram espaços; somem colchetes, parênteses e marcas como 1080p, BluRay, x264) e procura no TMDB.</li>
  <li>Quando o título e o ano batem sem dúvida, o filme é escolhido sozinho (<b>✓</b> ao lado do novo nome). Quando há dúvida (<b>?</b>), abre a janela de revisão: clique no filme certo (ou aperte 1–9). O ano do arquivo pode estar um ano antes ou depois do TMDB; isso é levado em conta.</li>
  <li>Se nenhum servir, corrija o título ou o ano no campo de busca da janela, ou marque <b>Nenhum destes</b> (<b>✕</b>: o arquivo fica como está).</li>
</ol>
<ul>
  <li><b>Modelo</b>: <code>{título}</code>, <code>{original}</code> (título original), <code>{ano}</code> e <code>{id}</code>. O padrão é <code>{título} ({ano}) [tmdbid-{id}]</code>.</li>
  <li>Também, lidos de dentro do vídeo: <code>{resolução}</code> (<code>2160p</code>, <code>1080p</code>, <code>720p</code>, <code>576p</code>, <code>480p</code>; um filme cortado mais largo, como 1920×800, continua <code>1080p</code>) e <code>{codec de vídeo}</code> (<code>H.264</code>, <code>HEVC</code>, <code>AV1</code>, <code>VP9</code>, <code>MPEG-4</code>). São lidos de MKV, WebM, MP4, MOV, M4V, AVI, MPG, VOB e FLV (pelo conteúdo, mesmo com a extensão errada), sem ler o vídeo inteiro, e também de arquivos baixados pela metade; em outros formatos (TS, WMV, RealMedia, ISO) ficam vazios. As legendas recebem os do seu vídeo. Use com um trecho opcional: <code>{título} ({ano})&lt; - {resolução}&gt;</code> dá <code>Filme (2010) - 1080p.mkv</code>, o nome que o Jellyfin usa para guardar várias versões do mesmo filme (com <b>Criar uma pasta para cada filme</b>, as versões ficam juntas numa pasta sem a resolução no nome).</li>
  <li><b>Mais variáveis</b>, do TMDB: <code>{gênero}</code>, <code>{gêneros}</code> (até três), <code>{país}</code>, <code>{idioma}</code> (o original, como <code>en</code>), <code>{duração}</code> (em minutos), <code>{classificação}</code> (a indicativa do país do idioma dos títulos: <code>pt-BR</code> dá a do Brasil), <code>{diretor}</code>, <code>{estúdio}</code>, <code>{coleção}</code> e a data de lançamento. Datas: <code>{data}</code> (<code>2010-05-03</code>), <code>{mês}</code> (<code>05</code>), <code>{dia}</code> e o nome do mês na língua da variável: <code>{nome do mês}</code> dá <code>maio</code>, <code>{month name}</code> dá <code>May</code> e <code>{nombre del mes}</code> dá <code>mayo</code>. Do nome do arquivo: <code>{edição}</code> (Director's Cut, Extended, Unrated, IMAX…), <code>{origem}</code> (BluRay, Remux, WEB-DL, WEBRip, HDTV, DVD…) e <code>{grupo}</code> (o grupo de lançamento: <code>-GRUPO</code> no fim de um nome com origem ou resolução). Limitação: as do TMDB chegam logo depois da busca (uma consulta a mais por filme), e país e estúdio vêm como o TMDB os escreve, em geral em inglês.</li>
  <li><b>O que já está ao lado</b>: se o vídeo tem um <code>.nfo</code> com o mesmo nome (ou a pasta tem um <code>movie.nfo</code>), como os que o Renome, o Jellyfin, o Kodi e o Emby gravam, o ID do TMDB dele diz qual é o filme, sem busca por nome. Com só o ID do IMDb, ou um link do TMDB ou do IMDb no texto (como nas notas de um lançamento), o TMDB é consultado por ele.</li>
  <li><b>Trechos opcionais</b>: um trecho entre <code>&lt; &gt;</code> só aparece quando todas as variáveis dentro dele têm valor (os sinais <code>&lt; &gt;</code> não vão para o nome). <code>&lt;{ano} - &gt;{título}</code> dá <code>2010 - Título</code>, ou só <code>Título</code> quando o ano não é conhecido.</li>
  <li><b>Reserva</b>: <code>{a|b}</code> põe a primeira das variáveis que tiver valor. <code>{título|ano}</code> dá o título, ou o ano quando não há título. Pode ter mais de duas (<code>{a|b|c}</code>) e funciona dentro de um trecho opcional.</li>
  <li><b>Algarismos</b>: <code>{variável:N}</code> escreve os números com N algarismos. <code>{a:3}</code> dá <code>005</code> em vez de <code>05</code>, e <code>{a:1}</code> dá <code>5</code>, sem zeros na frente. Casas decimais (<code>12.1</code>) e o disco antes da faixa (<code>1-05</code>) ficam como estão; texto sem número não muda.</li>
  <li><b>Trocar ":" por</b>: dois-pontos não são aceitos no Windows; por padrão viram <code> - </code>. Barras viram hífens e <code>? * &lt; &gt; |</code> são removidos.</li>
  <li>Só vídeos, legendas e pastas são buscados e renomeados; imagens, <code>.nfo</code> e outros arquivos da lista não mudam de nome, a não ser os que têm o nome do filme ou que vão junto com ele para a pasta nova (veja abaixo). Legendas com o mesmo nome do filme recebem a mesma escolha. Legendas mantêm o idioma e as marcas <b>forced</b> (só as falas em outra língua), <b>sdh</b>/<b>cc</b> (para surdos) e <b>foreign</b> no fim do nome, no formato que o Jellyfin, o Plex e o Kodi reconhecem: <code>Nome do Filme (1999) [tmdbid-12345].pt-BR.forced.srt</code>. Uma marca escrita com traço, sublinhado ou espaço (<code>Filme-forced.srt</code>) vira <code>.forced</code>.</li>
  <li><b>Criar uma pasta para cada filme</b>: o filme e as legendas vão para uma pasta com o novo nome, como o Jellyfin recomenda: <code>Filmes/Nome do Filme (1999) [tmdbid-12345]/Nome do Filme (1999) [tmdbid-12345].mkv</code>. Um filme que já está na pasta certa não é movido de novo. Se ele está numa pasta com o nome dele em outro formato (<code>Nome.do.Filme.1999.1080p</code>), numa pasta com o mesmo nome do vídeo (um lançamento com o título em outra língua, como <code>Movie.Name.1999.1080p/Movie.Name.1999.1080p.mkv</code>), ou numa pasta de qualquer nome que só tenha ele e o que acompanha um filme (legendas, imagens, <code>.nfo</code>, <code>.txt</code>, extras e propaganda do lançamento, veja abaixo), a pasta nova fica ao lado dela, não dentro (veja <b>Pastas antigas que ficam com arquivos</b>, em Pré-visualização e conflitos). Desfazer devolve os arquivos e apaga a pasta, se ela ficar vazia.</li>
  <li>O que um servidor de mídia deixou na pasta do filme (<code>backdrop.jpg</code>, <code>poster.jpg</code>, <code>movie.nfo</code>, <code>extrafanart/</code>) vai junto para a pasta nova, também ao enviar para outra pasta. Vai só o que um player usa: legendas, <code>.nfo</code> e imagens com os nomes que Jellyfin e Kodi leem (<code>poster</code>, <code>folder</code>, <code>fanart</code>, <code>backdrop</code>, <code>logo</code>, <code>landscape</code>, <code>banner</code>, <code>clearart</code>, <code>disc</code>, <code>thumb</code>…); outros textos e imagens (notas do lançamento, um selo "Blu-ray") ficam na pasta antiga. Os arquivos com o nome do filme (<code>Nome.nfo</code>, <code>Nome-poster.jpg</code>) ganham o nome novo. Limitação: só vale para arquivos que estão na lista e para a pasta que é só do filme (com o nome dele, ou só com ele e o que acompanha um filme); numa pasta com outras coisas, só os arquivos com o nome do filme vão junto.</li>
  <li><b>Extras</b>: vídeos numa subpasta como <code>Making Of</code>, <code>Bastidores</code>, <code>Trailers</code>, <code>Featurettes</code>, <code>Cenas deletadas</code>, <code>Entrevistas</code> ou <code>Extras</code>, ou com nome que começa com <code>Making of</code> seguido do título ou que termina como o Jellyfin e o Plex pedem (<code>-trailer</code>, <code>-behindthescenes</code>, <code>-featurette</code>, <code>-deleted</code>, <code>-interview</code>), não são buscados como filme. Eles vão, com o nome que têm, para a pasta de extras certa dentro da pasta nova do filme: <code>behind the scenes</code>, <code>trailers</code>, <code>featurettes</code>, <code>deleted scenes</code>, <code>interviews</code> ou <code>extras</code>. O Jellyfin e o Plex mostram esses vídeos como extras do filme; o Kodi só lê a pasta <code>extras</code>. Na lista, eles aparecem com a etiqueta <b>extra</b>.</li>
  <li><b>Propaganda do lançamento</b>: atalhos de link (<code>.url</code>), um "leia-me" com links (<code>LEIA-ME.txt</code>, <code>LEIA.txt</code>, <code>README.txt</code>), textos que ensinam a usar torrent ou a semear (<code>Como Configurar o Utorrent.txt</code>, <code>O Que é SEMEAR.txt</code>) e vídeos de menos de 100 MB ou imagens com nome de site (<code>SITE.COM.mp4</code>) não são buscados e não vão junto com o filme. Ficam na pasta antiga, que passa a se chamar <code>Nome do Filme (1999) [tmdbid-12345] (arquivos adicionais)</code>. Com <b>Mover para outra pasta</b>, ela fica onde estava, com esse nome, e a propaganda não chega à biblioteca. Nada é apagado, a não ser que você ligue <b>Mandar a propaganda do lançamento para a Lixeira</b>: aí, depois que o filme é movido, esses arquivos vão para a Lixeira do sistema, e a pasta antiga vai inteira quando só eles ficam nela (se sobrar qualquer outro arquivo, ela fica com "(arquivos adicionais)" no nome). Na lista, a etiqueta vira <b>propaganda → Lixeira</b>, e a confirmação sempre avisa. Limitações: <b>desfazer</b> devolve o filme, mas não tira nada da Lixeira (recupere por lá); no <b>Copiar para</b> a opção não vale; e um arquivo seu que pareça propaganda (um <code>.txt</code> com esses nomes e com links) vai junto. Antes de mandar, o Renome confere de novo cada arquivo, e uma pasta com qualquer outra coisa nunca vai inteira. Na lista, eles aparecem com a etiqueta <b>propaganda</b>. Limitações: um <code>.txt</code> seu com um desses nomes e com links também fica para trás; um vídeo de propaganda com mais de 100 MB ou com nome que não é de site é tratado como outro vídeo, e a pasta deixa de contar como só do filme.</li>
  <li>Para tirar os acentos, acrescente a regra <b>Remover caracteres → Acentos</b> depois desta.</li>
</ul>
<h4>Metadados (.nfo e pôster)</h4>
<p>Com <b>Salvar .nfo e pôster ao lado do filme</b>, ao renomear o programa cria, junto de cada vídeo, <code>Nome (ano) [tmdbid-…].nfo</code> e o pôster; opcionalmente também a imagem de fundo (fanart) e o logo do filme. Dentro da pasta do filme, as imagens se chamam <code>poster.jpg</code>, <code>fanart.jpg</code> e <code>logo.png</code>; soltas, levam o nome do filme na frente (<code>…-poster.jpg</code>). Jellyfin, Kodi e Emby leem esses arquivos.</p>
<p>O <code>.nfo</code> traz tudo o que o TMDB tem e o Jellyfin lê: título e título original, ano e data de lançamento, sinopse e frase de efeito, duração, nota e votos, classificação indicativa do país do idioma escolhido (ex.: BR-12), gêneros, palavras-chave (como etiquetas), países, estúdios, coleção (ex.: "Nome da Coleção"), trailer do YouTube, direção, roteiro, elenco com personagens e fotos, produtores, compositor e os IDs do TMDB e do IMDb. O arquivo do filme não é alterado, arquivos que já existem não são substituídos, e <b>desfazer</b> a renomeação apaga o que foi criado.</p>
<p>Filmes que <b>já têm o nome certo</b> também recebem os metadados: o botão Renomear os conta, e a confirmação avisa. Se o nome já traz <code>[tmdbid-…]</code>, o filme é reconhecido direto pelo ID, sem busca. Assim dá para completar uma biblioteca já organizada só com .nfo e imagens.</p>
<h4>Dados dentro do vídeo</h4>
<p>Com <b>Gravar os dados e a capa dentro do vídeo</b>, ao renomear o programa grava nos vídeos <b>MKV</b> e <b>MP4</b> o que o <code>.nfo</code> teria: título, título original, frase de efeito, data de lançamento, sinopse, gêneros, palavras-chave, países, estúdios, classificação etária, nota do TMDB, diretores, roteiristas, produtores, compositores, até 20 atores com seus personagens, a coleção e a posição do filme nela, o link do trailer, os códigos do IMDb e do TMDB, o pôster como capa e a imagem de fundo, do jeito que players (VLC, Kodi, Infuse, o do celular) e servidores de mídia leem. Vídeos que já têm o nome certo também recebem os dados.</p>
<p>Duas opções acompanham:</p>
<ul>
  <li><b>Apagar antes os dados que vieram no vídeo</b>: tira o que o arquivo trouxe (títulos com nome de site, comentários, propaganda, capas e imagens antigas, nomes de quem codificou). Ficam as <b>fontes</b> que as legendas estilizadas (ASS, comuns em anime) usam, os dados técnicos de cada faixa (taxa de bits, duração) e os <b>capítulos</b>.</li>
  <li><b>Dar nomes às faixas de áudio e legenda</b>: cada faixa recebe o nome do seu idioma, escrito nele mesmo, com a região quando ela importa e o que a faixa é: <code>Português (Brasil)</code>, <code>English – SDH</code>, <code>Español (Latinoamérica) – Forzada</code>, <code>English – Commentary</code>. O idioma vem da faixa; quando ela não diz ("und"), do nome antigo, e a faixa passa a dizer. Legendas forçadas, para surdos e faixas de comentário ditas só no nome antigo também ganham a marca certa no MKV. Quando duas faixas ficariam com o mesmo nome (duas dublagens em português, duas legendas em inglês), elas são diferenciadas pelo que o nome antigo dizia além do idioma (<code>Português – Dublagem clássica</code> e <code>Português – Redublagem</code>; quem fez a legenda), depois pelos canais e pelo formato (<code>English – 5.1 DTS</code>, <code>English – ASS</code>) e, se nada as diferencia, por número (<code>Español – 1</code>, <code>Español – 2</code>). Endereços de sites e @perfis são sempre tirados. A faixa de vídeo fica sem nome.</li>
</ul>
<p>O vídeo <b>não é regravado</b>: só os dados mudam, em segundos, mesmo num filme de 20 GB. No MKV, os dados novos (e as fontes e anexos que ficam) vão para o fim do arquivo, e os antigos viram espaço vazio; os nomes das faixas são trocados onde estão. No MP4, o índice do vídeo é escrito de novo no mesmo lugar quando cabe, ou no fim do arquivo. Antes de mudar qualquer coisa, o programa guarda cada byte alterado, e desfazer devolve o arquivo exatamente como era.</p>
<p><b>Limitações:</b> só MKV, WebM e MP4 (com M4V e MOV) completos; AVI, MPEG, TS e outros ficam como estão, com aviso. As <b>fotos dos atores não vão</b> para dentro do vídeo, só os nomes. <b>Jellyfin, Kodi e Emby dão preferência ao <code>.nfo</code> e às próprias buscas</b>: os dados de dentro do vídeo servem mais a players como VLC e Infuse e ao vídeo copiado sozinho. No MP4 não há lugar para a imagem de fundo nem para os personagens; o elenco, os diretores e os roteiristas vão no campo que Apple TV e Infuse leem, e título original, frase de efeito, coleção, trailer e palavras-chave vão em campos próprios que poucos players mostram. No MKV, a nota vai de 0 a 5 (a do TMDB dividida por 2), como o formato pede. Num MKV sem espaço no começo para apontar os dados novos, o índice do arquivo também vai para o fim, e no começo fica só o caminho até ele (como faz o mkvpropedit). O título que aparece no topo de alguns players (o "título do segmento" do MKV) e os nomes das faixas só são trocados se couberem onde estão; se o título não couber, o antigo é apagado e o player mostra o título das tags; se os nomes não couberem, as faixas ficam como estavam e o resto é gravado. Quando há uma só faixa de um idioma, o que o nome antigo dizia além do idioma não fica (não há o que diferenciar); de uma faixa de idioma desconhecido ficam as palavras que não são de site. A limpeza não mexe nos nomes dos capítulos. Com a limpeza ou uma capa nova, as fontes anexadas são copiadas para o fim do arquivo, que cresce o tamanho delas (as antigas viram espaço vazio). Um MP4 cujo índice vai para o fim deixa de começar a tocar antes do download terminar quando é transmitido pela internet (no computador, nada muda). Desfazer só funciona enquanto o vídeo não for mexido por outro programa. Os dados vêm do TMDB no idioma escolhido nas opções; sem pôster no TMDB, vai sem capa.</p>
<h4>Legendas</h4>
<p>Com <b>Baixar legendas</b>, o programa procura legendas para os filmes já identificados no <b>OpenSubtitles.com</b>, no <b>SubDL</b> e no <b>SubSource</b> e baixa as escolhidas <b>ao renomear</b>, já com o nome novo do vídeo, no formato que o Jellyfin, o Plex e o Kodi reconhecem: <code>Nome do Filme (1999).pt-BR.srt</code> (<code>.sdh.srt</code> quando é para surdos).</p>
<ol>
  <li>Em <b>Opções → Legendas</b>, informe a chave da API do OpenSubtitles (e, para baixar mais, o usuário e a senha da conta) e/ou a chave do SubDL e/ou a do SubSource. Todas são gratuitas. O SubSource busca pelo número do IMDb, que o programa pede ao TMDB: ele só é usado quando a chave do TMDB também está informada.</li>
  <li>Em <b>Idiomas</b>, escreva os idiomas na ordem que quiser, separados por vírgula: <code>pt-BR, en</code>. Vale o código de duas letras com ou sem país (<code>pt-BR</code>, <code>pt-PT</code>, <code>es</code>, <code>es-MX</code>) ou o de três (<code>por</code>, <code>eng</code>).</li>
  <li>Depois de <b>Buscar no TMDB</b>, clique em <b>Procurar legendas</b>. Procurar não gasta a cota. A janela de revisão mostra, para cada vídeo e idioma (com o nome do idioma por extenso), a legenda escolhida e as outras. O nome de cada legenda é o do vídeo para o qual ela foi feita, por isso costuma vir em inglês, mesmo numa legenda em português; troque se quiser, ou escolha <b>Não baixar</b>.</li>
  <li>Clique em <b>Renomear</b>. Vídeos que já têm o nome certo também recebem as legendas (o botão os conta).</li>
</ol>
<ul>
  <li><b>Qual vem primeiro</b>: a marcada com <b>★</b>, feita para este mesmo arquivo (o OpenSubtitles reconhece o vídeo por uma "impressão digital" tirada do começo e do fim dele, sem enviar o arquivo); depois as do mesmo lançamento que o nome do arquivo indica (grupo, WEB ou Blu-ray, resolução, codec); uma versão estendida ou sem cortes de um lado só fica para trás. Por fim, as mais baixadas, comparadas só com as do mesmo serviço (os números do OpenSubtitles são bem maiores e o SubDL não informa nenhum). Num empate, fica para depois a do OpenSubtitles que não tem ★, para poupar os poucos downloads por dia dele. As para surdos ficam um pouco atrás das outras.</li>
  <li><b>O que já tem</b>: um idioma que já tem uma legenda ao lado do vídeo, com o nome dele (<code>Filme.pt-BR.srt</code>, <code>Filme.por.srt</code>), é pulado. Um idioma que só existe como faixa de legenda dentro do MKV (as "forced" não contam) aparece na revisão como <b>já tem dentro do vídeo</b>, com <b>Não baixar</b> escolhido; para ter também a legenda num arquivo ao lado, escolha uma na lista. Uma legenda só com <code>pt</code> conta para <code>pt-BR</code> e <code>pt-PT</code>.</li>
  <li><b>Duração</b>: depois de baixar, o programa compara o fim da última fala com a duração do vídeo. Se a legenda termina mais de um minuto depois do vídeo, ou antes da metade dele, ela é de outra versão (outro corte ou outra velocidade), e a próxima da lista é tentada; se nenhuma combina, a primeira é gravada assim mesmo, com um aviso. Num pacote com várias legendas (como os do SubDL), é escolhida a do episódio e, entre as que sobram, a de nome mais parecido com o do vídeo.</li>
  <li><b>Cota</b>: quando a cota do OpenSubtitles acaba no meio, as que faltam são procuradas entre as do SubDL para o mesmo idioma. Quando os downloads que restam hoje não dão para todas, os idiomas são baixados na ordem em que foram pedidos (o primeiro é o mais importante) e, nos últimos, a do SubDL vem antes quando existe, para guardar a cota para os que só o OpenSubtitles tem; as que não puderem ser baixadas aparecem num aviso. A janela de revisão mostra quantos downloads restam hoje (com conta).</li>
  <li>As legendas são gravadas em UTF-8 (as que vêm em Windows-1252, comuns em português, são convertidas). Uma legenda com o mesmo nome que já exista nunca é substituída. <b>Desfazer</b> a renomeação apaga as legendas baixadas.</li>
</ul>
<p><b>Limitações:</b> o OpenSubtitles limita os downloads por dia: 5 sem conta, a partir de 10 com uma conta gratuita (mais com VIP); os limites do SubDL e do SubSource são deles. Sem a ★, a legenda pode estar adiantada ou atrasada em relação ao seu arquivo, principalmente se for de outro lançamento; a qualidade da tradução depende de quem a enviou. Legendas em mais de um arquivo (CD1, CD2) e legendas traduzidas por máquina ficam de fora. Só as faixas de legenda de arquivos MKV são vistas; as de MP4 não. Só o número do filme no TMDB, os idiomas e a impressão digital do vídeo são enviados (ao SubSource, o número no IMDb; ao OpenSubtitles, o usuário e a senha), nunca o nome do arquivo.</p>
<h4>Filmes que faltam da coleção</h4>
<p>Com <b>Mostrar os filmes que faltam da coleção</b> (ligada por padrão), quando um filme escolhido faz parte de uma coleção no TMDB (uma trilogia, uma franquia), a lista ganha linhas apagadas para os outros filmes já lançados da coleção que não estão nela, como <code>1999 · Título</code>, com a data de lançamento, na ordem em que saíram. São só um aviso, como os episódios que faltam: não entram em contagens nem em renomeação. <b>Clique no total</b>, na barra de baixo, para salvar a lista num arquivo CSV (coleção, título e lançamento). Para saber a coleção, o programa faz uma consulta a mais ao TMDB por filme e uma por coleção.</p>
<p>Quem decide o que entra numa coleção é o TMDB: às vezes ficam de fora filmes derivados, e às vezes entram filmes que você não consideraria parte dela.</p>
<h4>Limitações</h4>
<ul>
  <li>O filme é procurado pelo título e pelo ano do nome do arquivo. Nomes muito abreviados, só com siglas ou com o título em outro idioma podem não ser achados; nesse caso, corrija o título na revisão.</li>
  <li>Filmes com o mesmo nome (refilmagens, por exemplo) só se distinguem pelo ano; sem o ano no nome, a escolha costuma ir para a revisão.</li>
  <li>Filmes raros, regionais ou muito recentes podem não estar no TMDB, ou estar sem tradução, sinopse ou pôster.</li>
</ul>
<p class="tip">Só o título e o ano procurados (e, para as coleções, o número do filme no TMDB) são enviados ao TMDB, nunca o nome completo do arquivo nem as pastas.</p>`,
  },
  {
    id: "r-series",
    title: "Série (TMDB, AniList)",
    sub: true,
    html: `
<p>Dá a cada episódio o nome oficial do <b>TMDB</b>, com temporada, número e título, no formato que o Jellyfin reconhece. Usa a mesma chave da API da regra de filmes.</p>
${ex("Nome.da.Serie.S01E03.720p.WEB-DL.mkv", "Nome da Série (2008) - S01E03 - Título do Episódio.mkv")}
<div class="notice">
<p><b>Antes de usar: o nome dos arquivos importa</b></p>
<p>Cada arquivo é casado com o episódio pelo que o nome dele diz. O nome da série pode vir do campo <b>Série</b>, mas o episódio, não: o nome precisa trazer <b>o número da temporada e do episódio</b> (<code>S01E03</code>, <code>1x03</code>; a temporada também pode vir da pasta) <b>ou o título do episódio</b>. Um nome sem nenhum dos dois (<code>Nome da Série - parte A.mkv</code>, <code>video_0042.mkv</code>) não é achado e vai para a revisão, onde a escolha é feita à mão.</p>
<p>Se os seus arquivos estão longe disso, ponha acima desta regra, na lista, as regras que acertam o nome (<b>Substituir texto</b>, <b>Reorganizar partes</b>, <b>Expressão regular</b>, <b>Numerar</b>): a busca lê o nome como ele sai delas.</p>
</div>
<ol>
  <li>No campo <b>Série</b>, digite o nome, o ID do TMDB ou cole o link da página da série (<code>themoviedb.org/tv/1396-…</code>). Assim, só os arquivos dessa série são buscados; os que trazem no nome outra série (ou o <code>[tmdbid-…]</code> de outra) ficam como estão. <b>Vazio</b>, o programa separa os arquivos pela série que o nome de cada um diz (com o ano, quando os nomes o trazem; pelo número, quando trazem <code>[tmdbid-…]</code>) e busca uma série de cada vez, perguntando quando houver dúvida. Um arquivo sem o nome da série no nome vai com a série da maioria dos arquivos da mesma pasta; numa pasta sem nenhum nome de série, vale o nome da pasta; numa pasta com várias séries e nenhuma maioria, ele fica de fora (o programa avisa quantos).</li>
  <li>Clique em <b>Buscar episódios</b>. Se houver mais de uma série parecida, escolha a certa. O programa baixa a lista completa de episódios e procura o de cada arquivo visível.</li>
  <li>Os episódios encontrados com segurança ganham <b>✓</b>. Os duvidosos (<b>?</b>) e os não encontrados (<b>✕</b>) vão para a janela de revisão.</li>
</ol>
<h4>Como cada episódio é encontrado</h4>
<ul>
  <li><b>Pelo número</b>, em vários formatos: <code>S01E02</code>, <code>s1e2</code>, <code>1x02</code>, <code>T1 E2</code>, <code>Temporada 1 Episódio 2</code>, <code>Ep 02</code> (a temporada vem da pasta, como <code>Season 2</code> ou <code>Temporada 2</code>), numeração corrida (<code>Nome da Série - 125</code>), <code>201</code> (temporada 2, episódio 1) e data de exibição (<code>2024.03.15</code>). Arquivos com dois episódios (<code>S01E01E02</code>, <code>S01E01-02</code>) viram <code>S01E01-E02</code>. Nomes feitos só de blocos entre colchetes (<code>[Grupo][Nome da Série][S03E22][Título][1080p]</code>, também com <code>【】</code>) também são lidos: o bloco com o número, a série antes dele e o título depois.</li>
  <li><b>Pelo título</b>: o texto depois do número é comparado com os títulos de todos os episódios, no seu idioma, em inglês e no idioma original, ignorando acentos, maiúsculas e pequenos erros de grafia; algarismos romanos valem como números (<code>Parte II</code> = <code>Parte 2</code>). Com as temporadas todas numa pasta só, cada uma começando do 1 (<code>02 - Título.mkv</code>), o título escolhe a temporada. Sem número nenhum, o título sozinho basta, se for claro.</li>
  <li><b>Quando o número e o título discordam</b> (o nome diz S02E08, mas o título é o do S01E03), o arquivo fica com <b>?</b>, e a revisão mostra as duas opções, sugerindo a do título.</li>
  <li><b>Arquivos sem o nome da série</b> (<code>06 - Título.mkv</code>) fora da pasta da série só ficam com o episódio do número se o título também combinar (ou se não houver título); senão, vão para a revisão.</li>
  <li><b>Vídeos com dois episódios</b>: em alguns desenhos, o TMDB lista separados os dois segmentos de cada meia hora (dois episódios de 12 minutos), mas o arquivo tem os dois juntos. Quando o vídeo dura mais ou menos o tempo de dois episódios (o encontrado e o seguinte, ou o anterior), ele fica com <b>?</b>, e a revisão avisa e sugere primeiro os pares (<code>S01E02-E03</code>). Limitações: só vale quando o TMDB informa a duração dos episódios (não vale para o AniList), só para vídeos MKV, MP4 e AVI (dos quais dá para ler a duração) e só para pares da mesma temporada. Um <code>.nfo</code> antigo, com um episódio só, não é substituído: apague-o antes, para o programa gravar um novo.</li>
</ul>
<h4>Revisão</h4>
<p>Mostra o que foi lido no nome, as sugestões (clique, aperte 1–9, ou <b>Enter</b> para a primeira) e todos os episódios da série por temporada, com um filtro por título ou número (<code>s01e03</code>). <b>Ctrl+clique</b> marca mais de um episódio da mesma temporada, para um arquivo com episódios juntos. Legendas lidas do mesmo jeito recebem a mesma escolha. Só vídeos e legendas são buscados; imagens, <code>.nfo</code> e outros arquivos da lista ficam como estão.</p>
<ul>
  <li><b>Modelo</b>: <code>{série}</code>, <code>{original}</code> (nome original), <code>{ano}</code> (estreia), <code>{temporada}</code>, <code>{episódio}</code> (com dois dígitos), <code>{título}</code> e <code>{id}</code>. O padrão é <code>{série} ({ano}) - S{temporada}E{episódio} - {título}</code>.</li>
  <li>Também, lidos de dentro do vídeo: <code>{resolução}</code> e <code>{codec de vídeo}</code>, como na regra Filme (TMDB). Não entram no nome das pastas da série.</li>
  <li><b>Mais variáveis</b>, do TMDB: <code>{emissora}</code>, <code>{gênero}</code>, <code>{gêneros}</code>, <code>{idioma}</code>, <code>{país}</code>, a data de exibição do episódio e <code>{absoluto}</code>, o número do episódio contado desde o primeiro, sem os especiais (útil para anime: <code>{série} - {absoluto:3}</code>). Datas: <code>{data}</code> (<code>2010-05-03</code>), <code>{mês}</code> (<code>05</code>), <code>{dia}</code> e o nome do mês na língua da variável: <code>{nome do mês}</code> dá <code>maio</code>, <code>{month name}</code> dá <code>May</code> e <code>{nombre del mes}</code> dá <code>mayo</code>. Do nome do arquivo: <code>{edição}</code>, <code>{origem}</code> e <code>{grupo}</code> (também <code>[Grupo]</code> no começo, comum em anime).</li>
  <li><b>O que já está ao lado</b>: um <code>tvshow.nfo</code> na pasta dos episódios (ou na pasta de cima, quando eles estão numa pasta de temporada) diz qual é a série pelo ID do TMDB ou do IMDb, sem busca por nome. Se você digitar a série na regra, vale o que você digitou.</li>
  <li><b>Trechos opcionais</b>: um trecho entre <code>&lt; &gt;</code> só aparece quando todas as variáveis dentro dele têm valor (os sinais <code>&lt; &gt;</code> não vão para o nome). <code>{série} - S{temporada}E{episódio}&lt; - {título}&gt;</code> só põe o traço quando o episódio tem título. Vale também no modelo da pasta da série.</li>
  <li><b>Reserva</b>: <code>{a|b}</code> põe a primeira das variáveis que tiver valor. <code>{título|ano}</code> dá o título, ou o ano quando não há título. Pode ter mais de duas (<code>{a|b|c}</code>) e funciona dentro de um trecho opcional.</li>
  <li><b>Algarismos</b>: <code>{variável:N}</code> escreve os números com N algarismos. <code>{a:3}</code> dá <code>005</code> em vez de <code>05</code>, e <code>{a:1}</code> dá <code>5</code>, sem zeros na frente. Casas decimais (<code>12.1</code>) e o disco antes da faixa (<code>1-05</code>) ficam como estão; texto sem número não muda.</li>
  <li>Episódios sem tradução recebem o título em inglês (ou no idioma original), em vez de "Episódio 4".</li>
  <li>Legendas mantêm o idioma no fim do nome: <code>….pt-BR.srt</code>.</li>
  <li>Os arquivos que não estão na série escolhida ficam como estão. Cada arquivo guarda a sua série; buscar de novo não mexe nos que já estão resolvidos.</li>
</ul>
<h4>Pastas da série e da temporada</h4>
<p>Com <b>Organizar em pastas da série e da temporada</b>, cada episódio vai para a estrutura que o Jellyfin recomenda: <code>Séries/Nome da Série (2008) [tmdbid-12345]/Season 01/…</code>. A pasta da série é criada ao lado da pasta onde a série já está (se os arquivos estão em <code>Nome da Série/Season 1</code>, a nova pasta fica ao lado de <code>Nome da Série</code>, não dentro dela); com os arquivos soltos, dentro da pasta deles. Uma pasta conta como da série quando tem o nome dela ou quando todos os vídeos dentro dela são episódios dessa série, mesmo com outro nome (<code>Nome da Série Completa 1080p</code>); a pasta pessoal, Downloads, Vídeos e o topo de um disco nunca contam. O nome da pasta da série tem o próprio modelo, com as mesmas variáveis (padrão <code>{série} ({ano}) [tmdbid-{id}]</code>; use <code>{original}</code> para o nome original). As pastas antigas que ficarem vazias são apagadas. Se a pasta antiga da série ainda tiver outros arquivos (extras, imagens, um arquivo em conflito), ela fica ao lado da nova e passa a se chamar <code>Nome da Série (2008) [tmdbid-12345] (arquivos adicionais)</code>, para as duas aparecerem juntas; antes de renomear, a barra de baixo mostra <b>pasta(s) com sobras</b>, e a confirmação diz qual pasta e quantos arquivos ficam. Depois de renomear, a pasta antiga pode sumir (<code>Desenhos/Nome da Série</code>), e os arquivos aparecem na nova, ao lado dela (<code>Desenhos/Nome da Série (2008) [tmdbid-12345]/Season 01/…</code>): <b>nada foi apagado, só movido</b>. <b>Desfazer</b> devolve tudo ao lugar, recriando as pastas antigas.</p>
<p>Com <b>Mover para outra pasta</b> (a biblioteca em outro disco, por exemplo), a pasta do lançamento que os episódios deixam (<code>Serie.S06E01-02-03.1080p.WEB-DL</code>, com só episódios dessa série e o que vem com eles) fica onde estava; se ainda tiver arquivos, passa a se chamar <code>Nome da Série (2008) [tmdbid-12345] (arquivos adicionais)</code>. A <b>propaganda do lançamento</b> (atalhos <code>.url</code>, leia-me com links, vídeos curtos ou imagens com nome de site) não vai junto com os episódios, como nos filmes; com <b>Mandar a propaganda do lançamento para a Lixeira</b>, ela vai para a Lixeira depois que os episódios são movidos, e a pasta antiga vai inteira quando só ela fica nela. Desfazer não os tira da Lixeira.</p>
<h4>Metadados (.nfo e imagens)</h4>
<p>Com <b>Salvar .nfo e imagens para o Jellyfin</b>, ao renomear o programa cria:</p>
<ul>
  <li>na <b>pasta da série</b>: <code>tvshow.nfo</code> (título, título original, ano, sinopse, situação, duração, nota, classificação indicativa, gêneros, palavras-chave, emissoras e estúdios, criadores, trailer, elenco com personagens e os IDs do TMDB, IMDb e TVDB), <code>poster.jpg</code> e o pôster de cada temporada (<code>season01-poster.jpg</code>); opcionalmente <code>fanart.jpg</code> e <code>logo.png</code>;</li>
  <li>na <b>pasta da temporada</b>: <code>season.nfo</code>, com o nome e a sinopse da temporada;</li>
  <li>ao lado de <b>cada episódio</b>: <code>….nfo</code> (título, temporada e número, data de exibição, sinopse, duração, nota, direção, roteiro e atores convidados) e a miniatura <code>…-thumb.jpg</code>.</li>
</ul>
<p>Os arquivos da série e da temporada só são criados quando os episódios estão numa pasta da série (com o nome dela, ou com <code>[tmdbid-…]</code>), seja a de antes, seja a criada pela opção de pastas. Episódios que já têm o nome certo também recebem os metadados. Arquivos que já existem não são substituídos, e desfazer apaga o que foi criado.</p>
<h4>Dados dentro do vídeo</h4>
<p>Com <b>Gravar os dados e a capa dentro do vídeo</b>, cada episódio MKV ou MP4 recebe a série (com título original, gêneros, palavras-chave, canal, estúdios, classificação etária, elenco com personagens e trailer), a temporada, o número e o título do episódio, a data em que foi ao ar, a sinopse, a nota, os diretores, os roteiristas, os atores convidados, o pôster da temporada (ou da série) e a imagem de fundo da série. As opções de apagar os dados antigos e dar nomes às faixas funcionam como nos filmes, com as mesmas limitações; não vale para séries buscadas no AniList.</p>
<h4>Legendas</h4>
<p><b>Baixar legendas</b> funciona como na regra de filmes (veja <b>Filme (TMDB)</b>), para os episódios já identificados: a busca é pela série, temporada e episódio, e a legenda recebe o nome novo do episódio (<code>Série (2008) - S01E03 - Título.pt-BR.srt</code>). Limitações: só com o TMDB (com o AniList, a opção some); um arquivo com vários episódios fica sem legenda; um pacote de temporada do SubDL é aberto e só a legenda do episódio é usada, quando o nome dela diz qual é (<code>S01E03</code>).</p>
<h4>Episódios que faltam</h4>
<p>Com <b>Mostrar os episódios que faltam</b> (ligada por padrão), depois da busca a lista ganha linhas apagadas para os episódios já exibidos que nenhum vídeo da lista tem, por exemplo <code>S01E16 · Título</code>, com a data de exibição. Elas ficam no lugar do episódio, entre os vizinhos, e a barra de baixo mostra quantos faltam. São só um aviso: não podem ser selecionadas e não entram em contagens, renomeação nem na exportação da lista. <b>Clique nesse total</b> para salvar os episódios que faltam num arquivo CSV (série, temporada, episódio, código, título e data de exibição), para abrir numa planilha. A janela abre na pasta da série, com o nome dela no arquivo; dá para escolher outro lugar.</p>
<p>Só entram as temporadas de que a lista tem pelo menos um vídeo; temporadas inteiras que você não tem não aparecem. Episódios ainda não exibidos ou sem data também não. Um episódio que só tem a legenda conta como faltando.</p>
<h4>Anime no AniList</h4>
<p>Em <b>Onde buscar</b>, <b>AniList</b> busca o anime no AniList (anilist.co), sem conta nem chave; o TMDB e a chave dele não são usados. No campo <b>Série</b> vale também o ID do AniList ou o link da página (<code>anilist.co/anime/…</code>). No AniList, cada temporada é uma entrada separada, ligada à seguinte: o programa parte da primeira temporada e junta as que vêm depois, na ordem (temporada 1, 2…), e a busca não oferece as temporadas seguintes como séries à parte. Filmes e especiais não entram. A numeração corrida (<code>Série - 30</code>) é contada através das temporadas, como no TMDB.</p>
<ul>
  <li>Os <b>títulos dos episódios</b> vêm da lista dos serviços de streaming que o AniList guarda (<code>Episode 3 - Título</code>), em inglês; quando ela não existe, o episódio fica sem título, e a busca pelo título no nome do arquivo não ajuda.</li>
  <li>A <b>data de exibição</b> vem da grade do AniList (só as últimas 50 de cada temporada); um episódio que falta nela fica com a data do anterior (vários estreiam no mesmo dia), e o primeiro, com a data de estreia.</li>
  <li>A série fica com o nome do arquivo quando ele é um dos nomes dela no AniList (uma tradução, por exemplo); senão, com o nome em inglês, ou o principal, em japonês romanizado.</li>
  <li>O <code>{id}</code> é o do AniList, e o <code>[tmdbid-{id}]</code> do modelo vira <code>[anilistid-…]</code>, que o plugin do AniList para o Jellyfin entende. Variáveis a mais: <code>{gênero}</code>, <code>{gêneros}</code> e <code>{país}</code>.</li>
  <li>Os arquivos <b>.nfo e imagens</b> são só do TMDB: com o AniList, a opção some.</li>
</ul>
<h4>Limitações</h4>
<ul>
  <li><b>AniList</b>: a divisão em temporadas segue as entradas dele, ligadas como continuação; uma segunda parte cadastrada como outra coisa (um especial, um ONA à parte) não entra, e os arquivos dela vão para a revisão. Só uso não comercial e umas 30 consultas por minuto (o programa espera 2 segundos entre elas; uma série com 6 temporadas leva uns 12 segundos na primeira busca). As respostas ficam guardadas no máximo 7 dias.</li>
  <li>Uma série só é reconhecida no nome do arquivo pelos nomes que tem no TMDB (em qualquer idioma ou país) ou pelo que você digitou. Um apelido ou uma sigla que o TMDB não conhece faz o arquivo ser tratado como de outra série: digite a série, ou use esse nome no campo.</li>
  <li>A divisão em temporadas é a do TMDB. Animes e séries com numeração corrida às vezes estão divididos de outro jeito lá, e os números do arquivo não batem; confira na revisão.</li>
  <li>Os especiais (temporada 0) costumam ter numeração diferente da usada nos lançamentos e quase sempre precisam de revisão.</li>
  <li>Um arquivo com vários episódios só é reconhecido quando eles são da mesma temporada.</li>
  <li>Os episódios que faltam seguem a numeração do TMDB: se seus arquivos usam outra (a do DVD, ou a numeração corrida de animes), a lista do que falta pode sair errada. Episódios escondidos pelo filtro também contam como faltando.</li>
</ul>
<p class="tip">Só o nome da série é enviado ao TMDB (ou ao AniList), nunca o nome dos arquivos nem as pastas.</p>`,
  },
  {
    id: "r-music",
    title: "Música (tags)",
    sub: true,
    html: `
<p>Dá a cada música o nome que vem das <b>tags</b> gravadas no arquivo (ID3 do MP3, Vorbis do FLAC e do OGG, MP4 do M4A e outras), sem precisar de internet.</p>
${ex("01.mp3", "01 - Título da Música.mp3")}
<ul>
  <li><b>Modelo</b>: <code>{faixa}</code>, <code>{título}</code>, <code>{artista}</code>, <code>{artista do álbum}</code>, <code>{álbum}</code>, <code>{ano}</code>, <code>{disco}</code>, <code>{gênero}</code> e <code>{compositor}</code>. O padrão é <code>{faixa} - {título}</code>. A faixa tem dois dígitos (três em álbuns com mais de 99 faixas). <code>{disco}</code> só tem valor em álbuns de mais de um disco: num álbum de um disco só, fica vazio.</li>
  <li>Também: <code>{total de faixas}</code>, <code>{total de discos}</code>, <code>{ano original}</code> (o do primeiro lançamento do álbum; sem ele, o <code>{ano}</code>), <code>{gravadora}</code>, <code>{catálogo}</code> (o número de catálogo), <code>{artista invertido}</code> e <code>{artista do álbum invertido}</code> (como o artista é ordenado: <i>Beatles, The</i>; sem essa tag, o próprio nome) e <code>{inicial}</code> (a primeira letra do artista do álbum invertido, para pastas como <code>{inicial}/{artista do álbum invertido}</code>). Esses vêm das tags ou, quando o álbum é encontrado no MusicBrainz, do lançamento. Do próprio arquivo: <code>{formato}</code> (<code>FLAC</code>, <code>MP3</code>…), <code>{taxa de bits}</code> (em kbit/s), <code>{amostragem}</code> (em kHz: <code>44.1</code>, <code>96</code>) e <code>{bits}</code> (<code>16</code>, <code>24</code>; formatos com perda, como MP3, não têm). Exemplo: <code>{álbum} &lt;[{formato} {bits}-{amostragem}]&gt;</code> dá <code>Álbum [FLAC 24-96]</code>.</li>
  <li><b>Data de lançamento</b>, das tags (ou do MusicBrainz, ao identificar o álbum). Datas: <code>{data}</code> (<code>2010-05-03</code>), <code>{mês}</code> (<code>05</code>), <code>{dia}</code> e o nome do mês na língua da variável: <code>{nome do mês}</code> dá <code>maio</code>, <code>{month name}</code> dá <code>May</code> e <code>{nombre del mes}</code> dá <code>mayo</code>. Limitação: muitos arquivos só têm o ano; aí mês e dia ficam vazios.</li>
  <li><b>Trechos opcionais</b>: um trecho entre <code>&lt; &gt;</code> só aparece quando todas as variáveis dentro dele têm valor (os sinais <code>&lt; &gt;</code> não vão para o nome). No modelo das pastas, <code>{artista do álbum}/{álbum}/&lt;CD{disco}&gt;</code> cria a pasta <code>CD1</code>, <code>CD2</code>… só em álbuns de mais de um disco.</li>
  <li><b>Reserva</b>: <code>{a|b}</code> põe a primeira das variáveis que tiver valor. <code>{título|ano}</code> dá o título, ou o ano quando não há título. Pode ter mais de duas (<code>{a|b|c}</code>) e funciona dentro de um trecho opcional.</li>
  <li><b>Algarismos</b>: <code>{variável:N}</code> escreve os números com N algarismos. <code>{a:3}</code> dá <code>005</code> em vez de <code>05</code>, e <code>{a:1}</code> dá <code>5</code>, sem zeros na frente. Casas decimais (<code>12.1</code>) e o disco antes da faixa (<code>1-05</code>) ficam como estão; texto sem número não muda.</li>
  <li>Sem número de faixa nas tags, fica o número com que o nome do arquivo começa (<code>07. Título.flac</code>), para a ordem não se perder. Um álbum fica com um ano só, o mais comum entre as faixas: uma faixa bônus de um relançamento não ganha uma pasta à parte.</li>
  <li>Tags vazias não deixam sobras: com <code>{faixa} - {artista} - {título}</code>, uma música sem artista vira <code>01 - Título</code>.</li>
  <li><b>Número do disco na faixa</b>: em álbuns com mais de um disco, a faixa vira <code>1-01</code>, <code>2-01</code>…, para os discos não se misturarem.</li>
  <li><b>O álbum como um todo</b>: as faixas de um mesmo álbum (mesma pasta, ou discos <code>CD 01</code>/<code>CD 02</code>, e mesmo nome de álbum) combinam os dados do álbum. Uma faixa sem ano recebe o das outras. Sem "artista do álbum" nas tags, vale o artista da maioria das faixas (desconsiderando participações, como <code>feat.</code>); sem maioria, o álbum é uma coletânea: <code>Various Artists</code>, como o Jellyfin reconhece. Assim, as faixas de um álbum nunca se espalham em pastas diferentes.</li>
  <li><b>Faixas bônus</b>: numa pasta em que a maioria das músicas é de um álbum, as faixas com outro álbum nas tags (um single, uma trilha sonora) e numeradas depois das do álbum (<code>15</code>, <code>16</code> depois de <code>01</code>–<code>14</code>) ficam com esse álbum.</li>
  <li><b>Singles</b>: uma música com o álbum <code>Single</code> nas tags tem o próprio título como álbum.</li>
  <li><b>Coletâneas</b>: num álbum em que a maioria das faixas é de outros artistas que não o do álbum, o artista entra no nome antes do título quando o modelo não o tem: <code>03 - Artista da Faixa - Título</code>.</li>
  <li>Se o nome do álbum já traz um ano (<code>Programa 12 (2025-05-04)</code>), o <code>({ano})</code> do modelo é omitido.</li>
  <li>Músicas <b>sem título nas tags</b> ficam como estão e ganham <b>✕</b> (a não ser que a busca as identifique pelo som, veja abaixo); o card mostra quantas são. Com <b>Completar pelo nome do arquivo</b>, o programa lê <code>01 - Artista - Título</code>, <code>01. Título</code> ou <code>1-05 Título</code> do nome, e o álbum e o ano da pasta (<code>Artista - Álbum (1975)</code>, ou só <code>Álbum</code>; uma pasta <code>CD2</code> dá o disco). As tags que existem têm preferência.</li>
</ul>
<h4>Pastas de artista e álbum</h4>
<p>Com <b>Organizar em pastas de artista e álbum</b>, cada música vai para <code>{artista do álbum}/{álbum} ({ano})</code> (o modelo das pastas pode ser trocado; cada <code>/</code> é um nível). Assim, <code>Música/Artista/Album/CD1/01.mp3</code> vira <code>Música/Artista/Álbum (1975)/01 - Título da Música.mp3</code>: as pastas que já levam o nome do artista, do álbum ou do disco (ou que estão dentro da pasta do artista) são substituídas, não ganham pastas novas dentro. Arquivos soltos ganham as pastas dentro da pasta onde estão, a não ser que ela só tenha músicas de um álbum: aí ela conta como a pasta do álbum, qualquer que seja o nome (<code>Músicas/Pasta nova/01.flac</code> vira <code>Músicas/Artista/Álbum (1975)/01 - Título da Música.flac</code>), e é apagada se ficar vazia. A pasta pessoal, Música, Downloads e as outras pastas do sistema nunca contam. Pequenas diferenças de grafia entre a pasta e a tag (<code>Сказка об</code> e <code>Сказка о</code>) não atrapalham. Uma pasta que já reúne álbuns com o nome dela (<code>Programa (1000 - ..)</code> para os álbuns "Programa 1037 - …") é tratada como coleção: os álbuns ficam direto nela, sem pastas de artista no meio.</p>
<div class="notice">
<p><b>Pastas de músicas avulsas ficam juntas</b></p>
<p>Uma pasta em que quase todas as músicas são de álbuns diferentes, com uma ou duas faixas de cada (como uma pasta <code>Avulsas</code>, <code>Misc</code> ou <code>Singles</code>), é tratada como uma coletânea que você montou. As músicas dela são renomeadas normalmente, mas <b>ficam nela</b>: não vão cada uma para a pasta do seu álbum. O álbum de cada uma continua nas tags.</p>
<p>A regra exata: pelo menos 3 músicas, de pelo menos 3 álbuns, e pelo menos 4 em cada 5 desses álbuns com uma ou duas faixas na pasta. Uma pasta de álbum de verdade, com várias faixas do mesmo disco, é organizada como sempre. Se quiser separar as avulsas mesmo assim, mova-as à mão para as pastas que preferir.</p>
</div>
<p><b>Cópias</b>: se duas cópias idênticas de um álbum (encontradas pelo programa, como em <b>Cópias idênticas</b>) iriam para o mesmo lugar, a primeira segue e a outra fica onde está, marcada como cópia.</p>
<ul>
  <li>Letras (<code>.lrc</code>) com o mesmo nome de uma música recebem o novo nome dela e vão junto.</li>
  <li>Capas, <code>.cue</code>, <code>.log</code> e outros arquivos da pasta do álbum vão junto com a maioria das músicas da pasta (músicas de outros álbuns que não sejam faixas bônus seguem o álbum delas). Subpastas sem músicas (<code>Artwork</code>, <code>Scans</code>) vão junto, com o mesmo nome; arquivos da pasta acima de <code>CD 01</code>/<code>CD 02</code> também. Se dois desses arquivos tiverem o mesmo nome (um <code>log.txt</code> em cada disco), ganham o nome da pasta de origem: <code>log (CD 01).txt</code>.</li>
  <li>Nomes de artista ou álbum que só diferem em maiúsculas (<code>nome do artista</code> e <code>Nome do Artista</code>, de tags de álbuns diferentes) viram uma pasta só: a que já existe no disco ou a grafia mais usada.</li>
  <li>Pastas antigas que ficarem vazias são apagadas; desfazer devolve tudo ao lugar.</li>
  <li><b>Criar uma playlist por álbum</b>: depois de renomear, grava <code>&lt;nome da pasta&gt;.m3u8</code> na pasta de cada álbum, com as músicas (de todos os discos) na ordem dos discos e faixas. Vale também para os álbuns que já estão com os nomes certos (eles contam no botão <b>Renomear</b>). Não é criada se o álbum já tiver uma playlist (<code>.m3u</code> ou <code>.m3u8</code>): essa é atualizada com os novos nomes, e o resumo do fim avisa. Um <code>.cue</code> não impede, porque descreve o disco, e não serve de playlist para a maioria dos players. Também não é criada para uma música sozinha. Desfazer apaga a playlist criada.</li>
  <li>Arquivos <code>.cue</code> e listas <code>.m3u</code> passam a citar os novos nomes das músicas (veja <b>Renomear e desfazer</b>).</li>
</ul>
<h4>Corrigir pelo MusicBrainz</h4>
<p>Para tags erradas ou incompletas, <b>Buscar no MusicBrainz</b> identifica cada álbum no <b>MusicBrainz</b> (musicbrainz.org), um banco de dados aberto de música. Não precisa de chave.</p>
<ul>
  <li>As músicas visíveis são agrupadas por álbum. Se as tags já trazem o ID do MusicBrainz, o álbum é reconhecido direto (quando todas as músicas estão nele; senão, vai para a conferência); senão, o programa busca pelo artista e pelo nome do álbum.</li>
  <li>Um mesmo álbum costuma ter várias edições (original, remasterizada, de luxo, de outro país). O programa confere o <b>número de faixas</b>, o <b>título</b> e a <b>duração de cada uma</b> (uma faixa com o mesmo número mas outro título e outra duração não conta): se a melhor edição encontrada bate com as músicas, ela é escolhida sozinha (<b>✓</b>). Senão, abre a revisão, com capa, data, país, formato, gravadora e número de faixas (em verde quando é igual ao da pasta), para você escolher, ou <b>Nenhum</b> para manter as tags.</li>
  <li>Com o álbum escolhido, os nomes e as pastas usam os dados do MusicBrainz: título de cada faixa, artista, artista do álbum, nome do álbum e ano, com a grafia oficial. Cada música é casada com a sua faixa pelo disco e número (ou pelo título).</li>
  <li><b>Salvar a capa do álbum</b>: grava <code>cover.jpg</code> (do Cover Art Archive) na pasta do álbum, se ela ainda não tiver capa. Se a edição escolhida não tiver imagem (uma fita cassete, por exemplo), usa a capa do álbum. Desfazer apaga a capa criada.</li>
  <li><b>Gravar as tags nos arquivos</b>: depois de renomear, grava nas músicas identificadas tudo o que o MusicBrainz sabe delas: título, artistas (também cada um em separado), artista do álbum, álbum, data e data original, faixa e disco (com os totais), gravadora, número de catálogo, código de barras, país, tipo de lançamento, mídia, ISRC, gêneros, idioma, compositor, letrista, produtor, arranjador, mixagem e os IDs do MusicBrainz, que o Jellyfin, o Navidrome e o Plex usam. Para isso, cada álbum é consultado mais uma vez (uns 2 segundos). Vale também para as músicas que já estão com o nome certo (elas contam no botão <b>Renomear</b>). Uma música que já tem tudo isso não é regravada. Funciona com MP3 (gravado em ID3v2.3), FLAC, OGG, Opus e M4A.</li>
  <li><b>Apagar as outras tags</b>: tira o que não vem do MusicBrainz (comentários, endereços de sites, dados de quem ripou, "codificado por"), e no MP3 também as tags secundárias (ID3v1 e APE). Ficam as letras, o ReplayGain, o BPM, a folha de faixas embutida (CUESHEET) e o gênero e o compositor quando o MusicBrainz não os tiver. Desmarcada, as outras tags ficam como estão.</li>
  <li><b>Incluir a capa nos arquivos</b>: tira as imagens que já estão dentro de cada música e coloca a capa do álbum (do Cover Art Archive ou, se não houver, a <code>cover.jpg</code> da pasta). Em <b>Tamanho da capa</b>, escolha 500 ou 250 px para aparelhos de som de carro e tocadores antigos que travam ou não mostram capas grandes; as músicas também ficam menores. A <code>cover.jpg</code> salva na pasta continua grande. Limitação: a capa tirada da pasta (quando o Cover Art Archive não tem) entra no tamanho que tiver, sem ser reduzida.</li>
  <li>A gravação é feita numa cópia, que só toma o lugar do arquivo no fim; uma queda no meio não estraga a música. Se o programa for fechado ou o computador desligar durante a gravação, na próxima vez que o Renome abrir as músicas já gravadas vão para o <b>Histórico</b>, para desfazer, e a cópia que estava sendo gravada é apagada. Desfazer devolve as tags e as imagens antigas (no MP3 e no M4A, campos raros que a limpeza tirou e que não são texto, como dados binários de outros programas, e as tags ID3v1 e APE não voltam). A data de modificação muda, para que os players releiam as tags. Como o conteúdo muda, um torrent não reconhece mais esses arquivos.</li>
  <li>As consultas são espaçadas (uma a cada 2 segundos), como o MusicBrainz pede; cada álbum leva uns 4 segundos.</li>
</ul>
<h4>Discogs (opcional)</h4>
<p>Muitos lançamentos regionais, independentes e em vinil estão no <b>Discogs</b> (discogs.com) e não no MusicBrainz. Para usá-lo, crie uma conta gratuita no Discogs, gere um <b>token pessoal</b> em Configurações → Desenvolvedores e cole-o em <b>Opções → Discogs</b>.</p>
<ul>
  <li>Com o token, quando o MusicBrainz não acha nada para um álbum, o programa procura no Discogs pelo artista e pelo nome do álbum. A edição é conferida do mesmo jeito (número de faixas, títulos e durações): se bate, é escolhida sozinha; senão, vai para a revisão. Os candidatos do Discogs têm a etiqueta <b>Discogs</b>.</li>
  <li>Na revisão, ao lado de <b>Buscar</b>, escolha <b>MusicBrainz</b> ou <b>Discogs</b> para procurar na outra fonte, mesmo que a primeira tenha achado algo.</li>
  <li>Os nomes, as pastas, a capa (<code>cover.jpg</code>), as faixas que faltam e a gravação das tags funcionam igual, com os dados do Discogs. Os discos saem da posição das faixas (<code>1-05</code>, <code>CD2-3</code>); lados de vinil (<code>A1</code>, <code>B2</code>) são numerados como um disco só. As partes de uma obra (<code>Sonata: I. Allegro</code>) contam como faixas.</li>
  <li>Ao Discogs vão só o artista e o nome do álbum, com o seu token. O token fica salvo só neste computador, no cofre de senhas do sistema.</li>
</ul>
<p><b>Limitações do Discogs:</b> só é consultado quando o MusicBrainz não acha nada (ou quando você escolhe na revisão); a identificação pelo som não usa o Discogs. As tags gravadas a partir do Discogs têm menos campos: título, artistas, álbum, datas, faixa, disco, gravadora, número de catálogo, código de barras e gêneros (os estilos do Discogs entram primeiro); não há IDs, compositores, produtores nem ISRC, e por isso uma próxima busca procura de novo. A capa é a do Discogs, em geral com uns 600 pixels: o <b>Tamanho da capa</b> pode reduzi-la (500 ou 250), mas a opção Grande fica com os 600. O país e o ano mostrados na revisão são os da busca; o número de faixas só aparece depois de abrir a edição. O Discogs aceita cerca de 60 consultas por minuto; cada álbum usa 2 ou 3.</p>
<h4>Identificar pelo som (AcoustID)</h4>
<p>Com <b>Identificar pelo som</b> marcado (o padrão), a busca também cuida das músicas <b>sem título nas tags</b> (mesmo com <b>Completar pelo nome do arquivo</b>, já que o nome é só um palpite) e dos álbuns que a busca pelo nome não achou ou deixou em dúvida. Num álbum em dúvida, o resultado pelo som só vale se identificar um lançamento com segurança; senão, ficam os candidatos da busca. O programa ouve os 2 primeiros minutos de cada música, calcula a <b>impressão digital</b> do som e pergunta ao <b>AcoustID</b> (acoustid.org), um banco aberto de impressões digitais ligado ao MusicBrainz, qual gravação é aquela.</p>
<ul>
  <li>As músicas de uma pasta são repartidas entre os álbuns em que as gravações aparecem: se a maioria está num mesmo álbum, a pasta é esse álbum; músicas avulsas vão para o álbum de estúdio do artista, e não para uma coletânea.</li>
  <li>Entre as edições, fica a com o número de faixas mais próximo do da pasta e, depois, a mais antiga. Se as faixas e as durações batem, o álbum é escolhido sozinho; senão, vai para a revisão, que mostra <b>Pelo som:</b> com o álbum ouvido.</li>
  <li>Uma música sem título recebe o nome da faixa do álbum escolhido. Uma música que o AcoustID não conhece aparece como <b>não reconhecida</b> e fica como está.</li>
  <li>Lê MP3, FLAC, OGG, M4A (AAC e ALAC), WAV e AIFF. Outros formatos, como Opus e WMA, não são ouvidos.</li>
  <li>Cada música leva cerca de meio segundo para ser ouvida e consultada.</li>
</ul>
<p class="tip">Ao AcoustID vão só a impressão digital do som e a duração de cada música, nunca o arquivo.</p>
<h4>Editar as tags à mão</h4>
<p>Para o que o MusicBrainz e o Discogs não acham ou acham errado (gravações caseiras, coletâneas montadas, lançamentos raros), selecione as músicas na lista e clique em <b>Editar os dados</b>, na regra. Na janela, digite título, artista, artista do álbum, gênero, álbum, ano, faixa, total de faixas, disco e total de discos. O que você digitar vale no lugar do que a música e o catálogo dizem: o nome novo é feito com isso e, com <b>Gravar as tags nos arquivos</b>, vai para as tags (a capa só vem da pasta). Com vários selecionados, só os campos que você mudar valem para todos (útil para pôr o mesmo álbum, ano ou gênero de uma vez); um campo com valores diferentes aparece vazio e fica como cada um tem. Mudar o álbum ou o artista do álbum, ou editar uma música que não foi achada, tira das tags as identificações do MusicBrainz, que seriam de outro lançamento; mudar só o título, a faixa ou o gênero de uma música achada as mantém. Limitações: os dados digitados valem enquanto o programa estiver aberto e os arquivos na lista (como as buscas); <b>Limpar</b> os esquece e Ctrl+Z não os desfaz; outros campos (compositor, gravadora, letra) não são editados aqui; sem <b>Gravar as tags nos arquivos</b>, só o nome muda.</p>
<h4>Faixas que faltam</h4>
<p>Com <b>Mostrar as faixas que faltam</b> (ligada por padrão), nos álbuns identificados no MusicBrainz a lista ganha linhas apagadas para as faixas da edição escolhida que nenhuma música da lista tem, como <code>05 · Título</code> (<code>2-05</code> em álbuns com mais de um disco), no lugar delas, entre as vizinhas. São só um aviso: não entram em contagens nem em renomeação. <b>Clique no total</b>, na barra de baixo, para salvar a lista num arquivo CSV (álbum, disco, faixa e título). Não há consulta a mais: a lista de faixas é a que já foi usada para identificar o álbum.</p>
<p>A lista é a da <b>edição escolhida</b>: uma edição com faixas bônus mostra as bônus que você não tem; outra edição do mesmo álbum pode não ter. Na revisão dá para escolher a edição que corresponde à sua. Uma música que não casou com nenhuma faixa da edição faz a faixa dela aparecer como faltando.</p>
<h4>Limitações</h4>
<ul>
  <li>Sem a busca no MusicBrainz, o nome depende só das tags: tags erradas geram nomes errados.</li>
  <li>Lançamentos regionais, independentes, piratas ou muito recentes podem não estar no MusicBrainz; aí valem as tags, a não ser que o Discogs (com o seu token) os tenha.</li>
  <li>Pelo som, gravações muito parecidas (uma remasterização, uma regravação do próprio artista) podem ser confundidas. Quando o álbum fica em dúvida, ele vai para a revisão.</li>
  <li>Músicas em Opus, WMA e outros formatos não listados acima não são ouvidas.</li>
  <li>No MP3 e no M4A, desfazer a gravação das tags não traz de volta os campos raros que não são texto nem as tags ID3v1 e APE.</li>
  <li>No MP3, vários valores de um campo (gêneros, compositores…) ficam num só (<code>Rock; Pop</code>), porque o formato usado para que o Windows leia as tags (ID3v2.3) só guarda um valor por campo.</li>
</ul>
<p class="tip">Sem <b>Gravar as tags nos arquivos</b>, o Renome só lê as tags; o conteúdo das músicas não é alterado. Ao MusicBrainz vão só o artista e o nome do álbum.</p>`,
  },
  {
    id: "r-book",
    title: "Livro (Open Library, Google Books)",
    sub: true,
    html: `
<p>Dá a cada livro o nome que vem do <b>Open Library</b> (openlibrary.org), um catálogo aberto de livros mantido pelo Internet Archive. Quando o Open Library não conhece o ISBN, ele é procurado na <b>BrasilAPI</b> (brasilapi.com.br), que reúne os registros das editoras brasileiras na CBL. Nenhum dos dois precisa de chave. Com uma chave gratuita do <b>Google Books</b>, posta em <b>Opções → Google Books</b>, os livros que o Open Library não resolve são buscados lá também (veja abaixo).</p>
${ex("titulo_do_livro_autor.pdf", "Nome do Autor - Título do Livro (1937).pdf")}
<ol>
  <li>Adicione a regra e clique em <b>Buscar no Open Library</b>. Para cada livro (EPUB, MOBI, AZW3, PDF, FB2 e DjVu), o programa lê os dados gravados no próprio arquivo: título, autor, ISBN, editora e série. O que faltar vem do nome do arquivo.</li>
  <li>Com o <b>ISBN</b>, o livro é achado direto, na edição exata (<b>✓</b>), no Open Library ou na BrasilAPI. Sem ele, o programa busca pelo título e pelo autor: se batem sem dúvida, o livro é escolhido sozinho; senão (<b>?</b>), abre a revisão, com capa, autores, título original e número de edições, para você escolher (clique, ou aperte 1–9).</li>
  <li>A revisão mostra a <b>capa do arquivo</b> no canto (a capa do EPUB, ou a primeira página do PDF) e compara com a capa de cada candidato: os de capa com o mesmo desenho ganham o selo <b>mesma capa</b>. Uma edição com outra capa (outra arte, outra editora) não ganha o selo, mesmo sendo o livro certo.</li>
  <li>Se nenhum servir, corrija o título ou o autor na janela e busque de novo. Dá para buscar só pelo autor, com o título vazio, e ver os livros dele. Ou marque <b>Nenhum destes</b> (<b>✕</b>: o arquivo fica como está).</li>
</ol>
<h4>Google Books</h4>
<p>O Google Books é opcional e precisa de uma chave gratuita: crie um projeto no Google Cloud, ative a <b>Books API</b> e crie uma chave de API. A ordem importa: ative a Books API primeiro (em <b>APIs e serviços → Biblioteca</b>, busque "Books API" e clique em <b>Ativar</b>), porque o campo <b>Restrições da API</b> da chave só lista as APIs já ativadas no projeto. Depois, em <b>Credenciais → Criar credenciais → Chave de API</b>, escolha a Books API nas restrições e deixe <b>Restrições do aplicativo</b> em <b>Nenhum</b> (as outras opções são para sites, endereços IP e apps de celular). Ela não pede conta de serviço nem cartão. Com ela:</p>
<ul>
  <li>um ISBN que o Open Library não conhece é procurado primeiro no Google Books, depois na BrasilAPI; a edição achada vem com editora, ano, páginas, idioma, capa e sinopse;</li>
  <li>um livro sem ISBN que o Open Library não escolhe sozinho é buscado também pelo título e pelo sobrenome do autor, primeiro em edições no idioma dos títulos. Quando o Google acha o mesmo livro que o Open Library (título e autor batendo), ele só completa o que falta: editora, páginas, ISBN, capa e sinopse; o resto vem do Open Library. Os outros livros que ele acha entram na revisão depois dos do Open Library, marcados <b>Google Books</b>. Se o Open Library não achar nada, um livro do Google que bate sem dúvida é escolhido sozinho;</li>
  <li>a capa salva vem do Open Library; só quando ele não tem, do Google Books, no maior tamanho que ele dá (cerca de 800 pontos de largura). A sinopse do Google vai para o <code>metadata.opf</code> quando o Open Library não tem uma.</li>
</ul>
<h4>Audiolivros</h4>
<p>Com <b>Audiolivros também</b> marcado (o padrão), a regra cuida também de arquivos de áudio (MP3, M4B, M4A, FLAC, OGG, Opus…), no formato que o Audiobookshelf, o Jellyfin e o Plex leem: <code>Autor/Título/</code>.</p>
<ul>
  <li><b>Que arquivos são um livro</b>: os de uma pasta com o mesmo álbum nas tags (ou sem álbum) são um livro só; pastas de disco (<code>CD1</code>, <code>Disco 2</code>) contam como a pasta do livro. Um <code>.m4b</code> sem álbum é um livro sozinho, como costuma ser.</li>
  <li><b>De onde vêm os dados</b>: título do álbum, autor do artista do álbum (ou do artista), ano da data, narrador do compositor (onde os programas de audiolivro o guardam) e série do "movimento" (<code>MVNM</code>/<code>©mvn</code>, que o Mp3tag usa para audiolivros). Sem tags, do nome da pasta: <code>Autor - Título (Ano)</code>, com o narrador entre chaves (<code>{Nome}</code>) ou depois de "narrado por"; palavras como <code>(Unabridged)</code>, <code>[64kbps]</code> e <code>audiolivro</code> são ignoradas.</li>
  <li>Cada livro é buscado <b>uma vez só</b> no Open Library e no Google Books, e a escolha vale para todos os arquivos dele.</li>
  <li><b>Partes</b>: com vários arquivos, cada um ganha o número da sua parte no fim do nome (<code>Autor - Título - 03.mp3</code>), na ordem do disco, da faixa e do nome. Para pô-lo em outro lugar, use <code>{parte}</code> no modelo (<code>{parte} - {título}</code>). <code>{narrador}</code> dá o narrador (<code>{título} &lt;{{narrador}}&gt;</code>, no estilo do Audiobookshelf).</li>
  <li>Com <b>Organizar em pastas de autor e livro</b>, o livro vai para <code>Autor/Título</code> e sai da pasta antiga e das pastas de disco; a capa, o <code>.cue</code> e o que mais estiver na pasta do livro vão junto. A capa e o <code>metadata.opf</code> pedidos são gravados uma vez, na pasta do livro.</li>
  <li><b>Gravar os dados e a capa dentro dos audiolivros</b> (em Dentro do arquivo, desligado por padrão): depois de renomear, cada arquivo MP3, M4B, M4A, FLAC, OGG ou Opus recebe o livro como álbum, o título com a parte como título da faixa (<code>Título - 03</code>), o autor como artista e artista do álbum, o narrador como compositor, a parte como faixa (3 de 12), o ano, a editora, o idioma, a série e o número dela (no "movimento", onde o Audiobookshelf os lê), a sinopse como comentário, o gênero <code>Audiobook</code> e a capa do catálogo, reduzida a 1200 pixels (sem capa no catálogo, a da pasta do livro). O que o livro não diz fica como estava. O áudio não é regravado, e <b>desfazer</b> devolve as tags e as capas como eram. Com <b>Apagar as outras tags</b>, saem também comentários, endereços de sites e capas antigas.</li>
  <li><b>Limitações</b>: sem a opção acima, nada é gravado dentro dos arquivos de áudio; com ela, WAV, AAC solto e WMA ficam de fora e a capa vai em cada arquivo (100 a 300 KB a mais em cada um); o número na série só é gravado quando é inteiro; os capítulos de dentro de um <code>.m4b</code> não são lidos; um livro dividido em pastas que não são de disco (<code>Parte 1</code>, <code>Parte 2</code>) vira um livro por pasta; e a série só vem das tags quando está no campo de movimento.</li>
</ul>
<h4>De onde vêm os dados</h4>
<ul>
  <li><b>EPUB</b>: título, autores, ISBN, editora, idioma e série (dos dados do EPUB 2 ou 3). Sem ISBN nos dados, o programa o procura no texto das primeiras e das últimas páginas, onde fica a ficha catalográfica.</li>
  <li><b>MOBI e AZW3</b> (Kindle): título, autor, ISBN, editora e data, do cabeçalho do arquivo.</li>
  <li><b>PDF</b>: título e autor dos dados do documento, e o ISBN procurado no texto das primeiras e das últimas páginas. Títulos que os programas põem sozinhos (<code>Microsoft Word - final.docx</code>, <code>Sem título</code>) são ignorados.</li>
  <li><b>FB2</b>: título, autores, série, editora, ano e ISBN.</li>
  <li><b>DjVu</b>: só o nome do arquivo.</li>
  <li><b>Nome do arquivo</b>: entende <code>Autor - Título</code> e <code>Título - Autor</code> (a busca descobre qual é qual), <code>Título by Autor</code>, o ano entre parênteses (<code>(1899)</code>, <code>(2015, Editora)</code>), o número na série (<code>Autor - 03 - …</code>) e o ISBN. Marcas como <code>z-lib.org</code>, <code>libgen</code>, <code>epub</code> e <code>retail</code> são ignoradas, e <code>_</code> vira espaço.</li>
</ul>
<ul>
  <li><b>Modelo</b>: <code>{autor}</code> (o primeiro), <code>{autores}</code> (todos, separados por &amp;), <code>{autor invertido}</code> (pelo sobrenome: <i>Sobrenome, Nome</i>), <code>{inicial}</code> (a primeira letra do sobrenome), <code>{título}</code>, <code>{título original}</code>, <code>{ano}</code> (da primeira publicação da obra), <code>{ano da edição}</code>, <code>{editora}</code>, <code>{isbn}</code>, <code>{série}</code>, <code>{volume}</code> (o número na série, com dois dígitos: <code>03</code>, para os livros ficarem em ordem) e <code>{id}</code> (do Open Library). O padrão é <code>{autor} - {título} ({ano})</code>. Valores que faltam não deixam sobras: sem série, <code>{série} {volume} - {título}</code> vira só o título.</li>
  <li><b>Mais variáveis</b>: <code>{idioma}</code> (<code>pt</code>, <code>en</code>) e <code>{páginas}</code> (do Open Library: as da edição achada pelo ISBN, senão o número mais comum entre as edições). Limitação: o tradutor não está disponível, porque o Open Library não informa.</li>
  <li><b>O que já está ao lado</b>: um <code>.opf</code> com o mesmo nome do livro, ou o <code>metadata.opf</code> de uma pasta que só tem esse livro (como os que o Renome e os gerenciadores de biblioteca gravam), vale mais que os dados de dentro do arquivo: título, autores, ISBN, ano, editora, idioma e série vêm dele.</li>
  <li><b>Trechos opcionais</b>: um trecho entre <code>&lt; &gt;</code> só aparece quando todas as variáveis dentro dele têm valor (os sinais <code>&lt; &gt;</code> não vão para o nome). <code>{autor} - &lt;{série} {volume} - &gt;{título}</code> dá <code>Autor - Série 03 - Título</code> para livros de uma série e <code>Autor - Título</code> para os outros. Vale também no modelo das pastas.</li>
  <li><b>Reserva</b>: <code>{a|b}</code> põe a primeira das variáveis que tiver valor. <code>{título|ano}</code> dá o título, ou o ano quando não há título. Pode ter mais de duas (<code>{a|b|c}</code>) e funciona dentro de um trecho opcional.</li>
  <li><b>Algarismos</b>: <code>{variável:N}</code> escreve os números com N algarismos. <code>{a:3}</code> dá <code>005</code> em vez de <code>05</code>, e <code>{a:1}</code> dá <code>5</code>, sem zeros na frente. Casas decimais (<code>12.1</code>) e o disco antes da faixa (<code>1-05</code>) ficam como estão; texto sem número não muda.</li>
  <li><b>Trocar título e autor</b>: o botão ⇄ na revisão inverte os dois campos, para nomes lidos ao contrário.</li>
  <li>O <b>título</b> é o da edição no idioma escolhido nas Opções (<b>Idioma dos títulos</b>). Quando o arquivo traz outro título, de outra tradução, fica o do arquivo. O título original aparece na revisão e em <code>{título original}</code>.</li>
  <li>O mesmo livro em vários formatos (<code>.epub</code>, <code>.pdf</code>, <code>.mobi</code>) com os mesmos dados faz uma busca só e recebe a mesma escolha.</li>
</ul>
<h4>Pastas, capa e dados</h4>
<ul>
  <li><b>Organizar em pastas de autor e livro</b>: cada livro vai para <code>{autor}/{título}</code> (o modelo das pastas pode ser trocado; cada <code>/</code> é um nível), como o Audiobookshelf espera. Em bibliotecas grandes, <code>{inicial}/{autor invertido}/{título}</code> dá <code>S/Sobrenome, Nome/Título do Livro</code>. Um ponto no fim do nome de uma pasta (<i>Sobrenome, C. S.</i>) sai, porque o Windows não aceita pastas terminadas em ponto. Pastas que já têm o nome do autor ou do livro são aproveitadas, sem ganhar pastas novas dentro. Uma pasta que só tem um livro (em um ou mais formatos) conta como a pasta dele, qualquer que seja o nome: as pastas novas ficam ao lado dela, não dentro. Pastas que ficarem vazias são apagadas; desfazer devolve tudo ao lugar.</li>
  <li><b>Salvar a capa</b>: grava a capa do Open Library (ou, se ele não tiver, a do Google Books) como <code>cover.jpg</code> na pasta do livro; sem a opção de pastas, com o nome do arquivo do livro (<code>….jpg</code>).</li>
  <li><b>Salvar os dados do livro</b>: grava <code>metadata.opf</code> (ou <code>….opf</code>, sem a opção de pastas), no formato OPF, com título, autores, sinopse, assuntos, editora, ano, idioma, ISBN e série. O Audiobookshelf e os gerenciadores de e-books leem esse arquivo.</li>
  <li>Livros que já têm o nome certo também recebem a capa e os dados (eles contam no botão <b>Renomear</b>). Arquivos que já existem não são substituídos, e desfazer apaga o que foi criado. Sem a opção abaixo, o arquivo do livro nunca é alterado.</li>
  <li><b>Gravar os dados dentro do livro</b>, em <b>EPUB</b>, <b>AZW3</b>, <b>MOBI</b> e <b>FB2</b>: no EPUB, título, autores, ano, editora, idioma, ISBN e série vão para os dados de dentro do próprio EPUB (o arquivo OPF que vem nele), que os leitores de e-book e os gerenciadores mostram. Só os dados que mudam são trocados; o resto fica como estava: sinopse, assuntos, ilustradores, tradutores, a capa e o identificador próprio do livro (que leitores como o Kobo usam para reconhecê-lo). Um ISBN novo entra ao lado desse identificador, sem tomar o lugar dele. A série é gravada nos dois jeitos mais lidos (o antigo e o do EPUB 3, nos EPUB 3). O texto, as imagens e o resto do livro são copiados como estão. Livros que já têm o nome certo também recebem os dados, e os que já têm os mesmos dados são pulados.</li>
  <li>No <b>AZW3</b> e no <b>MOBI</b>, os mesmos dados vão para o cabeçalho do livro (os registros EXTH e o nome do livro), que o Kindle e os gerenciadores leem; num livro com as duas versões juntas (MOBI e KF8), nas duas. O texto e as imagens não mudam. A série não tem lugar nesses formatos. No <b>FB2</b>, autores, título, data, idioma e série vão para <code>title-info</code>, e editora, ano e ISBN para <code>publish-info</code>, na ordem que o formato pede; a sinopse, os gêneros, a capa e o resto ficam, e o arquivo continua na codificação em que estava (como Windows-1251). Nesses três formatos o livro é escrito de novo inteiro (é pequeno) e o original fica guardado no Histórico até o desfazer. Livros com DRM nunca são mexidos.</li>
  <li><b>Atualizar EPUB 2 para EPUB 3</b>: o EPUB antigo ganha a página de navegação do EPUB 3, feita do índice (NCX) que ele já tem, a data de modificação e a capa marcada como o EPUB 3 pede; o índice antigo continua, para leitores antigos. Texto, estilos, fontes e imagens não mudam. Um EPUB que já é 3 fica como está.</li>
  <li><b>Reduzir imagens grandes do EPUB</b>: imagens JPEG e PNG com mais de 1600 pixels no lado maior ficam com 1600, e JPEGs com mais de 300 KB são comprimidos de novo (qualidade 85); cada imagem só é trocada se ficar pelo menos 10% menor. Os nomes das imagens não mudam, então o livro continua apontando para elas. Bom para mandar ao Kindle por e-mail (que limita o tamanho) ou para leitores com pouco espaço.</li>
  <li><b>Limitações</b> dessas três opções: uma imagem reduzida perde detalhe (mapas e ilustrações finas podem ficar menos legíveis); um GIF, um SVG ou uma imagem num formato raro não são mexidos; o EPUB 3 feito assim não é verificado por um validador oficial; o original de um livro reescrito fica guardado no Histórico (ocupa o mesmo espaço até ser apagado com a entrada); com mais de 1 GB, o livro fica como está.</li>
  <li>A gravação é feita numa cópia, que só toma o lugar do livro no fim; se o programa for fechado no meio, o que já foi gravado vai para o <b>Histórico</b>. Desfazer devolve os dados antigos exatamente como eram. Como o conteúdo muda, um torrent não reconhece mais esses arquivos.</li>
</ul>
<h4>Editar os dados à mão</h4>
<p>Para o que nenhum catálogo acha ou acha errado (edições independentes, apostilas, traduções de fã), selecione os livros na lista e clique em <b>Editar os dados</b>, na regra. Na janela, digite título, autores (separados por <code>;</code>), ano, editora, idioma (<code>pt</code>, <code>en</code>…), série, número na série e ISBN. A janela já vem com o que o catálogo achou ou, sem busca, com o que o livro diz de si (dados de dentro do arquivo e nome). O que você digitar vale no lugar disso: o nome novo é feito com isso; com <b>Gravar os dados dentro do EPUB</b>, vai para dentro do EPUB e, com <b>Salvar os dados do livro</b>, para o <code>metadata.opf</code>. Com vários selecionados, só os campos que você mudar valem para todos; um campo com valores diferentes aparece vazio e fica como cada um tem. Mudar o título ou os autores deixa de usar o livro do catálogo: a capa e a sinopse dele não são salvas. Limitações: os dados digitados valem enquanto o programa estiver aberto e os arquivos na lista (como as buscas); <b>Limpar</b> os esquece e Ctrl+Z não os desfaz; há um ano só (o da edição e o original viram o mesmo); outros campos (sinopse, tradutor, assuntos) não são editados aqui; em PDF, MOBI e outros formatos, só o nome e o <code>metadata.opf</code> mudam.</p>
<h4>Volumes que faltam</h4>
<p>Com <b>Mostrar os volumes que faltam da série</b> (ligada por padrão), depois da busca, nos livros de uma série a lista ganha linhas apagadas para os volumes que faltam <b>entre os seus</b>, do 1 até o maior número que você tem, como <code>3</code>, no lugar deles. São só um aviso: não entram em contagens nem em renomeação. <b>Clique no total</b>, na barra de baixo, para salvar a lista num arquivo CSV (série e volume).</p>
<p>Nenhum catálogo tem uma lista confiável dos livros de cada série, por isso o programa só vê os buracos entre os seus arquivos: o que vem depois do seu último volume não aparece. A série vem dos dados do livro (EPUB, FB2); o número, deles ou do nome do arquivo (<code>Autor - 03 - Título</code>). Livros sem série nos dados não entram. Volumes como <code>2.5</code> (contos entre dois livros) não preenchem nem abrem buracos.</p>
<h4>Converter para outro formato</h4>
<p>Em <b>Converter para</b>, escolha <b>EPUB</b>, <b>AZW3</b> (para Kindle), <b>FB2</b>, <b>PDF</b>, <b>KEPUB</b> (Kobo), <b>TXT</b> (texto simples), <b>Markdown</b>, <b>DOCX</b> (Word) ou <b>ODT</b> (LibreOffice). Depois de renomear, cada livro em outro formato é convertido: EPUB, MOBI, AZW, AZW3, PRC, PDF, FB2 e FBZ, e também documentos do Word (DOCX), do LibreOffice (ODT), textos (TXT) e páginas (HTML, HTMLZ), que com a opção escolhida entram na regra. A lista já mostra o nome com a extensão nova. O original fica ao lado com a extensão dele (<code>Nome.docx</code>) ou vai para a Lixeira, conforme <b>O arquivo original</b>; desfazer devolve o original quando ele ficou ao lado. Os dados achados no catálogo ou digitados vão para dentro do livro novo. Um livro que já está no formato escolhido fica como está. Por isso um TXT não é convertido para TXT, nem um DOCX para DOCX.</p>
<p>O que vai junto: os títulos viram capítulos e o sumário (o do próprio livro, quando ele tem um); itálico, negrito, sublinhado, versalete e sobrescrito; listas, tabelas, citações, poemas e epígrafes; notas de rodapé, com link da chamada para a nota e de volta; imagens e capa; parágrafos centralizados e à direita. Fontes, tamanhos de letra em pontos e margens fixas ficam de fora, para o leitor ajustar. De um EPUB para outro formato, o estilo do próprio livro vai junto.</p>
<p><b>De PDF</b>: um PDF só guarda onde cada letra fica na página, então o texto é reconstruído. As letras viram palavras e linhas, as linhas viram blocos, e as colunas são postas em ordem de leitura. Cabeçalhos, rodapés e números de página repetidos saem. Os parágrafos são refeitos pelo recuo, pela linha curta no fim e pelo espaço entre eles; a palavra partida com hífen no fim da linha é juntada; o parágrafo cortado por uma página continua. Os títulos vêm do tamanho da letra e dos marcadores do PDF, que também dividem os capítulos. Um PDF escaneado, sem texto, vira um livro de páginas fixas, cada página uma imagem. Uma página cujo texto as fontes não deixam ler (símbolos no lugar das letras) entra como imagem.</p>
<p><b>Para PDF</b>: o livro é diagramado em páginas A5, ou do tamanho da tela do leitor escolhido (texto justificado, cada capítulo numa página nova) e impresso pelo próprio navegador do sistema, numa janela que não aparece; o PDF recebe título, autores e idioma.</p>
<p><b>Para o leitor (opcional)</b>: deixe em <b>Qualquer um</b> para só padronizar os livros num formato. Escolhendo o seu aparelho (os mais usados no topo, depois todos por marca), os formatos que ele não abre de fábrica ficam marcados no menu, com um aviso de qual usar; eles continuam podendo ser escolhidos. <b>Uso outro programa de leitura nele</b> (KOReader num Kindle ou Kobo desbloqueado, ou um aplicativo) tira o aviso. Com PDF, as páginas saem do tamanho da tela dele.</p>
<h4>DRM</h4>
<p><b>O Renome nunca converte livros protegidos por DRM, e nunca tenta abrir ou contornar essa proteção</b>: a lei proíbe (no Brasil, a Lei 9.610/98, art. 107; nos Estados Unidos, a DMCA). Um livro com DRM ganha a marca <b>DRM</b> na lista e não é convertido; o nome ainda pode mudar. São reconhecidos: EPUB com o conteúdo cifrado (Adobe, Apple, Readium LCP e outros), livros do Kindle com criptografia (MOBI, AZW, AZW3) e KFX, e PDF com cadeado, mesmo o que abre sem senha mas limita o que se pode fazer com ele. Fontes embaralhadas de um EPUB não são DRM: o livro é convertido, sem elas. Converter um livro sem DRM para ler no seu próprio aparelho é uso pessoal; o que você faz com os arquivos é responsabilidade sua.</p>
<h4>Limitações</h4>
<ul>
  <li><b>PDF</b>: muitos PDFs têm os dados do documento vazios ou errados (o nome do arquivo do Word, o nome do computador de quem o fez). Um PDF <b>escaneado</b> é só uma sequência de imagens, sem texto onde procurar o ISBN. Nesses casos resta o nome do arquivo: um nome claro, como <code>Autor - Título</code>, ajuda muito; um nome confuso leva à revisão. Vale acertar o nome desses arquivos com as outras regras, postas acima desta na lista: a busca lê o nome como ele sai delas.</li>
  <li><b>Sem ISBN</b>, o livro é achado pelo título e pelo autor, mas não se sabe qual é a edição: o nome usa a editora e o ISBN do próprio arquivo, quando ele os tem, e <code>{ano da edição}</code> fica vazio.</li>
  <li>O <b>Open Library</b> é mantido por voluntários. Livros brasileiros recentes ou de editoras pequenas podem não estar lá, ou estar sem capa, sem ano ou repetidos, com dados um pouco diferentes em cada cópia. Muitas traduções faltam: quando o título não é achado, a revisão mostra os outros livros do autor, onde a obra pode estar com o título original, ou nem estar. Nesse caso, marque <b>Nenhum destes</b> e renomeie à mão.</li>
  <li>A <b>BrasilAPI</b> só ajuda livros com ISBN, quase sempre de editoras brasileiras. Ela costuma vir sem capa e sem ano. O ano da primeira publicação e a capa vêm do Open Library quando ele tem a obra; se não tiver, <code>{ano}</code> fica vazio e não há capa. Entre os autores podem vir o tradutor ou o ilustrador: quando o arquivo diz quem é o autor, só ele fica.</li>
  <li>O <b>Google Books</b> precisa da sua chave e aceita cerca de 1.000 consultas por dia; cada livro gasta de uma a quatro. Acabada a cota, o programa segue só com o Open Library e a BrasilAPI até o dia seguinte. As respostas dele ficam guardadas só enquanto o programa está aberto: os termos do Google não deixam guardá-las no disco. Ele não informa a série nem o ano da primeira publicação, e às vezes junta edições diferentes num registro só, com dados misturados; as capas podem faltar ou ser pequenas. Um livro achado só nele, pelo título, fica sem <code>{ano}</code>, e a editora e o ISBN dele não são usados, porque não se sabe se o arquivo é aquela edição.</li>
  <li>Às vezes o <b>ISBN gravado no arquivo é de outro livro</b> (o de uma propaganda no fim, ou o da caixa de uma coleção), ou o catálogo tem um erro. Quando o título e o autor achados não batem com os do arquivo, o livro não é escolhido sozinho: vai para a revisão.</li>
  <li><code>{ano}</code> é o da primeira publicação da obra: um livro lançado em 1937 fica com 1937, mesmo numa edição de 2019. Quando o catálogo dá um ano posterior ao da edição gravada no arquivo, o que é erro dele, <code>{ano}</code> fica vazio. O ano da sua edição (<code>{ano da edição}</code>) só é conhecido quando o livro é achado pelo ISBN.</li>
  <li>A <b>série</b> e o <b>volume</b> vêm só dos dados do arquivo (do EPUB ou do FB2) ou do número no nome; o Open Library quase nunca os informa.</li>
  <li>Quadrinhos (CBZ, CBR) e revistas não são tratados por esta regra.</li>
  <li>Os dados só são <b>gravados dentro de EPUB</b>. MOBI, AZW3, PDF e FB2 ficam como estão (o <code>metadata.opf</code> ao lado serve para eles). Um EPUB danificado não é alterado e aparece na lista de erros. Um EPUB com DRM também é pulado, porque o leitor poderia recusar o livro alterado.</li>
  <li><b>Conversão de PDF</b>: o texto é refeito pela posição das letras, então colunas, tabelas, fórmulas, legendas e textos em volta de imagens podem sair na ordem errada ou misturados. Tabelas viram linhas de texto. Uma nota de rodapé só é reconhecida quando a chamada está elevada no texto e a nota fica no pé da mesma página; notas no fim do livro ficam como texto comum. Uma palavra com hífen de verdade partida no fim da linha (<code>bem-</code> / <code>vindo</code>) perde o hífen quando o livro não tem essa palavra inteira em outro lugar. Texto vertical ou da direita para a esquerda não é tratado. Não há reconhecimento de texto (OCR): um PDF escaneado vira páginas fixas, que não se ajustam à tela.</li>
  <li><b>Para AZW3</b>: o arquivo segue o formato KF8 e é conferido lendo-o de volta; foi testado num Kindle Paperwhite (livros de texto e quadrinhos), mas não em todos os modelos de Kindle. Kindles novos também aceitam EPUB pelo envio da Amazon.</li>
  <li><b>De livros do Kindle</b>: fontes embutidas em AZW3 ficam de fora. Livros com a compressão de dicionário (HUFF/CDIC) são lidos, mas esse caminho foi pouco testado.</li>
  <li><b>Para FB2</b>: o formato não guarda estilos, então cores, alinhamentos e tamanhos se perdem; ficam itálico, negrito, títulos, notas, poemas, citações, tabelas simples e imagens (menos SVG).</li>
  <li><b>De DOCX e ODT</b>: caixas de texto vão para depois do parágrafo; comentários e o texto apagado com alterações controladas ficam de fora; equações e desenhos vetoriais (WMF, EMF) não aparecem.</li>
  <li><b>De TXT</b>: os capítulos são reconhecidos pelos nomes comuns (<code>Capítulo 1</code>, <code>Parte I</code>, <code>Prólogo</code>…), e o itálico só quando marcado como <code>_assim_</code>.</li>
  <li><b>Para PDF</b>: só no Linux, por enquanto. A hifenização depende dos dicionários do sistema; sem eles, o texto justificado pode ter espaços largos. As páginas são A5 (ou do tamanho da tela do leitor), sem número de página. O tamanho da tela em milímetros é calculado pela resolução e pela densidade típica do modelo; em telas de 10,3″ que dividem a resolução com as de 7,8″, a letra fica um pouco maior. Leva alguns segundos por livro.</li>
  <li><b>Para TXT</b>: só o texto fica, em UTF-8: os títulos e os parágrafos (separados por uma linha vazia), as listas (com <code>•</code> ou o número), as citações recuadas e as quebras de cena (<code>* * *</code>). Imagens, capa, negrito, itálico, sublinhado e cores se perdem; as tabelas viram linhas com <code>|</code> entre as células; o endereço de um link da web fica entre parênteses depois das palavras dele; as notas de rodapé viram <code>[1]</code>, <code>[2]</code>… no texto e vão para o fim do arquivo.</li>
  <li><b>Para DOCX</b>: vão os títulos (com os estilos de título do Word, que montam o painel de navegação e o sumário), parágrafos, negrito, itálico, sublinhado, listas numeradas e com marcadores, citações, tabelas, imagens (ajustadas à página), links, notas de rodapé de verdade, a capa e os dados do livro. O documento sai em <b>A4</b>, com letra Times New Roman 12 e tamanhos padrão: fontes, tamanhos de letra, margens, cores e espaçamentos do livro de origem não vão, para você ajustar no Word. Cada capítulo (título de nível 1) começa numa página nova. Livros de layout complexo (páginas fixas, quadrinhos, colunas) saem com menos fidelidade, e imagens SVG ficam de fora. Foi conferido abrindo os arquivos no LibreOffice e lendo-os de volta, mas não em todas as versões do Word.</li>
  <li><b>Para ODT</b>: o mesmo que no DOCX, no formato do LibreOffice (e de quase todo editor de texto): títulos de verdade (painel de navegação e sumário), parágrafos, negrito, itálico, sublinhado, listas, citações, tabelas, imagens ajustadas à página, links, notas de rodapé, a capa e os dados do livro. Sai em <b>A4</b>, com letra padrão: fontes, tamanhos, margens e cores do livro de origem não vão. Foi conferido abrindo os arquivos no LibreOffice e lendo-os de volta.</li>
  <li><b>Para Markdown</b>: texto puro em UTF-8 com títulos (<code>#</code>), negrito, itálico, listas, citações, tabelas, links e notas de rodapé (<code>[^1]</code>). As imagens (e a capa, que é a primeira) vão para uma pasta ao lado, <code>Nome.assets</code>, e o texto aponta para elas; desfazer leva a pasta embora. Cores, fontes, tamanhos, alinhamento e a capa como página se perdem; sublinhado, sobrescrito e subscrito saem como etiquetas HTML, que a maioria dos leitores de Markdown aceita.</li>
  <li><b>Para KEPUB</b>: é o EPUB que o leitor da Kobo prefere (arquivo <code>.kepub.epub</code>). O texto é dividido em frases marcadas para o leitor contar o tempo de leitura, mostrar o progresso do capítulo e marcar palavras; o texto não muda. Em outros leitores abre como um EPUB comum. Páginas fixas (quadrinhos, livros escaneados) não têm texto e ficam como estão. O original (<code>Nome.epub</code>) fica ao lado ou vai para a Lixeira. Foi testado abrindo o arquivo de volta como EPUB; a leitura numa Kobo de verdade não foi testada.</li>
  <li><b>DOC</b> (o formato antigo do Word) não é oferecido: é um formato binário fechado, difícil de escrever sem corromper o arquivo, e o Word abre DOCX. Para ter um DOC, abra o DOCX e salve como DOC.</li>
  <li>DjVu e KFX não são convertidos.</li>
</ul>
<p class="tip">Ao Open Library e ao Google Books vão só o título, o autor e o ISBN procurados, e à BrasilAPI só o ISBN, nunca o nome completo do arquivo, as pastas ou o conteúdo do livro.</p>`,
  },
  {
    id: "r-comic",
    title: "Quadrinho",
    sub: true,
    html: `
<p>Dá a cada quadrinho um nome com a série e o número. Funciona de dois jeitos: <b>sem internet</b>, com o que o próprio arquivo diz, e, se você quiser, <b>buscando a série num catálogo</b> para completar nome, ano, editora e título de cada edição.</p>
${ex("Nome_da_Serie_012_(2019)_(Digital)_(grupo).cbz", "Nome da Série #012 (2019).cbz")}
<div class="notice">
<p><b>Antes de usar: o nome dos arquivos importa</b></p>
<p>Sem internet, esta regra só sabe o que cada arquivo diz de si: o <code>ComicInfo.xml</code>, quando existe, e o nome. Ela entende os jeitos mais comuns de escrever série, volume e número, mas não adivinha o que o nome não diz. Uma abreviação (<code>NmSr 12</code>) ou uma história numerada sem o nome da série (<code>07 - Nome da História</code>) não têm como virar <code>Nome da Série #007</code>.</p>
<p>Para um bom resultado, cada arquivo precisa ter pelo menos:</p>
<ul>
  <li>o <b>nome da série</b> por extenso, escrito sempre do mesmo jeito;</li>
  <li>o <b>número</b> da edição (<code>#12</code>, <code>012</code>) e, se a série teve mais de uma fase, o <b>volume</b> (<code>Vol. 2</code>);</li>
  <li>o título ou o ano, se quiser mantê-los, depois de " - " ou entre parênteses.</li>
</ul>
<p>Nomes assim funcionam bem: <code>Nome da Série #012</code>, <code>Nome da Série Vol. 2 #005</code>, <code>Nome da Série - Nome do Álbum (1990)</code>.</p>
<p>Se os seus arquivos estão longe disso, ponha acima desta regra, na lista, as regras que acertam o nome: <b>Substituir texto</b> para trocar abreviações pelo nome completo, <b>Reorganizar partes</b> ou <b>Expressão regular</b> para mudar a ordem, <b>Remover trecho</b> para tirar sobras. A regra <b>Quadrinho</b> e a busca leem o nome como ele sai dessas regras, e a coluna <b>Novo nome</b> mostra o resultado antes de renomear.</p>
<p>Dois atalhos: para uma pasta com uma série só, a opção <b>A série é o nome da pasta</b> dispensa outras regras; e, buscando no catálogo, o campo <b>Série a buscar</b> acha a série certa mesmo com um nome abreviado.</p>
</div>
<h4>Sem internet</h4>
<ul>
  <li>Em <b>CBZ, CBR, CB7 e CBT</b>, o programa lê o <code>ComicInfo.xml</code> de dentro do arquivo, quando existe: série, número, volume, título, ano, editora, roteiro e desenho. É o dado mais confiável, com uma exceção: se a série do <code>ComicInfo.xml</code> for outra que a do nome do arquivo (o original em inglês de uma edição traduzida, por exemplo), valem a série e o título do nome, que é como você chamou o arquivo.</li>
  <li>Sem ele (e sempre em <b>PDF, EPUB e livros do Kindle</b>), usa o nome do arquivo. Entende número de edição (<code>Série 012</code>, <code>#12</code>, <code>nº 12</code>, <code>Edição 12</code>, <code>#12.1</code>), volume ou tomo (<code>v02</code>, <code>Vol. 3</code>, <code>Vol. III</code>, <code>(Vol.03)</code>, <code>Tomo 5</code>, <code>T05</code>, <code>Livro 3</code>), capítulo de mangá (<code>Cap. 21</code>, <code>Ch. 21</code>, <code>c045</code>), o ano entre parênteses e o total (<code>(de 6)</code>, <code>#2 de 6</code>). O que vem entre o volume e o número é da série (<code>Série Vol. 2 Anual #01</code> é o anual, não a edição 1). Um número seguido de palavra faz parte do nome (<code>Nome com 714 Palavras</code>, <code>10 Anos</code>), e um número no começo, seguido de traço, é o da edição (<code>19 - Nome da História</code>). Marcas como <code>(Digital)</code>, <code>(c2c)</code> e nomes de grupos entre colchetes ou parênteses são ignorados.</li>
  <li>Um arquivo só com o número (<code>012.cbz</code>) pega a série da pasta onde está; uma pasta <code>Nome da Série (2012)</code> também dá o ano da série, e uma pasta <code>Vol. 3</code>, o volume.</li>
  <li>Um nome sem espaços, com as palavras grudadas (<code>CapitaoAuroraEspecial012.cbz</code>), é separado onde uma maiúscula segue uma minúscula e onde um número segue uma palavra: <code>Capitao Aurora Especial 012</code>. Nomes como <code>McLane</code> e uma minúscula no começo (<code>iHeroi</code>) ficam juntos. Limitação: siglas grudadas (<code>XMenAnual</code>) podem ser separadas no lugar errado; corrija na janela de escolha ou com <b>Editar os dados</b>.</li>
  <li>Num nome que começa pelo número (<code>19 - Nome da História</code>), o número é o do começo: números no meio do título não contam.</li>
  <li><b>A série é o nome da pasta</b>: para uma pasta de uma série só, com arquivos que trazem o número e o título da história (<code>Nome da Série (Completo)/01 - Nome da História</code>). Cada arquivo fica com a série da pasta (sem o ano e o que está entre parênteses), e o que o nome trazia vira o título: <code>Nome da Série #001 - Nome da História</code>. Se o nome só repete a série, ou uma parte dela (<code>SÉRIE v01</code> numa pasta com o nome original e o traduzido), não há título. Fica desligada, porque numa pasta que não é de uma série (<code>Downloads</code>) o nome dela viraria a série de todos.</li>
  <li>Um volume único ou encadernado sem número fica com a série e o ano (<code>Nome do Álbum (2024)</code>), sem as marcas do nome original.</li>
  <li>Alguns programas gravam letras acentuadas como o código delas entre sublinhados (<code>M_244_nica</code> para <i>Mônica</i>); o programa as devolve.</li>
  <li>Arquivos em que não dá para achar nem a série ficam como estão.</li>
</ul>
<h4>Buscando num catálogo</h4>
<p>Em <b>Onde buscar</b>, escolha o catálogo:</p>
<ul>
  <li><b>Grand Comics Database</b> (comics.org): feito por voluntários, com edições de muitos países, inclusive brasileiras. Dá o nome da série como foi publicada, o ano, a editora e os números das edições. Funciona melhor com uma <b>conta gratuita</b> do comics.org, posta em <b>Opções → Grand Comics Database</b>. Sem conta, o GCD aceita só umas 30 consultas por hora, e pode deixar de aceitar; na primeira busca sem conta, o programa avisa.</li>
  <li><b>Metron</b> (metron.cloud): feito por voluntários, forte em quadrinhos americanos, com cada edição e o código de barras dela. Pede o <b>token</b> de uma conta gratuita do Metron, colado em <b>Opções → Metron</b>. Só nele dá para achar a edição pelo <b>código de barras</b> (veja abaixo).</li>
  <li><b>Comic Vine</b> (comicvine.gamespot.com): forte em quadrinhos americanos, com o título de cada edição. Pede uma chave gratuita, colada em <b>Opções</b>.</li>
  <li><b>MangaDex</b> (mangadex.org): mangás, sem conta nem chave. Dá o nome e o ano da série (no seu idioma, quando há, ou em inglês) e o autor; o volume e o capítulo ficam os do arquivo.</li>
  <li><b>AniList</b> (anilist.co): mangás, sem conta nem chave. Dá o nome, o ano, o autor e o número de volumes da série; o volume e o capítulo ficam os do arquivo.</li>
  <li><b>MangaUpdates</b> (mangaupdates.com): mangás, sem conta nem chave. Dá o nome, o ano, o autor, a editora original e o número de volumes da série; o volume e o capítulo ficam os do arquivo. Os dados vêm do MangaUpdates.</li>
</ul>
<p>No AniList e no MangaUpdates, quando o nome do arquivo é um dos nomes da série (uma tradução, por exemplo), a série fica com esse nome; senão, com o nome em inglês (AniList) ou o principal, muitas vezes em japonês romanizado.</p>
<ol>
  <li>Clique em <b>Buscar a série</b>. Os arquivos são agrupados pela série (ou use <b>Série a buscar</b> para todos de uma vez). Quando só uma série tem aquele nome e o ano dos arquivos (ou é a única achada) e edições suficientes para os números deles, ela é escolhida sozinha; sem o ano, o nome não basta (uma tradução de uma série nova pode ter o nome de uma antiga), e você escolhe; senão, você escolhe entre as publicações, que mostram país, idioma, ano de início e número de edições. Se o nome completo não achar nada (<i>Série: História</i>), a busca tenta só a série.</li>
  <li>Na janela de escolha dá para buscar de novo com outro nome e estreitar a lista com o <b>Ano</b> em que a série começou e a <b>Editora</b> (parte do nome basta; os catálogos de mangá não são buscados por editora). As séries com menos edições que o número dos arquivos vão para o fim. O GCD compara o nome letra por letra: maiúsculas e acentos não contam, mas a pontuação sim, por isso o programa busca o nome como foi digitado e também sem a pontuação (<i>Série: Nome</i> acha também <i>Série Nome</i>). Com o ano, o GCD é consultado pela palavra mais longa do nome, e aí a pontuação não atrapalha: <i>Série Nome</i> acha também <i>Série: Nome</i>. Na editora, vale o nome curto que o catálogo usa (<i>Titan</i> é achada com <i>Titan Comics</i>), e dá para pôr mais de uma, separadas por <code>;</code>. No GCD, a editora custa uma consulta a mais para cada editora diferente encontrada (até 12, as mais frequentes primeiro): junte o ano para serem poucas, principalmente sem conta.</li>
  <li><b>Editoras a ignorar</b> (na regra): séries dessas editoras nunca entram nas buscas, nem na automática nem na janela de escolha; só por link colado. Útil quando uma editora com séries de mesmo nome sempre aparece no lugar da certa. Separe com <code>;</code>; parte do nome basta, como no campo Editora. Limitação: o MangaDex e o AniList não dizem a editora, então nada é tirado deles.</li>
  <li>Cada arquivo é casado com a edição pelo número (ou pelo volume, num mangá numerado por volumes; um volume único, com a única edição da série). Os que não casam ficam com o nome da série e o número deles mesmos, na mesma pasta dos outros, e abrem a revisão, com a lista de edições da série, para escolher a edição exata. <b>Nenhuma destas</b> devolve o nome que o arquivo diz.</li>
  <li>A revisão mostra a <b>capa do arquivo</b> (a primeira página; num PDF, a primeira página desenhada) e compara com a capa de cada edição: as de capa igual sobem para o topo com o selo <b>mesma capa</b>, que vale também para a mesma arte em outra língua. Com até 60 edições com capa, a comparação é feita sozinha; com mais, aperte <b>Comparar capas</b> (as 300 primeiras; cada capa é baixada uma vez por sessão). Uma capa variante ou uma página de abertura antes da capa não batem.</li>
  <li>Na tela <b>Escolher a série</b>, a capa do arquivo aparece no canto e é comparada com a da mesma edição (ou volume) em cada uma das 9 primeiras séries: as que batem sobem com o selo <b>mesma capa</b>, depois que todas forem comparadas. Assim dá para separar a publicação certa de outra com o mesmo nome. Funciona com o Metron, o Comic Vine e o MangaDex (uma ou duas consultas a mais por série; séries com mais de 200 edições ficam de fora); no AniList e no MangaUpdates, que têm só a capa da série, só para o volume 1. <b>O Grand Comics Database não entrega as capas para programas</b> (nem na lista de séries, nem nas edições): com ele não há comparação de capas. Clique numa capa (a do arquivo, a de uma série ou a de uma edição) para vê-la grande, ao lado da capa do arquivo; Esc ou um clique fecha. As capas aparecem aos poucos: cada série pede ao catálogo a lista das edições dela e depois baixa a capa, então o tempo depende de quão rápido o site responde e do intervalo que ele exige entre as consultas (o programa espera 3 segundos entre as do Metron, cerca de 1 segundo no Comic Vine e meio segundo no MangaDex). Com o Metron, comparar as 9 séries pode levar meio minuto; enquanto isso, já dá para escolher.</li>
</ol>
<ul>
  <li><b>Modelo pronto</b>: <b>Padrão do Renome</b> (que serve também para o Komga, que trata cada pasta como uma série) ou <b>Kavita</b> (sem o título depois de " - ", que o Kavita não lê). Os dois preenchem o modelo e as pastas e ligam as pastas de série, porque os dois servidores querem cada série na sua pasta. Depois dá para mudar à vontade.</li>
  <li><b>Modelo</b>: <code>{série}</code>, <code>{ano da série}</code>, <code>{número}</code> (três dígitos: <code>012</code>), <code>{volume}</code> (dois), <code>{capítulo}</code> (três), <code>{título}</code> (da edição), <code>{ano}</code> (da edição), <code>{total}</code>, <code>{editora}</code>, <code>{roteiro}</code>, <code>{arte}</code> e <code>{id}</code> (do catálogo). O padrão é <code>{série} v{volume} #{número} c{capítulo} - {título} ({ano})</code>: o que falta sai junto com a marca grudada nele (<code>v</code>, <code>#</code>, <code>c</code>), terminada em ponto (<code>Vol. </code>) ou com o traço antes. Assim, uma edição americana vira <code>Série #012 (2019)</code>, um volume de mangá, <code>Série v03</code>, e um encadernado com título, <code>Série v01 - Título (2018)</code>.</li>
  <li><b>Mais variáveis</b>, do <code>ComicInfo.xml</code>: <code>{arco}</code>, <code>{selo}</code>, <code>{formato}</code>, <code>{gênero}</code>, <code>{arte-final}</code>, <code>{colorista}</code>, <code>{letrista}</code>, <code>{capista}</code>, <code>{editor}</code>, <code>{tradutor}</code>, <code>{páginas}</code>, <code>{faixa etária}</code>, <code>{idioma}</code>, <code>{série alternativa}</code>, <code>{número alternativo}</code>, <code>{gtin}</code>, e a data de capa (a do catálogo, quando a edição é achada nele). Datas: <code>{data}</code> (<code>2010-05-03</code>), <code>{mês}</code> (<code>05</code>), <code>{dia}</code> e o nome do mês na língua da variável: <code>{nome do mês}</code> dá <code>maio</code>, <code>{month name}</code> dá <code>May</code> e <code>{nombre del mes}</code> dá <code>mayo</code>. <code>{scan}</code> é quem digitalizou: a do <code>ComicInfo.xml</code>, senão a última nota entre parênteses no nome que não é ano nem palavra conhecida (<code>(Grupo)</code>), ou o que vem depois de <code>--</code>. O que vem depois de <code>--</code> ou <code>__</code> nunca entra no nome da série, e <code>c2c</code> e <code>FCBD</code> são ignorados.</li>
  <li><b>Outros formatos de dados</b>: sem <code>ComicInfo.xml</code>, o <code>MetronInfo.xml</code> de dentro do arquivo é lido (série, número, volume, histórias, data de capa, editora e selo, criadores por função, arco, páginas, classificação, idioma, GTIN e o ID do Comic Vine); sem os dois, os dados que alguns programas guardam no comentário do zip (ComicBookInfo).</li>
  <li><b>Trechos opcionais</b>: um trecho entre <code>&lt; &gt;</code> só aparece quando todas as variáveis dentro dele têm valor (os sinais <code>&lt; &gt;</code> não vão para o nome). <code>{série} #{número}&lt; - {roteiro}&gt;</code> só põe o roteirista quando ele é conhecido. Vale também no modelo das pastas.</li>
  <li><b>Reserva</b>: <code>{a|b}</code> põe a primeira das variáveis que tiver valor. <code>{título|ano}</code> dá o título, ou o ano quando não há título. Pode ter mais de duas (<code>{a|b|c}</code>) e funciona dentro de um trecho opcional.</li>
  <li><b>Algarismos</b>: <code>{variável:N}</code> escreve os números com N algarismos. <code>{a:3}</code> dá <code>005</code> em vez de <code>05</code>, e <code>{a:1}</code> dá <code>5</code>, sem zeros na frente. Casas decimais (<code>12.1</code>) e o disco antes da faixa (<code>1-05</code>) ficam como estão; texto sem número não muda.</li>
  <li><b>Organizar em pastas de série</b>: cada quadrinho vai para <code>{série} ({ano da série})</code> (o modelo das pastas pode ser trocado; cada <code>/</code> é um nível). Um quadrinho que já está numa pasta com o nome da série fica onde está, mesmo que a pasta tenha outro formato (<code>Nome da Série Vol. 2 (1988-1998)</code>, <code>Nome da Série/Vol. 1</code>, <code>Nome da Série</code> para um especial <code>Nome da Série - Especial</code>, ou uma grafia um pouco diferente). Uma pasta em que todos os quadrinhos são de uma série só conta como a pasta da série, qualquer que seja o nome (<code>Meus quadrinhos</code>): a pasta nova fica ao lado dela, não dentro, e o que sobrar nela segue a regra das pastas com sobras (veja Pré-visualização e conflitos). Os quadrinhos da lista são organizados juntos, como uma biblioteca:<ul><li>cada série fica com uma grafia só, a mais comum na lista (maiúsculas, acentos e uma letra trocada numa palavra, como em <code>Apocalipse</code> e <code>Apocalypse</code>, contam como a mesma série), no nome da pasta e no dos arquivos;</li><li>um especial ou volume único vai para a pasta da série cujo nome começa o dele (<code>Nome da Série - Especial</code> em <code>Nome da Série</code>; havendo mais de uma, a de nome mais longo);</li><li>volumes únicos com a mesma parte antes do " - " (<code>Nome da Série - Álbum Um</code>, <code>Nome da Série - Álbum Dois</code>) vão juntos para uma pasta com essa parte;</li><li>os outros ficam cada um na pasta da sua série, mesmo com um arquivo só.</li></ul>Desfazer devolve tudo ao lugar.</li>
</ul>
<h4>Código de barras (Metron)</h4>
<p>Com o <b>Metron</b>, um quadrinho que tem o código de barras gravado no <code>ComicInfo.xml</code> (o campo GTIN) ou no <code>MetronInfo.xml</code> é achado direto por ele, com a edição exata, sem passar pela escolha da série. Com <b>Ler o código de barras impresso nas páginas</b>, o programa também procura o código na imagem da primeira e das duas últimas páginas (a capa e a contracapa) dos quadrinhos que não o têm gravado: o UPC dos americanos, com os 5 algarismos a mais que dizem a edição e a capa, ou o ISBN de um encadernado. Um código lido assim vai também para o <code>ComicInfo.xml</code> quando os dados são gravados. Os que não são achados pelo código seguem a busca pelo nome.</p>
<h4>Gravar os dados no arquivo</h4>
<p>Com <b>Gravar os dados no arquivo (ComicInfo.xml)</b>, depois de renomear, cada CBZ casado com uma edição do catálogo recebe dentro dele um <code>ComicInfo.xml</code> com série, número, título, total de edições, volume, data de capa, roteiro, desenho, editora, o endereço da edição no catálogo e o que mais o arquivo já informava (arco, selo, colorista…). É o arquivo que o Komga, o Kavita e os leitores de quadrinhos leem. Se o CBZ já tinha um, só os campos que mudam são trocados: sinopse, lista de páginas e o resto ficam. As páginas são copiadas como estão, sem perder qualidade. Quadrinhos que já têm o nome certo também recebem os dados (eles contam no botão <b>Renomear</b>), e os que já têm os mesmos dados são pulados. Os achados no MangaDex, no AniList e no MangaUpdates ficam marcados como mangá.</p>
<p>A gravação é feita numa cópia, que só toma o lugar do arquivo no fim; se o programa for fechado no meio, o que já foi gravado vai para o <b>Histórico</b>. Desfazer devolve o <code>ComicInfo.xml</code> antigo, ou tira o que foi posto. Como o conteúdo muda, um torrent não reconhece mais esses arquivos.</p>
<h4>Editar os dados à mão</h4>
<p>Para o que nenhum catálogo acha (edições nacionais, fanzines, scans raros), selecione os quadrinhos na lista e clique em <b>Editar os dados</b>, na regra. Na janela, digite série, ano da série, volume, número, título, ano, editora, roteiro e desenho. O que você digitar vale no lugar do que o arquivo e o catálogo dizem: o nome novo é feito com isso e, com <b>Gravar os dados</b>, vai para o <code>ComicInfo.xml</code> (sem endereço de catálogo). Com vários selecionados, só os campos que você mudar valem para todos (útil para corrigir a série ou a editora de uma vez); um campo com valores diferentes aparece vazio e fica como cada um tem. Limitações: os dados digitados valem enquanto o programa estiver aberto e os arquivos na lista (como as buscas); <b>Limpar</b> os esquece e Ctrl+Z não os desfaz; outros campos (arco, colorista, sinopse) não são editados aqui.</p>
<h4>Apagar o ComicInfo.xml</h4>
<p>Com <b>Apagar o ComicInfo.xml dos CBZ</b> (e <b>Gravar os dados</b> desligada), cada CBZ da regra que tiver um <code>ComicInfo.xml</code> fica sem ele depois de renomear. Serve para limpar dados errados gravados por outro programa. O nome novo é feito antes, ainda com o que ele dizia. Com <b>Gravar os dados</b> ligada, a opção vira <b>Gravar do zero</b>: o <code>ComicInfo.xml</code> dos quadrinhos achados no catálogo fica só com o que o catálogo diz (a lista de páginas fica); os não achados ficam como estão, porque é o que eles dizem que dá o nome. Desfazer devolve o antigo. Limitações: só o <code>ComicInfo.xml</code> sai; o <code>MetronInfo.xml</code> e os dados no comentário do zip (ComicBookLover) ficam; um quadrinho convertido para CBZ não passa por essa limpeza.</p>
<h4>Converter para CBZ</h4>
<p>Em <b>Converter para</b>, a opção <b>CBZ sem perda</b> converte CBR, CB7, CBT, PDF, EPUB, MOBI/AZW3 e pastas de imagens: cada quadrinho em RAR, 7z ou TAR passa a ser um CBZ, o formato que todo leitor abre. A extensão muda já na prévia (<code>Nome.cbr</code> → <code>Nome.cbz</code>), e os <code>.cbz</code> que na verdade são RAR ou 7z também são convertidos, mesmo sem mudar de nome (eles contam no botão <b>Renomear</b>). As páginas são copiadas como estão, na mesma ordem e sem perder qualidade. Um <b>PDF</b> é convertido página por página, sempre do jeito que preserva mais. Quando a página é uma imagem só, como num quadrinho escaneado, a imagem sai como está: JPEG continua JPEG; as outras viram PNG, sem perda. Isso vale também para imagens em JPEG 2000, JBIG2 e fax, que são decodificadas sem perda e gravadas em PNG. Imagens em CMYK (de gráfica) viram RGB, com as cores aproximadas. O que é desenhado por baixo da imagem, como o fundo e a moldura de uma página da web impressa em PDF, fica de fora, desde que a imagem cubra quase toda a página. Uma página que o PDF mostra girada ou espelhada sai desvirada: um JPEG é girado sem perda quando as medidas dele permitem (quase sempre); senão vira PNG, maior, mas também sem perda, e uma página vazia vira uma página branca do tamanho das outras. Só quando nada disso serve (texto e desenho de verdade, páginas em camadas, várias imagens numa página, carimbos e comentários por cima) a página é <b>desenhada</b> como um leitor a mostra, na resolução da sua imagem mais nítida (ou, se ela não tiver imagens, no <b>Tamanho das páginas desenhadas</b>: 1600, 2400 ou 3200 pontos no lado maior), e gravada em PNG ou, quando sai bem menor, em JPEG. Várias páginas são desenhadas ao mesmo tempo, uma por núcleo do processador. Na prévia, um PDF que vai ter páginas desenhadas ganha a etiqueta <b>N pág. desenhadas</b>, e no fim o aviso diz quantas foram. Em <b>Páginas de PDF que não são só uma imagem</b>, <b>Não desenhar</b> deixa esses PDFs como estão: só são convertidos os que dão para converter sem desenhar nada. </p>
<p>Um <b>EPUB</b> ou um livro do <b>Kindle</b> (MOBI, AZW3) é convertido quando toda página dele é uma imagem, como nos quadrinhos vendidos nesses formatos: as imagens saem como estão, na ordem de leitura, com a capa primeiro. Um livro com texto (uma página com mais que um número, ou sem imagem) não é quadrinho e fica como está, porque o texto se perderia; um EPUB ou livro do Kindle com DRM também. Uma <b>pasta só de imagens</b>, adicionada em <b>Pastas (renomear as próprias pastas)</b>, recebe o nome do quadrinho e vira um CBZ com as imagens dela (e as das subpastas, como capítulos), na ordem dos números; um <code>ComicInfo.xml</code> que esteja nela vai junto. Uma pasta com qualquer outro tipo de arquivo (vídeo, documento) fica como está.</p>
<p>Com <b>Gravar os dados no arquivo</b> ligada, o título e o autor do próprio PDF, EPUB ou livro do Kindle vão para o <code>ComicInfo.xml</code> quando o catálogo não os dá. Com <b>Gravar os dados no arquivo</b> também ligada, o <code>ComicInfo.xml</code> já vai no CBZ novo; sem ela, o que o original trazia vai igual.</p>
<p>O CBZ é escrito numa cópia ao lado e só toma o lugar do original quando está completo e conferido. Em <b>O arquivo original</b> você escolhe o que acontece com ele. <b>Manter ao lado</b> deixa o original na mesma pasta, com o nome novo e a extensão dele (<code>Nome.cbr</code>; uma pasta fica com o nome novo, sem extensão); desfazer o põe de volta e apaga o CBZ. <b>Excluir</b> manda o original para a Lixeira do sistema, de onde dá para recuperá-lo; desfazer só devolve o nome antigo ao CBZ, que continua CBZ.</p>
<p><b>Converter para</b> é uma escolha só: <b>Não converter</b>, <b>CBZ sem perda</b>, <b>CBZ reduzido</b> ou <b>Livro digital</b>. A conversão sem perda só troca o arquivo e não mexe nas imagens; para ajustá-las a um aparelho (contraste, recorte, páginas duplas…), escolha <b>Livro digital</b> e, em <b>Formato do livro digital</b>, <b>CBZ</b>. Uma regra que pede as duas ao mesmo tempo (a linha de comando aceita) faz só o livro digital.</p>
<p><b>Renomear as páginas em sequência</b> (com <b>CBZ sem perda</b>): dentro de um CBZ, as imagens costumam ter nomes sem sentido (endereços de sites, <code>p-10.jpg</code>), e muitos programas mostram esses nomes como índice. Com a opção, as páginas passam a se chamar <code>001.jpg</code>, <code>002.jpg</code>… (<code>0001</code> em volumes de mil páginas ou mais), na ordem em que o leitor as mostra (a ordem natural dos nomes: <code>p2</code> antes de <code>p10</code>). Pastas dentro do CBZ são achatadas numa sequência só. Só os nomes mudam: as imagens ficam byte a byte como estavam, em qualquer formato (JPEG, PNG, WebP). Arquivos que não são página (<code>Thumbs.db</code>, <code>.DS_Store</code>, <code>__MACOSX</code>) saem; o <code>ComicInfo.xml</code> fica, e a lista de páginas dele é <b>refeita</b> (número, tamanho em bytes e em pixels, capa na primeira); as marcas da lista antiga (capa, página dupla, marcador) seguem as páginas delas. Um CBZ já assim, com a lista certa, não é escrito de novo. <b>Desfazer</b> devolve o arquivo antigo.</p>
<p><b>CBZ reduzido</b>: faz um CBZ de páginas em sequência (como acima) com as imagens maiores que o limite diminuídas: <b>Tamanho máximo da página</b> é o lado maior, em pixels (1200 para celular, 1600, 2048 para tablet, ou outro valor). As páginas menores ficam intactas, byte a byte, e nada é ampliado. Uma imagem reduzida continua no formato que tinha (JPEG, com a <b>qualidade</b> escolhida, 85 por padrão; PNG continua PNG, sem perda); GIF vira PNG, e outros formatos viram JPEG. Regravar um JPEG perde um pouco de nitidez. Com <b>Formato das páginas</b> em <b>WebP</b> ou <b>AVIF</b>, todas as páginas são refeitas nesse formato (a qualidade vale para elas), e o arquivo fica bem menor; mas nem todo leitor abre WebP e AVIF (muitos aparelhos e programas de quadrinhos antigos não abrem), e o AVIF demora para ser gerado: confira o seu leitor com um arquivo antes de converter a coleção. Também vale para o CBZ de <b>Livro digital</b> com formato <b>CBZ</b>. O CBZ reduzido (e a renumeração) é refeito mesmo em quadrinhos que a regra não renomeia; um que já está como pedido fica como está. Uma página que o Renome não consegue ler (por exemplo um AVIF) não se perde quando só se renumera. Desfazer devolve o arquivo antigo.</p>
<h4>Livro digital para leitores, tablets e celulares</h4>
<p>Em <b>Converter para</b>, escolha <b>Livro digital</b> e, em <b>Formato do livro digital</b>, o formato; depois de renomear, cada quadrinho (CBZ, CBR, CB7, CBT ou PDF de imagens) vira um livro de <b>páginas fixas</b>, uma página por imagem. Em <b>Para o leitor</b>, escolha o seu aparelho, para as páginas saírem no tamanho da tela dele: os mais usados vêm no topo, e depois 127 modelos de Boox, Kindle, Kobo, Nook, PocketBook, reMarkable, Supernote, tolino e Xteink, mais iPad, tablet Android e celular, agrupados por marca e por linha, do mais novo ao mais antigo, cada um com o tamanho da tela e se é colorido. Os formatos que o aparelho não abre de fábrica ficam marcados no menu, com um aviso de qual usar (o Kindle, por exemplo, só abre AZW3 e PDF); eles continuam podendo ser escolhidos. Se você usa nele outro programa de leitura, como o KOReader num Kindle ou Kobo desbloqueado, ou um aplicativo, ligue <b>Uso outro programa de leitura nele</b> e o aviso some. Os formatos:</p>
<ul>
  <li><b>AZW3</b>, para Kindle (copie pelo cabo para a pasta <code>documents</code>).</li>
  <li><b>EPUB</b>, para aplicativos de leitura e tablets; <b>KEPUB</b> é o mesmo livro com o nome que o leitor próprio do Kobo usa (<code>Nome.kepub.epub</code>), mais rápido nele.</li>
  <li><b>CBZ ajustado</b>: um CBZ com as páginas já cortadas, divididas e no tamanho da tela, para o KOReader e Kindles antigos. Um CBZ que vira CBZ é refeito no mesmo lugar, e o antigo fica guardado no histórico.</li>
  <li><b>PDF</b>, para reMarkable e para o Kindle Scribe (que mostra melhor PDF que AZW3). Um PDF de imagens que vira PDF também é refeito no lugar.</li>
</ul>
<p>O livro leva os dados da edição achada ou digitada no editor de dados (série, número, título, roteirista, editora, ano), ou os do <code>ComicInfo.xml</code>, e um mangá (de fonte de mangá, ou com <code>Manga</code> igual a <code>YesAndRightToLeft</code>) abre da direita para a esquerda. O original fica ao lado, com a extensão dele, ou vai para a Lixeira, e desfazer o devolve.</p>
<ul>
  <li><b>Tamanho</b>: as páginas são reduzidas para caber na tela do aparelho escolhido (ou em <b>Outro tamanho</b>, digitado); nos leitores de tela cinza, ficam em tons de cinza, o que deixa o arquivo menor sem mudar o que se vê. <b>Tamanho original</b> não mexe no tamanho.</li>
  <li><b>Limites</b>: os fabricantes nem sempre dizem a resolução exata; algumas telas (Kindle Paperwhite e Colorsoft de 2026, Xteink X3) vêm de medições de terceiros ou do modelo anterior igual. Os tolino de antes de 2024 não abrem CBZ. Os Xteink X3 e X4 de fábrica leem só EPUB simples, numa tela pequena de poucos tons de cinza: quadrinhos podem aparecer mal neles.</li>
  <li><b>Cortar as margens vazias</b>: tira as bordas brancas ou pretas, iguais em volta, que o escaneamento deixa, com uma pequena folga. Com <b>Cortar também o número da página</b>, um número ou marca pequena sozinho no alto ou no pé, separado do desenho por margem, sai junto.</li>
  <li><b>Páginas duplas</b> (mais largas que altas): <b>dividir em duas</b>, na ordem de leitura (no mangá, a da direita primeiro); <b>girar inteira</b>, para ler com o leitor deitado; <b>girar e depois dividir</b> (a inteira e as duas metades); ou deixar como estão. Uma capa larga, escaneada junto com a contracapa, fica só com a frente (a metade direita; no mangá, a esquerda).</li>
  <li><b>Melhorar o contraste</b> (ligada por padrão): estica os tons, para o preto acinzentado do escaneamento virar preto e o fundo amarelado virar branco; em telas de tinta eletrônica, escurece um pouco os tons médios, que elas mostram claros demais.</li>
  <li><b>Ampliar páginas pequenas</b>: uma página menor que a tela é ampliada para preenchê-la.</li>
  <li><b>Usar só os 16 tons de cinza da tela</b> (telas cinza): a página é reduzida aos 16 tons que a tela mostra e gravada em PNG quando isso fica menor que em JPEG, o que quase sempre acontece em desenhos com traço.</li>
  <li><b>Suavizar retículas</b> (telas coloridas de tinta, como Colorsoft e Kobo Libra Colour): um leve desfoque reduz o "arco-íris" que pontos finos de retícula fazem nessas telas.</li>
  <li><b>Webtoon</b>: uma tira vertical muito comprida é cortada em páginas da altura da tela, nos espaços brancos (ou pretos) entre os quadros.</li>
  <li><b>Juntar os números num volume</b>: os números da mesma série (e volume) na mesma pasta viram um livro só, <code>Série #1-5</code>, com um item no sumário para cada número, em ordem de número. Os quadrinhos continuam na pasta, renomeados no próprio formato, e desfazer apaga o volume e devolve os nomes. Um número sozinho vira livro sozinho.</li>
  <li><b>Tamanho máximo do livro</b>: acima dele, o livro é feito em partes (<code>Nome.azw3</code>, <code>Nome (2).azw3</code>…), cada uma com o título dizendo qual é (<code>(2/3)</code>); desfazer apaga as partes. O envio por e-mail ao Kindle aceita até 50 MB, e o app e o site, até 200 MB.</li>
</ul>
<p>Uma página que não precisa de nenhuma mudança (nem corte, nem divisão, nem redução, nem ajuste de tons) vai como estava, sem perder qualidade. As outras são gravadas em JPEG de boa qualidade; quando o escaneamento original já era muito comprimido, um pouco mais, para o livro não crescer.</p>
<p><b>Limitações:</b> pastas de imagens e quadrinhos que já são EPUB ou MOBI não são transformados (converta-os antes para CBZ); o livro é feito de imagens (o texto dos balões não pode ser buscado nem aumentado como letra); uma página dupla que não é exatamente mais larga que alta não é dividida, e uma página única muito larga (um pôster) é; o corte de margens não reconhece bordas com textura ou degradê, e o corte do número da página só reconhece um número separado do desenho por margem; o ajuste de contraste vale para a página inteira (não clareia só uma parte escura); o webtoon corta onde a linha é lisa e branca ou preta, e uma tira sem esse espaço é cortada no meio de um quadro; no Kindle Scribe e nos Kindles coloridos o PNG não é usado (eles mostram páginas em PNG em branco), e nesses o PDF costuma funcionar melhor que o AZW3; ao juntar números, todos precisam ter a série achada ou digitada, e o volume usa os dados do primeiro; as partes de um livro dividido são cortadas entre páginas, sem olhar onde termina cada número. o AZW3 de páginas fixas foi testado num Kindle Paperwhite, mas não em todos os modelos de Kindle; para mandar ao Kindle, copie pelo cabo para a pasta <code>documents</code> (o e-mail do Kindle aceita EPUB, mas converte de novo).</p>
<h4>Edições que faltam</h4>
<p>Com <b>Mostrar as edições que faltam</b> (ligada por padrão), depois da busca a lista mostra linhas apagadas para as edições já publicadas da série que nenhum arquivo da lista tem, como <code>#7 · Título</code>, com a data de capa. Elas ficam no lugar da edição, entre as vizinhas, e a barra de baixo mostra quantas faltam. São só um aviso: não podem ser selecionadas e não entram em contagens nem em renomeação. <b>Clique nesse total</b> para salvar as edições que faltam num arquivo CSV (série, número, título e data de capa); a janela abre na pasta da série. Só entram as séries de que a lista tem algum arquivo casado com uma edição.</p>
<h4>Limitações</h4>
<ul>
  <li>Os <b>CBR</b> (RAR) são lidos com a libarchive, uma biblioteca de código aberto embutida no programa. Ela abre quase todos, mas alguns RAR antigos dão erro (o programa oficial do RAR abre): esses ficam como estão e aparecem na lista de erros. RAR com senha e RAR divididos em partes (<code>.part1.rar</code>) não são convertidos. Arquivos RAR não podem ser escritos: para gravar os dados num CBR, é preciso convertê-lo.</li>
  <li>Nomes de arquivo muito fora do comum podem ser lidos errado (um número que faz parte do nome da série, por exemplo). Confira a coluna <b>Novo nome</b> antes de renomear.</li>
  <li>Os catálogos têm lacunas: edições brasileiras e de outros países podem faltar no Comic Vine, e o GCD, feito por voluntários, pode estar incompleto. Quando não houver a série certa, pule-a: os arquivos ficam com o nome que eles mesmos dizem. A busca nem sempre acha a série pelo nome traduzido; no seletor, dá para buscar de novo com outro nome (o original, por exemplo).</li>
  <li>No GCD, a revisão mostra só os números das edições, sem título nem capa: trazê-los custaria uma consulta por edição. Uma série com o mesmo nome em outro idioma (a edição francesa, quando há uma em português) não é escolhida sozinha.</li>
  <li>O GCD e o Comic Vine contam <b>edições e volumes</b>, não capítulos: capítulos soltos de mangá não são buscados e ficam com o nome lido do arquivo. O Metron também. O MangaDex, o AniList e o MangaUpdates só dão a série.</li>
  <li><b>Limites de consultas</b>: o GCD aceita umas 25 por minuto com conta (umas 30 por hora sem conta); o Comic Vine, umas 200 por hora, só para uso não comercial; o Metron, umas 20 por minuto e 5.000 por dia (cada busca de série com muitas edições gasta uma consulta a mais para cada 100 edições, e o programa espera 3 segundos entre elas); o AniList, só uso não comercial e umas 30 por minuto. O programa gasta poucas por série e guarda as respostas enquanto estiver aberto; se chegar ao limite, espere um pouco e busque de novo.</li>
  <li>As <b>edições que faltam</b> seguem a lista do catálogo: anuais, especiais e edições de numeração estranha (<code>#1.5</code>, <code>#0</code>) aparecem como faltando se você não as tiver, e uma série com centenas de edições, de que você tem poucas, enche a lista. Desligue a opção nesse caso. No GCD, sem data de capa.</li>
  <li>O <b>código de barras</b> só ajuda no Metron, e só quando o Metron tem o código daquela edição (muitas antigas e as brasileiras não têm). Muitos arquivos não trazem a contracapa, ou a trazem com o código cortado, borrado ou pequeno demais; os PDFs não são lidos (seria preciso desenhar as páginas). Um código que serve para várias edições (o UPC sem os 5 algarismos a mais, que as revistas de banca usavam) não diz a edição e é ignorado. Ler as páginas leva de meio segundo a alguns segundos por arquivo, então numa coleção grande demora. Raramente, um risco na imagem pode ser lido como um código válido de outra edição: confira a prévia.</li>
  <li>O <b>MangaDex</b>, o <b>AniList</b> e o <b>MangaUpdates</b> não têm a lista de volumes de um mangá (só dos capítulos que os leitores enviaram, e os de mangás licenciados costumam ter sido tirados). Por isso, nele, as que faltam são só as que faltam <b>entre os seus arquivos</b>, do 1 até o maior número que você tem (por volume, quando todos os arquivos têm um; senão pelo número ou pelo capítulo): o que vem depois do último não aparece.</li>
  <li>No <b>GCD</b>, cada capa variante é cadastrada como uma edição à parte com o mesmo número; o programa fica só com uma por número (a capa comum, quando há), na contagem, na revisão e nas edições que faltam.</li>
  <li>Os dados só são <b>gravados em CBZ</b> (que seja ZIP por dentro). CBR, CB7, CBT, PDF, EPUB e livros do Kindle recebem os dados só se forem convertidos; os EPUB que não são quadrinhos podem recebê-los pela regra de livros. Um arquivo danificado não é alterado e aparece na lista de erros. Sem as opções ligadas, o arquivo nunca é alterado.</li>
  <li>A <b>conversão</b> lê e escreve cada arquivo inteiro: numa coleção grande leva tempo e precisa de espaço livre para uma cópia de cada vez. O CBZ fica mais ou menos do tamanho do original (às vezes um pouco maior, porque as páginas não são comprimidas de novo). Com <b>Manter ao lado</b>, os dois ficam na pasta, e o Komga e o Kavita mostram os dois até você apagar os originais. Com <b>Excluir</b>, desfazer não traz o original de volta: ele fica na Lixeira, até você esvaziá-la. Um arquivo que não pôde ser convertido (danificado, com senha) volta para a extensão que tem de verdade (<code>Nome.cbr</code>).</li>
  <li>Uma página <b>desenhada</b> é uma imagem da página: o texto deixa de ser texto, a resolução é fixa e o arquivo fica bem maior que o PDF (um livro de texto de 1 MB pode virar um CBZ de 90 MB). Páginas em camadas ganham uma pequena perda ao serem juntadas. O desenho é feito pelo <code>hayro</code>, uma biblioteca de código aberto embutida no programa, que ainda não reproduz tudo do PDF (alguns modos de mistura de cores e transparência), e leva alguns segundos por livro. PDFs protegidos por senha não são convertidos. Imagens guardadas dentro do conteúdo da página só são tiradas como estão quando não estão comprimidas (as outras são desenhadas).</li>
  <li>Um <b>EPUB</b> ou livro do <b>Kindle</b> com texto não é convertido, nem mesmo um livro ilustrado ou um quadrinho que traga o texto dos balões por cima das imagens: o CBZ só guarda imagens, e não há como desenhar o texto do livro nelas. Também não são convertidos os que têm várias imagens numa página (a posição de cada uma se perderia), os com DRM (quase todos os comprados em lojas) e os livros do Kindle com a compressão mais forte do formato (alguns feitos pelo programa da Amazon). Os EPUB do Internet Archive, feitos por reconhecimento de texto, têm páginas sem imagem e não são convertidos. Um AZW3 que fique ao lado guarda essa extensão; um MOBI ou um AZW3 com as duas versões do formato fica <code>.mobi</code>.</li>
  <li>Uma <b>pasta de imagens</b> só é convertida se tiver apenas imagens (JPEG, PNG, GIF, WebP, AVIF, JPEG XL), o <code>ComicInfo.xml</code> e os arquivos que o sistema cria sozinho (<code>Thumbs.db</code>, arquivos ocultos), em até três níveis de subpastas. Uma pasta de fotos também é só de imagens: se ela estiver na lista com a regra ligada, vira CBZ, então confira a prévia.</li>
  <li>Só se grava o que o catálogo (ou o próprio arquivo) informa: no GCD, os números das edições vêm sem título, e nos catálogos de mangá só há a série. Um <code>MetronInfo.xml</code> que o arquivo tenha não é atualizado.</li>
</ul>
<p class="tip">Aos catálogos vão só o nome da série procurada e os números das séries e edições, nunca o nome completo do arquivo, as pastas ou o conteúdo. O login do GCD vai só ao comics.org.</p>`,
  },
  {
    id: "r-photo",
    title: "Foto",
    sub: true,
    html: `
<p>Dá nome a <b>fotos e vídeos</b> de celular ou câmera pela <b>data em que foram tirados</b> e, se você quiser, organiza em pastas por data. Funciona sem internet: tudo é lido dos próprios arquivos.</p>
${ex("IMG_4821.JPG", "2019-05-12 14.30.22.JPG")}
${ex("IMG-20190513-WA0001.jpg", "2019-05-13.jpg")}
<h4>De onde vem a data</h4>
<ol>
  <li><b>De dentro do arquivo</b>: nas fotos, a data do EXIF (JPEG, HEIC, PNG, WebP, TIFF e os RAW baseados em TIFF, como DNG, CR2, NEF, ARW, PEF e SRW); nos vídeos MP4, MOV, M4V e 3GP, a data de gravação.</li>
  <li><b>Do nome do arquivo</b> (opção ligada por padrão): <code>IMG_20190512_143022</code>, <code>PXL_20190512_143022123</code>, <code>VID_20190512_143022</code>, <code>IMG-20190512-WA0001</code> (WhatsApp: o dia em que a foto chegou, veja as limitações), <code>Screenshot_2019-05-12-14-30-22</code>, <code>WhatsApp Image 2019-05-12 at 14.30.22</code>, <code>2019-05-12 14.30.22</code>. Um nome só com o dia deixa a hora vazia. Nos <b>vídeos</b>, um nome com data e hora (<code>20260913_185946</code>, <code>VID_…</code>) vale mais que a data de dentro: o celular põe no nome o início da gravação, e dentro do vídeo costuma ficar a hora em que o arquivo foi fechado, segundos ou minutos depois.</li>
  <li><b>Da data de modificação</b>, só se você ligar a opção. Numa foto copiada, baixada ou recebida, ela costuma ser a data da cópia.</li>
</ol>
<p>Sem nenhuma delas, o arquivo <b>fica como está</b> e ganha uma marca na lista; o card diz quantos ficaram assim. Uma data tirada do nome ou da modificação também ganha marca (passe o mouse para ver de onde veio).</p>
<h4>Definir a data à mão</h4>
<p>Quando a data de uma foto está errada ou falta (uma foto recebida pelo WhatsApp perde a data em que foi tirada e só guarda, no nome, o dia em que chegou), selecione as fotos e vídeos na lista e clique em <b>Definir a data</b>, na regra. Digite dia, mês e ano e, se quiser, hora e minuto. A data digitada vale mais que todas as outras: o arquivo é nomeado, vai para a pasta dessa data e, com <b>Acertar a data do arquivo</b>, fica com ela como data de modificação. Sem hora, cada foto fica com a hora que já tinha (de dentro dela ou do nome), ou sem hora. Com várias selecionadas, todas recebem os campos que você mudar. Apagar todos os campos volta à data do arquivo. A marca na lista diz <b>Data digitada à mão</b>. Limitações: a data não é gravada dentro da foto (no EXIF), só no nome, na pasta e na data de modificação; vale enquanto o programa estiver aberto e os arquivos na lista; <b>Limpar</b> a esquece.</p>
<h4>Modelo</h4>
<p>Use <code>{ano}</code>, <code>{mês}</code>, <code>{dia}</code>, <code>{hora}</code>, <code>{minuto}</code>, <code>{segundo}</code>, <code>{data}</code> (2019-05-12), <code>{nome do mês}</code>, <code>{câmera}</code> (marca e modelo, como <code>Apple iPhone 12</code>), <code>{largura}</code>, <code>{altura}</code> e <code>{nome}</code> (o nome atual). Os modelos prontos dão <code>2019-05-12 14.30.22</code>, <code>20190512_143022</code>, com a câmera entre parênteses, ou a data antes do nome atual. O que fica vazio (uma hora que não se sabe, uma câmera que a foto não diz) some junto com os separadores e parênteses em volta.</p>
<h4>Onde a foto foi tirada</h4>
<p><code>{cidade}</code>, <code>{estado}</code> e <code>{país}</code> dizem onde a foto foi tirada, pela posição de GPS gravada nela (celulares gravam quando a localização está ligada, nas fotos e nos vídeos). Servem no nome e nas pastas: <code>{ano}/{país}/{cidade}</code>, <code>{ano}-{mês}-{dia} - {cidade}</code>. O lugar vem de uma lista de cidades do mundo que vai dentro do Renome (a GeoNames, de lugares com 500 habitantes ou mais): <b>nada é enviado para a internet</b>. O país sai no idioma do programa; a cidade e o estado, como a GeoNames os escreve (em geral, no idioma do país ou em inglês: <code>São Paulo</code>, <code>Munich</code>, <code>State of Berlin</code>). Uma foto sem GPS fica com eles vazios; os sinais em volta somem, como com <code>{câmera}</code>.</p>
<p><b>Limitações</b>: é a cidade mais próxima, pesada pelo tamanho (um bairro afastado de uma cidade grande fica com a cidade, não com a vizinha pequena), e não um mapa com as divisas. Perto de uma divisa, a foto pode cair na cidade ao lado. No Brasil, em Portugal e no Japão os bairros e distritos dão o nome do município; em outros países, um bairro grande pode aparecer no lugar da cidade (<code>Brooklyn</code>, <code>Manhattan</code>). Longe de qualquer lugar (mais de 150 km, no mar), fica vazio. Só fotos: a posição dos vídeos não é lida.</p>
<h4>Arquivos que andam juntos</h4>
<p>Na mesma pasta, os arquivos com o <b>mesmo nome antes da extensão</b> são uma foto só e recebem o mesmo nome novo: o JPEG e o RAW (<code>IMG_0001.JPG</code> e <code>IMG_0001.CR2</code>), as edições (<code>IMG_0001.xmp</code>, <code>IMG_0001.CR2.xmp</code>, o <code>.AAE</code> do iPhone) e a foto e o vídeo de uma Live Photo (<code>IMG_0001.HEIC</code> e <code>IMG_0001.MOV</code>). A data é a do arquivo que a tem dentro (a foto antes do RAW e do vídeo).</p>
<h4>Fotos do mesmo segundo</h4>
<p>Fotos em sequência (rajada) e fotos cujo nome novo já existe na pasta ganham <code>-1</code>, <code>-2</code>… em vez de dar conflito, na ordem dos nomes atuais; os arquivos que andam juntos ganham o mesmo número. Renomeadas assim, ficam como estão numa próxima vez. Cópias idênticas não ganham número: o conflito avisa que são iguais. Já duas versões da mesma foto que não são cópias exatas (o original de 15 MB e um JPG recomprimido de 500 KB) são <b>levadas as duas</b>, cada uma com seu número. Para ficar só com a melhor, abra <b>Comparar</b> nas fotos parecidas antes de renomear e use <b>Manter só a maior</b>.</p>
<h4>Opções</h4>
<ul>
  <li><b>Acertar o relógio</b>: horas somadas à data da câmera e à do nome (não à de modificação, nem a um nome só com o dia), para uma câmera com o relógio errado ou fotos de viagem em outro fuso. Vale para todos os arquivos da lista: para corrigir só os de uma câmera, filtre a lista antes.</li>
  <li><b>Organizar em pastas por data</b>: modelo de pasta com <code>/</code> entre os níveis (<code>{ano}/{ano}-{mês}</code>, <code>{ano}/{mês} - {nome do mês}</code>…). As pastas são criadas na pasta que você adicionou; se ela mesma já for uma pasta de data (<code>Fotos/2019/2019-05</code>), na pasta acima delas. Pastas que ficarem vazias são apagadas.</li>
  <li><b>Acertar a data do arquivo</b>: a data de modificação dos arquivos renomeados ou movidos passa a ser a da foto, o que ajuda galerias e celulares que ordenam por ela. O conteúdo do arquivo não é alterado, e desfazer devolve a data antiga.</li>
</ul>
<p>As <b>cópias idênticas</b> e as <b>fotos parecidas</b> continuam funcionando junto com a regra: aparecem no rodapé, e dois cliques na marca de uma abrem a comparação lado a lado, de onde as que sobram vão para a Lixeira (veja <b>Cópias idênticas</b>).</p>
<p><b>Limitações:</b></p>
<ul>
  <li><b>Fotos sem a data em que foram tiradas.</b> O WhatsApp e muitos outros aplicativos de mensagem e redes sociais apagam os dados EXIF quando a foto é enviada ou salva, e o mesmo acontece com várias fotos baixadas da internet ou editadas. Nelas, só sobra a data do nome, que no WhatsApp (<code>IMG-20190513-WA0001</code>) é o dia em que a foto <b>chegou</b>, e não o dia em que foi tirada, ou a data de modificação, que é o dia da cópia ou do download. O Renome não tem como descobrir a data verdadeira: uma foto tirada em 2015 e recebida em 2019 é nomeada e vai para a pasta de 2019. Antes de renomear, filtre a lista por <code>WA</code> ou passe o mouse nas marcas de data tirada do nome e corrija essas fotos com <b>Definir a data</b>; ou desligue <b>Do nome do arquivo</b> para que elas fiquem como estão. Para receber uma foto com a data, peça que ela seja enviada pelo WhatsApp <b>como documento</b>: assim o arquivo chega sem alterações, com o EXIF.</li>
  <li>Na primeira vez, o começo de cada foto e vídeo é lido para achar a data: num HD externo, cerca de um minuto para 13 mil arquivos, com o andamento no rodapé (<b>Lendo as datas das fotos…</b>). A lista aparece quando a leitura termina; depois, a prévia é instantânea. A janela continua respondendo, e a busca de cópias e de imagens parecidas espera essa leitura. Copiar uma coleção grande para outra pasta leva o tempo de copiar todos os dados.</li>
  <li>Alguns RAW podem não ter a data lida (como CR3, RAF, ORF, RW2, X3F, CRW e MRW): ficam com a data do JPEG de mesmo nome, ou com a do nome. Vídeos MTS, M2TS e AVI só têm a data do nome ou da modificação.</li>
  <li>A data de gravação de um vídeo vem, pela regra do formato, no horário universal (UTC), e é mostrada no fuso deste computador; um vídeo gravado em outro fuso fica com a hora daqui. Os vídeos do iPhone dizem o fuso e ficam certos. Algumas câmeras gravam a hora local como se fosse UTC: corrija com <b>Acertar o relógio</b>.</li>
  <li>Dois arquivos diferentes com o mesmo nome e extensões diferentes na mesma pasta (<code>foto.jpg</code> e <code>foto.png</code>) são tratados como uma foto só.</li>
  <li>Com pastas por data, uma foto que estava numa subpasta (<code>Fotos/Viagem</code>) sai dela para a pasta da data.</li>
  <li><b>Acertar a data do arquivo</b> vale só para os arquivos renomeados ou movidos; um que já tem o nome certo não é tocado. A data de criação não é alterada.</li>
  <li>Nada é gravado dentro das fotos.</li>
  <li>O lugar de um vídeo só é lido nos MP4 e MOV de celular (iPhone e Android). Vídeos de câmeras (MTS, M2TS, AVI) e de câmeras de ação, que guardam a posição de outro jeito, ficam sem lugar.</li>
</ul>`,
  },
  {
    id: "r-subtitle",
    title: "Legenda",
    sub: true,
    html: `
<p>Arruma <b>legendas de texto</b> e tira as que vêm <b>dentro de vídeos MKV</b>. Funciona sem internet e não muda o nome dos arquivos: só a extensão, quando a legenda vira SRT. Pode ficar junto com a regra Filme ou Série, que dão o nome. Tudo pode ser desfeito pelo Histórico: a legenda volta exatamente como era, e as extraídas são apagadas.</p>
${ex("Filme.pt-BR.ass", "Filme.pt-BR.srt")}
<p>Formatos lidos: <b>SRT</b> (SubRip), <b>ASS</b> e <b>SSA</b> (SubStation), <b>VTT</b> (WebVTT), <b>SUB</b> de texto (MicroDVD e SubViewer) e <b>SMI</b> (SAMI). O formato é reconhecido pelo conteúdo, não pela extensão. Um arquivo que não é legenda de texto conhecida (um <code>.sub</code> de imagem do VobSub, um <code>.sub</code> que é outra coisa) <b>não é tocado</b>. Na lista, cada legenda que vai mudar ganha uma marca com o que será feito (passe o mouse para ver os detalhes).</p>
<h4>Opções</h4>
<ul>
  <li><b>Converter para SRT</b>: as legendas em outros formatos viram SRT, que quase todo aparelho, TV e programa lê. Itálico, negrito, sublinhado e a legenda posicionada no alto (<code>{\\an8}</code>) vão junto; na SubStation, um estilo em itálico também. Cores, fontes, tamanhos, posições exatas, karaokê e desenhos se perdem. O original fica ao lado, com a extensão dele, ou vai para a Lixeira, como você escolher.</li>
  <li><b>Gravar em UTF-8</b> (ligada por padrão): legendas antigas em outras codificações passam para UTF-8, e acentos deixam de virar símbolos estranhos. A codificação é deduzida pelo idioma no nome do arquivo (<code>.ru</code> é Windows-1251, <code>.pl</code> é Windows-1250…) ou, sem idioma, pelo próprio texto, do jeito que os navegadores fazem (ocidental, Europa Central, cirílica, grega, turca, hebraica, árabe, japonesa, chinesa, coreana…). Sem essa opção, uma legenda editada continua na codificação que tinha.</li>
  <li><b>Tirar propagandas e créditos</b>: tira as linhas com avisos de sites de legenda (em qualquer ponto do filme) e, só no começo e no fim, endereços de sites e créditos de quem fez, sincronizou ou traduziu a legenda (<code>Legendas por…</code>, <code>Tradução:</code> com os nomes embaixo). Uma frase que só menciona um site, no meio de uma fala, fica.</li>
  <li><b>Tirar marcações para surdos</b>: tira sons e descrições entre colchetes (<code>[música]</code>, <code>[risos]</code>); entre parênteses quando estão em maiúsculas, sozinhos e curtos na linha, ou antes da fala (<code>(Suspira)</code>); nomes de quem fala, em maiúsculas, antes de dois-pontos (<code>JOÃO: Onde você estava?</code>); e linhas só de notas musicais. Quando sobra só uma fala de um diálogo, o travessão dela sai também.</li>
  <li><b>Atrasar ou adiantar</b>: segundos somados a todos os tempos (positivo atrasa, negativo adianta; aceita décimos, como <code>-1,5</code>). Linhas que ficariam antes do começo do vídeo saem.</li>
  <li><b>Taxa de quadros</b>: para a legenda que começa certa e vai se atrasando ou adiantando aos poucos. Ela foi feita para outra versão do vídeo (cinema e Blu-ray em 23,976 quadros por segundo, TV europeia em 25). Escolha de qual taxa para qual: os tempos são esticados ou encolhidos na mesma proporção.</li>
  <li><b>Extrair legendas de vídeos MKV</b>: as legendas de texto (SRT, ASS, VTT) de dentro do vídeo viram arquivos ao lado dele, com o nome do vídeo, o idioma da faixa e as marcas <code>.forced</code> e <code>.sdh</code> quando a faixa diz (<code>Filme.pt-BR.forced.srt</code>). Em <b>Idiomas</b>, escolha quais (<code>pt-BR, en</code>); vazio, são todas. Com <b>Converter para SRT</b>, saem em SRT; as limpezas também valem para elas, mas os tempos não mudam, porque a faixa já está no tempo do vídeo. O vídeo não é alterado.</li>
</ul>
<p><b>Limitações:</b></p>
<ul>
  <li><b>Legendas em imagem</b> (PGS dos Blu-ray, VobSub dos DVD, DVB) não são texto: não podem ser extraídas nem convertidas, porque seria preciso reconhecer as letras de cada imagem. A lista diz quantas dessas há em cada vídeo.</li>
  <li>A extração lê o <b>vídeo inteiro</b> (a legenda está espalhada pelo arquivo): num HD externo, um filme de 20 GB leva alguns minutos. Há andamento e o botão Parar. Só vídeos MKV e WebM: legendas dentro de MP4 e AVI não são extraídas.</li>
  <li>A conversão para SRT perde o que o SRT não tem: cores, fontes, posições exatas, efeitos e karaokê. Uma legenda ASS cheia de letreiros posicionados fica com todos eles como falas comuns, embaixo.</li>
  <li>A <b>codificação</b> de uma legenda antiga sem idioma no nome é um palpite feito pelo texto: uma legenda muito curta, ou numa codificação parecida com outra (como a turca e a ocidental), pode sair errada. Desfazer volta o arquivo original.</li>
  <li>As limpezas seguem padrões, não entendem o texto: uma fala inteira entre parênteses e curta, ou um nome em maiúsculas antes de dois-pontos, também sai; um som descrito em minúsculas no meio da fala fica. Legendas escritas todas em maiúsculas só perdem o que está entre colchetes ou sozinho entre parênteses. Os créditos são procurados em português, inglês e espanhol.</li>
  <li>Uma legenda que só tem propaganda ou créditos não é esvaziada: fica como está, com aviso.</li>
  <li>Uma legenda <b>MicroDVD</b> marca os tempos em quadros: sem a taxa de quadros nela (<code>{1}{1}23.976</code>) ou num vídeo ao lado com o mesmo começo de nome, ela não pode ser convertida nem ter os tempos mudados, e ganha a marca <b>sem quadros/s</b>.</li>
  <li>SAMI (<code>.smi</code>) com vários idiomas: só o primeiro é convertido. Um SAMI só é limpo ou mudado de tempo quando é convertido para SRT.</li>
  <li>Uma legenda editada é gravada de novo inteira, na forma padrão do formato: a numeração das falas, linhas em branco a mais e finais de linha misturados podem mudar, sem mudar o que aparece na tela.</li>
</ul>`,
  },
  {
    id: "preview",
    title: "Pré-visualização e conflitos",
    html: `
<p>A coluna <b>Novo nome</b> mostra o resultado das regras na hora. Nas linhas que mudam:</p>
<ul>
  <li>no <b>Nome atual</b>, o que vai sair aparece <span class="del">em vermelho, riscado</span>;</li>
  <li>no <b>Novo nome</b>, o que entra aparece <span class="ins">em azul</span>;</li>
  <li>o que só mudou de lugar (o autor que passou para a frente do título, por exemplo) aparece <span class="mov">em roxo, sublinhado com pontinhos</span>, nos dois lados.</li>
  <li>um arquivo que vai mudar de pasta ganha um ícone de pasta no novo nome, e a coluna <b>Pasta</b> mostra, em azul, a pasta completa para onde ele vai (<code>→ ~/Música/Artista/Álbum (2019)</code>), no mesmo formato da pasta atual dos outros arquivos.</li>
  <li>com uma regra de busca ligada (filme, série, música, livro, quadrinho), um arquivo que ela não trata (um <code>.zip</code> na pasta da série, por exemplo) ganha a etiqueta cinza <b>fora da regra</b>; passe o mouse para ver o motivo. A linha continua normal: dá para renomeá-lo à mão, mas a busca não vai mexer nele.</li>
</ul>
<p>Na primeira coluna, ● indica que o arquivo será renomeado, <span class="bad">!</span> vermelho indica um conflito e <span class="warn">!</span> amarelo indica um aviso. Passe o mouse para ver o motivo.</p>
<h4>Editar à mão</h4>
<p>Clique duas vezes no novo nome (ou selecione um arquivo e aperte <kbd>F2</kbd>) para escrever o nome que quiser. <kbd>Enter</kbd> confirma e <kbd>Esc</kbd> cancela. Um nome editado à mão ignora as regras, mas a pasta para onde elas levam o arquivo (a da série, a do filme) continua valendo; ↺ volta a usar as regras.</p>
<h4>Pastas antigas que ficam com arquivos</h4>
<p>Quando as regras dão um nome novo à pasta de uma série, de um filme, de um álbum, de um autor ou de uma série de quadrinhos, a pasta nova é criada <b>ao lado</b> da antiga, e os arquivos passam para ela. A pasta antiga que ficar vazia é apagada. Se ainda ficarem arquivos nela (extras, imagens, um arquivo em conflito, um arquivo fora da lista), ela não é apagada: passa a se chamar como a nova, com <code>(arquivos adicionais)</code> no fim, e as duas aparecem juntas. Por exemplo, <code>Nome do Filme.1999.1080p.BluRay</code> com um <code>sample.mkv</code> vira <code>Nome do Filme (1999) [tmdbid-12345] (arquivos adicionais)</code>, ao lado de <code>Nome do Filme (1999) [tmdbid-12345]</code>.</p>
<ul>
  <li>Antes de renomear, a barra de baixo mostra, em amarelo, <b>pasta(s) com sobras</b> (passe o mouse para ver quais), e a confirmação diz qual pasta e quantos arquivos ficam nela, mesmo com a confirmação desligada.</li>
  <li><b>Desfazer</b> devolve os arquivos e o nome antigo da pasta.</li>
  <li>A pasta pessoal, Downloads, Documentos, Vídeos, Música, Imagens, a Área de trabalho e o topo de um disco nunca são renomeados.</li>
  <li>Uma pasta que vira duas (<code>Título do Livro</code> → <code>Autor/Título do Livro</code>) fica com o nome que tem: não há uma pasta nova só ao lado dela. O mesmo vale para uma pasta de onde os arquivos vão para lugares diferentes (uma pasta com músicas de vários artistas).</li>
  <li>Um filme só ganha a pasta nova ao lado quando a pasta onde está tem o nome dele (com ou sem marcas como 1080p) ou do vídeo, ou quando ela só tem o filme e o que o acompanha: legendas, imagens, <code>.nfo</code>, <code>.txt</code>, extras e propaganda do lançamento. Uma pasta com outro vídeo, um documento ou uma planilha não conta: a pasta do filme é criada dentro dela.</li>
</ul>
<h4>Conflitos</h4>
<p>Arquivos com conflito não são renomeados. Os motivos são:</p>
<ul>
  <li>nome vazio, ou contendo <code>/</code>;</li>
  <li>nome com mais de 255 bytes (no Windows, mais de 255 caracteres);</li>
  <li>dois arquivos ficariam com o mesmo nome na mesma pasta;</li>
  <li>já existe um arquivo com esse nome fora da lista (nada é sobrescrito);</li>
  <li>no Windows: os caracteres <code>\\ : * ? " &lt; &gt; |</code>, ou ponto ou espaço no fim do nome.</li>
</ul>
<p>Em outros sistemas, esses caracteres do Windows só geram um aviso amarelo, desligável nas Opções. No Windows, no macOS e em discos que não diferenciam maiúsculas (exFAT, FAT, NTFS, como pendrives), nomes que só diferem em maiúsculas contam como iguais.</p>
<p><b>Exportar lista</b>, no rodapé, salva a lista como está na tela (pasta, nome atual, novo nome, pasta para onde vai, situação e problema) num arquivo CSV, que abre em qualquer planilha. Serve para conferir com calma um lote grande antes de renomear.</p>
<p>Quando há o que falta (episódios, edições, faixas, filmes ou volumes), o rodapé mostra o total, com uma caixa ao lado: <b>desmarcada</b>, as linhas apagadas somem da lista, para ver só os seus arquivos; <b>marcada</b>, elas voltam. Nada é buscado de novo, e o total e a exportação continuam iguais. A escolha fica salva.</p>
`,
  },
  {
    id: "identical",
    title: "Cópias idênticas",
    html: `
<p>Depois que você adiciona arquivos, o programa procura, em segundo plano, arquivos da lista com <b>conteúdo idêntico</b>, mesmo que tenham nomes diferentes. Nada é apagado nem alterado: é só um aviso.</p>
<ul>
  <li>Arquivos com cópia ganham uma etiqueta com um <b>número de grupo</b> ao lado do nome: arquivos com o mesmo número são idênticos entre si, mesmo com nomes diferentes.</li>
  <li><b>Selecione um arquivo</b> e as cópias dele ficam destacadas na lista. Passar o mouse sobre a etiqueta mostra os nomes das outras cópias.</li>
  <li>O rodapé mostra quantos arquivos têm cópia. <b>Clique nele</b> para ver só esses arquivos, com as cópias lado a lado; clique de novo para ver todos. Daí você pode removê-los da lista ou renomeá-los à parte.</li>
  <li>Quando duas cópias iriam ficar com o mesmo nome, o conflito avisa que os arquivos são idênticos.</li>
  <li>Quando o <b>mesmo arquivo já está no destino</b> com o nome novo (um episódio copiado de novo para a biblioteca, por exemplo), ele não é movido nem copiado, não ganha <code>(2)</code> e não ganha <code>.nfo</code> nem imagens: fica onde está, marcado <b>já no destino</b>. Para isso o programa compara o tamanho e pedaços do começo, do meio e do fim dos dois arquivos, sem ler tudo.</li>
</ul>
<p>A busca é feita em etapas para ser rápida: só arquivos do mesmo tamanho são comparados; depois, só o começo e o fim; o arquivo inteiro só é lido quando tudo isso coincide. Com arquivos grandes, o rodapé mostra o progresso. Arquivos vazios, pastas e atalhos (links simbólicos) ficam de fora.</p>
<h4>Músicas repetidas</h4>
<p>Além das cópias idênticas, o programa acha a <b>mesma música em arquivos diferentes</b>: um MP3 e um FLAC da mesma faixa, ou uma música no seu álbum e de novo numa coletânea. Elas ganham uma etiqueta com contorno, <b>♪</b> e o número do grupo (passe o mouse para ver quais são as outras), e o rodapé mostra <b>N música(s) repetida(s)</b>: clique para ver só elas, agrupadas. Nada é apagado nem alterado.</p>
<ul>
  <li>Contam como a mesma música: mesmo <b>título</b> e mesmo <b>artista</b> nas tags, sem diferença de maiúsculas, acentos e pontuação, e sem o que está entre parênteses ou colchetes (<code>(Remaster 2011)</code>); participações (<code>feat.</code>) não contam. A <b>duração</b> precisa ser a mesma, com até 3 segundos de diferença.</li>
  <li>Cópias idênticas de um mesmo arquivo já aparecem como cópias; só entram aqui quando há também outro arquivo da mesma música.</li>
</ul>
<p><b>Limitações:</b> só valem as tags, não o som. Músicas sem título, sem artista ou sem duração ficam de fora; tags erradas geram falsos alarmes ou deixam repetidas passarem. Uma versão ao vivo ou remixada com o mesmo título e quase a mesma duração conta como a mesma música, e a mesma gravação com títulos escritos de jeitos diferentes (<code>Pt. 1</code> e <code>Part One</code>) não é reconhecida. Na primeira vez, as tags de cada música da lista são lidas, o que demora um pouco em pastas grandes.</p>
<h4>Filmes, episódios, quadrinhos e livros repetidos</h4>
<p>Na mesma busca, o programa acha o <b>mesmo filme, episódio, quadrinho ou livro em arquivos diferentes</b>: um filme em 4K e em 1080p, uma edição em CBR e em CBZ, um livro em EPUB e em PDF. Eles ganham uma etiqueta <b>≡</b> com o número do grupo, e o que vale a pena manter ganha <b>★</b>. Passe o mouse para ver os outros arquivos, a resolução e o codec de cada vídeo, o tamanho de cada um e por que aquele é o melhor. O rodapé soma tudo em <b>N arquivo(s) repetido(s)</b> (junto com as músicas): clique para ver só eles, agrupados. Nada é apagado nem alterado; para ficar só com o melhor, selecione os outros e remova-os ou apague-os você mesmo.</p>
<ul>
  <li><b>Filmes</b>: mesmo título e ano no nome (<code>Filme.2010.1080p…</code> e <code>Filme (2010)</code>), ou o mesmo <code>[tmdbid-…]</code>. Sem ano no nome, não entra, porque poderia ser outra versão. Trailers, amostras e extras (<code>-trailer</code>, <code>-sample</code>, pastas <code>Extras</code>, <code>Bonus</code>…) e o que vem depois do ano com travessão (<code>Filme (2010) - Making Of</code>) não contam como o filme. O melhor é o de maior resolução e, com a mesma, o maior arquivo.</li>
  <li><b>Episódios</b>: mesma série (no nome, ou na pasta acima da pasta da temporada), mesma temporada e episódio (ou data, ou número absoluto); as partes de um episódio (<code>Parte 1</code>, <code>Parte 2</code>) ficam separadas. O melhor, como nos filmes.</li>
  <li><b>Quadrinhos</b>: mesma série, volume e número, do <code>ComicInfo.xml</code> ou do nome. O melhor é o maior, que costuma ter as páginas mais nítidas; com tamanho parecido, o CBZ.</li>
  <li><b>Livros</b>: mesmo ISBN e título nos dados do livro, ou as mesmas palavras no nome (em qualquer ordem: <code>Autor - Título</code> e <code>Título - Autor</code>) em <b>formatos diferentes</b>. O melhor é o formato mais prático: EPUB, depois AZW3, MOBI, FB2 e PDF.</li>
</ul>
<p><b>Limitações:</b> tudo vem do nome e dos dados dentro dos arquivos, não do conteúdo: nomes enganosos geram falsos alarmes ou deixam repetidos passarem. Dois arquivos do mesmo formato com o mesmo nome em pastas diferentes só contam como o mesmo livro se o ISBN e o título baterem (documentos como contas mensais costumam ter o mesmo nome). A resolução só é lida de vídeos MKV, MP4, AVI e outros formatos comuns; sem ela, vale o tamanho. "Melhor" é uma regra simples: um arquivo maior não é sempre melhor, e duas versões diferentes do mesmo filme (uma edição estendida, por exemplo) aparecem como repetidas.</p>
<h4>Imagens parecidas</h4>
<p>Depois disso, o programa compara as <b>imagens</b> da lista e acha as que se parecem: a mesma foto em outro tamanho ou formato, recomprimida ou com pequenas edições (brilho, um texto por cima), e fotos tiradas em sequência. Elas ganham uma etiqueta com contorno, um ícone de imagem e o número do grupo (passe o mouse para ver quais são as outras), e o rodapé mostra <b>N imagem(ns) parecida(s)</b>: clique para ver só elas, agrupadas. Nada é apagado nem alterado.</p>
<ul>
  <li>Cada imagem vira uma "impressão" do desenho dela, tirada de uma cópia bem pequena em tons de cinza, já virada como a foto aparece. Imagens com impressões quase iguais ficam no mesmo grupo; uma imagem parecida com duas outras junta as três.</li>
  <li>Formatos: JPEG, PNG, WebP, GIF (o primeiro quadro), BMP e TIFF. HEIC e arquivos RAW de câmera só entram quando trazem uma miniatura em JPEG por dentro (quase todo RAW traz; o HEIC quase nunca).</li>
  <li>Cópias idênticas de um mesmo arquivo já aparecem como cópias; só entram aqui quando há também outra imagem parecida.</li>
  <li>As impressões ficam guardadas na pasta de cache do programa: da próxima vez, só as imagens novas ou alteradas são lidas. Uma impressão que não é usada por 90 dias é esquecida.</li>
</ul>
<p><b>Limitações:</b> conta só a forma geral da imagem, não o que ela mostra. Uma foto <b>recortada</b>, girada à mão ou espelhada não é reconhecida, e duas imagens diferentes com a mesma composição (capturas de tela do mesmo programa, páginas de texto, céus) podem ser dadas como parecidas. Imagens de uma cor só ficam de fora. Na primeira vez, cada imagem é lida inteira: num HD externo, alguns milhares de fotos levam minutos (cerca de 2 minutos para 3.700 fotos), com o progresso no rodapé.</p>
<h4>Comparar e mandar para a Lixeira</h4>
<p>Com o filtro de <b>imagens parecidas</b> ou de <b>cópias idênticas</b> ligado, o rodapé mostra <b>Comparar</b>; clicar duas vezes na etiqueta de grupo de uma linha também abre a comparação naquele grupo. A janela mostra um grupo por vez, lado a lado:</p>
<ul>
  <li>Cada arquivo aparece com a imagem, o nome, a pasta, o tamanho em pixels e em bytes, e a data em que a foto foi tirada (ou, sem ela, a da última modificação). O de mais pixels (ou, empatando, o maior arquivo) ganha o selo <b>★ maior</b>, e o mais antigo, <b>mais antiga</b>.</li>
  <li>Clique numa imagem para vê-la grande; as setas passam pelas imagens do grupo (vendo grande) ou pelos grupos. <b>Esc</b> volta ou fecha.</li>
  <li>Marque <b>Mandar para a Lixeira</b> nos arquivos que não quer, em quantos grupos quiser. <b>Manter só a maior</b> marca todos do grupo menos o maior.</li>
  <li>Nada sai do lugar até você clicar em <b>Mover para a Lixeira</b> e confirmar. Se em algum grupo todos estiverem marcados, a confirmação avisa. Os arquivos vão para a <b>Lixeira do sistema</b> (de onde podem ser recuperados até ela ser esvaziada) e saem da lista; os grupos são refeitos.</li>
</ul>
<p><b>Limitações:</b> mandar para a Lixeira não entra no Histórico: para trazer um arquivo de volta, use a Lixeira do sistema (no macOS, arraste-o da Lixeira para uma pasta: o <b>Colocar de Volta</b> do Finder não aparece para ele). Arquivos que não são imagens (cópias idênticas de vídeos, músicas) aparecem sem imagem, só com os dados. Num disco sem Lixeira (alguns pendrives e discos de rede), o arquivo fica onde está e o programa avisa.</p>`,
  },
  {
    id: "r-rom",
    title: "Jogo",
    sub: true,
    html: `
<p>Dá a <b>ROMs e imagens de disco</b> o nome que o projeto de preservação dá a cada uma, <b>identificando o arquivo pelo conteúdo</b>. Funciona com <b>DATs</b>: arquivos .dat ou .xml (formato Logiqx) que listam os jogos de um sistema, com o tamanho e os códigos (CRC32, MD5 e SHA-1) de cada arquivo. O Renome <b>não traz DATs nem jogos</b>: você baixa os DATs do projeto que usa. Ele serve para organizar arquivos que você já tem.</p>
<h4>Como usar</h4>
<ol>
  <li>Adicione os arquivos (ou a pasta das ROMs) à lista, como de costume: arrastando, pela pasta ou pelo ícone de adicionar.</li>
  <li>Escolha a regra <b>Jogo</b> no menu <b>+ Regra</b> e, no card, <b>adicione os DATs</b> (um arquivo, vários, ou uma pasta com eles).</li>
  <li>Clique em <b>Examinar</b>. O Renome lê os arquivos (com progresso e botão <b>Parar</b>) e a lista mostra, para cada um, o novo nome e as etiquetas do que ele é: o DAT em que foi identificado, <b>desconhecido</b>, <b>repetido</b>, o estado do jogo…</li>
  <li>Confira a prévia e clique em <b>Renomear</b>. Tudo vai para o <b>Histórico</b> e pode ser desfeito. Se a lista mudar (arquivos novos), examine de novo: o que já foi lido fica guardado e não é lido outra vez.</li>
</ol>
<h4>O card</h4>
<p>O card segue a ordem do trabalho: <b>Nome</b> (os modelos do nome e a opção de empacotar em zip), <b>Pastas</b> (onde cada jogo fica ao mover ou copiar para outra pasta), <b>DATs</b>, <b>Filtros</b> (quais jogos e arquivos contam; embaixo, recolhidas, as <b>Opções de leitura</b>), <b>Identificação</b> (o botão <b>Examinar</b> e, depois dele, <b>Ver relatório</b>) e <b>Ferramentas</b>, que abrem janelas próprias e não mudam a regra. Cada janela de ferramenta diz no alto o que faz, tem os campos no meio e, embaixo, <b>Fechar</b> e o botão da ação; enquanto trabalha, mostra o andamento e o botão <b>Parar</b>. <kbd>Esc</kbd> fecha a janela.</p>
<h4>A lista de DATs</h4>
<p>O card mostra os DATs pelo nome (o caminho completo aparece na dica), com quantos jogos cada um tem e o total no alto. A lista rola sozinha e tem <b>busca</b> por nome. Cada linha tem um botão para <b>tirar da lista</b>, e <b>Remover todos</b> limpa tudo. Ao adicionar uma <b>pasta</b>, os DATs que ela tem entram um a um (o aviso diz quantos), para você tirar os que não interessam. Um arquivo que sumiu aparece como <b>não encontrado</b>, e um que não é DAT diz por quê.</p>
<h4>Onde conseguir DATs</h4>
<p>Os DATs são feitos e mantidos pelos projetos de preservação, não pelo Renome, e o Renome não os baixa: pegue-os no projeto e adicione o arquivo ou a pasta ao cartão. Cada site tem as suas regras de uso, então leia-as. Alguns pontos de partida:</p>
<ul>
<li><b>No-Intro</b> (consoles de cartucho e portáteis): <code>https://no-intro.org</code>, os DATs saem do <code>https://datomatic.no-intro.org</code></li>
<li><b>Redump</b> (discos): <code>http://redump.org/</code></li>
<li><b>TOSEC</b> (computadores e outros): <code>https://www.tosecdev.org/downloads</code></li>
<li><b>MAME</b> (arcade): <code>https://www.mamedev.org</code> and <code>https://github.com/mamedev/mame</code>; os pacotes de DATs do <b>progetto-SNAPS</b>: <code>https://www.progettosnaps.net/dats/</code>; <b>Pleasuredome</b>: <code>https://www.pleasuredome.org.uk</code></li>
<li><b>FinalBurn Neo</b>: <code>https://github.com/finalburnneo/FBNeo</code> (a pasta <code>dats</code>)</li>
<li><b>libretro-database</b> (muitos sistemas): <code>https://github.com/libretro/libretro-database</code> (as pastas <code>dat</code> e <code>metadat</code>)</li>
<li><b>Total DOS Collection</b> (DOS): <code>http://www.totaldoscollection.org/nugnugnug/</code></li>
<li><b>ADVANsCEne</b> (listas de portáteis da cena): <code>https://www.advanscene.com</code></li>
</ul>
<h4>Como identifica</h4>
<p>Só o <b>conteúdo</b> identifica: o tamanho e os códigos do arquivo são comparados com os do DAT. O nome do arquivo nunca decide (serve só de pista, no relatório, para dizer que um arquivo desconhecido tem o nome de um item, mas outro tamanho ou outro conteúdo). Arquivos dentro de <b>zip, 7z e RAR</b> são lidos por dentro; um compactado que tem <b>todos</b> os arquivos de um jogo, e nada além, recebe o nome do jogo (o nome dos arquivos dentro dele é conferido: se diferir do DAT, o botão <b>Corrigir nomes nos compactados</b> os regrava). Só se lê o que pode combinar: um arquivo cujo tamanho nenhum item tem nem é aberto. O que já foi lido fica guardado enquanto o tamanho e a data do arquivo não mudam; <b>Ler tudo de novo</b> ignora o guardado.</p>
<h4>O estado de cada jogo</h4>
<p>Tudo é conferido sempre: nomes (e maiúsculas), tamanhos, conteúdo, itens que faltam e arquivos que sobram. Não há o que ligar ou desligar: a <b>prévia</b> é o controle. Cada arquivo mostra, além do DAT, o estado do jogo:</p>
<ul>
  <li><b>Identificado</b>: recebe o nome do DAT (o modelo <code>{file}</code> é o nome do item; também há <code>{game}</code>, <code>{description}</code>, <code>{year}</code>, <code>{maker}</code>, <code>{parent}</code>, <code>{system}</code>, <code>{title}</code> (o nome sem as etiquetas), <code>{letter}</code> (a primeira letra, <code>#</code> para número), <code>{region}</code> (a primeira etiqueta que não é lista de idiomas) e <code>{languages}</code>; num <i>nome</i> um <code>/</code> vira <code>_</code>: para <b>pastas</b> use o campo <i>Pastas</i>, logo abaixo; <code>{item}</code> e <code>{ext}</code>). Se o jogo tem outros arquivos que não estão na lista, a etiqueta <b>jogo incompleto: faltam N</b> avisa.</li>
  <li><b>Incompleto: faltam N</b> (um compactado com parte de um jogo) e <b>com sobras: N</b> (um compactado com arquivos que o DAT não conhece): <b>não são renomeados</b> e, ao enviar para outra pasta, <b>ficam onde estão</b> até você clicar na etiqueta. A confirmação antes de renomear diz quantos são.</li>
  <li><b>Desconhecido</b>, <b>mais de um jogo</b> (nenhum nome decide) ou <b>ilegível</b>: não são renomeados.</li>
  <li><b>Repetido</b>: tem o mesmo conteúdo de outro arquivo da lista, que recebe o nome; este fica como está.</li>
  <li>Arquivos <b>ignorados</b> (a lista de nomes ignorados, como <code>*.nfo</code>, ou as extensões escolhidas) ficam de fora. Sem examinar, nada muda.</li>
</ul>
<p>Itens que ninguém conseguiu copiar (<b>sem dump</b>) nunca contam como faltantes, e um arquivo que bate com um item marcado como <b>dump ruim</b> é avisado. Dá para filtrar por <b>sistema</b> (parte do nome do DAT).</p>
<h4>Quais jogos olhar (filtro)</h4>
<p>O campo <b>Jogos a olhar</b> do card limita os DATs a parte dos jogos, um termo por linha: um <b>texto</b> no nome, uma <b>/expressão/</b> (expressão regular) ou <code>region:Europe</code> (a etiqueta entre parênteses do nome, como em <code>(Europe, USA)</code>). Um <code>-</code> na frente <b>tira</b> o que o termo pega. O jogo fica se casa com algum termo que inclui (ou se não há nenhum) e com nenhum que tira. Os jogos que não passam <b>deixam de contar</b>: não aparecem como faltantes e <b>não dão nome</b> a arquivos (um arquivo deles fica como desconhecido, onde está). No CLI: <code>--filter</code>, quantas vezes quiser.</p>
<p>Mais termos: <code>lang:Pt</code> (um código de idioma numa etiqueta como <code>(En,Pt)</code>), <code>category:demo</code> (também <code>beta</code>, <code>proto</code>, <code>sample</code>, <code>unlicensed</code>, <code>homebrew</code>, <code>aftermarket</code>, <code>pirate</code>, <code>debug</code>, <code>program</code>, <code>bios</code>, <code>device</code>, <code>baddump</code>, <code>promo</code>, <code>hack</code>, <code>translation</code>, <code>rerelease</code>) e <code>only:retail</code>, que tira todos esses tipos de uma vez. <b>Um jogo de cada família</b>: uma linha <code>single</code> deixa só o melhor jogo de cada pai e seus clones (num DAT sem pais, a família é dada pelo título). O melhor é o que as linhas <code>prefer:</code> mais gostam, na ordem em que estão escritas: <code>prefer:region:Europe,USA</code> (o primeiro é melhor), <code>prefer:lang:Pt,En</code>, <code>prefer:newest</code>, <code>prefer:oldest</code>, <code>prefer:verified</code>, <code>prefer:good</code> (sem dump ruim), <code>prefer:retail</code>, <code>prefer:parent</code> e <code>prefer:/expressão/</code>. Em empate, fica o primeiro do DAT. Os tipos são lidos das etiquetas como os projetos de preservação as escrevem, nas três convenções (nomes por extenso, nomes datados e códigos curtos) e com as variações de cada uma: <code>demo</code> pega <code>(Demo)</code>, <code>(Demo 2)</code>, <code>(Trade Demo)</code>, <code>(Kiosk)</code>, <code>(Taikenban)</code>, <code>(Trial)</code>, <code>(demo-kiosk)</code> e <code>[Demo]</code>, mas não <i>Demolition</i>, porque só conta a palavra inteira dentro de uma etiqueta. <b>Limite:</b> uma etiqueta que é outro título e contém uma dessas palavras (um disco bônus chamado “… Taikenban”, por exemplo) também conta como desse tipo.</p>
<h4>Empacotar cada jogo em um zip</h4>
<p>Com a opção <b>Empacotar cada jogo</b> no formato zip, depois de renomear, cada jogo que tem <b>todos</b> os seus arquivos na lista vira um zip com o nome do jogo (o modelo do compactado), com os itens dentro pelos nomes do DAT; um jogo de um arquivo só também vira zip. O zip é sempre escrito igual (mesma ordem, mesma data, sem extras), escrito e <b>conferido de ponta a ponta</b> antes de os arquivos saírem da pasta, e entra no <b>Histórico</b>: <b>desfazer devolve os arquivos</b> como eram (com a data deles) e apaga o zip. Se o zip mudou depois, ou outro arquivo ocupa o lugar de um dos arquivos, o desfazer não mexe em nada e avisa. Jogos incompletos não viram zip. O zip não é idêntico, byte a byte, aos de outros programas de preservação. Nos outros formatos (zip com Zstandard, 7z, pasta), o zip é feito e depois convertido, como os compactados (veja abaixo).</p>
<h4>Pastas: outra pasta, por DAT e por modelo</h4>
<p>Com <b>Mover</b> ou <b>Copiar para outra pasta</b> (ao lado do botão Renomear), os arquivos identificados vão para o destino, e a opção <b>Em uma pasta com o nome do DAT</b> separa cada sistema numa pasta. Um arquivo que o DAT <b>não identificou</b> (ou que ainda não foi examinado), e um compactado <b>incompleto ou com sobras</b>, <b>não vão sozinhos</b>: ficam onde estão, com a etiqueta do que são, e a confirmação conta quantos. Clique na etiqueta para enviá-los mesmo assim, com o nome que têm. Um arquivo que já está certo e no lugar não precisa de nada.</p>
<p><b>Pastas por modelo.</b> O campo <i>Pastas</i> da regra (<code>rename --to PASTA --folders MODELO</code>) põe cada jogo nas pastas que o modelo diz, níveis separados por <code>/</code>, em vez da pasta do DAT: <code>{region}/{letter}</code> dá, por exemplo, <code>USA/A/…</code>. Campos: <code>{system}</code>, <code>{game}</code>, <code>{title}</code>, <code>{letter}</code>, <code>{region}</code> e <code>{languages}</code>.</p>
<h4>Relatório</h4>
<p>O botão <b>Ver relatório</b>, no card, abre o que o último exame encontrou, com um resumo no alto (completos, incompletos, ausentes, desconhecidos, repetidos). Cada <b>jogo</b> é um bloco: o nome, a situação, a pasta (uma vez só) e os itens, cada um <b>presente</b>, <b>faltando</b> (com o tamanho e os códigos para procurá-lo) ou <b>sobrando</b> no compactado. Os <b>desconhecidos</b>, os <b>repetidos</b> e os <b>outros</b> (os que cabem em mais de um jogo, os que não puderam ser lidos, os ignorados) vêm <b>agrupados por pasta</b>: o caminho aparece uma vez e, embaixo, só os nomes. O botão <b>Exportar relatório</b> grava o que está na tela em <b>TXT</b> (blocos por jogo, arquivos por pasta), <b>CSV</b> (uma linha por arquivo, com a pasta em uma coluna) ou <b>JSON</b>. As listas dos jogos presentes e dos faltantes também podem ser gravadas, com ou sem a descrição. O relatório só mostra: a renomeação é feita pela lista. O relatório mostra só os <b>DATs que têm algum jogo com arquivo na lista</b>, cada um com os seus números; <b>abra um DAT</b> (um por vez) para ver os jogos, <b>100 por vez</b> (<b>Mostrar mais</b>, até 500 na tela), com uma <b>busca</b> por nome. Os DATs sem nenhum arquivo na lista não são listados nem contados (aparece só uma linha com quantos são); marcados por padrão: <b>Completos</b> e <b>Incompletos</b>. Os jogos <b>ausentes</b> mostram só o nome e quantos arquivos têm; o tamanho e os códigos para procurar só aparecem nos arquivos que faltam de um jogo <b>incompleto</b>. A exportação é <b>completa</b> (não só a página) e é gravada um DAT por vez, com o andamento.</p>
<p><b>Salvar DAT do que falta</b> (no relatório): escreve, numa pasta que você escolhe, um DAT por DAT com algo faltando, só com os jogos incompletos ou ausentes e, neles, só os arquivos que não foram achados (os sem dump não entram: ninguém os tem). Serve para procurar o que falta em outras fontes, ou para usar como DAT no próprio Renome. Na linha de comando: <code>rom fixdat</code>.</p>
<h4>Cabeçalhos de ROM e imagens CHD</h4>
<p>Algumas ROMs têm, na frente, um <b>cabeçalho</b> que os DATs não contam (o do formato iNES do NES e o do disco do Famicom, o do Atari 7800 e o do Lynx, e os blocos de 512 bytes de copiadores antigos, como os do Super Nintendo e do PC Engine). Se um arquivo não casa com nenhum item, o Renome tenta de novo <b>sem o cabeçalho</b>; se o resto casa, o arquivo é identificado e <b>renomeado</b> como de costume, e uma <b>reconstrução</b> grava o conjunto com o arquivo <b>sem o cabeçalho</b>, como o DAT conta (a partir de uma cópia: o original nunca muda). Para outros sistemas, o campo <b>Cabeçalhos de outros sistemas</b> do card (nas <i>Opções de leitura</i>) aceita uma regra por linha, além das que o programa já conhece: <code>sig 4e45531a 16</code> (o arquivo começa com esses bytes; o cabeçalho tem 16) ou <code>size 1024 512 512</code> (o tamanho sobra 512 ao dividir por 1024; o cabeçalho tem 512); <code>#</code> começa um comentário. Na linha de comando: <code>--header-rule</code>.</p>
<p>Isso vale também para ROMs <b>dentro de zip, 7z e RAR</b>. Duas outras formas de a ROM diferir do DAT são tratadas do mesmo jeito: uma imagem de <b>Nintendo 64</b> com os bytes em outra ordem (<code>.v64</code>, com os pares trocados, ou <code>.n64</code>, com cada palavra invertida) é reconhecida pelos primeiros bytes e identificada como a do DAT (que traz a ordem <code>.z64</code>); ela é <b>renomeada mantendo a própria extensão</b> (porque o conteúdo não é o de um <code>.z64</code>), e uma <b>reconstrução</b> grava o conjunto com a imagem na ordem do DAT. E uma ROM <b>cortada no fim</b> (as de DS e GBA com o espaço vazio removido, chamadas <i>trimmed</i>) é identificada quando, preenchida até a próxima potência de dois com <code>FF</code> ou <code>00</code>, vira a do DAT: o arquivo continua como está ao renomear, e a reconstrução o grava inteiro. <b>Limites</b>: o preenchimento só é tentado até potências de dois que o DAT tem, até oito vezes o tamanho do arquivo, e só com <code>FF</code> e <code>00</code>; a ordem de bytes só é reconhecida no Nintendo 64.</p>
<p>Imagens de disco <b>CHD</b> (versões 3, 4 e 5) são identificadas só pelo <b>cabeçalho</b>, que guarda o SHA-1 que os DATs listam: sem ler gigabytes. Um CHD de versão mais antiga é dado como ilegível. O nome vem do item do DAT, com <code>.chd</code>. Os conjuntos reconstruídos <b>copiam</b> os CHDs que acham. Para <b>criar</b>, <b>conferir</b>, <b>desmontar</b> e <b>recomprimir</b> CHDs, veja <i>Imagens CHD</i> abaixo.</p>
<p><b>Compactados com a extensão errada.</b> Um arquivo compactado é lido como o que os seus <b>primeiros bytes</b> dizem, não pela extensão: um <code>.zip</code> que é 7z, ou um ZIP, 7z ou RAR com outra extensão, é aberto e identificado. Um arquivo comum que só começa como um compactado é lido como arquivo comum. O compactado mantém o nome: o Renome não troca extensões.</p>
<h4>Opções de leitura</h4>
<p>Ficam recolhidas embaixo dos filtros, e abrem sozinhas quando alguma está em uso: <b>Reler tudo e conferir a integridade</b> não usa o que ficou guardado das leituras anteriores (mais lento) e acusa o dano silencioso (veja abaixo); <b>Poupar o computador</b> (<code>--gentle</code>) lê um arquivo por vez, com prioridade baixa, e o computador continua livre para outros usos; e <b>Cabeçalhos de outros sistemas</b>, explicado acima.</p>
<h4>Ferramentas</h4>
<p>As ferramentas ficam no fim do card. <b>Reconstruir conjuntos</b> só aparece quando o DAT em uso tem jogos de vários arquivos ou conjuntos que compartilham arquivos (arcade, discos com várias faixas): com um arquivo por jogo, renomear e enviar para outra pasta já monta a coleção. O menu <b>Utilitários</b> traz o que funciona sem DAT, com arquivos escolhidos na janela: <b>Imagens CHD</b>, <b>Playlists de vários discos</b> e <b>Aplicar patches</b>. Criar e comparar DATs ficam na janela da biblioteca de DATs. As que montam conjuntos mostram antes um <b>plano</b> (<b>Ver o plano</b>) e só gravam no segundo clique; mudar uma opção descarta o plano mostrado.</p>
<h4>Reconstruir conjuntos</h4>
<p>O botão <b>Reconstruir conjuntos…</b> monta, a partir dos arquivos da lista <b>e do que há dentro dos compactados</b> (zip, 7z, RAR), <b>um zip, um 7z ou uma pasta por jogo</b> na pasta de destino. Um arquivo pode servir a vários jogos, e um jogo pode vir de vários lugares. Escolha:</p>
<ul>
  <li>o <b>arranjo</b>, como os campos <code>merge</code> e <code>cloneof</code> do DAT dizem: <b>dividido</b> (o clone só tem o que o pai não tem), <b>mesclado</b> (o pai tem também os arquivos dos clones; se dois clones têm um arquivo de mesmo nome e conteúdo diferente, o conflito é avisado e esse arquivo não entra), <b>não mesclado</b> (cada jogo tem tudo o que lista) e <b>autônomo</b> (como o não mesclado, com os arquivos da BIOS de que o jogo precisa). Num DAT sem clones nem <code>merge</code> (consoles), todos dão o mesmo;</li>
  <li>a <b>saída</b>: um zip por jogo (sempre escrito igual, conferido de ponta a ponta antes de entrar no lugar), um <b>zip com Zstandard</b> (menor e mais rápido, mas poucos programas leem), um 7z por jogo (cada arquivo compactado separadamente, para poder tirar um sem abrir os outros; conferido lendo de volta; mais lento, e menos programas o leem do que o zip) ou uma pasta por jogo; e uma pasta por DAT, se quiser;</li>
  <li>se monta também os conjuntos <b>incompletos</b> (por padrão só os completos);</li>
  <li>se manda os arquivos usados para uma <b>pasta de quarentena</b> (compactados só quando tudo neles foi usado; nada é apagado).</li>
</ul>
<p>O botão <b>Ver o plano</b> mostra o que seria feito, sem tocar em nada: quantos conjuntos, quantos <b>substituiriam</b> o que já está no lugar, quantos já estão certos (não são refeitos) e os conflitos. Só então <b>Montar</b>. <b>Os originais ficam onde estão</b> (copia-se por padrão); o que estiver no caminho de um conjunto novo vai para a pasta <code>_replaced</code> do destino, nunca para a lixeira; tudo entra no <b>Histórico</b>, e desfazer apaga os conjuntos novos e devolve o que foi substituído e movido. O destino <b>não pode estar dentro</b> das pastas dos arquivos de origem. Na linha de comando: <code>rom rebuild</code>.</p>
<p><b>Limitações</b>: <b>imagens de disco (CHD)</b> são só copiadas como estão (não são criadas nem recomprimidas): ao lado do zip ou 7z, em uma pasta com o nome do jogo, ou dentro da pasta do jogo quando a saída é pasta; a cópia é conferida pelo tamanho e pelo código no cabeçalho. Um DAT que já é "dividido" não tem como virar "não mesclado" (os arquivos do pai não estão listados no clone). Os arquivos de compactados 7z e RAR são extraídos para uma pasta temporária no destino antes de montar. Os zips não saem byte a byte iguais aos de outros programas de preservação (não há zips no estilo torrent).</p>
<p>No arranjo <b>autônomo</b> a máquina também recebe os arquivos da sua <b>cadeia de BIOS</b> (uma BIOS pode ter outra BIOS) e dos <b>dispositivos</b> que usa (<code>device_ref</code>). Um arquivo que começa com um <b>cabeçalho</b> que o DAT não conta é gravado <b>sem ele</b>, como o DAT conta; o original nunca é tocado.</p>
<p><b>Links em vez de cópias.</b> Quando os conjuntos são feitos como <b>pastas</b>, <i>Arquivos nos conjuntos</i> pode ser um <b>hardlink</b> (os mesmos dados com dois nomes: sem espaço extra, mas os dois na mesma unidade) ou um <b>link simbólico</b> (pode ser em outra unidade, mas quebra se o original mudar de lugar). Arquivos soltos e imagens de disco CHD são ligados; arquivos que vêm de dentro de um arquivo compactado, ou com cabeçalho cortado, são copiados, e também o que o sistema não deixa ligar. Não vale junto com a quarentena (que move os originais) nem com conjuntos em arquivo compactado. O desfazer tira os links e deixa os originais. Na linha de comando: <code>--link hard|soft</code>.</p>
<p><b>Conjuntos do MAME nas três formas</b> (split, merged e non-merged). As coleções são publicadas com <b>um DAT para cada forma</b>, e o que o DAT lista <b>é</b> a forma: o DAT split dá ao clone só o que difere do pai, o merged põe os arquivos dos clones no pai, o non-merged faz cada conjunto inteiro. Então, para <b>mudar uma coleção de uma forma para outra</b>, use <b>Reconstruir conjuntos</b> com o <b>DAT da forma que você quer</b> e aponte para os arquivos que tem, na forma em que estiverem (os zips são lidos por dentro, os arquivos são achados por tamanho e hash, não pelo nome). Não há mais nada a escolher além do DAT. A opção <i>arranjo</i> do Reconstruir só vale para um DAT que tenha <code>cloneof</code>/<code>romof</code> (como o que o próprio MAME escreve); os DATs publicados não têm. Limites: um jogo cujos arquivos você não tem não é feito (a menos que peça conjuntos parciais), e os conjuntos de BIOS e de dispositivos são conjuntos à parte nas formas split e merged, como o DAT diz.</p>
<p><b>Folhas de faixas</b> (<code>.cue</code>, <code>.gdi</code>): quando o DAT lista a folha de um disco e você só tem a sua, com as faixas pelos nomes de antes, a reconstrução <b>põe os nomes de faixa do DAT</b> na sua folha e só usa o resultado <b>se ele for exatamente o arquivo que o DAT lista</b> (tamanho e códigos). Nada mais é inventado. O Escanear sozinho só renomeia uma folha que já é o arquivo do DAT; uma sua continua desconhecida e com os nomes antigos, então use a Reconstrução para esses discos.</p>
<h4>Conferir a integridade (dano silencioso)</h4>
<p>Marque <b>Reler tudo e conferir a integridade</b> (nas opções de leitura do card; na linha de comando, <code>rom scan --fresh</code>) e clique <b>Examinar</b>: todos os arquivos são lidos de novo, sem usar o que ficou guardado, e cada um é comparado com a leitura anterior. Um arquivo que <b>mudou sem mudar de tamanho nem de data</b> (a marca de um arquivo que se estragou sozinho no disco) aparece no relatório, com um aviso no topo e uma seção na aba <i>Outros</i>. Só dá para comparar o que já tinha sido lido antes: na primeira leitura não há com o que comparar. Um arquivo que você alterou de verdade muda de data e não é acusado.</p>
<h4>Empacotar cada jogo e o formato da coleção</h4>
<p>Marque <b>Empacotar cada jogo</b> e escolha o <b>formato</b>: um zip por jogo, um zip com Zstandard (menor; menos programas leem), um 7z por jogo (menos programas leem) ou uma pasta por jogo. Ao renomear, os arquivos soltos de um jogo completo entram num pacote com o nome do jogo, e os compactados identificados que estão em outro formato (zip, 7z, RAR) são convertidos. Cada pacote novo é gravado ao lado, <b>lido de volta e conferido</b>, e só então o antigo vai para a pasta <code>_replaced</code> ao lado (nunca para a Lixeira); desfazer no Histórico devolve. Um compactado que não dá para ler por inteiro, ou cujos nomes de dentro não servem para o formato novo, fica como está e é avisado. Um RAR é lido, mas não pode ser escrito: vira o formato escolhido. Para converter uma pasta qualquer sem DAT, a linha de comando tem <code>renome-cli rom convert PASTA --format zip|zip-zstd|7z|folders</code>.</p>
<h4>Nomes dentro dos compactados</h4>
<p>Um compactado com o jogo inteiro, mas com os arquivos de dentro por outros nomes, tem esses nomes corrigidos <b>ao renomear</b>, sem passo à parte: se você renomeia o jogo, renomeia também o que ele guarda. Cada zip ou 7z é regravado no mesmo formato com os nomes do DAT, conferido lendo de volta, e só então o antigo vai para a pasta <code>_replaced</code> ao lado; desfazer no Histórico devolve. Um RAR não pode ser regravado: com <b>Empacotar cada jogo</b> ele é convertido. Na linha de comando: <code>rom rename-inside</code>.</p>
<h4>Imagens CHD: criar, conferir, desmontar, recomprimir</h4>
<p>O botão <b>Imagens CHD…</b>, ou <code>renome-cli rom chd create|verify|info|extract|recompress</code>, trabalha com imagens de disco CHD usando o <b>chdman</b> que vem <b>dentro do programa</b>: nada a instalar, e funciona sem internet. É a ferramenta de CHD do projeto MAME (versão 0.289), levada como um programa separado; a licença dele (BSD e outras, todas permissivas) está em <code>THIRD-PARTY-NOTICES.md</code> nos fontes.</p>
<ul>
<li><b>Converter discos para CHD</b>: escolha arquivos ou <b>pastas</b>; de cada <code>.cue</code>, <code>.gdi</code>, <code>.toc</code>, <code>.ccd</code> ou <code>.iso</code> sai um CHD (os <code>.bin</code> vão junto do seu <code>.cue</code>). Uma <code>.iso</code> vira CD, ou DVD quando passa de uns 900 MB; uma imagem de disco rígido (<code>.img</code>) só escolhida como arquivo. A compressão é a que o chdman escolhe, a menos que você diga (<code>lzma,zlib,huff,flac</code>). A imagem nova é gravada ao lado, <b>lida de volta por inteiro e conferida</b>, e só então vai para o lugar; <b>nada que já existe é sobrescrito</b>. Com <b>Tirar os originais do caminho</b> (<code>--put-away</code>), o que deu origem a cada CHD vai para a pasta <code>_replaced</code> ao lado: o espaço é economizado sem um segundo passo, e desfazer devolve.</li>
<li><b>Conferir</b>: lê os CHDs por inteiro e diz se estão íntegros; <b>Ver</b> mostra versão, tipo, tamanho, compressão e o SHA-1 que os DATs listam.</li>
<li><b>Converter CHD de volta para disco</b>: <code>.cue</code> e <code>.bin</code> de um CD, <code>.iso</code> de um DVD, <code>.img</code> de um disco rígido, ao lado do CHD ou na pasta que você escolher; também aceita pastas, e também tira os CHDs do caminho se você pedir. <b>Limite</b>: o CHD não guarda de que arquivo veio, então uma <code>.iso</code> pequena convertida como CD volta como <code>.cue</code> e <code>.bin</code> (o mesmo conteúdo, em outro formato). Para ela voltar como <code>.iso</code>, converta-a escolhendo o tipo <b>DVD</b>, se o seu emulador aceitar.</li>
<li><b>Recomprimir</b>: grava a imagem de novo com outra compressão, ou na versão atual do formato, em outra pasta.</li>
</ul>
<p>Tudo o que é criado entra numa entrada do <b>Histórico</b>: desfazer apaga. Uma imagem de CD danificada pode fazer o chdman girar sem parar; o Renome o encerra depois de um minuto sem resposta e avisa. <b>Limitações</b>: imagens de laserdisc não são tratadas; as cópias de Windows e Linux são para processadores Intel/AMD de 64 bits, e a do macOS traz Intel e Apple Silicon.</p>
<h4>Playlists de vários discos</h4>
<p>O botão <b>Playlists de vários discos…</b>, ou <code>renome-cli rom playlist PASTAS</code>, cria <b>playlists .m3u</b> para jogos de vários discos: <code>Nome (Disc 1).cue</code> e <code>Nome (Disc 2).cue</code> viram <code>Nome.m3u</code> na mesma pasta (também para <code>.chd</code>, <code>.gdi</code>, <code>.iso</code>, <code>.cdi</code> e <code>.ccd</code>). Uma playlist que já diz o mesmo é deixada em paz, e <b>uma que diz outra coisa nunca é sobrescrita</b>. O que for criado entra no Histórico (desfazer apaga). Limite: os discos são achados pela etiqueta <code>(Disc N)</code>, <code>(Disk N)</code> ou <code>(CD N)</code> no nome do arquivo, então dê antes os nomes do DAT aos arquivos.</p>
<h4>Aplicar patches</h4>
<p><b>Aplicar patches…</b>, ou <code>renome-cli rom patch ROM --patch ARQUIVO --patch ARQUIVO…</code>, aplica a <b>uma ROM ou imagem</b> um ou mais patches <b>IPS, IPS32, UPS, BPS, PPF e xdelta</b>, <b>um depois do outro, na ordem da lista</b> (cada um sobre o que o anterior fez: uma tradução, depois uma correção feita para o jogo traduzido), gerando <b>uma cópia nova</b> (<code>Nome (patch 1) (patch 2).ext</code>) ao lado dela ou na pasta de saída. O original <b>nunca é tocado</b> e nada é sobrescrito; desfazer no Histórico apaga a cópia. Patches nem sempre combinam: na dúvida, aplique um, teste no emulador, e aplique o próximo na cópia. <b>Somas de verificação.</b> UPS e BPS trazem as somas do arquivo a que se destinam, do resultado e delas mesmas: tudo é conferido, e um patch que diz ser para outro arquivo (inclusive porque um patch anterior mudou o arquivo de um jeito que ele não espera) para tudo antes de gravar. O PPF 2 e 3 guarda um bloco da imagem original, comparado antes de usar; o xdelta guarda a soma de cada pedaço que faz, e um arquivo de origem errado aparece aí. Um patch IPS não tem nada disso, e é assim que muita ROM com patch fica com a <b>soma do próprio cabeçalho errada</b>. Por isso, no fim, as somas que a ROM guarda no cabeçalho são <b>refeitas</b> (caixa na janela; <code>--no-fix</code> desliga) para <b>SNES, Mega Drive, Game Boy e Color, Game Boy Advance, DS e Nintendo 64</b> (só z64) — mas <b>só as que estavam certas na ROM original</b>: uma ROM cujas somas já estavam erradas, ou um sistema que não reconheço, fica como o patch deixou. O que foi refeito aparece. As somas do Nintendo 64 não foram testadas com uma ROM real. Limites: um patch por vez numa ROM por vez, sem lote; o arquivo é lido inteiro na memória (até 1 GB); ROMs dentro de zip precisam ser extraídas antes; patches xdelta com compressão que não seja LZMA, ou com tabela de códigos própria, não são lidos.</p>
<h4>Criar e comparar DATs</h4>
<ul>
  <li><b>Criar DAT de uma pasta</b>: lê os arquivos de uma pasta e escreve um DAT pronto para usar, com nome, tamanho, CRC32, MD5 e SHA-1. Você escolhe como os arquivos viram jogos (cada compactado vira um jogo com seus arquivos dentro, cada pasta vira um jogo, ou cada arquivo inteiro vira um jogo), se os nomes ficam em minúsculas e se um jogo numa pasta com o nome de outro é seu <b>clone</b>. Na linha de comando: <code>rom mkdat</code>, que também preenche o cabeçalho (<code>--name</code>, <code>--description</code>, <code>--version</code>, <code>--author</code>, <code>--url</code>) e herda descrição, ano e fabricante de outro DAT (<code>--inherit</code>).</li>
  <li><b>Comparar dois DATs</b>: mostra o que mudou de uma versão para outra: jogos <b>novos</b>, <b>removidos</b>, <b>renomeados</b> (o mesmo conteúdo com outro nome) e <b>alterados</b> (arquivos acrescentados, tirados, corrigidos ou renomeados). Para renomear uma coleção para os nomes novos, troque o DAT na regra e examine: o conteúdo identifica os arquivos, e os nomes novos aparecem na prévia. Na linha de comando: <code>rom diff ANTIGO NOVO</code>.</li>
</ul>
<h4>Na linha de comando: quarentena e lotes</h4>
<p><code>renome-cli rom empty-quarantine PASTA</code> manda para a <b>Lixeira</b> o que uma reconstrução deixou na pasta de quarentena (<code>--older-than DIAS</code> mantém os mais novos; <code>--dry-run</code> só conta). Mandar esses arquivos embora faz com que o desfazer daquela reconstrução não consiga mais devolvê-los.</p>
<p><code>renome-cli rom batch ARQUIVO.json</code> roda, um depois do outro, os perfis de um arquivo JSON: uma lista em que cada perfil tem <code>"action"</code> (<code>scan</code>, <code>rename</code>, <code>rebuild</code>, <code>fixdat</code>, <code>verify</code> ou <code>empty-quarantine</code>), um <code>"name"</code> opcional, as opções pelos nomes longos sem os traços (<code>"dat"</code>, <code>"to"</code>, <code>"format"</code>, <code>"filter"</code>…; uma lista repete a opção; <code>true</code> liga uma chave) e <code>"paths"</code>. <code>--only NOME</code> roda só alguns; <code>--stop-on-error</code> para na primeira falha.</p>
<p><b>Limitações</b>: lê DATs em XML (Logiqx, o que o MAME escreve, listas de portáteis) e a forma de texto com parênteses (<code>game ( … )</code>, que bibliotecas de emuladores e coleções de DOS publicam); não recomprime zips já existentes no lugar nem faz zips no estilo torrent; os nomes dos arquivos <i>dentro</i> de um compactado não são mudados pelo botão Renomear (o botão <b>Corrigir nomes nos compactados</b>, ou <code>rom rename-inside</code>, faz isso para zip e 7z; um RAR precisa ser convertido antes); um arquivo que serve a vários jogos com nomes diferentes não é renomeado. Na linha de comando a mesma regra vale com <code>-r rom:dats=ARQUIVO.dat</code> (e <code>pack=true</code> para zips); <code>rom scan --format txt|csv|json -o ARQUIVO</code> grava o relatório.</p>
`,
  },
  {
    id: "apply",
    title: "Renomear e desfazer",
    html: `
<p><b>Renomear</b> (<kbd>Ctrl</kbd>+<kbd>Enter</kbd>) aplica os novos nomes dos arquivos visíveis que mudam e não têm conflito. Antes, o programa pede confirmação (desligável nas Opções).</p>
<ul>
  <li>A renomeação é feita em duas etapas, passando por um nome temporário. Por isso dá para trocar nomes entre si (a ↔ b), e nenhum arquivo é sobrescrito.</li>
  <li>Pastas e arquivos de dentro delas podem ser renomeados juntos: primeiro o conteúdo, depois a pasta.</li>
  <li>Folhas de faixas e listas de reprodução (<code>.cue</code>, <code>.m3u</code>, <code>.m3u8</code>) que citam arquivos renomeados ou movidos são atualizadas com os novos nomes. Um <code>.cue</code> que cita só arquivos inexistentes (o disco inteiro num arquivo que depois foi dividido em faixas) é refeito com uma faixa por arquivo, casando cada <code>TRACK</code> com a música da pasta que tem aquele número nas tags; se não der, é apagado. Listas <code>.m3u</code> em que nenhuma música existe também são apagadas. São as únicas alterações que o Renome faz em arquivos; o conteúdo original fica guardado no histórico, e desfazer o devolve.</li>
  <li>Ao terminar, um aviso no canto inferior direito confirma quantos arquivos foram renomeados e some sozinho.</li>
  <li>Se um arquivo falhar (sem permissão, apagado por outro programa…), os outros seguem, e no fim aparece a lista do que falhou e por quê.</li>
  <li>Depois de renomear, as regras são desligadas (desligável nas Opções), para não serem aplicadas duas vezes.</li>
</ul>
<h4>Enviar para outra pasta</h4>
<p>Ao lado do botão Renomear, o seletor diz para onde vão os arquivos: <b>Na mesma pasta</b> (o normal: só renomeia), <b>Mover para outra pasta…</b> ou <b>Copiar para outra pasta…</b>. Serve para organizar uma pasta de downloads direto na sua biblioteca, inclusive em outro disco. A escolha não fica salva e volta para "Na mesma pasta" depois de cada envio: a lista passa a mostrar os arquivos no lugar novo, e enviá-los de novo os mandaria outra vez.</p>
<ul>
  <li>As pastas que as regras criam (artista e álbum, filme, série e temporada, autor, série de quadrinhos) ficam dentro da pasta escolhida: <code>Destino/Artista/Álbum (1999)/01 - Música.flac</code>.</li>
  <li>Os outros arquivos mantêm as subpastas a partir da pasta que você adicionou: com <code>Fotos</code> adicionada, <code>Fotos/2024/Praia/x.jpg</code> vai para <code>Destino/2024/Praia/x.jpg</code>. Arquivos adicionados um a um vão direto para o destino.</li>
  <li>Todos os arquivos visíveis vão, mesmo os que mantêm o nome. A coluna Pasta mostra onde cada um vai ficar.</li>
  <li>Com a regra de filmes ou a de séries, um vídeo (ou legenda) que o TMDB <b>não identificou</b> não vai para a pasta de destino sozinho: fica onde está, com a etiqueta <b>não identificado</b> na lista, e a barra de baixo conta quantos são. Clique na etiqueta para enviá-lo mesmo assim, com o nome que ele tem (ela vira <b>não identificado · enviar</b>; clique de novo para desfazer). Um vídeo que já está na pasta de destino não precisa de nada. Na linha de comando, <code>--move-unidentified</code> envia todos.</li>
  <li><b>Copiar</b>: os originais ficam exatamente como estão, e as cópias recebem os nomes novos. Capas, <code>.nfo</code>, playlists e tags gravadas vão para as cópias. Listas <code>.cue</code>/<code>.m3u</code> copiadas junto passam a citar as cópias; as originais não mudam. A data de modificação de cada arquivo é mantida na cópia.</li>
  <li>As pastas que ficarem vazias na origem são apagadas, mas só as que estão dentro da pasta que você adicionou: ela mesma, e as de fora dela, ficam.</li>
  <li><b>Mover</b> para outro disco: o arquivo é copiado e só é apagado do disco de origem depois que a cópia está completa e conferida.</li>
  <li>Durante a cópia aparece o progresso e o botão <b>Parar</b>: o que já foi copiado fica (e pode ser desfeito), e o resto fica como estava.</li>
  <li>Cada cópia é feita com um nome provisório e só recebe o nome final quando está inteira; se o programa fechar no meio, a cópia pela metade é apagada ao abrir de novo. Nada é sobrescrito: um nome que já existe no destino aparece como conflito.</li>
  <li><b>Desfazer</b> uma cópia apaga as cópias criadas, mas só as que continuam como o Renome as deixou. Uma cópia que você editou depois fica, e o aviso diz quais. Desfazer um movimento traz os arquivos de volta, mesmo de outro disco.</li>
</ul>
<p><b>Limitações</b>: o espaço livre no destino não é conferido antes; se acabar, os arquivos que não couberem falham (sem deixar nada pela metade) e aparecem na lista de erros. Copiar muitos arquivos grandes leva o tempo do disco: o Renome não acelera a cópia. Pastas adicionadas como itens são copiadas ou movidas inteiras.</p>
<h4>Histórico</h4>
<p>Cada renomeação fica registrada no <b>Histórico</b>, mesmo depois de fechar o programa. Lá você pode:</p>
<ul>
  <li><b>Desfazer</b>: volta os nomes anteriores. Enquanto desfaz, uma barra mostra quanto falta (as músicas cujas tags estão voltando e, depois, os arquivos que voltam de outro disco), com o botão <b>Parar</b>. Parado, o que já voltou fica como está e o resto continua no Histórico, para desfazer depois. Limitação: um arquivo grande que está voltando de outro disco termina antes de parar.</li>
  <li><b>Tentar de novo</b>: aparece quando parte do desfazer falhou (por exemplo, um arquivo foi movido depois). Devolva o arquivo ao lugar e tente de novo.</li>
  <li><b>✕</b>: exclui a entrada do histórico. Os arquivos não mudam, mas aquela renomeação não poderá mais ser desfeita.</li>
  <li><b>Limpar histórico</b>: exclui todas as entradas de uma vez, com o mesmo efeito.</li>
</ul>
<p class="tip"><kbd>Ctrl</kbd>+<kbd>Z</kbd> desfaz alterações na <i>lista</i> (adicionar, remover, mover, editar nome). Para desfazer uma renomeação já feita, use o Histórico.</p>
<p>Se o programa for fechado ou o computador desligar no meio de uma renomeação (ou de um desfazer), na próxima vez que o Renome abrir ele termina o serviço com segurança: os arquivos que ainda estavam com um nome temporário voltam ao nome de antes, os que já tinham sido renomeados entram no <b>Histórico</b>, para você desfazer se quiser, e os que um desfazer já tinha devolvido saem dele. Nenhum arquivo se perde.</p>
`,
  },
  {
    id: "recipes",
    title: "Receitas",
    html: `
<h4>Fotos com a data em que foram tiradas</h4>
<p>Inserir → Data em que a foto foi tirada, formato <code>%Y-%m-%d %H.%M.%S </code>, no início.</p>
${ex("IMG_1234.jpg", "2024-07-15 14.32.10 IMG_1234.jpg")}
<h4>Numerar as fotos de várias pastas</h4>
<p>Adicione as pastas (com subpastas). Numerar → modelo <code>{pasta} {n}</code>, 3 dígitos, recomeçar em cada pasta.</p>
${ex("Praia/IMG_0001.jpg", "Praia/Praia 001.jpg")}
<h4>Limpar nomes de episódios</h4>
<p>Substituir texto <code>.</code> por espaço (Nome sem extensão), depois Remover trecho de texto <code> 720p</code> até o fim.</p>
${ex("Serie.S01E02.720p.WEB.mkv", "Serie S01E02.mkv")}
<h4>Padronizar extensões</h4>
<p>Extensão → minúsculas. Adicione Extensão → Definir <code>jpg</code> com o filtro <code>*.jpeg</code> para unificar.</p>`,
  },
  {
    id: "shortcuts",
    title: "Atalhos de teclado",
    html: `
<table>
  <tr><td><kbd>Ctrl</kbd>+<kbd>Enter</kbd></td><td>Renomear (funciona até digitando numa regra)</td></tr>
  <tr><td><kbd>Ctrl</kbd>+<kbd>Z</kbd></td><td>Desfazer a última alteração na lista</td></tr>
  <tr><td><kbd>Ctrl</kbd>+<kbd>O</kbd></td><td>Adicionar arquivos</td></tr>
  <tr><td><kbd>F2</kbd></td><td>Editar o novo nome do arquivo selecionado</td></tr>
  <tr><td><kbd>↑</kbd> <kbd>↓</kbd> <kbd>Home</kbd> <kbd>End</kbd></td><td>Andar pela lista de arquivos e selecionar (chegue nela com <kbd>Tab</kbd> ou um clique); com <kbd>Shift</kbd>, estende a seleção</td></tr>
  <tr><td><kbd>Delete</kbd></td><td>Remover os selecionados da lista</td></tr>
  <tr><td><kbd>Ctrl</kbd>+<kbd>A</kbd></td><td>Selecionar todos</td></tr>
  <tr><td><kbd>F1</kbd></td><td>Abrir esta ajuda</td></tr>
  <tr><td><kbd>Esc</kbd></td><td>Fechar janela ou menu</td></tr>
</table>
<p>No macOS, use <kbd>⌘</kbd> no lugar de <kbd>Ctrl</kbd>.</p>`,
  },
  {
    id: "options",
    title: "Opções",
    html: `
<p>A engrenagem abre as opções, divididas em <b>Geral</b>, <b>Renomeação</b>, <b>Buscas online</b>, <b>Contas e chaves</b> (cada serviço com chave mostra <b>configurado</b>, e o menu conta quantos estão prontos) e <b>Atalhos</b>:</p>
<ul>
  <li><b>Idioma</b> e <b>Tema</b> (claro, escuro ou do sistema).</li>
  <li><b>Tamanho do texto</b>: <b>Normal</b>, <b>Grande</b> (15% maior) ou <b>Maior</b> (30% maior). A janela inteira cresce na mesma proporção, como o zoom de um navegador; numa tela pequena, aumente também a janela.</li>
  <li><b>Lembrar as regras ao fechar o programa</b>.</li>
  <li><b>Incluir arquivos ocultos ao adicionar pastas</b>.</li>
  <li><b>Procurar versões novas ao abrir</b> (ligado por padrão): o Renome consulta a página dele no GitHub e, havendo versão nova, mostra no rodapé <b>Versão … disponível</b>. No AppImage, no Windows e no macOS, o botão baixa a versão nova, confere a assinatura do projeto (um arquivo alterado no caminho é descartado sem instalar nada), instala e reabre o programa. Com <code>.deb</code> ou <code>.rpm</code>, o botão abre a página da versão para baixar o pacote. No Flatpak a opção não aparece: o próprio Flatpak atualiza. Limitação: no Windows e no macOS o Renome não é assinado pela Microsoft nem pela Apple, então o sistema pode mostrar um aviso como na primeira instalação; e no macOS, com chaves salvas nas Opções, a primeira abertura de cada versão nova pede a senha do Mac para o Renome ler as chaves (escolha <b>Sempre permitir</b>).</li>
  <li><b>Pedir confirmação antes de renomear</b>.</li>
  <li><b>Se dois arquivos ficarem com o mesmo nome, acrescentar (2), (3)…</b> (desligado por padrão): em vez de os dois aparecerem como problema e não serem renomeados, o primeiro fica com o nome e os outros ganham <code> (2)</code>, <code> (3)</code>… antes da extensão. Vale também para um nome que outro arquivo da pasta já tem e mantém. Cópias idênticas achadas por <b>Arquivos idênticos</b> continuam marcadas como cópias.</li>
  <li><b>Desligar as regras depois de renomear</b>.</li>
  <li><b>Avisar sobre nomes que o Windows não aceita</b>: caracteres como <code>:</code> e <code>?</code>, ponto ou espaço no fim, e nomes reservados como <code>CON</code> e <code>NUL</code>. Útil para arquivos que vão para o Windows. Num pendrive ou disco formatado para Windows (FAT, exFAT), esses nomes não são aceitos de jeito nenhum: lá eles são erro, com ou sem esta opção.</li>
  <li><b>Buscas online: guardar as respostas por</b> 1 dia, 7 dias (o padrão), 30 dias, 6 meses, ou não guardar. As respostas do TMDB, MusicBrainz, AcoustID, Discogs, Open Library, Grand Comics Database, Comic Vine, Metron, MangaDex, AniList e MangaUpdates ficam guardadas no disco; buscar de novo os mesmos arquivos fica instantâneo e não gasta os limites dos serviços (o GCD sem conta aceita só umas 30 consultas por hora). O TMDB só permite guardar por até 6 meses, as do AniList ficam no máximo 7 dias (os termos dele não deixam fazer uma cópia dos dados) e as do Discogs valem só 6 horas, qualquer que seja a escolha. As chaves e senhas não vão junto. O botão <b>Limpar</b> apaga tudo e mostra quanto ocupa. Limitação: uma série ainda em exibição, uma série de quadrinhos em andamento ou uma correção feita no catálogo só aparecem depois que a resposta guardada vence; para ver logo, limpe.</li>
  <li><b>TMDB</b>, <b>Google Books</b>, <b>Comic Vine</b>, <b>Metron</b>, <b>Grand Comics Database</b> e <b>Discogs</b>: as chaves, os tokens e a conta que as regras de filme, série, livro, quadrinho e música usam; cada um tem um botão <b>Testar</b>.</li>
  <li><b>Servidor de mídia</b> (aba própria; Jellyfin, Emby ou Plex, um ou mais): com o endereço e a chave (no Plex, o token), <b>Ler as bibliotecas</b> traz as pastas de cada biblioteca do servidor (as coleções e listas que o próprio servidor monta não aparecem: não são pastas de arquivos). Quando o mesmo caminho existe neste computador, a pasta já fica pronta; quando o servidor a vê com outro caminho (num container ou em outro computador), escolha a mesma pasta aqui. Desmarque as pastas sobre as quais não quer avisar. Depois de renomear ou desfazer, o Renome pega as pastas de onde os arquivos saíram e para onde foram e, das que estão dentro dessas bibliotecas, avisa só essas ao servidor, com o caminho que ele usa; ele as procura de novo e os arquivos aparecem com o nome novo. Arquivos fora das bibliotecas não geram aviso. O rodapé diz quantas pastas foram avisadas. Só o pedido e o caminho das pastas são enviados. Limitações: se o servidor recusa o aviso por pasta, a biblioteca inteira é procurada; e um servidor com certificado próprio (https feito em casa) não é aceito: use o endereço <code>http://</code> da rede local. Uma biblioteca criada depois no servidor só entra ao clicar em <b>Ler de novo</b>.</li>
  <li>As chaves, o token e a senha ficam só neste computador, <b>criptografados no cofre de senhas do sistema</b> (o Chaveiro do GNOME ou a Carteira do KDE no Linux, o Gerenciador de Credenciais no Windows, as Chaves no macOS), e não no arquivo de opções. Limitação: um sistema sem cofre de senhas (algumas instalações mínimas do Linux) não tem onde criptografá-los; aí eles ficam no arquivo de opções, sem criptografia, e as Opções avisam. O cofre protege contra quem lê os arquivos do disco, não contra outro programa aberto na sua própria sessão.</li>
  <li>Quando o cofre está trancado (por exemplo, com login automático no Linux), o sistema pede a senha dele; o programa abre mesmo assim, e as chaves aparecem depois de destrancar. No macOS, como o Renome não é assinado pela Apple, o sistema pode perguntar se ele pode usar as Chaves, de novo a cada versão nova; escolha <b>Permitir sempre</b>. Se o acesso for negado (ou o cofre não for destrancado), as chaves guardadas lá não são apagadas nem trocadas: as Opções avisam e têm um botão <b>Tentar de novo</b>.</li>
</ul>
<p>As opções ficam em <code>~/.config/renome</code> (Linux), <code>%APPDATA%\\renome</code> (Windows) ou <code>~/Library/Application Support/renome</code> (macOS). O histórico fica em <code>~/.local/share/renome/history</code> no Linux e na mesma pasta das opções nos outros sistemas. As respostas guardadas das buscas ficam em <code>~/.cache/renome/answers</code> (Linux), <code>%LOCALAPPDATA%\\io.github.rafaellgc.Renome\\cache\\answers</code> (Windows) ou <code>~/Library/Caches/renome/answers</code> (macOS).</p>`,
  },
  {
    id: "cli",
    title: "Linha de comando",
    html: `
<p>Tudo o que a janela faz também pode ser feito pelo terminal, com o <code>renome-cli</code>: as mesmas regras, as mesmas buscas, as mesmas Opções, chaves, conjuntos salvos e o mesmo Histórico. Um renomeado pelo terminal pode ser desfeito na janela, e vice-versa.</p>
<p>Este capítulo é para quem nunca usou o terminal também. Ele tem quatro partes: esta (como abrir o programa e dar os primeiros passos), <b>Linha de comando: renomear</b> (as regras e todas as opções de <code>preview</code> e <code>apply</code>, cada uma com exemplo), <b>Linha de comando: os outros comandos</b> (Histórico, conjuntos, Opções, chaves e o resto, com todos os subcomandos) e <b>Linha de comando: scripts e limitações</b>.</p>
<h4>Onde ele está</h4>
<ul>
  <li><b>Linux, pacote .deb ou .rpm</b>: <code>renome-cli</code>, já no caminho do sistema.</li>
  <li><b>AppImage</b>: <code>./Renome.AppImage cli …</code> (a palavra <code>cli</code> antes do comando).</li>
  <li><b>Flatpak</b>: <code>flatpak run --command=renome-cli io.github.rafaellgc.Renome …</code></li>
  <li><b>Windows</b>: <code>renome-cli.exe</code>, na pasta onde o Renome foi instalado (normalmente <code>%LOCALAPPDATA%\\Renome</code>). Ao instalar, o instalador pergunta se deve acrescentar essa pasta ao <code>PATH</code> do usuário, para chamá-lo de qualquer pasta (vale para os terminais abertos depois); as atualizações mantêm a resposta e desinstalar tira a pasta de novo. Para mudar de ideia, instale de novo e responda outra vez.</li>
  <li><b>macOS</b>: <code>/Applications/Renome.app/Contents/MacOS/renome-cli</code>. Para chamá-lo só pelo nome: <code>sudo mkdir -p /usr/local/bin &amp;&amp; sudo ln -s /Applications/Renome.app/Contents/MacOS/renome-cli /usr/local/bin/renome-cli</code>.</li>
</ul>
<h4>Como ler os exemplos</h4>
<ul>
  <li>A linha que começa com <code>$</code> é o que você digita (sem o <code>$</code>) e termina com <kbd>Enter</kbd>. As linhas de baixo, mais recuadas, são a resposta do programa, copiada de uma execução de verdade.</li>
  <li>Nos exemplos o programa se chama <code>renome-cli</code>. Se o seu é o AppImage, o Flatpak ou o do macOS, troque esse nome pela forma da lista acima.</li>
  <li><code>.</code> quer dizer "a pasta onde o terminal está". Para ir a uma pasta, use <code>cd</code>: <code>cd ~/Fotos</code> (no Windows PowerShell: <code>cd $HOME\\Fotos</code>). Um nome com espaço vai entre aspas: <code>cd "Minhas Fotos"</code>. Dica: digite o começo de um nome e aperte <kbd>Tab</kbd> para o terminal completar; <kbd>↑</kbd> traz de volta o comando anterior.</li>
  <li>As regras vão entre aspas simples (<code>-r 'replace:find=_,replace= '</code>) para o terminal não mexer em <code>$</code>, <code>*</code> e <code>\\</code>. No Windows, use o <b>PowerShell</b>, onde as aspas simples também valem (no Prompt de Comando antigo, não).</li>
  <li>Para encurtar, os exemplos usam poucos arquivos de teste e mostram a lista inteira que o programa escreveu. A sua terá os seus arquivos.</li>
</ul>
<h4>Primeiro passeio: ver, renomear, desfazer</h4>
<p><b>1. Ver o que aconteceria.</b> <code>preview</code> mostra o nome atual e o novo e <b>não muda nada</b>. Aqui a regra troca o <code>_</code> por espaço:</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= '", "~/Fotos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  relatorio_final_v2.txt → relatorio final v2.txt\n4 arquivos · 3 alterados · 1 sem mudança")}
<p>A última linha conta: 4 arquivos na pasta, 3 mudariam e 1 já está certo. Os que não mudam ficam escondidos; <code>--all</code> mostra todos:</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= ' --all", "~/Fotos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  ficha.pdf\n  relatorio_final_v2.txt → relatorio final v2.txt\n4 arquivos · 3 alterados")}
<p><b>2. Renomear de verdade.</b> <code>apply</code> usa os mesmos argumentos, mostra a lista e <b>pergunta</b> antes. Responda <code>s</code> e <kbd>Enter</kbd> para renomear; só <kbd>Enter</kbd> (ou <code>n</code>) cancela:</p>
${cmd("renome-cli apply . -r 'replace:find=_,replace= '", "~/Fotos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  relatorio_final_v2.txt → relatorio final v2.txt\n4 arquivos · 3 alterados · 1 sem mudança\nRenomear? [s/N] s\n3 arquivos renomeados")}
<p><b>3. Conferir o Histórico.</b> Toda renomeação fica registrada. O primeiro número é o <b>ID</b> da entrada; depois vêm a data, quantos arquivos e, quando for o caso, <code>desfeito</code>:</p>
${cmd("renome-cli history", "20261127-093015-482-31207  2026-11-27 09:30:15  3 arquivos  ")}
<p><b>4. Desfazer.</b> <code>undo</code> sem nada desfaz a última renomeação:</p>
${cmd("renome-cli undo", "3 arquivos restaurados")}
${cmd("renome-cli history", "20261127-093015-482-31207  2026-11-27 09:30:15  3 arquivos  desfeito")}
<p>Pronto: você já sabe o essencial. O resto do capítulo explica cada regra, cada opção e cada comando.</p>
<h4>Dicas para quem está começando</h4>
<ul>
  <li><b>Só quatro comandos mexem nos seus arquivos</b>: <code>apply</code>, <code>undo</code>, <code>rom rename</code> e <code>duplicates --trash</code> (que manda para a Lixeira). Todos os outros só leem ou mexem nas configurações do Renome. <code>preview</code> é sempre seguro: use à vontade até a lista ficar como você quer.</li>
  <li>Digitou algo errado? O programa diz o quê, e nada é renomeado. Veja <b>Quando o comando dá erro</b>, na parte "renomear".</li>
  <li><code>renome-cli --help</code> lista os comandos; <code>renome-cli COMANDO --help</code> (por exemplo <code>renome-cli history --help</code>) lista as opções do comando; <code>renome-cli history show --help</code> as do subcomando.</li>
  <li><kbd>Ctrl</kbd>+<kbd>C</kbd> para o que estiver rodando (veja "Buscas online" na próxima parte).</li>
  <li><code>renome-cli manual</code> mostra o índice deste manual no terminal; <code>renome-cli manual cli</code> abre este capítulo; <code>renome-cli manual r-number</code> (ou <code>number</code>), a regra de numerar.</li>
</ul>
<h4>Os comandos, em resumo</h4>
<table>
  <tr><td><code>preview</code>, <code>apply</code></td><td>mostram / fazem a renomeação, movida ou cópia. Parte "renomear".</td></tr>
  <tr><td><code>rules</code></td><td>lista os tipos de regra e as opções de cada uma</td></tr>
  <tr><td><code>undo [ID]</code></td><td>desfaz a última renomeação, ou a do ID</td></tr>
  <tr><td><code>history</code></td><td>lista (<code>list</code>), mostra (<code>show ID</code>), apaga uma (<code>delete ID</code>) ou todas (<code>clear</code>) as entradas do Histórico</td></tr>
  <tr><td><code>sets</code></td><td>conjuntos de regras salvos: <code>list</code>, <code>show</code>, <code>save</code>, <code>export</code>, <code>import</code>, <code>rename</code>, <code>delete</code></td></tr>
  <tr><td><code>options</code></td><td>lê e muda as Opções: <code>list</code>, <code>get</code>, <code>set</code>, <code>reset</code></td></tr>
  <tr><td><code>keys</code></td><td>chaves e contas dos serviços, no cofre de senhas: <code>list</code>, <code>set</code>, <code>delete</code>, <code>test</code></td></tr>
  <tr><td><code>servers</code></td><td>servidores de mídia: <code>list</code>, <code>add</code>, <code>remove</code>, <code>libraries</code>, <code>pair</code>, <code>on</code>, <code>off</code>, <code>test</code></td></tr>
  <tr><td><code>duplicates PASTAS</code></td><td>cópias idênticas, a mesma música ou obra repetida, fotos parecidas</td></tr>
  <tr><td><code>rom scan|rename PASTAS</code></td><td>ROMs e imagens de disco: identifica por conteúdo com os seus DATs e renomeia</td></tr>
  <tr><td><code>rom rebuild PASTAS --to DESTINO | verify PASTAS | fixdat PASTAS | mkdat PASTA | diff ANTIGO NOVO</code></td><td>DAT do que falta, DAT de uma pasta, o que mudou entre dois DATs (mesmas ferramentas do card).</td></tr>
  <tr><td><code>update</code></td><td>procura a versão nova (<code>check</code>) ou instala (<code>install</code>)</td></tr>
  <tr><td><code>manual [CAPÍTULO]</code></td><td>este manual, no terminal</td></tr>
  <tr><td><code>cache</code></td><td>tamanho (<code>size</code>) e limpeza (<code>clear</code>) das respostas guardadas</td></tr>
  <tr><td><code>completions SHELL</code></td><td>o complemento com <kbd>Tab</kbd> para bash, zsh, fish, PowerShell ou elvish</td></tr>
</table>
<p>As mensagens seguem o idioma das Opções; <code>--lang en</code> (ou <code>pt</code>, <code>es</code>) troca só nesta vez.</p>`,
  },
  {
    id: "cli-rename",
    title: "Linha de comando: renomear",
    sub: true,
    html: `
<p>É o que a janela faz com a lista de arquivos e as regras: <code>renome-cli preview CAMINHOS… -r REGRA</code> mostra, <code>renome-cli apply CAMINHOS… -r REGRA</code> renomeia. Os <b>caminhos</b> são arquivos e pastas (uma pasta entra com as subpastas). <code>apply</code> mostra a lista e pergunta antes; <code>--yes</code> não pergunta, mas avisa, como a janela, das pastas antigas que ficam com sobras e das propagandas que vão para a Lixeira (e também quando o leitor escolhido não abre o formato do e-book).</p>
<h4>Escrevendo uma regra</h4>
<p>Cada <code>-r</code> é uma regra: <code>-r TIPO:opção=valor,opção=valor</code>. O <b>tipo</b> vem primeiro, depois dois-pontos, depois as opções separadas por vírgula. Veja os tipos com <code>renome-cli rules</code>:</p>
${cmd("renome-cli rules", "Regras (renome-cli rules TIPO mostra as opções):\n  replace      Substituir texto\n  regex        Expressão regular\n  rearrange    Reorganizar partes\n  list         Nomes de uma lista\n  case         Maiúsculas / minúsculas\n  insert       Inserir\n  number       Numerar\n  remove       Remover caracteres\n  convert      Converter caracteres\n  removeRange  Remover trecho\n  charAt       Caractere em posição\n  extension    Extensão\n  movie        Filme\n  series       Série\n  music        Música\n  book         Livro\n  comic        Quadrinho\n  photo        Foto\n  subtitle     Legenda")}
<p>E as opções de um tipo com <code>renome-cli rules TIPO</code>; cada opção traz o nome (em inglês, igual em qualquer idioma), o que faz, os valores aceitos e o <b>padrão</b>, que vale quando você não a escreve:</p>
${cmd("renome-cli rules number", "Numerar (number)\n\nOpções:\n  template\n      Modelo\n      {n} número · {nome} nome atual · {pasta} nome da pasta\n      modelo com {chaves} · padrão: {nome} {n}\n  start\n      Início\n      número inteiro · padrão: 1\n  step\n      Passo\n      número inteiro · padrão: 1\n  digits\n      Dígitos\n      número inteiro 0…12 · padrão: 2\n  perFolder\n      Recomeçar a numeração em cada pasta\n      sim/não · padrão: no\n  pairs\n      Mesmo nome com outra extensão conta como um só\n      Um vídeo e suas legendas (filme.mkv, filme.pt-BR.srt) ou uma foto e seu RAW recebem o mesmo número ou a mesma linha.\n      sim/não · padrão: yes\n\nToda regra aceita também only=FILTRO (só nos arquivos) e off (desligada).")}
<ul>
  <li><b>Só o tipo</b> usa tudo no padrão: <code>-r case</code> é "maiúsculas/minúsculas" no modo padrão (Título inteligente).</li>
  <li><b>Sim/não</b>: escreva <code>yes</code> ou <code>no</code> (também valem <code>sim</code>, <code>não</code>, <code>true</code>, <code>false</code>, <code>1</code>, <code>0</code>).</li>
  <li><b>Texto com vírgula, ou com espaço no começo ou no fim</b>: ponha entre aspas duplas <i>dentro</i> da regra, como <code>find="a,b"</code>. Espaço no meio do texto não precisa de aspas.</li>
</ul>
${cmd("renome-cli preview . -r 'replace:find=\"a,b\",replace=x'", "~/Fotos\n  a,b.txt → x.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r 'replace:find=\" \",replace=_'", "~/Fotos\n  um dois tres.txt → um_dois_tres.txt\n1 arquivo · 1 alterado")}
<p>Várias regras: repita o <code>-r</code>. Elas rodam <b>na ordem em que você escreve</b>, e cada uma enxerga o resultado da anterior. Aqui a primeira troca <code>_</code> por espaço e a segunda arruma as maiúsculas:</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= ' -r case", "~/Fotos\n  IMG_0001.jpg → Img 0001.jpg\n  IMG_0002.jpg → Img 0002.jpg\n  ficha.pdf → Ficha.pdf\n  relatorio_final_v2.txt → Relatorio Final V2.txt\n4 arquivos · 4 alterados")}
<p>Todo tipo de regra aceita ainda duas opções extras:</p>
<ul>
  <li><code>only=FILTRO</code>: a regra só age nos arquivos que combinam com o filtro (o mesmo da lista da janela: <code>*.mp4</code>, <code>&gt;40MB</code>, <code>-trailer</code>…). Os outros passam por ela sem mudar.</li>
  <li><code>off</code>: deixa a regra desligada, como o botão da janela. Útil para guardar uma regra num conjunto sem usá-la.</li>
</ul>
${cmd("renome-cli preview . -r 'replace:find=Aula,replace=Lição,only=*.mp4'", "~/Aulas\n  Aula 01 - Intro.mp4 → Lição 01 - Intro.mp4\n  Aula 02 - Basico.mp4 → Lição 02 - Basico.mp4\n  Aula 03 - Final.mp4 → Lição 03 - Final.mp4\n4 arquivos · 3 alterados · 1 sem mudança")}
${cmd("renome-cli preview . -r 'replace:find=Aula,replace=Lição,off'", "3 arquivos · 0 alterados")}
<p>De onde vêm as regras (use uma forma ou combine; valem na ordem em que aparecem):</p>
<table>
  <tr><td><code>-r 'replace:find=_,replace= '</code></td><td>uma regra escrita na hora (repetível)</td></tr>
  <tr><td><code>--set "Minhas séries"</code></td><td>um conjunto salvo (veja <code>sets</code>, na próxima parte)</td></tr>
  <tr><td><code>--rules regras.json</code></td><td>um arquivo de regras exportado pela janela; <code>-</code> lê da entrada do terminal</td></tr>
  <tr><td><code>--saved</code></td><td>as regras que a janela lembrou ao fechar</td></tr>
</table>
<h4>Quando o comando dá erro</h4>
<p>Um engano de digitação nunca renomeia nada: o programa diz o que não entendeu e sai com o código <code>3</code>.</p>
${cmd("renome-cli preview . -r replace_text:find=a", "Erro: Regra desconhecida: replace_text (veja renome-cli rules)")}
${cmd("renome-cli preview . -r replace:search=a", "Erro: A regra replace não tem a opção search (veja renome-cli rules replace)")}
${cmd("renome-cli preview . -r number:digits=many", "Erro: Valor inválido para number.digits: many (esperado: número inteiro 0…12)")}
${cmd("renome-cli preview .", "Erro: Nenhuma regra: use -r, --set, --rules ou --saved.")}
<h4>As regras de texto, uma por uma</h4>
<p>Cada regra abaixo tem um exemplo; o capítulo da regra (<code>renome-cli manual replace</code>, por exemplo) explica as opções com mais calma. Todas aceitam <code>target=name</code> (só o nome, o padrão), <code>target=ext</code> (só a extensão) ou <code>target=full</code> (nome e extensão), quando a regra tem essa opção.</p>
<p><b>Substituir texto</b> (<code>replace</code>): <code>find</code> é o que procurar, <code>replace</code> o que colocar no lugar, <code>caseSensitive=yes</code> diferencia maiúsculas, <code>firstOnly=yes</code> troca só a primeira ocorrência.</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= '", "~/Fotos\n  relatorio_final_v2.txt → relatorio final v2.txt\n2 arquivos · 1 alterado · 1 sem mudança")}
${cmd("renome-cli preview . -r replace:find=jpg,replace=jpeg,target=ext", "~/Fotos\n  Foto Praia.jpg → Foto Praia.jpeg\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r replace:find=A,replace=x,caseSensitive=yes,firstOnly=yes", "~/Fotos\n  ARQ2.txt → xRQ2.txt\n2 arquivos · 1 alterado · 1 sem mudança")}
<p><b>Expressão regular</b> (<code>regex</code>): como a anterior, mas <code>pattern</code> é um padrão. No texto novo, <code>$1</code>, <code>$2</code>… são os trechos entre parênteses (e não <code>\\1</code>). Entre aspas simples, o terminal não mexe no <code>$</code>.</p>
${cmd("renome-cli preview . -r 'regex:pattern=^Aula (\\d+) - (.*)$,replace=$2 ($1)'", "~/Aulas\n  Aula 01 - Intro.mp4 → Intro (01).mp4\n  Aula 02 - Basico.mp4 → Basico (02).mp4\n  Aula 03 - Final.mp4 → Final (03).mp4\n3 arquivos · 3 alterados")}
${cmd("renome-cli preview . -r 'regex:pattern=\\d+,replace=#'", "~/Aulas\n  Aula 01 - Intro.mp4 → Aula # - Intro.mp4\n  Aula 02 - Basico.mp4 → Aula # - Basico.mp4\n  Aula 03 - Final.mp4 → Aula # - Final.mp4\n3 arquivos · 3 alterados")}
<p><b>Reorganizar partes</b> (<code>rearrange</code>): corta o nome nas partes separadas por <code>separator</code> e as monta na ordem de <code>order</code> (números das partes).</p>
${cmd("renome-cli preview . -r 'rearrange:separator= - ,order=2 1'", "~/Aulas\n  Aula 01 - Intro.mp4 → Intro Aula 01.mp4\n  Aula 02 - Basico.mp4 → Basico Aula 02.mp4\n  Aula 03 - Final.mp4 → Final Aula 03.mp4\n3 arquivos · 3 alterados")}
<p><b>Nomes de uma lista</b> (<code>list</code>): o 1º arquivo recebe a 1ª linha de <code>names</code>, o 2º a 2ª, e assim por diante. Separe as linhas com <code>\\n</code>. Vale a ordem da lista (veja <code>--sort</code>).</p>
${cmd("renome-cli preview . -r 'list:names=Introdução\\nPrimeiros passos\\nFechamento'", "~/Aulas\n  Aula 01 - Intro.mp4 → Introdução.mp4\n  Aula 02 - Basico.mp4 → Primeiros passos.mp4\n  Aula 03 - Final.mp4 → Fechamento.mp4\n3 arquivos · 3 alterados\n3 nomes para 3 arquivos")}
<p><b>Maiúsculas / minúsculas</b> (<code>case</code>), com <code>mode</code>: <code>lower</code>, <code>upper</code>, <code>sentence</code> (só a 1ª letra), <code>title</code> (cada palavra) ou <code>titleSmart</code> (o padrão: como <code>title</code>, mas palavras curtas de ligação — de, da, e, of, the… — ficam em minúsculas, fora do começo do nome). Em qualquer modo, <code>keepWords=SWAT,USA</code> mantém essas palavras como estão escritas.</p>
${cmd("renome-cli preview . -r case:mode=upper", "~/Fotos\n  relatório final.txt → RELATÓRIO FINAL.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r case:mode=lower", "~/Fotos\n  RELATÓRIO FINAL.TXT → relatório final.TXT\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r case:mode=sentence", "~/Fotos\n  um dois tres.txt → Um dois tres.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r case:mode=title", "~/Fotos\n  um dois tres.txt → Um Dois Tres.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r case:mode=upper,target=ext", "~/Fotos\n  Foto Praia.jpg → Foto Praia.JPG\n1 arquivo · 1 alterado")}
<p><b>Inserir</b> (<code>insert</code>): coloca um texto (<code>source=text</code>, com <code>text=</code>) ou uma data/nome (<code>source=now</code> a data de hoje, <code>modified</code> a de modificação do arquivo, <code>taken</code> a da foto, <code>folder</code> o nome da pasta) no lugar dado por <code>at</code>: <code>start</code>, <code>end</code> (antes da extensão), <code>index</code> (na posição <code>position</code>, contando do começo) ou <code>fromEnd</code> (contando do fim). <code>dateFormat</code> escolhe o formato da data (<code>%Y</code> ano, <code>%m</code> mês, <code>%d</code> dia, <code>%H</code> hora, <code>%M</code> minuto, <code>%S</code> segundo).</p>
${cmd("renome-cli preview . -r 'insert:text=Curso ,at=start'", "~/Aulas\n  Aula 01 - Intro.mp4 → Curso Aula 01 - Intro.mp4\n  Aula 02 - Basico.mp4 → Curso Aula 02 - Basico.mp4\n  Aula 03 - Final.mp4 → Curso Aula 03 - Final.mp4\n3 arquivos · 3 alterados")}
${cmd("renome-cli preview . -r insert:text=_v2,at=end", "~/Fotos\n  a1.txt → a1_v2.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r insert:text=X,at=index,position=2", "~/Fotos\n  a1.txt → aX1.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r insert:text=-,at=fromEnd,position=2", "~/Fotos\n  um dois tres.txt → um dois tr-es.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r 'insert:source=now,dateFormat=%Y-%m-%d ,at=start'", "~/Fotos\n  a1.txt → 2026-11-27 a1.txt\n1 arquivo · 1 alterado")}
<p><b>Numerar</b> (<code>number</code>): <code>template</code> usa <code>{n}</code> (o número), <code>{nome}</code> (o nome atual) e <code>{pasta}</code>; <code>start</code>, <code>step</code> e <code>digits</code> (quantos dígitos, com zeros à esquerda); <code>perFolder=yes</code> recomeça a contagem em cada pasta. A numeração segue a ordem da lista (<code>--sort</code>, <code>--desc</code>).</p>
${cmd("renome-cli preview . -r 'number:template={n}. {nome}'", "~/Aulas\n  Aula 01 - Intro.mp4 → 01. Aula 01 - Intro.mp4\n  Aula 02 - Basico.mp4 → 02. Aula 02 - Basico.mp4\n  Aula 03 - Final.mp4 → 03. Aula 03 - Final.mp4\n3 arquivos · 3 alterados")}
${cmd("renome-cli preview . -r 'number:template=Aula {n},start=10,step=5,digits=3'", "~/Aulas\n  Aula 01 - Intro.mp4 → Aula 010.mp4\n  Aula 02 - Basico.mp4 → Aula 015.mp4\n  Aula 03 - Final.mp4 → Aula 020.mp4\n3 arquivos · 3 alterados")}
<p><b>Remover caracteres</b> (<code>remove</code>): <code>extraSpaces</code> (espaços repetidos e nas pontas), <code>allSpaces</code>, <code>accents</code>, <code>digits</code>, <code>leadingNumber</code> (o número de faixa do começo), <code>chars</code> (uma lista de caracteres a tirar) e <code>maxLength</code> (corta o nome nesse tamanho).</p>
${cmd("renome-cli preview . -r remove:extraSpaces=yes", "~/Fotos\n    espaços   demais .txt → espaços demais.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r remove:accents=yes", "~/Fotos\n  relatório final.txt → relatorio final.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r remove:chars=-", "~/Aulas\n  Aula 01 - Intro.mp4 → Aula 01 Intro.mp4\n  Aula 02 - Basico.mp4 → Aula 02 Basico.mp4\n  Aula 03 - Final.mp4 → Aula 03 Final.mp4\n3 arquivos · 3 alterados")}
${cmd("renome-cli preview . -r remove:digits=yes", "~/Aulas\n  Aula 01 - Intro.mp4 → Aula - Intro.mp4\n  Aula 02 - Basico.mp4 → Aula - Basico.mp4\n  Aula 03 - Final.mp4 → Aula - Final.mp4\n3 arquivos · 3 alterados")}
${cmd("renome-cli preview . -r remove:maxLength=12", "~/Fotos\n  um nome muito comprido de verdade.txt → um nome muit.txt\n1 arquivo · 1 alterado")}
<p><b>Converter caracteres</b> (<code>convert</code>): <code>mojibake</code> (conserta acentos quebrados; ligado por padrão), <code>transliterate</code> (outros alfabetos em letras latinas), <code>splitWords</code> (separa palavras grudadas) e <code>webSafe</code> (<code>dash</code> ou <code>underscore</code>: só letras sem acento, números e pontos).</p>
${cmd("renome-cli preview . -r convert:mojibake=yes", "~/Fotos\n  SÃ£o Paulo.txt → São Paulo.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r convert:webSafe=dash", "~/Fotos\n  Café Preto.txt → Cafe-Preto.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r convert:splitWords=yes", "~/Fotos\n  MinhaViagemDeFerias.txt → Minha Viagem De Ferias.txt\n1 arquivo · 1 alterado")}
<p><b>Remover trecho</b> (<code>removeRange</code>): do ponto <code>from</code> (<code>start</code>, <code>position</code> com <code>fromPosition</code>, ou <code>text</code> com <code>fromText</code>) até o ponto <code>to</code> (<code>end</code>, <code>position</code> com <code>toPosition</code>, ou <code>text</code> com <code>toText</code>); <code>inclusive=yes</code> leva junto os textos que delimitam.</p>
${cmd("renome-cli preview . -r 'removeRange:from=text,fromText=Aula ,to=text,toText= - ,inclusive=yes'", "~/Aulas\n  Aula 01 - Intro.mp4 → Intro.mp4\n  Aula 02 - Basico.mp4 → Basico.mp4\n  Aula 03 - Final.mp4 → Final.mp4\n3 arquivos · 3 alterados")}
${cmd("renome-cli preview . -r removeRange:from=start,to=position,toPosition=5", "~/Aulas\n  Aula 01 - Intro.mp4 → 01 - Intro.mp4\n  Aula 02 - Basico.mp4 → 02 - Basico.mp4\n  Aula 03 - Final.mp4 → 03 - Final.mp4\n3 arquivos · 3 alterados")}
<p><b>Caractere em posição</b> (<code>charAt</code>): troca (<code>replace</code>) ou tira, se <code>replace</code> ficar vazio, o caractere da posição <code>position</code> (<code>fromEnd=yes</code> conta do fim); <code>onlyIf</code> faz isso só se o caractere for aquele.</p>
${cmd("renome-cli preview . -r 'charAt:position=1,replace=#'", "~/Fotos\n  a1.txt → #1.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r charAt:position=1,fromEnd=yes", "~/Fotos\n  um dois tres.txt → um dois tre.txt\n1 arquivo · 1 alterado")}
<p><b>Extensão</b> (<code>extension</code>), com <code>mode</code>: <code>lower</code>, <code>upper</code>, <code>set</code> (a extensão de <code>value</code>), <code>remove</code> ou <code>content</code> (a que o arquivo realmente é: um <code>.jpg</code> que é PNG vira <code>.png</code>).</p>
${cmd("renome-cli preview . -r extension:mode=lower", "~/Fotos\n  Note.TXT → Note.txt\n  Photo.JPG → Photo.jpg\n2 arquivos · 2 alterados")}
${cmd("renome-cli preview . -r extension:mode=set,value=jpg", "~/Fotos\n  other.JPG → other.jpg\n  photo.jpeg → photo.jpg\n2 arquivos · 2 alterados")}
${cmd("renome-cli preview . -r extension:mode=remove", "~/Fotos\n  leia-me.txt → leia-me\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r extension:mode=content", "~/Fotos\n  figura.jpg → figura.png\n1 arquivo · 1 alterado")}
<h4>As regras que buscam na internet ou leem o arquivo</h4>
<p>As de <b>filme, série, música, livro e quadrinho</b> buscam nos catálogos (TMDB, MusicBrainz, Open Library, Grand Comics Database…) e precisam das chaves que a janela também pede (<code>renome-cli keys</code>, na próxima parte). <b>Foto</b> e <b>legenda</b> trabalham só com o que há no arquivo e no nome, sem internet. Em todas, <code>renome-cli rules TIPO</code> lista as opções com o padrão, e <code>renome-cli manual TIPO</code> traz o capítulo da regra. Exemplos de partida:</p>
<ul>
  <li><code>renome-cli preview . -r movie</code>: filmes, no modelo <code>{título} ({ano}) [tmdbid-{id}]</code>. Mude o modelo com <code>-r 'movie:template={título} ({ano})'</code> (os nomes entre chaves seguem o idioma; <code>renome-cli rules movie</code> mostra quais há).</li>
  <li><code>renome-cli preview . -r 'series:folders=yes'</code>: episódios de série, com as pastas da série arrumadas.</li>
  <li><code>renome-cli preview . -r music</code>: músicas, pelas tags (e, se o arquivo não tiver, pelo som).</li>
  <li><code>renome-cli preview . -r book</code>, <code>-r comic</code>: livros e quadrinhos.</li>
  <li><code>renome-cli preview . -r subtitle</code>: legendas (converter, tirar propagandas, acertar o tempo).</li>
</ul>
<p>A regra de foto dá nome pela data em que a foto foi tirada (a do arquivo, senão a do nome) e funciona sem internet:</p>
${cmd("renome-cli preview . -r photo", "~/Fotos\n  IMG_20240315_101530.jpg → 2024-03-15 10.15.30.jpg\n  Screenshot_2023-12-01-08-05-00.png → 2023-12-01 08.05.00.png\n2 arquivos · 2 alterados")}
<h4>Todas as opções de preview e apply</h4>
<p>As opções valem para os dois comandos. Em cada uma, o exemplo mostra o efeito.</p>
<p><b><code>--filter EXPRESSÃO</code></b>: o filtro da lista da janela; só o que ele mostra é renomeado. Aceita nomes (<code>*.mp4</code>), tamanho (<code>&gt;40MB</code>), data (<code>=2024</code>, <code>&gt;=2024-06</code>), tempo (<code>&lt;7d</code>), pasta (<code>pasta:Temporada</code> ou <code>folder:…</code>) e <code>-</code> na frente para esconder (<code>-trailer</code>). Veja o capítulo "Lista de arquivos". O rodapé diz quantos arquivos entraram no filtro.</p>
${cmd("renome-cli preview . -r case:mode=upper --filter '>1MB'", "~/Fotos\n  grande.bin → GRANDE.bin\n1 de 2 arquivos (filtro) · 1 alterado")}
${cmd("renome-cli preview . -r case:mode=upper --filter '*.mp4 -notas'", "~/Fotos\n  Aula 01.mp4 → AULA 01.mp4\n1 de 3 arquivos (filtro) · 1 alterado")}
<p><b><code>--sort ORDEM</code></b> e <b><code>--desc</code></b>: a ordem dos arquivos (<code>name</code>, <code>new</code>, <code>ext</code>, <code>dir</code>, <code>size</code>, <code>modified</code>), que a numeração e a regra de lista seguem; <code>--desc</code> inverte.</p>
${cmd("renome-cli preview . -r 'number:template={n} {nome}' --sort name --desc", "~/Aulas\n  Aula 03 - Final.mp4 → 01 Aula 03 - Final.mp4\n  Aula 02 - Basico.mp4 → 02 Aula 02 - Basico.mp4\n  Aula 01 - Intro.mp4 → 03 Aula 01 - Intro.mp4\n3 arquivos · 3 alterados")}
<p><b><code>--hidden</code></b> inclui os arquivos ocultos (nomes que começam com ponto). <b><code>--no-recursive</code></b> não entra nas subpastas. Sem ele, as subpastas das pastas dadas entram:</p>
${cmd("renome-cli preview . -r case:mode=upper", "~/Fotos\n  a.txt → A.txt\n~/Fotos/sub\n  b.txt → B.txt\n2 arquivos · 2 alterados")}
${cmd("renome-cli preview . -r case:mode=upper --no-recursive", "~/Fotos\n  a.txt → A.txt\n1 arquivo · 1 alterado")}
${cmd("renome-cli preview . -r case:mode=upper --hidden", "~/Fotos\n  .segredo.txt → .SEGREDO.txt\n  a.txt → A.txt\n2 arquivos · 2 alterados")}
<p><b><code>--folders</code></b>: as pastas dadas entram elas mesmas, para serem renomeadas (em vez do que há dentro delas).</p>
${cmd("renome-cli preview ferias --folders -r case:mode=upper", "~/Fotos\n  ferias → FERIAS\n1 arquivo · 1 alterado")}
<p><b><code>--name CAMINHO=NOME</code></b>: dá um nome à mão a um arquivo, como digitar na coluna Novo nome. Repetível. Precisa de pelo menos uma regra (use <code>off</code> se só quer o nome à mão).</p>
${cmd("renome-cli preview . -r case:mode=upper --name a1.txt=primeiro.txt", "~/Fotos\n  a1.txt → primeiro.txt  (à mão)\n  a2.txt → A2.txt\n2 arquivos · 2 alterados")}
<p><b><code>--to PASTA</code></b> move os arquivos (já com o nome novo) para a pasta; <b><code>--copy</code></b>, junto, copia em vez de mover. A pasta é criada se não existir. Com a regra de filmes ou a de séries, os vídeos que o TMDB não identificou ficam onde estão (e a saída avisa quantos); <b><code>--move-unidentified</code></b>, junto, envia também esses.</p>
${cmd("renome-cli preview . -r case:mode=upper --to ~/Organizado", "~/Fotos\n  a.txt → ~/Organizado/A.txt\n  b.txt → ~/Organizado/B.txt\n2 arquivos · 2 alterados")}
${cmd("renome-cli apply a.txt --to ~/Copias --copy -r case:mode=upper --yes", "~/Fotos\n  a.txt → ~/Copias/A.txt\n1 arquivo · 1 alterado\n1 arquivo copiado")}
<p><b><code>--all</code></b> lista também os arquivos que não mudam (que normalmente ficam escondidos):</p>
${cmd("renome-cli preview . -r case:mode=upper --all", "~/Fotos\n  B.txt\n  a.txt → A.txt\n2 arquivos · 1 alterado")}
<p><b><code>--csv ARQUIVO</code></b> grava a lista num arquivo CSV (o <b>Exportar lista</b> da janela), que abre em qualquer planilha. <b><code>--missing</code></b> lista também o que falta (episódios, edições, faixas, filmes da coleção, volumes) e <b><code>--missing-csv ARQUIVO</code></b> grava isso num CSV.</p>
${cmd("renome-cli preview . -r case:mode=upper --csv list.csv", "~/Fotos\n  a.txt → A.txt\nLista exportada\n2 arquivos · 1 alterado · 1 sem mudança")}
<p><b><code>--yes</code></b> (<code>-y</code>) não pergunta antes de renomear. Em um script, sem terminal para responder, o <code>apply</code> exige <code>--yes</code>:</p>
${cmd("renome-cli apply . -r case:mode=upper", "~/Fotos\n  a.txt → A.txt\n1 arquivo · 1 alterado\nErro: Sem terminal para perguntar: use --yes para renomear.")}
<p><b><code>--strict</code></b>: se sobrar qualquer conflito (dois arquivos com o mesmo nome, um nome já existente…), não renomeia <b>nada</b>. Sem ele, renomeia o que está certo e deixa só os conflitos. Aqui <code>a1.txt</code> bate com o <code>arq.txt</code> que já existe:</p>
${cmd("renome-cli apply . -r replace:find=a1,replace=arq -r 'insert:text=_,at=end,only=b1*' --yes", "~/Fotos\n  a1.txt → arq.txt  (Já existe um arquivo com esse nome)\n  b1.txt → b1_.txt\n3 arquivos · 1 alterado · 1 conflito · 1 sem mudança\n1 arquivo renomeado")}
${cmd("renome-cli apply . -r replace:find=a1,replace=arq -r 'insert:text=_,at=end,only=b1*' --strict --yes", "~/Fotos\n  a1.txt → arq.txt  (Já existe um arquivo com esse nome)\n  b1.txt → b1_.txt\n3 arquivos · 1 alterado · 1 conflito · 1 sem mudança\n1 conflito: nada foi renomeado (--strict).")}
<p><b>Buscas em dúvida</b>: <code>--choose ask</code> (o padrão no terminal) mostra os candidatos numerados e espera o número; <code>auto</code> fica só com o que é certo; <code>skip</code> nem busca os duvidosos. Em vez do número, dá para digitar outra busca, como nas janelas de escolha: um link ou ID do catálogo, ou o nome, com <code>Título 1999</code> num filme, <code>título / autor</code> num livro, <code>artista / álbum</code> num álbum e <code>nome 1999 / editora</code> numa série de quadrinhos. <code>--pick CAMINHO=ID</code> força uma escolha (<code>tmdb:603</code>, um link do catálogo ou um título).</p>
<p><b><code>--edit CAMINHO:CAMPO=VALOR,…</code></b> faz o que a janela <b>Editar os dados</b> faz: corrige à mão os dados que a regra lê de um arquivo. Os campos mudam com a regra (<code>renome-cli preview --help</code> lista todos): música <code>title</code>, <code>artist</code>, <code>album</code>, <code>year</code>, <code>track</code>…; livro <code>title</code>, <code>authors</code>, <code>year</code>, <code>isbn</code>…; quadrinho <code>series</code>, <code>volume</code>, <code>number</code>…; foto <code>date</code>, <code>day</code>, <code>month</code>, <code>year</code>, <code>hour</code>, <code>minute</code>. Exemplo para um livro: <code>--edit "livro.epub:title=O Título,authors=Fulano; Beltrano"</code>. Uma foto com a data errada:</p>
${cmd("renome-cli preview . -r photo --edit 'IMG_20240315_101530.jpg:date=2018-03-27 14:30'", "~/Fotos\n  IMG_20240315_101530.jpg → 2018-03-27 14.30.00.jpg\n1 arquivo · 1 alterado")}
<p><b>Parar com <kbd>Ctrl</kbd>+<kbd>C</kbd></b>: durante as buscas faz o papel do botão Parar: o que já foi achado fica escolhido, e o programa pergunta se continua com isso. Durante a renomeação, para no ponto em que está: o que já foi renomeado fica no Histórico (e pode ser desfeito), e as etapas seguintes não são feitas. Um segundo <kbd>Ctrl</kbd>+<kbd>C</kbd>, ou um enquanto uma pergunta espera resposta, encerra na hora.</p>
<p>Depois de renomear, o resto acontece como na janela: tags e capas gravadas, <code>.nfo</code>, listas de reprodução, legendas baixadas, livros convertidos e os servidores de mídia avisados (<code>--no-server</code> não avisa).</p>
<h4>Opções que valem para todos os comandos</h4>
<table>
  <tr><td><code>--lang pt|en|es</code></td><td>idioma das mensagens, só nesta vez (o padrão é o das Opções)</td></tr>
  <tr><td><code>--json</code></td><td>escreve o resultado em JSON, para scripts (parte "scripts e limitações")</td></tr>
  <tr><td><code>--color auto|always|never</code></td><td>cores; <code>never</code> (ou a variável <code>NO_COLOR</code>) tira todas</td></tr>
  <tr><td><code>-q</code>, <code>--quiet</code></td><td>menos mensagens: só o que importa</td></tr>
  <tr><td><code>--no-server</code></td><td>não avisa os servidores de mídia depois de renomear</td></tr>
  <tr><td><code>-h</code>, <code>--help</code></td><td>a ajuda do comando</td></tr>
  <tr><td><code>-V</code>, <code>--version</code></td><td>a versão do programa</td></tr>
</table>`,
  },
  {
    id: "cli-commands",
    title: "Linha de comando: os outros comandos",
    sub: true,
    html: `
<p>Os exemplos desta parte foram rodados de verdade, numa pasta de teste. Os IDs e as horas do Histórico são só de exemplo: os seus serão outros.</p>
<h4>undo e history: o Histórico</h4>
<p>Toda renomeação feita por <code>apply</code> (ou pela janela) vira uma <b>entrada</b> do Histórico, com um <b>ID</b> como <code>20261127-093015-482-31207</code> (data, hora e um sufixo). Com ela dá para ver o que foi feito e desfazer. Para os exemplos, duas renomeações seguidas na mesma pasta:</p>
${cmd("renome-cli apply . -r 'replace:find=_,replace= ' --yes", "~/Fotos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  relatorio_final_v2.txt → relatorio final v2.txt\n4 arquivos · 3 alterados · 1 sem mudança\n3 arquivos renomeados")}
${cmd("renome-cli apply . -r case:mode=upper,target=ext --yes", "~/Fotos\n  IMG 0001.jpg → IMG 0001.JPG\n  IMG 0002.jpg → IMG 0002.JPG\n  ficha.pdf → ficha.PDF\n  relatorio final v2.txt → relatorio final v2.TXT\n4 arquivos · 4 alterados\n4 arquivos renomeados")}
<p><b><code>renome-cli history</code></b> (ou <code>history list</code>, que é a mesma coisa): lista as entradas, da mais nova para a mais velha. Cada linha tem o ID, a data, quantos arquivos e, se for o caso, <code>desfeito</code>. É de onde você copia o ID para os outros comandos.</p>
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 arquivos  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 arquivos  ")}
${cmd("renome-cli history list", "20261127-101244-097-31544  2026-11-27 10:12:44  4 arquivos  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 arquivos  ")}
<p><b><code>renome-cli history show ID</code></b>: mostra o que aquela entrada renomeou, nome antigo → novo. <b>O ID tem que ser inteiro</b>, como aparece na lista: selecione-o com o mouse, copie e cole no comando. Um número como <code>1</code> não vale:</p>
${cmd("renome-cli history show 20261127-093015-482-31207", "~/Fotos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  relatorio_final_v2.txt → relatorio final v2.txt")}
${cmd("renome-cli history show 1", "Erro: Não há entrada 1 no Histórico.")}
<p><b><code>renome-cli undo</code></b>: desfaz a <b>última</b> renomeação que ainda não foi desfeita, devolvendo os nomes antigos (e movendo de volta o que foi movido).</p>
${cmd("renome-cli undo", "4 arquivos restaurados")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 arquivos  desfeito\n20261127-093015-482-31207  2026-11-27 09:30:15  3 arquivos  ")}
<p><b><code>renome-cli undo ID</code></b>: desfaz uma entrada específica (copie o ID da lista). Aqui, a mais velha, depois de a mais nova já ter sido desfeita:</p>
${cmd("renome-cli undo 20261127-093015-482-31207", "3 arquivos restaurados")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 arquivos  desfeito\n20261127-093015-482-31207  2026-11-27 09:30:15  3 arquivos  desfeito")}
<p>Sem nada a desfazer, o <code>undo</code> só avisa:</p>
${cmd("renome-cli undo", "Nada para desfazer")}
<p><b>Cuidado com a ordem.</b> Desfaça primeiro a mais nova e depois as mais velhas. Se uma entrada mais nova mexeu nos mesmos arquivos e ainda não foi desfeita, desfazer a mais velha falha, porque os arquivos já não têm o nome que ela espera. Aqui, de novo duas renomeações seguidas (como no começo desta seção), sem nenhuma desfeita:</p>
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 arquivos  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 arquivos  ")}
${cmd("renome-cli undo 20261127-093015-482-31207", "0 arquivos restaurados\nErro: IMG 0001.jpg — arquivo não encontrado (foi movido ou apagado?)\nErro: IMG 0002.jpg — arquivo não encontrado (foi movido ou apagado?)\nErro: relatorio final v2.txt — arquivo não encontrado (foi movido ou apagado?)")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 arquivos  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 arquivos  Não foi possível desfazer")}
<p>Quando algo não pôde voltar (um arquivo foi movido, apagado ou já tem outro nome), o programa conta quantos voltaram, lista os que falharam e termina com o código <code>1</code>; a entrada fica marcada <b>Não foi possível desfazer</b> no Histórico.</p>
<p><b><code>renome-cli history delete ID</code></b>: apaga <b>só a entrada</b> do Histórico. <b>Os arquivos ficam como estão</b> (com o nome novo) e, sem a entrada, aquela renomeação não pode mais ser desfeita pelo programa. Serve para limpar entradas que você não vai mais desfazer.</p>
${cmd("renome-cli history delete 20261127-093015-482-31207", "Entrada 20261127-093015-482-31207 apagada.")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 arquivos  desfeito")}
<p><b><code>renome-cli history clear</code></b>: apaga <b>todas</b> as entradas. Também não mexe nos arquivos. Não pergunta nada, então use com cuidado.</p>
${cmd("renome-cli history clear", "1 entrada apagada.")}
${cmd("renome-cli history", "O Histórico está vazio.")}
<h4>sets: conjuntos de regras salvos</h4>
<p>Um conjunto é uma lista de regras com um nome, os mesmos <b>Conjuntos</b> da janela. Para salvar, escreva as regras como em <code>apply</code> (com <code>-r</code>, <code>--set</code>, <code>--rules</code> ou <code>--saved</code>) e dê o nome:</p>
${cmd("renome-cli sets save 'Aulas do curso' -r 'removeRange:from=text,fromText=Aula ,to=text,toText= - ,inclusive=yes' -r case", "Conjunto Aulas do curso salvo, com 2 regras.")}
<p><code>sets list</code> lista os conjuntos com quantas regras cada um tem; <code>sets show NOME</code> mostra as regras no mesmo formato do <code>-r</code> (dá para copiar e usar de novo):</p>
${cmd("renome-cli sets list", "Aulas do curso  2 regras")}
${cmd("renome-cli sets show 'Aulas do curso'", "-r 'removeRange:fromText=\"Aula \",toText=\" - \"'\n-r case")}
<p>Para usar um conjunto, <code>--set NOME</code> em <code>preview</code> ou <code>apply</code>:</p>
${cmd("renome-cli preview . --set 'Aulas do curso'", "~/Aulas\n  Aula 01 - Intro.mp4 → Intro.mp4\n  Aula 02 - Basico.mp4 → Basico.mp4\n  Aula 03 - Final.mp4 → Final.mp4\n3 arquivos · 3 alterados")}
<p><code>sets export NOME ARQUIVO</code> grava o conjunto num arquivo JSON, o mesmo formato que a janela exporta; sem o arquivo (ou com <code>-</code>) escreve na tela, para você ver ou redirecionar (<code>… &gt; aulas.json</code>). <code>sets import ARQUIVO</code> lê um arquivo desses e o salva como conjunto, com o nome do arquivo (<code>aulas.json</code> vira o conjunto <code>aulas</code>). Um arquivo de regras também pode ser usado direto, sem importar, com <code>--rules</code>:</p>
${cmd("renome-cli sets export 'Aulas do curso' aulas.json")}
${cmd("renome-cli sets export 'Aulas do curso'", "[\n  {\n    \"enabled\": true,\n    \"id\": \"s1a21b2c120000\",\n    \"rule\": {\n      \"from\": \"text\",\n      \"fromPosition\": 1,\n      \"fromText\": \"Aula \",\n      \"inclusive\": true,\n      \"to\": \"text\",\n      \"toPosition\": 1,\n      \"toText\": \" - \",\n      \"type\": \"removeRange\"\n    }\n  },\n  {\n    \"enabled\": true,\n    \"id\": \"s1a21b2c120010\",\n    \"rule\": {\n      \"keepWords\": \"\",\n      \"mode\": \"titleSmart\",\n      \"target\": \"name\",\n      \"type\": \"case\"\n    }\n  }\n]")}
${cmd("renome-cli sets import aulas.json", "Conjunto aulas salvo, com 2 regras.")}
${cmd("renome-cli preview . --rules aulas.json --filter '*.mp4'", "~/Aulas\n  Aula 01 - Intro.mp4 → Intro.mp4\n  Aula 02 - Basico.mp4 → Basico.mp4\n  Aula 03 - Final.mp4 → Final.mp4\n3 de 4 arquivos (filtro) · 3 alterados")}
<p><code>sets rename NOME NOVO</code> troca o nome e <code>sets delete NOME</code> apaga (só o conjunto salvo; nenhum arquivo seu):</p>
${cmd("renome-cli sets rename 'Aulas do curso' 'Limpar aulas'", "Conjunto Aulas do curso agora se chama Limpar aulas.")}
${cmd("renome-cli sets list", "aulas  2 regras\nLimpar aulas  2 regras")}
${cmd("renome-cli sets delete 'Limpar aulas'", "Conjunto Limpar aulas apagado.")}
${cmd("renome-cli sets list", "aulas  2 regras")}
<h4>options: as Opções do programa</h4>
<p>As mesmas Opções da engrenagem da janela. <code>options list</code> mostra todas, com o valor atual e o que cada uma faz. As marcadas "só da janela" não afetam o terminal (tema, tamanho do texto…), mas podem ser lidas e mudadas.</p>
${cmd("renome-cli options list", "lang = pt\n    Idioma · um de pt, en, es\nincludeHidden = false\n    Incluir arquivos ocultos ao adicionar pastas · sim/não\nwarnWindows = true\n    Avisar sobre nomes que o Windows não aceita · sim/não\nnumberClashes = false\n    Se dois arquivos ficarem com o mesmo nome, acrescentar (2), (3)… · sim/não\ntmdbLang = \n    Idioma dos títulos · um de auto, pt-BR, pt-PT, en-US, en-GB, es-ES, es-MX, fr-FR, it-IT, de-DE, ja-JP\ncacheDays = 7\n    Guardar as respostas por · um de 0, 1, 7, 30, 180\ncheckUpdates = true\n    Procurar versões novas ao abrir · sim/não\ntheme = system (só da janela)\n    Tema · um de light, dark, system\ntextSize = normal (só da janela)\n    Tamanho do texto · um de normal, large, larger\nconfirmApply = true (só da janela)\n    Pedir confirmação antes de renomear · sim/não\ndisableRulesAfterApply = true (só da janela)\n    Desligar as regras depois de renomear · sim/não\nrememberRules = true (só da janela)\n    Lembrar as regras ao fechar o programa · sim/não\nshowMissing = true (só da janela)\n    Mostrar na lista as linhas apagadas do que falta. Desmarcada, elas somem, mas continuam contadas aqui e na exportação. · sim/não")}
<p><code>options get NOME</code> mostra o valor de uma; <code>options set NOME VALOR</code> muda; <code>options reset NOME</code> volta ao padrão. Os valores aceitos aparecem na lista (<code>um de …</code>, <code>sim/não</code>, número); um valor fora da lista dá erro e nada muda:</p>
${cmd("renome-cli options get lang", "pt")}
${cmd("renome-cli options set cacheDays 30", "cacheDays = 30. Com a janela aberta, ela pode gravar por cima ao fechar.")}
${cmd("renome-cli options set warnWindows no", "warnWindows = false. Com a janela aberta, ela pode gravar por cima ao fechar.")}
${cmd("renome-cli options set cacheDays 5", "Erro: Valor inválido para options.cacheDays: 5 (esperado: um de 0, 1, 7, 30, 180)")}
${cmd("renome-cli options get language", "Erro: Opção desconhecida: language (veja renome-cli options list)")}
${cmd("renome-cli options reset cacheDays", "cacheDays = —. Com a janela aberta, ela pode gravar por cima ao fechar.")}
<p>Em sim/não, escreva <code>yes</code> ou <code>no</code> (valem também <code>sim</code>, <code>não</code>, <code>true</code>, <code>false</code>). Depois de <code>reset</code> o programa mostra <code>—</code>: a opção não tem mais valor guardado e vale o padrão. <b>Atenção</b>: mude as Opções com a janela fechada. Se ela estiver aberta, grava as Opções que tem ao fechar e pode desfazer a sua mudança (é o aviso que o programa repete).</p>
<h4>cache: as respostas guardadas das buscas</h4>
<p>As respostas dos catálogos ficam guardadas no disco (as Opções dizem por quanto tempo). <code>cache size</code> diz quanto ocupam; <code>cache clear</code> apaga tudo (chaves e senhas não estão ali), para uma busca nova mostrar o que mudou no catálogo:</p>
${cmd("renome-cli cache size", "As respostas guardadas ocupam 0 B.")}
${cmd("renome-cli cache clear", "Respostas guardadas apagadas.")}
<h4>keys: chaves e contas dos serviços</h4>
<p>As buscas online precisam de chaves de API ou contas gratuitas. O <code>keys</code> guarda no <b>cofre de senhas do sistema</b>, como a janela, e nunca mostra os valores.</p>
<ul>
  <li><code>renome-cli keys list</code>: lista as chaves e se estão definidas (nunca os valores). Os nomes são: <code>tmdb</code>, <code>google-books</code>, <code>comicvine</code>, <code>metron</code>, <code>discogs</code>, <code>opensubtitles-key</code>, <code>opensubtitles-user</code>, <code>opensubtitles-password</code>, <code>subdl</code>, <code>subsource</code>, <code>gcd-email</code>, <code>gcd-password</code>.</li>
  <li><code>renome-cli keys set tmdb</code>: pede o valor e você o digita <b>sem ele aparecer</b> na tela. Em um script, <code>--stdin</code> lê o valor da entrada, para a chave não ir parar no histórico do terminal: <code>printf '%s' "$CHAVE" | renome-cli keys set tmdb --stdin</code>. <b>Cuidado</b>: um valor vazio apaga a chave.</li>
  <li><code>renome-cli keys test tmdb</code>: testa a chave ou a conta, como o botão <b>Testar</b> das Opções, e diz se o serviço respondeu e aceitou.</li>
  <li><code>renome-cli keys delete tmdb</code>: apaga a chave do cofre.</li>
</ul>
<p>Em sistemas sem cofre de senhas, a chave vai para o arquivo de opções, sem criptografia, e o programa avisa.</p>
<h4>servers: avisar os servidores de mídia</h4>
<p>Depois de renomear, o Renome pode avisar o Jellyfin, o Emby ou o Plex de que aquelas pastas mudaram, como na aba <b>Servidor de mídia</b> das Opções. Cada servidor tem um <b>ID</b>, que você vê em <code>servers list</code>.</p>
<ol>
  <li><code>renome-cli servers add jellyfin http://192.168.0.10:8096</code> (use <code>jellyfin</code> também para o Emby; para o Plex, <code>plex</code>): adiciona o servidor, <b>pede a chave</b> (no Plex, o token; <code>--stdin</code> lê da entrada) e já lê as bibliotecas.</li>
  <li><code>renome-cli servers list</code>: lista os servidores e as pastas de cada biblioteca, dizendo qual está avisada e qual não tem pasta neste computador.</li>
  <li><code>renome-cli servers pair ID PASTA_NO_SERVIDOR PASTA_AQUI</code>: quando o servidor vê a pasta com outro caminho (num container, ou em outro computador), diz qual pasta daqui é a mesma. Exemplo: <code>renome-cli servers pair ID /media/filmes ~/Filmes</code>.</li>
  <li><code>renome-cli servers on ID PASTA_NO_SERVIDOR</code> avisa sobre aquela pasta; <code>servers off ID PASTA_NO_SERVIDOR</code> deixa de avisar.</li>
  <li><code>renome-cli servers libraries ID</code>: lê de novo as bibliotecas (para uma biblioteca criada depois no servidor); os pares ficam.</li>
  <li><code>renome-cli servers test ID</code>: testa o endereço e a chave.</li>
  <li><code>renome-cli servers remove ID</code>: tira o servidor.</li>
</ol>
<p>Um renomeado sem aviso: <code>--no-server</code> em qualquer comando que renomeia.</p>
<h4>duplicates: arquivos repetidos</h4>
<p><code>renome-cli duplicates PASTAS</code> procura repetições (as pastas entram com as subpastas) e <b>não apaga nada</b>. Escolha o que procurar:</p>
<ul>
  <li><code>--identical</code>: cópias idênticas, byte a byte, mesmo com nomes diferentes.</li>
  <li><code>--repeated</code>: a mesma música, filme, episódio, quadrinho ou livro em vários arquivos (formatos ou qualidades diferentes); a melhor de cada grupo vem marcada com ★.</li>
  <li><code>--similar</code>: fotos parecidas (mais lento, pois compara as imagens).</li>
  <li>Sem nenhuma das três, procura as cópias idênticas e as repetidas.</li>
</ul>
${cmd("renome-cli duplicates . --identical", "2 arquivos com cópia idêntica\n  1\n    ~/Fotos/copia de foto2.jpg (14 B)\n    ~/Fotos/photo2.jpg (14 B)")}
<p>Os grupos vêm numerados, e o programa não escolhe por você (só o <code>--repeated</code> marca a melhor com ★). Para ficar só com um de cada, mande os outros para a <b>Lixeira</b> com <code>--trash ARQUIVO…</code>, que recebe os arquivos a mandar e <b>não procura nada</b>. O programa lista os arquivos e pergunta antes (<code>--yes</code> não pergunta). Isso <b>não</b> pode ser desfeito pelo Histórico, mas a Lixeira do sistema guarda os arquivos e dá para restaurá-los de lá:</p>
<p><code>renome-cli duplicates --trash "copia de foto2.jpg"</code></p>
<p>Também aceitam <code>--hidden</code> (inclui arquivos ocultos) e <code>--no-recursive</code> (sem subpastas).</p>
<h4>rom: ROMs e imagens de disco</h4>
<p><code>renome-cli rom scan PASTAS --dat DAT</code> examina as pastas e conta o que está completo, parcial, ausente ou desconhecido, <b>sem alterar nada</b>; <code>renome-cli rom rename PASTAS --dat DAT</code> dá aos arquivos identificados os nomes do DAT: mostra o plano e pergunta antes (<code>--yes</code> não pergunta). É o mesmo módulo da janela (veja a regra <b>Jogo</b>). Em <code>preview</code> e <code>apply</code> a mesma identificação é a regra <code>rom</code>: <code>renome-cli apply PASTA -r rom:dats=sistema.dat</code> dá o nome do DAT aos arquivos identificados (com <code>--to</code>, os que nenhum DAT conhece ficam onde estão, e <code>--move-unidentified</code> os envia mesmo assim).</p>
<ul>
  <li><code>--dat DAT</code> (obrigatório; pode repetir): um arquivo DAT ou uma pasta de DATs.</li>
  <li><code>--ignore GLOB</code>, <code>--ext EXT</code>: ignora nomes (<code>*</code> e <code>?</code> valem) ou fica só com estas extensões; podem repetir.</li>
  <li><code>--check NOME=off|verify|fix</code>: cada verificação (<code>missing</code>, <code>name</code>, <code>case</code>, <code>size</code>, <code>hash</code>, <code>unneeded</code>). No <code>rename</code>, nomes e maiúsculas já corrigem.</li>
  <li><code>--name MODELO</code> e <code>--archive-name MODELO</code>: o nome de um arquivo solto (padrão <code>{file}</code>) e o de um compactado com um jogo inteiro (padrão <code>{game}</code>); campos <code>{file} {item} {ext} {game} {description} {year} {maker} {parent} {system}</code>.</li>
  <li><code>--fresh</code> lê tudo de novo; <code>--threads N</code>; <code>--no-nodump</code>.</li>
  <li><code>scan --list present|missing [--description]</code>: só a lista dos jogos, um por linha; <code>scan --show complete,partial,absent</code>: quais jogos detalhar (padrão: parciais).</li>
  <li><code>rename --to PASTA [--copy] [--by-dat]</code>: manda os identificados para a pasta, copiando ou movendo, com o nome do DAT.</li>
</ul>
${cmd("renome-cli rom scan ~/roms --dat sistema.dat --show partial", "24 arquivos examinados · 20 identificados · 4 desconhecidos · 18 jogos completos · 2 parciais · 5 ausentes · 7 itens faltando")}
<p>Só o <code>rom rename</code> mexe nos arquivos, e vai para o Histórico (<code>renome-cli undo</code> desfaz). Parar com <kbd>Ctrl</kbd>+<kbd>C</kbd> deixa tudo consistente.</p>
<h4>update: a versão nova</h4>
<ul>
  <li><code>renome-cli update check</code>: só procura, e diz se há versão nova e o endereço da página dela. (<code>renome-cli update</code> sozinho só mostra a ajuda.)</li>
  <li><code>renome-cli update install</code>: baixa a versão nova, confere a assinatura do projeto (um arquivo alterado no caminho é descartado) e instala, no AppImage, no Windows e no macOS. Com <code>.deb</code> ou <code>.rpm</code>, baixe o pacote da página da versão; no Flatpak, o próprio Flatpak atualiza.</li>
</ul>
<h4>manual: este manual</h4>
<p><code>renome-cli manual</code> mostra o índice, com o código de cada capítulo; <code>renome-cli manual CÓDIGO</code> mostra um capítulo (vale o começo do título também: <code>renome-cli manual numerar</code>); <code>--all</code> mostra o manual inteiro, que você pode ler aos poucos: <code>renome-cli manual --all | less</code>. Com <code>--json</code>, a saída é para um programa ler.</p>
${cmd("renome-cli manual", "  start          Primeiros passos\n  files          Lista de arquivos\n  rules          Como as regras funcionam\n  Por tipo de arquivo\n    r-movie        Filme (TMDB)\n    r-photo        Foto\n    r-subtitle     Legenda\n    r-book         Livro (Open Library, Google Books)\n    r-music        Música (tags)\n    r-comic        Quadrinho\n    r-series       Série (TMDB, AniList)\n  Texto do nome\n    r-charAt       Caractere em posição\n    r-convert      Converter caracteres\n    r-regex        Expressão regular\n    r-extension    Extensão\n    r-insert       Inserir\n    r-case         Maiúsculas / minúsculas\n    r-list         Nomes de uma lista\n    r-number       Numerar\n    r-remove       Remover caracteres\n    r-removeRange  Remover trecho\n    r-rearrange    Reorganizar partes\n    r-replace      Substituir texto\n  preview        Pré-visualização e conflitos\n  identical      Cópias idênticas\n  apply          Renomear e desfazer\n  recipes        Receitas\n  shortcuts      Atalhos de teclado\n  options        Opções\n  cli            Linha de comando\n    cli-rename     Linha de comando: renomear\n    cli-commands   Linha de comando: os outros comandos\n    cli-scripts    Linha de comando: scripts e limitações\n\nPara ler um capítulo: renome-cli manual CÓDIGO")}
<h4>completions: Tab completa os comandos</h4>
<p><code>renome-cli completions SHELL</code> escreve o complemento, e você o guarda onde o seu terminal o lê. Depois, <kbd>Tab</kbd> completa comandos, opções e até os tipos de regra. Reabra o terminal depois de instalar.</p>
<table>
  <tr><td>bash</td><td><code>renome-cli completions bash &gt; ~/.local/share/bash-completion/completions/renome-cli</code></td></tr>
  <tr><td>zsh</td><td><code>mkdir -p ~/.zfunc &amp;&amp; renome-cli completions zsh &gt; ~/.zfunc/_renome-cli</code>, e no <code>~/.zshrc</code>: <code>fpath+=(~/.zfunc)</code> e <code>autoload -U compinit &amp;&amp; compinit</code></td></tr>
  <tr><td>fish</td><td><code>renome-cli completions fish &gt; ~/.config/fish/completions/renome-cli.fish</code></td></tr>
  <tr><td>PowerShell</td><td><code>renome-cli completions powershell | Out-File -Append $PROFILE</code></td></tr>
  <tr><td>elvish</td><td><code>renome-cli completions elvish</code> (guarde onde o seu elvish lê)</td></tr>
</table>`,
  },
  {
    id: "cli-scripts",
    title: "Linha de comando: scripts e limitações",
    sub: true,
    html: `
<h4>Saída para programas: --json</h4>
<p><code>--json</code> escreve o resultado em JSON (os nomes dos campos são em inglês e não mudam, em qualquer idioma). O <code>preview</code> traz cada arquivo (<code>path</code>, <code>newPath</code>, <code>status</code>, <code>problem</code>) e os totais:</p>
${cmd("renome-cli preview . -r case:mode=upper --json", "{\n  \"items\": [\n    {\n      \"isDir\": false,\n      \"manual\": false,\n      \"newPath\": \"/home/ana/Fotos/A.txt\",\n      \"path\": \"/home/ana/Fotos/a.txt\",\n      \"problem\": null,\n      \"status\": \"ok\",\n      \"tags\": []\n    }\n  ],\n  \"missing\": [],\n  \"notes\": [],\n  \"totals\": {\n    \"changed\": 1,\n    \"conflicts\": 0,\n    \"files\": 1,\n    \"leftFolders\": 0,\n    \"sameThere\": 0\n  },\n  \"trash\": [],\n  \"trashFolders\": []\n}")}
<p>Os outros comandos também: <code>history --json</code> lista as entradas (<code>failed</code> maior que zero é uma entrada que não pôde ser desfeita), <code>undo --json</code> diz quantos voltaram e quais falharam, <code>duplicates --json</code> traz os grupos.</p>
${cmd("renome-cli history --json", "[\n  {\n    \"id\": \"20261127-101244-097-31544\",\n    \"created\": \"2026-11-27T10:12:44.482911037-03:00\",\n    \"count\": 4,\n    \"undone\": false,\n    \"reverted\": 0,\n    \"failed\": 0,\n    \"extra\": 0,\n    \"tagged\": 0\n  },\n  {\n    \"id\": \"20261127-093015-482-31207\",\n    \"created\": \"2026-11-27T09:30:15.482911037-03:00\",\n    \"count\": 3,\n    \"undone\": false,\n    \"reverted\": 0,\n    \"failed\": 3,\n    \"extra\": 0,\n    \"tagged\": 0\n  }\n]")}
${cmd("renome-cli undo --json", "{\"failed\":[],\"restored\":4}")}
${cmd("renome-cli duplicates . --identical --json", "{\n  \"identical\": [\n    [\n      \"/home/ana/Fotos/copia de foto2.jpg\",\n      \"/home/ana/Fotos/photo2.jpg\"\n    ]\n  ],\n  \"similar\": [],\n  \"songs\": [],\n  \"works\": []\n}")}
<p>Com o <code>jq</code> (um programa de terminal para ler JSON): <code>renome-cli history --json | jq -r '.[0].id'</code> escreve o ID da entrada mais nova.</p>
<h4>Códigos de saída</h4>
<p>O código de saída diz como terminou; no bash, <code>echo $?</code> mostra o do último comando (no PowerShell, <code>$LASTEXITCODE</code>).</p>
<table>
  <tr><td><code>0</code></td><td>deu certo</td></tr>
  <tr><td><code>1</code></td><td>algum arquivo falhou (não pôde ser renomeado, ou não pôde voltar)</td></tr>
  <tr><td><code>2</code></td><td>sobraram conflitos, ou casos em dúvida sem escolha. O que estava certo foi renomeado (com <code>--strict</code>, nada)</td></tr>
  <tr><td><code>3</code></td><td>comando, regra, opção ou valor errados (nada foi feito)</td></tr>
  <tr><td><code>130</code></td><td>parado com <kbd>Ctrl</kbd>+<kbd>C</kbd></td></tr>
</table>
<p>Um exemplo de script em bash: renomeia e só mostra a mensagem final se não houve problema.</p>
<p><code>if renome-cli apply ~/Fotos -r 'case:mode=lower' --yes --strict; then echo "tudo certo"; else echo "parou, código $?"; fi</code></p>
<h4>Em scripts e tarefas agendadas</h4>
<ul>
  <li>Sem terminal para perguntar, o <code>apply</code> exige <code>--yes</code> e, sem <code>--choose</code>, os casos em dúvida são tratados como <code>auto</code> (só o que é certo).</li>
  <li><code>--color never</code> (ou a variável <code>NO_COLOR</code>) tira as cores do que vai para um arquivo de registro.</li>
  <li>Use <code>--strict</code> quando preferir não renomear nada a renomear pela metade.</li>
  <li>Guarde o ID da entrada (<code>history --json</code>) se quiser desfazer depois.</li>
</ul>
<h4>Limitações</h4>
<ul>
  <li>Converter um livro para <b>PDF</b> precisa da janela (é ela que imprime as páginas); pelo terminal, a conversão para PDF avisa e o livro fica como está.</li>
  <li>A janela e o terminal nunca renomeiam ao mesmo tempo: um espera o outro terminar.</li>
  <li>Uma Opção mudada pelo terminal enquanto a janela está aberta pode ser desfeita quando a janela fechar, porque ela grava as Opções que tem; mude as Opções com a janela fechada.</li>
  <li>As escolhas pelo terminal mostram texto, não as capas que a janela compara.</li>
  <li>No Windows, numa sessão SSH as chaves não podem ser lidas nem guardadas (o Windows não abre o Gerenciador de Credenciais para ela): use um terminal da própria sessão.</li>
  <li>No macOS, numa sessão SSH as chaves podem ser lidas mas não guardadas (o chaveiro recusa): a chave vai para o arquivo de opções, e o renome-cli avisa. Na primeira vez que o renome-cli lê as chaves guardadas pela janela, o macOS pede a senha da sessão: escolha <b>Sempre Permitir</b>.</li>
  <li><code>history show</code> e <code>undo ID</code> pedem o ID inteiro, e <code>history clear</code> e <code>duplicates --trash</code> não podem ser desfeitos pelo programa.</li>
</ul>`,
  },
];
