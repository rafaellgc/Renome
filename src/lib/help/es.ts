import { cmd, ex, type Section } from "./types";

export const es: Section[] = [
  {
    id: "start",
    title: "Primeros pasos",
    html: `
<p>Renome renombra muchos archivos a la vez, en tres pasos:</p>
<ol>
  <li><b>Añada los archivos</b>: arrastre archivos o carpetas a la ventana, o use <b>+ Añadir</b>.</li>
  <li><b>Arme las reglas</b>: en <b>+ Regla</b>, elija qué hacer con los nombres (reemplazar texto, numerar, insertar una fecha…). La columna <b>Nuevo nombre</b> muestra el resultado al instante, antes de cambiar nada en el disco.</li>
  <li><b>Renombre</b>: haga clic en <b>Renombrar</b> (o <kbd>Ctrl</kbd>+<kbd>Enter</kbd>). Si algo sale mal, deshágalo en el <b>Historial</b>.</li>
</ol>
<p>Nada cambia en el disco hasta que haga clic en Renombrar, así que puede experimentar con libertad.</p>`,
  },
  {
    id: "files",
    title: "Lista de archivos",
    html: `
<h4>Añadir</h4>
<p>El botón <b>+ Añadir</b> tiene tres opciones:</p>
<ul>
  <li><b>Archivos…</b>: elija uno o varios archivos.</li>
  <li><b>Carpetas (con subcarpetas)…</b>: añade todos los archivos de dentro de las carpetas, incluidas las subcarpetas.</li>
  <li><b>Carpetas (renombrar las propias carpetas)…</b>: añade las carpetas en sí, para cambiar su nombre. Aparecen con un icono de carpeta.</li>
</ul>
<p>Arrastrar a la ventana funciona como "Archivos" y "Carpetas (con subcarpetas)". Los archivos que ya están en la lista se ignoran, y los recién añadidos quedan seleccionados.</p>
<p>Los archivos ocultos (que empiezan con punto, como <code>.config</code>, y, en Windows, los marcados como ocultos o de sistema, como <code>desktop.ini</code> y <code>Thumbs.db</code>) quedan fuera al añadir carpetas, salvo que active la opción correspondiente. Una carpeta oculta que usted mismo añade entra con todo lo que tiene.</p>
<p>También puede abrir el programa con archivos: <code>renome foto1.jpg foto2.jpg carpeta/</code>.</p>

<h4>Filtrar</h4>
<p>El campo <b>Filtrar</b> muestra solo los archivos que coinciden. <b>Solo se renombran los archivos visibles</b>, y la numeración cuenta solo esos.</p>
<ul>
  <li>Términos separados por comas o espacios: <code>jpg, vacaciones</code> muestra los nombres que contienen "jpg" <i>o</i> "vacaciones".</li>
  <li><code>*</code> y <code>?</code> son comodines: <code>*.png</code> (termina en .png), <code>IMG_????.jpg</code> (cuatro caracteres cualesquiera).</li>
  <li>Entre comillas, busca la frase completa: <code>"breaking bad"</code>.</li>
  <li>Con <code>-</code> delante, oculta lo que coincide: <code>-*.srt</code> oculta los subtítulos; <code>*.mkv -sample</code> muestra los .mkv, salvo las muestras.</li>
  <li>Mayúsculas y acentos no importan: <code>cancion</code> encuentra "Canción".</li>
  <li><b>Tamaño</b>: <code>&gt;700MB</code> muestra los archivos de más de 700 MB; <code>&lt;100MB</code>, los menores. Unidades: B, KB, MB, GB y TB, como en la columna Tamaño. Con decimales, use punto: <code>&lt;1.5GB</code>. Los espacios no molestan: <code>&gt; 40 MB</code> vale igual.</li>
  <li><b>Fecha de modificación</b> (la de la columna Modificado), como año, mes o día, siempre el año primero: <code>=2024</code> (en 2024), <code>&gt;=2024-06</code> (desde junio de 2024), <code>&lt;2024-05-12</code> (antes del 12 de mayo de 2024). <code>&gt;2024</code> quiere decir desde 2025.</li>
  <li><b>Hace cuánto</b> se modificó: <code>&lt;7d</code> (en los últimos 7 días), <code>&gt;3mes</code> (hace más de 3 meses), <code>&gt;1a</code> (hace más de un año). Unidades: <code>d</code> (días), <code>sem</code> (semanas), <code>mes</code> (meses) y <code>a</code> (años); también escrito entero: <code>&lt; 2 semanas</code>.</li>
  <li><b>Carpeta</b>: <code>carpeta:</code> delante del texto busca en el nombre de las carpetas donde está el archivo, desde la carpeta que añadió: <code>carpeta:"Temporada 2"</code> (entre comillas si tiene espacios), <code>-carpeta:extras</code> oculta lo que está en una carpeta Extras, <code>carpeta:S0?</code> acepta comodines. Con varias, basta que coincida una.</li>
  <li>Tamaño y fecha se suman al resto, y todos deben cumplirse: <code>*.mkv &gt;1GB</code> muestra solo los .mkv de más de 1 GB; <code>&gt;=2024-01 &lt;2024-07</code>, el primer semestre de 2024. Con <code>-</code> delante, se invierte: <code>-&lt;100MB</code> oculta los pequeños.</li>
  <li>Las carpetas de la lista no tienen tamaño: un filtro de tamaño las oculta. La fecha es la del archivo, no la de cuándo se tomó una foto.</li>
</ul>

<h4>Ordenar y organizar</h4>
<ul>
  <li>Haga clic en el título de una columna para ordenar; otra vez para invertir.</li>
  <li>Para leer nombres largos, arrastre el borde derecho del título de <b>Nombre actual</b>, <b>Nuevo nombre</b> o <b>Carpeta</b> para ensanchar la columna (la lista se desplaza de lado si no cabe). Nunca queda más estrecha de lo normal; doble clic en el borde la devuelve a lo normal. El ancho dura hasta limpiar la lista o cerrar el programa: no se guarda.</li>
  <li>El orden predeterminado es por <b>Nuevo nombre</b>: la lista se reordena mientras cambia las reglas.</li>
  <li>Seleccione con clic, <kbd>Ctrl</kbd>+clic (varios) y <kbd>Mayús</kbd>+clic (un intervalo).</li>
  <li><b>⤒ ⤓</b> mueven los seleccionados hacia arriba o abajo, útil para ajustar la numeración. No funcionan con el orden por Nuevo nombre.</li>
  <li><b>Quitar</b> (o <kbd>Supr</kbd>) saca los seleccionados de la lista; <b>Limpiar</b> la vacía. Los archivos del disco no se tocan. Lo que las búsquedas encontraron para ellos también sale, y un archivo añadido de nuevo empieza de cero (<kbd>Ctrl</kbd>+<kbd>Z</kbd> lo trae todo de vuelta).</li>
  <li><kbd>Ctrl</kbd>+<kbd>Z</kbd> deshace el último cambio en la lista.</li>
</ul>

<h4>Columnas de información</h4>
<p>El botón <b>☰</b>, en el extremo izquierdo del encabezado de la lista, aparece según las reglas y activa columnas con lo que guardan los archivos: con la regla de música, <b>Artista</b>, <b>Álbum</b>, <b>Título</b>, <b>Pista</b>, <b>Año</b>, <b>Género</b>, <b>Duración</b> y <b>Formato</b> (como <code>MP3 · 320 kbps</code> o <code>FLAC · 24/96</code>); con la de película o serie, <b>Resolución</b> y <b>Códec</b>; con la regla Insertar usando la fecha en que se tomó la foto, <b>Fecha de la foto</b>. Sin ninguna de estas, el botón no aparece. La elección queda guardada y vuelve con la regla. Haga clic en el título de una para ordenar la lista: al ordenar por artista o año, cada álbum queda en orden de disco y pista. Los archivos sin la información van al final. <b>Exportar lista</b> incluye también las columnas activadas.</p>
<p><b>Limitaciones:</b> la información se lee del propio archivo, solo mientras la columna está activada; en carpetas grandes o discos lentos, ordenar por una de estas columnas la primera vez tarda un poco, porque hay que leer cada archivo. La resolución y el códec solo salen de los formatos de vídeo que Renome lee (MKV, WebM, MP4, MOV, AVI, MPEG y FLV), y la fecha de la foto solo de fotos con datos EXIF. Con muchas columnas activadas en una ventana estrecha, la lista se desplaza hacia los lados.</p>`,
  },
  {
    id: "rules",
    title: "Cómo funcionan las reglas",
    html: `
<p>Las reglas se aplican <b>de arriba abajo</b>, cada una sobre el resultado de la anterior. El orden importa: numerar y luego cambiar mayúsculas no da lo mismo que al revés.</p>
<ul>
  <li>La <b>casilla</b> del título activa y desactiva la regla sin borrarla. Desactivada, queda bloqueada: para cambiar sus opciones o buscar, actívela antes.</li>
  <li>Las flechas arriba y abajo cambian el orden; la <b>×</b> quita la regla; un clic en el título pliega la tarjeta, que entonces muestra un resumen de lo que hace la regla (el texto reemplazado, la plantilla, cuántos se encontraron).</li>
  <li>Las reglas largas (película, serie, música, libro, cómic, foto, subtítulo) se dividen en bloques con títulos (<b>Nombre</b>, <b>Búsqueda</b>, <b>Archivos al lado</b>, <b>Dentro del archivo</b>…). Una explicación larga muestra dos líneas; haga clic en ella para leer el resto.</li>
  <li>Una regla con error (una expresión inválida, por ejemplo) queda con borde rojo y se ignora hasta que se corrija.</li>
  <li><b>Una regla por tipo de archivo a la vez</b>: película, serie, música, libro, cómic y foto no van juntas, porque cada una hace el nombre entero (la de foto también renombra vídeos por la fecha) y una desharía los nombres de la otra. La regla de subtítulo entra una sola vez y solo combina con película y serie (o con ninguna de ellas, para arreglar subtítulos sueltos); con música, libro, cómic o foto queda desactivada. Con una de ellas en la lista, las demás quedan desactivadas en <b>+ Regla</b> hasta que se quite (desactivarla no basta). Las demás reglas (reemplazar, numerar, insertar…) combinan con cualquiera. Un conjunto de reglas guardado antes con más de una se abre solo con la primera, y un aviso dice cuáles quedaron fuera. Para una carpeta con películas y series mezcladas, renombre en dos pasadas.</li>
  <li>Una búsqueda en internet (película, serie, música, libro, cómic) se puede detener con <b>Detener</b>, en el cuadro de progreso. Lo encontrado se queda, y buscar de nuevo sigue con el resto. La consulta en curso termina antes, lo que puede tardar unos segundos.</li>
  <li><b>Pegar un enlace</b>: cuando la búsqueda por nombre no encuentra el correcto, pegue en el campo de búsqueda de la ventana de elección el enlace de la página en el catálogo, y viene exactamente ese elemento. Película: enlace de TMDB o IMDb, o el código <code>tt…</code>. Serie: ID o enlace de TMDB, enlace de IMDb, o ID/enlace de AniList. Libro: un ISBN o el enlace de Open Library. Álbum (en el campo del álbum): enlace del lanzamiento en MusicBrainz o Discogs. Cómic: enlace de la serie en el catálogo elegido en la regla (Comic Vine, también de un número; GCD; MangaDex; AniList; MangaUpdates). Limitaciones: en Metron solo sirve la dirección con el número de la serie (no la del nombre); un enlace de un catálogo distinto al de la regla se rechaza; un número solo se lee como título (solo en la serie vale como ID).</li>
</ul>
<h4>Solo en los archivos</h4>
<p>Al final de cada regla de texto (reemplazar, numerar, mayúsculas, lista…) está el campo <b>Solo en los archivos</b>. Vacío, la regla vale para todos. Con algo escrito, igual que en el filtro de la lista (<code>srt</code>, <code>*.mkv</code>, <code>vacaciones</code>, <code>-trailer</code>, <code>&gt;700MB</code>, <code>&gt;=2024</code>), solo actúa en los archivos que coinciden; los demás pasan sin cambios. Ejemplo: mayúsculas solo en los subtítulos, con <code>srt</code>. Las reglas por tipo de archivo (película, serie, música…) no tienen el campo, porque ya eligen sus archivos.</p>
<h4>Aplicar a</h4>
<p>Varias reglas preguntan dónde actuar:</p>
<ul>
  <li><b>Nombre (sin extensión)</b>: lo predeterminado. En <code>foto.jpg</code>, actúa solo sobre <code>foto</code>.</li>
  <li><b>Extensión</b>: solo sobre <code>jpg</code>.</li>
  <li><b>Nombre completo</b>: sobre <code>foto.jpg</code> entero.</li>
</ul>
<p>Las carpetas no tienen extensión: en <code>Serie.2020</code>, el <code>.2020</code> es parte del nombre.</p>
<h4>Guardar y abrir reglas</h4>
<p>El botón <b>Conjuntos</b>, junto a <b>+ Regla</b>, guarda conjuntos de reglas con un nombre dentro del programa. <b>Guardar las reglas actuales…</b> pide un nombre y guarda; los conjuntos guardados aparecen en la lista, en orden alfabético, con cuántas reglas tienen. Un clic en uno lo abre en lugar de las reglas actuales. El lápiz lo renombra y la papelera lo elimina (eliminar no toca las reglas abiertas). Guardar con el nombre de un conjunto que ya existe pregunta antes de reemplazarlo. Para llevar un conjunto a otro equipo, use <b>Exportar a un archivo…</b> e <b>Importar de un archivo…</b> (archivos <code>.json</code>). Por defecto, el programa también recuerda las reglas al cerrarse.</p>
<h4>Posiciones</h4>
<p>Cuando una regla pide una posición, cuenta caracteres visibles desde 1. Las letras con tilde y los emojis cuentan como un carácter.</p>`,
  },
  {
    id: "r-replace",
    title: "Reemplazar texto",
    sub: true,
    html: `
<p>Cambia un texto por otro.</p>
${ex("foto_de_vacaciones.jpg", "foto de vacaciones.jpg")}
<ul>
  <li><b>Buscar</b> y <b>Reemplazar por</b>: deje "Reemplazar por" vacío para borrar el texto. Lo que escribe se encuentra en cualquier forma en que esté escrito en el nombre: <code>?</code> encuentra <code>？</code> y las otras formas anchas y parecidas que algunos programas ponen en lugar de los signos que Windows no acepta; <code>ción</code> encuentra también las letras guardadas con el acento aparte (como las guarda macOS); <code>fi</code> encuentra la ligadura <code>ﬁ</code>; <code>'</code> y <code>-</code> encuentran <code>’</code> y <code>–</code>; los caracteres invisibles en medio no estorban. Una forma especial escrita (<code>？</code>, <code>–</code>) encuentra solo a sí misma. Expresión regular busca exactamente lo que está escrito.</li>
  <li><b>Distinguir mayúsculas</b>: sin marcar, "Foto" también encuentra "foto" y "FOTO".</li>
  <li><b>Solo la 1ª aparición en cada nombre</b>: cambia solo la primera vez que aparece el texto <i>en cada nombre</i>. En <code>a_b_c</code>, cambiar <code>_</code> por un espacio da <code>a b_c</code>. Si el texto aparece una sola vez, todos los nombres cambian igual.</li>
</ul>`,
  },
  {
    id: "r-regex",
    title: "Expresión regular",
    sub: true,
    html: `
<p>Para patrones que "Reemplazar texto" no alcanza. Los grupos entre paréntesis se reutilizan en el reemplazo como <code>$1</code>, <code>$2</code>…</p>
${ex("01 - Apertura.mp3", "Apertura (01).mp3")}
<p>Expresión <code>(\\d+) - (.*)</code>, reemplazar por <code>$2 ($1)</code>.</p>
<table>
  <tr><td><code>.</code></td><td>cualquier carácter</td></tr>
  <tr><td><code>\\d</code> <code>\\s</code> <code>\\w</code></td><td>dígito, espacio, letra/dígito/_</td></tr>
  <tr><td><code>*</code> <code>+</code> <code>?</code></td><td>cero o más, uno o más, opcional</td></tr>
  <tr><td><code>{2}</code> <code>{1,3}</code></td><td>exactamente 2, de 1 a 3 veces</td></tr>
  <tr><td><code>[abc]</code> <code>[^abc]</code></td><td>uno de esos caracteres, cualquiera menos esos</td></tr>
  <tr><td><code>^</code> <code>$</code></td><td>inicio y fin del texto</td></tr>
  <tr><td><code>( )</code></td><td>grupo, reutilizado como <code>$1</code>, <code>$2</code>…</td></tr>
  <tr><td><code>\\.</code> <code>\\(</code></td><td>el propio punto, el propio paréntesis</td></tr>
</table>
<p class="tip">Si un grupo va seguido de letras o dígitos, use llaves: <code>\${1}a</code>. Escrito <code>$1a</code>, el programa busca un grupo llamado "1a", que no existe.</p>
<p>También funcionan los grupos con nombre: <code>(?P&lt;anio&gt;\\d{4})</code> y luego <code>\${anio}</code>.</p>`,
  },
  {
    id: "r-rearrange",
    title: "Reorganizar partes",
    sub: true,
    html: `
<p>Divide el nombre en un separador y lo arma de nuevo en otro orden. No hacen falta expresiones regulares.</p>
${ex("Serie - Episodio - S01E02.mkv", "Serie - S01E02 - Episodio.mkv")}
<ul>
  <li><b>Separador</b>: el texto entre las partes (aquí, <code> - </code>). Se quitan los espacios alrededor de cada parte y se descartan las partes vacías.</li>
  <li>La tarjeta muestra las partes del primer archivo de la lista, numeradas. <b>Haga clic en una parte</b> para añadirla al nuevo orden.</li>
  <li><b>Nuevo orden</b>: los números son las partes; todo lo demás se mantiene como texto. Para el ejemplo: <code>1 - 3 - 2</code>.</li>
  <li>Las partes que no aparecen en el orden se eliminan. El orden <code>2 (1)</code> en <code>García - Ana</code> da <code>Ana (García)</code>.</li>
  <li>Si un nombre tiene menos partes de las que pide el orden, queda como está.</li>
</ul>`,
  },
  {
    id: "r-list",
    title: "Nombres de una lista",
    sub: true,
    html: `
<p>Da a cada archivo un nombre de una lista que usted escribe o pega. Sirve cuando ninguna base de datos tiene la obra, o la tiene mal: copie la lista de episodios o pistas de un sitio web y aplíquela de una vez.</p>
<ul>
  <li>Un nombre por línea: la 1.ª línea va al 1.er archivo de la tabla, la 2.ª al 2.º, y así sucesivamente. Cuenta el orden actual de la tabla (ordénela antes, con clic en las columnas o moviendo los archivos) y solo los archivos que muestra el filtro. Las líneas en blanco no cuentan.</li>
  <li><b>Mismo nombre con otra extensión cuenta como uno</b> (activado en las reglas nuevas): un video y sus subtítulos, o una foto y su RAW, ocupan una sola línea y reciben el mismo nombre; cada uno conserva su extensión, el subtítulo su idioma (<code>Nombre.es.srt</code>) y la edición la extensión de la foto (<code>Nombre.CR2.xmp</code>).</li>
  <li><b>Rellenar con los nombres actuales</b> (aparece con el cuadro vacío): pone en el cuadro los nombres de la tabla, en su orden. Luego basta con editar los que deben cambiar; los que quedan iguales no cambian.</li>
</ul>
${ex("Archivo 01.mkv", "Primer Episodio.mkv")}
<p>Cada archivo conserva su extensión. Si la línea termina con la misma extensión del archivo (<code>Primer Episodio.mkv</code>), no se repite. Debajo de la tarjeta se ve cuántos nombres hay para cuántos archivos; con menos nombres, los últimos archivos no cambian.</p>
<p>Con <b>Solo en los archivos</b> rellenado, el orden cuenta solo los archivos que coinciden; entonces el botón de rellenar desaparece y la tarjeta muestra solo cuántos nombres hay.</p>
<p><b>Limitaciones</b>: un archivo de más o de menos en la tabla desplaza todos los nombres siguientes; revise la vista previa antes de renombrar. Con subtítulos junto a los videos, active <b>Mismo nombre con otra extensión cuenta como uno</b>, o escriba <code>mkv</code> en <b>Solo en los archivos</b>.</p>`,
  },
  {
    id: "r-case",
    title: "Mayúsculas / minúsculas",
    sub: true,
    html: `
<ul>
  <li><b>minúsculas</b>: <code>Foto De La Playa</code> → <code>foto de la playa</code></li>
  <li><b>MAYÚSCULAS</b>: → <code>FOTO DE LA PLAYA</code></li>
  <li><b>Primera letra mayúscula</b>: → <code>Foto de la playa</code></li>
  <li><b>Cada Palabra En Mayúscula</b>: → <code>Foto De La Playa</code></li>
  <li><b>Cada Palabra, excepto de/la/y/of…</b>: → <code>Foto de la Playa</code>. Las palabras cortas de enlace (de, del, la, los, y, con, of, the, and, da, do…) quedan en minúsculas, salvo al inicio del nombre o de una parte (después de <code> - </code>, <code>:</code> o <code>(</code>).</li>
</ul>
<p>En los dos modos "Cada Palabra", los números romanos quedan en mayúsculas (<code>Fase III</code>, <code>Parte II</code>) y las palabras con mayúsculas en medio quedan como están (<code>iPhone</code>, <code>McDonald's</code>).</p>
<p><b>Mantener como está escrito</b> (en cualquier modo): palabras, separadas por comas, que quedan exactamente como están en el nombre. Escríbalas en mayúsculas o minúsculas, da igual: con <code>swat</code>, <b>minúsculas</b> convierte <code>SWAT Kats - S01E01</code> en <code>SWAT kats - s01e01</code>. Solo cuenta la palabra entera (<code>swa</code> no toma <code>SWAT</code>). Empieza vacío.</p>
<p>Use "Aplicar a: Extensión" para cambiar solo la extensión.</p>`,
  },
  {
    id: "r-insert",
    title: "Insertar",
    sub: true,
    html: `
<p>Añade algo al nombre.</p>
<h4>Qué</h4>
<ul>
  <li><b>Texto</b>: un texto fijo.</li>
  <li><b>Fecha actual</b>: la fecha de hoy.</li>
  <li><b>Fecha de modificación del archivo</b>.</li>
  <li><b>Fecha en que se tomó la foto</b>: leída de los datos EXIF de la foto (JPEG, HEIC, PNG, WebP, TIFF y formatos RAW). Las fotos sin esa fecha quedan como están, salvo que <b>"Sin esa fecha, usar la de modificación"</b> esté marcado. Los vídeos aún no se leen.</li>
  <li><b>Nombre de la carpeta</b>: el nombre de la carpeta donde está el archivo.</li>
</ul>
${ex("IMG_1234.jpg", "2024-07-15 IMG_1234.jpg")}
<h4>Formato de fecha</h4>
<table>
  <tr><td><code>%Y</code> <code>%y</code></td><td>año con 4 o 2 dígitos (2024, 24)</td></tr>
  <tr><td><code>%m</code> <code>%d</code></td><td>mes y día (07, 15)</td></tr>
  <tr><td><code>%H</code> <code>%M</code> <code>%S</code></td><td>hora, minuto, segundo</td></tr>
  <tr><td><code>%j</code></td><td>día del año (001–366)</td></tr>
</table>
<p>Ejemplo: <code>%Y-%m-%d %H.%M.%S</code> da <code>2024-07-15 14.32.10</code>. Una <code>/</code> en el formato se convierte en <code>-</code>, porque los nombres de archivo no admiten barras.</p>
<h4>Dónde</h4>
<ul>
  <li><b>Al inicio</b> o <b>Al final</b> del nombre (antes de la extensión).</li>
  <li><b>En la posición</b> N: antes del N-ésimo carácter (1 = al inicio).</li>
  <li><b>En la posición (contando desde el final)</b> N: N caracteres antes del final (0 = al final, 1 = antes del último).</li>
</ul>`,
  },
  {
    id: "r-number",
    title: "Numerar",
    sub: true,
    html: `
<p>Numera los archivos en el orden de la lista.</p>
${ex("playa.jpg", "Viaje 01.jpg")}
<ul>
  <li><b>Plantilla</b>: el nuevo nombre, con variables:
    <ul>
      <li><code>{n}</code>: el número;</li>
      <li><code>{nombre}</code>: el nombre actual (sin extensión);</li>
      <li><code>{carpeta}</code>: el nombre de la carpeta donde está el archivo.</li>
    </ul>
    Ejemplos: <code>Viaje {n}</code>, <code>{nombre} - {n}</code>, <code>{carpeta} {n}</code>.</li>
  <li><b>Inicio</b> y <b>Paso</b>: 1 y 1 dan 1, 2, 3…; 10 y 10 dan 10, 20, 30…; un paso negativo cuenta hacia atrás.</li>
  <li><b>Dígitos</b>: completa con ceros a la izquierda (2 dígitos: 01, 02… 10).</li>
  <li><b>Mismo nombre con otra extensión cuenta como uno</b> (activado en las reglas nuevas): en la misma carpeta, <code>pelicula.mkv</code> y sus subtítulos (<code>pelicula.srt</code>, <code>pelicula.es.srt</code>), o una foto con su RAW y sus ediciones (<code>IMG_1.jpg</code>, <code>IMG_1.CR2</code>, <code>IMG_1.CR2.xmp</code>), reciben el mismo número. También van juntos el <code>.nfo</code> y las imágenes que Jellyfin, Plex y Kodi guardan junto al video (<code>pelicula-thumb.jpg</code>, <code>-poster</code>, <code>-fanart</code>…). El subtítulo conserva su idioma, la imagen su <code>-thumb</code> y la edición la extensión de la foto.</li>
  <li><b>Reiniciar la numeración en cada carpeta</b>: cada carpeta empieza de nuevo.</li>
</ul>
<p>La numeración sigue el orden de la lista y cuenta solo los archivos visibles en el filtro. Con el orden por Nuevo nombre, sigue el orden del nombre actual. Para controlar el orden, ordene por otra columna o use ⤒ ⤓.</p>`,
  },
  {
    id: "r-remove",
    title: "Quitar caracteres",
    sub: true,
    html: `
<ul>
  <li><b>Espacios repetidos y en los extremos</b>: <code>  foto   de  la playa </code> → <code>foto de la playa</code>. Quita también los caracteres invisibles (espacio de ancho cero, guion invisible, marcas de dirección del texto).</li>
  <li><b>Todos los espacios</b>: → <code>fotodelaplaya</code></li>
  <li><b>Acentos</b>: <code>Canción</code> → <code>Cancion</code>; también letras especiales, como <code>Ørsted</code> → <code>Orsted</code>, <code>Straße</code> → <code>Strasse</code>, <code>Łódź</code> → <code>Lodz</code></li>
  <li><b>Dígitos</b>: <code>foto123</code> → <code>foto</code></li>
  <li><b>Número al inicio</b>: el número de pista al comienzo del nombre y el separador que lo sigue: <code>01 - Canción</code>, <code>01. Canción</code> y <code>1-05 Canción</code> pasan a <code>Canción</code>. Números de hasta tres dígitos: los años (<code>1999 Viaje</code>) y las fechas (<code>2024-07-15 Playa</code>) quedan, y también un nombre que es solo el número.</li>
  <li><b>Caracteres</b>: cada carácter escrito se quita donde aparezca. <code>_#</code> quita todos los <code>_</code> y <code>#</code>. Cada uno quita también sus otras formas, como en Reemplazar texto (<code>?</code> quita <code>？</code>, <code>ç</code> quita una ç guardada con el acento aparte).</li>
  <li><b>Limitar a</b> N caracteres: corta el nombre (sin la extensión) después de N caracteres, quitando los espacios y guiones que sobren al final. Útil para radios de coche, memorias USB y programas antiguos que no aceptan nombres largos. Con 0 no hay límite. Cuidado: dos nombres largos que solo cambian al final pueden quedar iguales, y el conflicto aparece en la lista.</li>
</ul>`,
  },
  {
    id: "r-convert",
    title: "Convertir caracteres",
    sub: true,
    html: `
<p>Cambia caracteres por otros, sin borrar nada.</p>
<ul>
  <li><b>Arreglar acentos rotos</b>: los nombres creados en un sistema y leídos con otra codificación quedan con los acentos cambiados por pares de signos: <code>CoraÃ§Ã£o</code>, <code>SÃ£o JoÃ£o</code>, <code>donâ€™t</code>. La opción devuelve el texto correcto: <code>Coração</code>, <code>São João</code>, <code>don’t</code>. Un nombre que ya está bien queda como está.</li>
  <li><b>Otros alfabetos en letras latinas</b>: el cirílico (ruso, ucraniano, serbio…) y el griego pasan a letras latinas, como se pronuncian: <code>Кино</code> → <code>Kino</code>, <code>Щедрик</code> → <code>Shchedrik</code>, <code>Ελλάδα</code> → <code>Ellada</code>. El resto del nombre queda igual. El japonés, el chino, el árabe y otros alfabetos no se convierten.</li>
  <li><b>Separar palabras pegadas</b>: pone un espacio antes de cada mayúscula que empieza una palabra nueva: <code>MiViajeDeVerano</code> → <code>Mi Viaje De Verano</code>, <code>HTMLParaPrincipiantes</code> → <code>HTML Para Principiantes</code>. Los números quedan con su palabra (<code>S01E02</code> no cambia). Los nombres con mayúsculas en medio a propósito también se separan (<code>McDonald</code> → <code>Mc Donald</code>, <code>iPhone</code> → <code>i Phone</code>); revise la vista previa.</li>
  <li><b>Nombre seguro para internet</b>: deja solo letras sin acento, números y puntos, con <code>-</code> o <code>_</code> entre las palabras: <code>Férias em São Paulo (2024)</code> → <code>Ferias-em-Sao-Paulo-2024</code>. Sirve para enviar archivos a sitios web, servidores FTP y aparatos antiguos. También convierte el cirílico y el griego; las letras de otros alfabetos salen del nombre. Si no queda nada, el nombre queda vacío y la lista muestra el error.</li>
</ul>
<p><b>Limitaciones</b>: solo arregla el defecto más común (texto en UTF-8 leído como Latin-1 o Windows-1252). Los nombres cuyos acentos se volvieron <code>?</code> o <code>�</code> perdieron la letra para siempre y no tienen arreglo. Un nombre que mezcla letras correctas y rotas en la misma palabra puede quedar como está.</p>
<p>Para arreglar nombres sacados de las etiquetas, ponga esta regla debajo de la regla Música (etiquetas).</p>`,
  },
  {
    id: "r-removeRange",
    title: "Quitar fragmento",
    sub: true,
    html: `
<p>Borra un trozo del nombre, definido por dónde empieza y dónde termina.</p>
<ul>
  <li><b>Desde</b>: el inicio del nombre, una posición, o la primera vez que aparece un texto.</li>
  <li><b>Hasta</b>: el final del nombre, una posición, o un texto (buscado después del inicio).</li>
  <li><b>Quitar también los textos delimitadores</b>: si los propios textos de inicio y fin también se van.</li>
</ul>
${ex("Película [1080p] (2020).mkv", "Película  (2020).mkv")}
<p>Desde el texto <code>[</code> hasta el texto <code>]</code>, quitando los delimitadores. Los textos distinguen mayúsculas. Si alguno no aparece en un nombre, ese nombre queda como está.</p>`,
  },
  {
    id: "r-charAt",
    title: "Carácter en posición",
    sub: true,
    html: `
<p>Cambia o borra el carácter de una posición.</p>
<ul>
  <li><b>Posición</b>: desde 1. Con <b>Contar desde el final</b>, 1 es el último carácter.</li>
  <li><b>Solo si es</b>: solo lo cambia si el carácter de esa posición es este (vacío = cualquiera). No distingue mayúsculas, salvo que <b>Distinguir mayúsculas</b> esté marcado.</li>
  <li><b>Cambiar por</b>: el nuevo carácter. Vacío lo borra.</li>
</ul>
${ex("_foto.jpg", "foto.jpg")}
<p>Posición 1, solo si es <code>_</code>, cambiar por nada.</p>`,
  },
  {
    id: "r-extension",
    title: "Extensión",
    sub: true,
    html: `
<ul>
  <li><b>minúsculas</b> / <b>MAYÚSCULAS</b>: <code>foto.JPG</code> → <code>foto.jpg</code></li>
  <li><b>Definir</b>: cambia la extensión por otra (<code>jpeg</code> → <code>jpg</code>). No convierte el archivo, solo cambia el nombre.</li>
  <li><b>Quitar</b>: elimina la extensión.</li>
  <li><b>Por el contenido</b>: mira los primeros bytes de cada archivo y le da la extensión de lo que es en realidad. Un <code>.jpg</code> que es PNG pasa a <code>.png</code>; un <code>.cbz</code> que es RAR pasa a <code>.cbr</code> (y un <code>.rar</code> con solo imágenes pasa a <code>.cbz</code> cuando es zip); un archivo sin extensión recibe una. Las extensiones que ya sirven para ese contenido quedan: un RAW de cámara (<code>.nef</code>, <code>.cr2</code>) es TIFF por dentro y no pasa a <code>.tif</code>; un <code>.m4b</code> no pasa a <code>.m4a</code>; las MAYÚSCULAS siguen en MAYÚSCULAS. En un nombre como <code>programa_1.0_x86[0]</code>, lo que sigue al último punto no es extensión, así que la nueva se añade al final. Cuando el nombre ya trae, antes de la extensión equivocada, una que sirve para el contenido, la equivocada solo se quita: <code>pelicula.nfo.pdf</code> que es texto pasa a <code>pelicula.nfo</code>, y <code>foto.png.jpg</code> que es PNG pasa a <code>foto.png</code>. La extensión de dentro solo queda si el archivo es de verdad de ese tipo: <code>datos.json.pdf</code> solo pasa a <code>datos.json</code> si el contenido es JSON válido, y lo mismo vale para XML, HTML, subtítulos y listas; los formatos de texto libre (<code>.txt</code>, <code>.nfo</code>, <code>.csv</code>, <code>.log</code>) aceptan cualquier texto.</li>
</ul>
<p>El texto se trata aparte: un archivo de texto solo cambia cuando su nombre dice que es de un formato que no es texto (<code>.pdf</code>, <code>.jpg</code>, <code>.mp3</code>…). Entonces pasa a <code>.txt</code>, o a <code>.html</code>, <code>.xml</code>, <code>.svg</code>, <code>.json</code>, <code>.srt</code>, <code>.vtt</code>, <code>.ass</code> o <code>.m3u8</code> cuando su comienzo dice cuál es. Un <code>.csv</code>, <code>.md</code>, <code>.log</code> o un archivo de texto sin extensión (<code>README</code>) queda como está.</p>
<p><b>Limitaciones:</b> reconoce imágenes, audio, vídeo, PDF, libros (EPUB, MOBI, FB2, DjVu), archivos comprimidos, documentos de Office y LibreOffice, fuentes y texto. Los documentos antiguos de Office (<code>.doc</code>, <code>.xls</code>), los programas y las bases de datos no se reconocen y quedan como están. Entre los textos, solo se distinguen los tipos de arriba: un CSV llamado <code>.pdf</code> pasa a <code>.txt</code>. No convierte nada: solo corrige el nombre.</p>
<p>Esta regla no afecta a las carpetas.</p>`,
  },
  {
    id: "r-movie",
    title: "Película (TMDB)",
    sub: true,
    html: `
<p>Da a cada película su nombre oficial de <b>TMDB</b> (themoviedb.org), en el formato que reconoce Jellyfin. Necesita una <b>clave de la API de TMDB</b>, gratuita, introducida en Opciones.</p>
${ex("Nombre.de.la.Pelicula.2001.1080p.BluRay.x264.mkv", "Nombre de la Película (2001) [tmdbid-12345].mkv")}
<div class="notice">
<p><b>Antes de usarla: el nombre de los archivos importa</b></p>
<p>La película se busca por el <b>título</b> y el <b>año</b> que hay en el nombre del archivo. Los nombres llenos de marcas de lanzamiento (<code>Nombre.de.la.Pelicula.2001.1080p.BluRay</code>) funcionan bien, porque las marcas se descartan. Pero un nombre sin el título (<code>pelicula1.mkv</code>), solo con siglas o abreviaturas, o con el título en un idioma que TMDB no tiene, no se encuentra o va a la revisión; sin el año, las películas con el mismo nombre se confunden.</p>
<p>Si sus archivos están lejos de eso, ponga encima de esta regla, en la lista, las reglas que arreglan el nombre (<b>Reemplazar texto</b>, <b>Quitar fragmento</b>, <b>Expresión regular</b>): la búsqueda lee el nombre tal como sale de ellas, y la columna <b>Nuevo nombre</b> muestra el resultado antes de renombrar.</p>
</div>
<ol>
  <li>Añada la regla y haga clic en <b>Buscar en TMDB</b>. El programa toma el título y el año del nombre de cada archivo (los puntos pasan a espacios; se quitan corchetes, paréntesis y marcas como 1080p, BluRay, x264) y busca en TMDB.</li>
  <li>Cuando título y año coinciden sin duda, la película se elige sola (<b>✓</b> junto al nuevo nombre). Si hay dudas (<b>?</b>), se abre la ventana de revisión: haga clic en la película correcta (o pulse 1–9). El año del archivo puede diferir en uno del de TMDB; se tiene en cuenta.</li>
  <li>Si ninguna sirve, corrija el título o el año en el campo de búsqueda de la ventana, o elija <b>Ninguna de estas</b> (<b>✕</b>: el archivo queda como está).</li>
</ol>
<ul>
  <li><b>Plantilla</b>: <code>{título}</code>, <code>{original}</code> (título original), <code>{año}</code> e <code>{id}</code>. La predeterminada es <code>{título} ({año}) [tmdbid-{id}]</code>.</li>
  <li>También, leídos desde dentro del vídeo: <code>{resolución}</code> (<code>2160p</code>, <code>1080p</code>, <code>720p</code>, <code>576p</code>, <code>480p</code>; una película recortada más ancha, como 1920×800, sigue siendo <code>1080p</code>) y <code>{códec de vídeo}</code> (<code>H.264</code>, <code>HEVC</code>, <code>AV1</code>, <code>VP9</code>, <code>MPEG-4</code>). Se leen de MKV, WebM, MP4, MOV, M4V, AVI, MPG, VOB y FLV (por su contenido, incluso con la extensión equivocada), sin leer el vídeo entero, y también de archivos descargados a medias; en otros formatos (TS, WMV, RealMedia, ISO) quedan vacíos. Los subtítulos reciben los de su vídeo. Úselos en una parte opcional: <code>{título} ({año})&lt; - {resolución}&gt;</code> da <code>Película (2010) - 1080p.mkv</code>, el nombre que Jellyfin usa para guardar varias versiones de la misma película (con <b>Crear una carpeta para cada película</b>, las versiones quedan juntas en una carpeta sin la resolución en el nombre).</li>
  <li><b>Más variables</b>, de TMDB: <code>{género}</code>, <code>{géneros}</code> (hasta tres), <code>{país}</code>, <code>{idioma}</code> (el original, como <code>en</code>), <code>{duración}</code> (en minutos), <code>{clasificación}</code> (la por edades del país del idioma de los títulos: <code>es-ES</code> da la de España), <code>{director}</code>, <code>{estudio}</code>, <code>{colección}</code> y la fecha de estreno. Fechas: <code>{fecha}</code> (<code>2010-05-03</code>), <code>{mes}</code> (<code>05</code>), <code>{día}</code> y el nombre del mes en el idioma de la variable: <code>{nombre del mes}</code> da <code>mayo</code>, <code>{month name}</code> da <code>May</code> y <code>{nome do mês}</code> da <code>maio</code>. Del nombre del archivo: <code>{edición}</code> (Director's Cut, Extended, Unrated, IMAX…), <code>{fuente}</code> (BluRay, Remux, WEB-DL, WEBRip, HDTV, DVD…) y <code>{grupo}</code> (el grupo de lanzamiento: <code>-GRUPO</code> al final de un nombre con fuente o resolución). Limitación: las de TMDB llegan justo después de la búsqueda (una consulta más por película), y país y estudio vienen como TMDB los escribe, en general en inglés.</li>
  <li><b>Lo que ya está al lado</b>: si el vídeo tiene un <code>.nfo</code> con el mismo nombre (o la carpeta tiene un <code>movie.nfo</code>), como los que graban Renome, Jellyfin, Kodi y Emby, su ID de TMDB dice qué película es, sin buscar por el nombre. Con solo el ID de IMDb, o un enlace de TMDB o IMDb en el texto (como en las notas de un lanzamiento), se consulta TMDB por él.</li>
  <li><b>Partes opcionales</b>: una parte entre <code>&lt; &gt;</code> solo aparece cuando todas las variables dentro de ella tienen valor (los signos <code>&lt; &gt;</code> no van al nombre). <code>&lt;{año} - &gt;{título}</code> da <code>2010 - Título</code>, o solo <code>Título</code> cuando no se conoce el año.</li>
  <li><b>Alternativa</b>: <code>{a|b}</code> pone la primera de esas variables que tenga valor. <code>{título|año}</code> da el título, o el año cuando no hay título. Puede tener más de dos (<code>{a|b|c}</code>) y funciona dentro de una parte opcional.</li>
  <li><b>Cifras</b>: <code>{variable:N}</code> escribe los números con N cifras. <code>{a:3}</code> da <code>005</code> en vez de <code>05</code>, y <code>{a:1}</code> da <code>5</code>, sin ceros delante. Los decimales (<code>12.1</code>) y el disco antes de la pista (<code>1-05</code>) quedan como están; el texto sin número no cambia.</li>
  <li><b>Cambiar ":" por</b>: Windows no acepta dos puntos; por defecto pasan a <code> - </code>. Las barras pasan a guiones y se quitan <code>? * &lt; &gt; |</code>.</li>
  <li>Solo se buscan y renombran vídeos, subtítulos y carpetas; las imágenes, los <code>.nfo</code> y otros archivos de la lista conservan su nombre, salvo los que tienen el nombre de la película o van con ella a la carpeta nueva (vea abajo). Los subtítulos con el mismo nombre que la película reciben la misma elección. Los subtítulos conservan el idioma y las marcas <b>forced</b> (solo las líneas en otro idioma), <b>sdh</b>/<b>cc</b> (para sordos) y <b>foreign</b> al final del nombre, como los leen Jellyfin, Plex y Kodi: <code>Nombre de la Película (1999) [tmdbid-12345].pt-BR.forced.srt</code>. Una marca escrita con guion, guion bajo o espacio (<code>Pelicula-forced.srt</code>) pasa a <code>.forced</code>.</li>
  <li><b>Crear una carpeta para cada película</b>: la película y sus subtítulos van a una carpeta con el nuevo nombre, como recomienda Jellyfin: <code>Películas/Nombre de la Película (1999) [tmdbid-12345]/Nombre de la Película (1999) [tmdbid-12345].mkv</code>. Una película que ya está en la carpeta correcta no se mueve de nuevo. Si está en una carpeta con su nombre en otro formato (<code>Nombre.de.la.Pelicula.1999.1080p</code>), en una carpeta con el mismo nombre que el vídeo (un lanzamiento con el título en otro idioma, como <code>Movie.Name.1999.1080p/Movie.Name.1999.1080p.mkv</code>), o en una carpeta de cualquier nombre que solo tenga la película y lo que la acompaña (subtítulos, imágenes, <code>.nfo</code>, <code>.txt</code>, extras y publicidad del lanzamiento, vea abajo), la carpeta nueva queda junto a ella, no dentro (vea <b>Carpetas antiguas que se quedan con archivos</b>, en Vista previa y conflictos). Deshacer devuelve los archivos y borra la carpeta si queda vacía.</li>
  <li>Lo que un servidor multimedia dejó en la carpeta de la película (<code>backdrop.jpg</code>, <code>poster.jpg</code>, <code>movie.nfo</code>, <code>extrafanart/</code>) va con ella a la carpeta nueva, también al enviar a otra carpeta. Va solo lo que usa un reproductor: subtítulos, <code>.nfo</code> e imágenes con los nombres que leen Jellyfin y Kodi (<code>poster</code>, <code>folder</code>, <code>fanart</code>, <code>backdrop</code>, <code>logo</code>, <code>landscape</code>, <code>banner</code>, <code>clearart</code>, <code>disc</code>, <code>thumb</code>…); otros textos e imágenes (notas del lanzamiento, un sello "Blu-ray") se quedan en la carpeta antigua. Los archivos con el nombre de la película (<code>Nombre.nfo</code>, <code>Nombre-poster.jpg</code>) reciben el nombre nuevo. Limitación: solo los archivos que están en la lista y solo de una carpeta que es de la película (con su nombre, o solo con ella y lo que acompaña a una película); en una carpeta con otras cosas, solo van los archivos con el nombre de la película.</li>
  <li><b>Extras</b>: los vídeos en una subcarpeta como <code>Making Of</code>, <code>Detrás de cámaras</code>, <code>Trailers</code>, <code>Featurettes</code>, <code>Escenas eliminadas</code>, <code>Entrevistas</code> o <code>Extras</code>, o con un nombre que empieza por <code>Making of</code> seguido del título o que termina como piden Jellyfin y Plex (<code>-trailer</code>, <code>-behindthescenes</code>, <code>-featurette</code>, <code>-deleted</code>, <code>-interview</code>), no se buscan como película. Van, con el nombre que tienen, a la carpeta de extras correcta dentro de la carpeta nueva de la película: <code>behind the scenes</code>, <code>trailers</code>, <code>featurettes</code>, <code>deleted scenes</code>, <code>interviews</code> o <code>extras</code>. Jellyfin y Plex los muestran como extras de la película; Kodi solo lee la carpeta <code>extras</code>. En la lista llevan la etiqueta <b>extra</b>.</li>
  <li><b>Publicidad del lanzamiento</b>: los accesos directos a enlaces (<code>.url</code>), un "léeme" con enlaces (<code>LEEME.txt</code>, <code>README.txt</code>, <code>INFO.txt</code>), textos que enseñan a usar torrent o a sembrar (<code>Cómo configurar uTorrent.txt</code>) y los vídeos de menos de 100 MB o imágenes con nombre de sitio web (<code>SITIO.COM.mp4</code>) no se buscan y no van con la película. Se quedan en la carpeta antigua, que pasa a llamarse <code>Nombre de la Película (1999) [tmdbid-12345] (archivos adicionales)</code>. Con <b>Mover a otra carpeta</b>, se queda donde estaba, con ese nombre, y la publicidad no llega a la biblioteca. No se borra nada, salvo que active <b>Enviar la publicidad del lanzamiento a la Papelera</b>: entonces, después de mover la película, esos archivos van a la Papelera del sistema, y la carpeta antigua va entera cuando solo quedan ellos (si queda cualquier otro archivo, se queda con "(archivos adicionales)" en el nombre). En la lista la etiqueta pasa a ser <b>publicidad → Papelera</b>, y la confirmación siempre lo avisa. Limitaciones: <b>deshacer</b> devuelve la película pero no saca nada de la Papelera (recupérelo desde allí); con <b>Copiar a</b> la opción no hace nada; y un archivo suyo que parezca publicidad (un <code>.txt</code> con esos nombres y enlaces) va también. Antes de enviar, Renome vuelve a revisar cada archivo, y una carpeta con cualquier otra cosa nunca va entera. En la lista llevan la etiqueta <b>publicidad</b>. Limitaciones: un <code>.txt</code> suyo con uno de esos nombres y con enlaces también se queda atrás; un vídeo de publicidad de más de 100 MB o sin nombre de sitio cuenta como otro vídeo, y la carpeta deja de contar como solo de la película.</li>
  <li>Para quitar las tildes, añada la regla <b>Quitar caracteres → Acentos</b> después de esta.</li>
</ul>
<h4>Metadatos (.nfo y póster)</h4>
<p>Con <b>Guardar .nfo y póster junto a la película</b>, al renombrar se crean, junto a cada vídeo, <code>Nombre (año) [tmdbid-…].nfo</code> y el póster; opcionalmente también la imagen de fondo (fanart) y el logo de la película. Dentro de la carpeta de la película, las imágenes se llaman <code>poster.jpg</code>, <code>fanart.jpg</code> y <code>logo.png</code>; sueltas, llevan delante el nombre de la película (<code>…-poster.jpg</code>). Jellyfin, Kodi y Emby leen estos archivos.</p>
<p>El <code>.nfo</code> incluye todo lo que TMDB tiene y Jellyfin lee: título y título original, año y fecha de estreno, sinopsis y eslogan, duración, nota y votos, la clasificación por edades del país del idioma elegido (ej.: ES-12), géneros, palabras clave (como etiquetas), países, estudios, colección (ej.: "Nombre de la Colección"), tráiler de YouTube, dirección, guion, reparto con personajes y fotos, productores, compositor y los ids de TMDB e IMDb. El archivo de la película no cambia, los archivos que ya existen no se reemplazan y <b>deshacer</b> el renombrado borra lo creado.</p>
<p>Las películas que <b>ya tienen el nombre correcto</b> también reciben los metadatos: el botón Renombrar las cuenta y la confirmación lo avisa. Si el nombre ya trae <code>[tmdbid-…]</code>, la película se reconoce directamente por ese id, sin buscar. Así una biblioteca ya organizada puede recibir solo los .nfo y las imágenes.</p>
<h4>Datos dentro del vídeo</h4>
<p>Con <b>Grabar los datos y la portada dentro del vídeo</b>, al renombrar el programa graba en los vídeos <b>MKV</b> y <b>MP4</b> lo que tendría el <code>.nfo</code>: título, título original, eslogan, fecha de estreno, sinopsis, géneros, palabras clave, países, estudios, clasificación por edad, nota de TMDB, directores, guionistas, productores, compositores, hasta 20 actores con sus personajes, la colección y el lugar de la película en ella, el enlace del tráiler, los códigos de IMDb y TMDB, el póster como portada y la imagen de fondo, como los leen los reproductores (VLC, Kodi, Infuse, el del móvil) y los servidores multimedia. Los vídeos que ya tienen el nombre correcto también reciben los datos.</p>
<p>Dos opciones lo acompañan:</p>
<ul>
  <li><b>Borrar antes los datos que traía el vídeo</b>: quita lo que trajo el archivo (títulos con nombre de sitio, comentarios, publicidad, portadas e imágenes antiguas, nombres de quien lo codificó). Se quedan las <b>fuentes</b> que usan los subtítulos con estilo (ASS, comunes en anime), los datos técnicos de cada pista (tasa de bits, duración) y los <b>capítulos</b>.</li>
  <li><b>Dar nombre a las pistas de audio y subtítulos</b>: cada pista recibe el nombre de su idioma, escrito en ese idioma, con la región cuando importa y lo que es la pista: <code>Português (Brasil)</code>, <code>English – SDH</code>, <code>Español (Latinoamérica) – Forzada</code>, <code>English – Commentary</code>. El idioma viene de la pista; cuando no lo dice ("und"), del nombre antiguo, y la pista pasa a decirlo. Los subtítulos forzados, para sordos y las pistas de comentarios dichos solo en el nombre antiguo también reciben la marca correcta en MKV. Cuando dos pistas quedarían con el mismo nombre (dos doblajes en portugués, dos subtítulos en inglés), se distinguen por lo que decía su nombre antiguo además del idioma (<code>Português – Dublagem clássica</code> y <code>Português – Redublagem</code>; quién hizo el subtítulo), luego por los canales y el formato (<code>English – 5.1 DTS</code>, <code>English – ASS</code>) y, si nada las distingue, por un número (<code>Español – 1</code>, <code>Español – 2</code>). Las direcciones de sitios y los @perfiles siempre se quitan. La pista de vídeo se queda sin nombre.</li>
</ul>
<p>El vídeo <b>no se regraba</b>: solo cambian los datos, en segundos, incluso en una película de 20 GB. En MKV, los datos nuevos (y las fuentes y adjuntos que se quedan) van al final del archivo, y los antiguos quedan como espacio vacío; los nombres de las pistas se cambian donde están. En MP4, el índice del vídeo se escribe de nuevo en el mismo lugar cuando cabe, o al final del archivo. Antes de cambiar nada, el programa guarda cada byte que cambia, y deshacer devuelve el archivo exactamente como era.</p>
<p><b>Limitaciones:</b> solo MKV, WebM y MP4 (con M4V y MOV) completos; AVI, MPEG, TS y otros se quedan como están, con aviso. <b>Las fotos de los actores no van</b> dentro del vídeo, solo sus nombres. <b>Jellyfin, Kodi y Emby prefieren el <code>.nfo</code> y sus propias búsquedas</b>: los datos de dentro del vídeo sirven más a reproductores como VLC e Infuse y al vídeo copiado solo. En MP4 no hay lugar para la imagen de fondo ni para los personajes; el reparto, los directores y los guionistas van en el campo que leen Apple TV e Infuse, y el título original, el eslogan, la colección, el tráiler y las palabras clave van en campos propios que pocos reproductores muestran. En MKV la nota va de 0 a 5 (la de TMDB dividida por 2), como pide el formato. En un MKV sin espacio al principio para apuntar a los datos nuevos, el índice del archivo también va al final, y al principio queda solo el camino hasta él (como hace mkvpropedit). El título que aparece arriba en algunos reproductores (el "título del segmento" del MKV) y los nombres de las pistas solo se cambian si caben donde están; si el título no cabe, el antiguo se borra y el reproductor muestra el título de las etiquetas; si los nombres no caben, las pistas se quedan como estaban y el resto se graba. Cuando hay una sola pista de un idioma, lo que decía su nombre antiguo además del idioma no se queda (no hay nada que distinguir); una pista de idioma desconocido conserva las palabras que no son de un sitio. La limpieza no toca los nombres de los capítulos. Con la limpieza o una portada nueva, las fuentes adjuntas se copian al final del archivo, que crece lo que ocupan (las antiguas quedan como espacio vacío). Un MP4 cuyo índice va al final deja de empezar a reproducirse antes de que termine la descarga cuando se transmite por internet (en el ordenador, nada cambia). Deshacer solo funciona mientras otro programa no toque el vídeo. Los datos vienen de TMDB en el idioma elegido en las opciones; sin póster en TMDB, va sin portada.</p>
<h4>Subtítulos</h4>
<p>Con <b>Descargar subtítulos</b>, el programa busca subtítulos para las películas ya identificadas en <b>OpenSubtitles.com</b>, <b>SubDL</b> y <b>SubSource</b> y descarga los elegidos <b>al renombrar</b>, ya con el nombre nuevo del vídeo, como los leen Jellyfin, Plex y Kodi: <code>Nombre de la Película (1999).es.srt</code> (<code>.sdh.srt</code> cuando es para sordos).</p>
<ol>
  <li>En <b>Opciones → Subtítulos</b>, indique la clave de API de OpenSubtitles (y, para descargar más, el usuario y la contraseña de la cuenta) y/o la clave de SubDL y/o la de SubSource. Todas son gratuitas. SubSource busca por el número de IMDb, que el programa pide a TMDB: solo se usa cuando la clave de TMDB también está indicada.</li>
  <li>En <b>Idiomas</b>, escriba los idiomas en el orden que quiera, separados por comas: <code>es, en</code>. Vale el código de dos letras con o sin país (<code>es</code>, <code>es-MX</code>, <code>pt-BR</code>) o el de tres (<code>spa</code>, <code>eng</code>).</li>
  <li>Después de <b>Buscar en TMDB</b>, haga clic en <b>Buscar subtítulos</b>. Buscar no gasta la cuota. La ventana de revisión muestra, para cada vídeo e idioma (con el nombre del idioma completo), el subtítulo elegido y los demás. El nombre de cada subtítulo es el del vídeo para el que se hizo, por eso suele estar en inglés, incluso en un subtítulo en español; cámbielo si quiere, o elija <b>No descargar</b>.</li>
  <li>Haga clic en <b>Renombrar</b>. Los vídeos que ya tienen el nombre correcto también reciben los subtítulos (el botón los cuenta).</li>
</ol>
<ul>
  <li><b>Cuál va primero</b>: el marcado con <b>★</b>, hecho para este mismo archivo (OpenSubtitles reconoce el vídeo por una "huella" tomada de su principio y su final, sin enviar el archivo); después los del mismo lanzamiento que indica el nombre del archivo (grupo, WEB o Blu-ray, resolución, códec); una versión extendida o sin cortes de un solo lado queda atrás. Por último, los más descargados, comparados solo con los del mismo servicio (las cifras de OpenSubtitles son mucho mayores y SubDL no da ninguna). En un empate, el de OpenSubtitles sin ★ queda después, para ahorrar sus pocas descargas al día. Los para sordos quedan un poco detrás de los demás.</li>
  <li><b>Lo que ya tiene</b>: un idioma con un subtítulo al lado del vídeo, con su nombre (<code>Película.es.srt</code>, <code>Película.spa.srt</code>), se omite. Un idioma que solo existe como pista de subtítulos dentro del MKV (las "forced" no cuentan) aparece en la revisión como <b>ya lo tiene dentro del vídeo</b>, con <b>No descargar</b> elegido; para tener también el subtítulo en un archivo al lado, elija uno de la lista. Un subtítulo solo con <code>pt</code> cuenta para <code>pt-BR</code> y <code>pt-PT</code>.</li>
  <li><b>Duración</b>: después de descargar, el programa compara el final de la última línea con la duración del vídeo. Un subtítulo que termina más de un minuto después del vídeo, o antes de su mitad, es de otra versión (otro corte u otra velocidad), y se prueba el siguiente de la lista; si ninguno coincide, el primero se guarda igualmente, con un aviso. En un paquete con varios subtítulos (como los de SubDL), se elige el del episodio y, entre los que quedan, el de nombre más parecido al del vídeo.</li>
  <li><b>Cuota</b>: cuando la cuota de OpenSubtitles se agota a mitad de camino, los que faltan se buscan entre los de SubDL del mismo idioma. Cuando las descargas que quedan hoy no alcanzan para todos, los idiomas se descargan en el orden pedido (el primero es el más importante) y, en los últimos, el de SubDL va antes cuando existe, para guardar la cuota para los que solo tiene OpenSubtitles; los que no se puedan descargar aparecen en un aviso. La ventana de revisión muestra cuántas descargas quedan hoy (con cuenta).</li>
  <li>Los subtítulos se guardan en UTF-8 (los que vienen en Windows-1252, comunes en español, se convierten). Un subtítulo con el mismo nombre que ya exista nunca se reemplaza. <b>Deshacer</b> el renombrado borra los subtítulos descargados.</li>
</ul>
<p><b>Limitaciones:</b> OpenSubtitles limita las descargas por día: 5 sin cuenta, desde 10 con una cuenta gratuita (más con VIP); los límites de SubDL y SubSource son suyos. Sin la ★, el subtítulo puede ir adelantado o atrasado respecto a su archivo, sobre todo si es de otro lanzamiento; la calidad de la traducción depende de quien lo subió. Los subtítulos en más de un archivo (CD1, CD2) y los traducidos por máquina quedan fuera. Solo se ven las pistas de subtítulos de archivos MKV, no las de MP4. Solo se envían el número de la película en TMDB, los idiomas y la huella del vídeo (a SubSource, el número en IMDb; a OpenSubtitles, el usuario y la contraseña), nunca el nombre del archivo.</p>
<h4>Películas que faltan de la colección</h4>
<p>Con <b>Mostrar las películas que faltan de la colección</b> (activada por defecto), cuando una película elegida es parte de una colección en TMDB (una trilogía, una franquicia), la lista muestra filas atenuadas para las otras películas ya estrenadas de la colección que no están en ella, como <code>1999 · Título</code>, con la fecha de estreno, en el orden en que salieron. Son solo un aviso, como los episodios que faltan: no entran en conteos ni en el renombrado. <b>Haga clic en el total</b>, en la barra de abajo, para guardar la lista en un archivo CSV (colección, título y estreno). Para saber la colección, el programa hace una consulta más a TMDB por película y una por colección.</p>
<p>Quien decide qué entra en una colección es TMDB: a veces quedan fuera películas derivadas, y a veces entran películas que usted no consideraría parte de ella.</p>
<h4>Limitaciones</h4>
<ul>
  <li>La película se busca por el título y el año del nombre del archivo. Los nombres muy abreviados, solo con siglas o con el título en otro idioma pueden no encontrarse; en ese caso, corrija el título en la revisión.</li>
  <li>Las películas con el mismo nombre (remakes, por ejemplo) solo se distinguen por el año; sin el año en el nombre, la elección suele ir a la revisión.</li>
  <li>Las películas raras, regionales o muy recientes pueden no estar en TMDB, o estar sin traducción, sinopsis o póster.</li>
</ul>
<p class="tip">Solo se envían a TMDB el título y el año buscados (y, para las colecciones, el número de la película en TMDB), nunca el nombre completo del archivo ni las carpetas.</p>`,
  },
  {
    id: "r-series",
    title: "Serie (TMDB, AniList)",
    sub: true,
    html: `
<p>Da a cada episodio el nombre oficial de <b>TMDB</b>, con temporada, número y título, en el formato que Jellyfin reconoce. Usa la misma clave de la API que la regla de películas.</p>
${ex("Nombre.de.la.Serie.S01E03.720p.WEB-DL.mkv", "Nombre de la Serie (2008) - S01E03 - Título del Episodio.mkv")}
<div class="notice">
<p><b>Antes de usarla: el nombre de los archivos importa</b></p>
<p>Cada archivo se empareja con su episodio por lo que dice su nombre. El nombre de la serie puede venir del campo <b>Serie</b>, pero el episodio no: el nombre necesita <b>el número de temporada y de episodio</b> (<code>S01E03</code>, <code>1x03</code>; la temporada también puede venir de la carpeta) <b>o el título del episodio</b>. Un nombre sin ninguno de los dos (<code>Nombre de la Serie - parte A.mkv</code>, <code>video_0042.mkv</code>) no se encuentra y va a la revisión, donde se elige a mano.</p>
<p>Si sus archivos están lejos de eso, ponga encima de esta regla, en la lista, las reglas que arreglan el nombre (<b>Reemplazar texto</b>, <b>Reorganizar partes</b>, <b>Expresión regular</b>, <b>Numerar</b>): la búsqueda lee el nombre tal como sale de ellas.</p>
</div>
<ol>
  <li>En el campo <b>Serie</b>, escriba el nombre o el ID de TMDB, o pegue el enlace de la página de la serie (<code>themoviedb.org/tv/1396-…</code>). Así solo se buscan los archivos de esa serie; los que traen en el nombre otra serie (o el <code>[tmdbid-…]</code> de otra) quedan como están. <b>Vacío</b>, el programa separa los archivos por la serie que dice el nombre de cada uno (con el año, cuando los nombres lo traen; por el número, cuando traen <code>[tmdbid-…]</code>) y busca una serie cada vez, preguntando si hay dudas. Un archivo sin el nombre de la serie va con la serie de la mayoría de los archivos de la misma carpeta; en una carpeta sin nombres de serie, vale el nombre de la carpeta; en una carpeta con varias series y sin mayoría, queda fuera (el programa avisa cuántos).</li>
  <li>Haga clic en <b>Buscar episodios</b>. Si hay más de una serie parecida, elija la correcta. El programa descarga la lista completa de episodios y busca el de cada archivo visible.</li>
  <li>Los episodios encontrados con seguridad reciben <b>✓</b>. Los dudosos (<b>?</b>) y los no encontrados (<b>✕</b>) van a la ventana de revisión.</li>
</ol>
<h4>Cómo se encuentra cada episodio</h4>
<ul>
  <li><b>Por el número</b>, en varios formatos: <code>S01E02</code>, <code>s1e2</code>, <code>1x02</code>, <code>T1 E2</code>, <code>Temporada 1 Episodio 2</code>, <code>Ep 02</code> (la temporada viene de la carpeta, como <code>Season 2</code> o <code>Temporada 2</code>), numeración absoluta (<code>Nombre de la Serie - 125</code>), <code>201</code> (temporada 2, episodio 1) y fecha de emisión (<code>2024.03.15</code>). Los archivos con dos episodios (<code>S01E01E02</code>, <code>S01E01-02</code>) quedan como <code>S01E01-E02</code>. Los nombres hechos solo de bloques entre corchetes (<code>[Grupo][Nombre de la Serie][S03E22][Título][1080p]</code>, también con <code>【】</code>) también se leen: el bloque con el número, la serie antes y el título después.</li>
  <li><b>Por el título</b>: el texto después del número se compara con los títulos de todos los episodios, en su idioma, en inglés y en el idioma original, sin tener en cuenta acentos, mayúsculas ni pequeños errores; los números romanos valen como números (<code>Parte II</code> = <code>Parte 2</code>). Con todas las temporadas en una sola carpeta, cada una empezando por el 1 (<code>02 - Título.mkv</code>), el título elige la temporada. Sin número, basta el título si está claro.</li>
  <li><b>Cuando el número y el título no coinciden</b> (el nombre dice S02E08, pero el título es el de S01E03), el archivo queda con <b>?</b>, y la revisión muestra las dos opciones, sugiriendo la del título.</li>
  <li><b>Archivos sin el nombre de la serie</b> (<code>06 - Título.mkv</code>) fuera de la carpeta de la serie solo reciben el episodio del número si el título también coincide (o si no hay título); si no, van a la revisión.</li>
  <li><b>Vídeos con dos episodios</b>: en algunos dibujos animados, TMDB lista aparte los dos segmentos de cada media hora (dos episodios de 12 minutos), pero el archivo tiene los dos juntos. Cuando el vídeo dura más o menos lo que dos episodios (el encontrado y el siguiente, o el anterior), queda con <b>?</b>, y la revisión avisa y sugiere primero los pares (<code>S01E02-E03</code>). Limitaciones: solo cuando TMDB da la duración de los episodios (no con AniList), solo para vídeos MKV, MP4 y AVI (de los que se puede leer la duración) y solo para pares de la misma temporada. Un <code>.nfo</code> antiguo, con un solo episodio, no se reemplaza: bórrelo antes para que se escriba uno nuevo.</li>
</ul>
<h4>Revisión</h4>
<p>Muestra lo que se leyó en el nombre, las sugerencias (clic, 1–9, o <b>Enter</b> para la primera) y todos los episodios de la serie por temporada, con un filtro por título o número (<code>s01e03</code>). <b>Ctrl+clic</b> marca más de un episodio de la misma temporada, para un archivo con varios episodios. Los subtítulos leídos igual reciben la misma elección. Solo se buscan vídeos y subtítulos; las imágenes, los <code>.nfo</code> y otros archivos de la lista quedan como están.</p>
<ul>
  <li><b>Plantilla</b>: <code>{serie}</code>, <code>{original}</code> (nombre original), <code>{año}</code> (estreno), <code>{temporada}</code>, <code>{episodio}</code> (dos dígitos), <code>{título}</code> e <code>{id}</code>. La predeterminada es <code>{serie} ({año}) - S{temporada}E{episodio} - {título}</code>.</li>
  <li>También, leídos desde dentro del vídeo: <code>{resolución}</code> y <code>{códec de vídeo}</code>, como en la regla Película (TMDB). No entran en el nombre de las carpetas de la serie.</li>
  <li><b>Más variables</b>, de TMDB: <code>{cadena}</code>, <code>{género}</code>, <code>{géneros}</code>, <code>{idioma}</code>, <code>{país}</code>, la fecha de emisión del episodio y <code>{absoluto}</code>, el número del episodio contado desde el primero, sin los especiales (útil para anime: <code>{serie} - {absoluto:3}</code>). Fechas: <code>{fecha}</code> (<code>2010-05-03</code>), <code>{mes}</code> (<code>05</code>), <code>{día}</code> y el nombre del mes en el idioma de la variable: <code>{nombre del mes}</code> da <code>mayo</code>, <code>{month name}</code> da <code>May</code> y <code>{nome do mês}</code> da <code>maio</code>. Del nombre del archivo: <code>{edición}</code>, <code>{fuente}</code> y <code>{grupo}</code> (también <code>[Grupo]</code> al principio, común en anime).</li>
  <li><b>Lo que ya está al lado</b>: un <code>tvshow.nfo</code> en la carpeta de los episodios (o en la de arriba, cuando están en una carpeta de temporada) dice qué serie es por su ID de TMDB o IMDb, sin buscar por el nombre. Si escribe la serie en la regla, vale lo que escribió.</li>
  <li><b>Partes opcionales</b>: una parte entre <code>&lt; &gt;</code> solo aparece cuando todas las variables dentro de ella tienen valor (los signos <code>&lt; &gt;</code> no van al nombre). <code>{serie} - S{temporada}E{episodio}&lt; - {título}&gt;</code> solo pone el guion cuando el episodio tiene título. También vale en la plantilla de la carpeta de la serie.</li>
  <li><b>Alternativa</b>: <code>{a|b}</code> pone la primera de esas variables que tenga valor. <code>{título|año}</code> da el título, o el año cuando no hay título. Puede tener más de dos (<code>{a|b|c}</code>) y funciona dentro de una parte opcional.</li>
  <li><b>Cifras</b>: <code>{variable:N}</code> escribe los números con N cifras. <code>{a:3}</code> da <code>005</code> en vez de <code>05</code>, y <code>{a:1}</code> da <code>5</code>, sin ceros delante. Los decimales (<code>12.1</code>) y el disco antes de la pista (<code>1-05</code>) quedan como están; el texto sin número no cambia.</li>
  <li>Los episodios sin traducción reciben el título en inglés (o en el idioma original), en lugar de "Episodio 4".</li>
  <li>Los subtítulos conservan el idioma al final del nombre: <code>….pt-BR.srt</code>.</li>
  <li>Los archivos que no están en la serie elegida quedan como están. Cada archivo guarda su serie; buscar de nuevo no toca los ya resueltos.</li>
</ul>
<h4>Carpetas de la serie y la temporada</h4>
<p>Con <b>Organizar en carpetas de la serie y la temporada</b>, cada episodio va a la estructura que recomienda Jellyfin: <code>Series/Nombre de la Serie (2008) [tmdbid-12345]/Season 01/…</code>. La carpeta de la serie se crea junto a la carpeta donde ya está la serie (si los archivos están en <code>Nombre de la Serie/Season 1</code>, la nueva carpeta queda junto a <code>Nombre de la Serie</code>, no dentro); con archivos sueltos, dentro de su carpeta. Una carpeta cuenta como de la serie cuando tiene su nombre o cuando todos los vídeos que contiene son episodios de esa serie, aunque se llame de otro modo (<code>Nombre de la Serie Completa 1080p</code>); la carpeta personal, Descargas, Vídeos y la raíz de un disco nunca cuentan. El nombre de la carpeta de la serie tiene su propia plantilla, con las mismas variables (predeterminada <code>{serie} ({año}) [tmdbid-{id}]</code>; use <code>{original}</code> para el nombre original). Las carpetas antiguas que quedan vacías se borran. Si la carpeta antigua de la serie aún tiene otros archivos (extras, imágenes, un archivo en conflicto), se queda junto a la nueva y pasa a llamarse <code>Nombre de la Serie (2008) [tmdbid-12345] (archivos adicionales)</code>, para que ambas aparezcan juntas; antes de renombrar, la barra inferior muestra <b>carpeta(s) con sobrantes</b>, y la confirmación dice qué carpeta y cuántos archivos se quedan. Después de renombrar, la carpeta antigua puede desaparecer (<code>Dibujos/Nombre de la Serie</code>) y los archivos aparecen en la nueva, junto a ella (<code>Dibujos/Nombre de la Serie (2008) [tmdbid-12345]/Season 01/…</code>): <b>no se borró nada, solo se movió</b>. <b>Deshacer</b> lo devuelve todo a su sitio y vuelve a crear las carpetas antiguas.</p>
<p>Con <b>Mover a otra carpeta</b> (la biblioteca en otro disco, por ejemplo), la carpeta del lanzamiento que dejan los episodios (<code>Serie.S06E01-02-03.1080p.WEB-DL</code>, con solo episodios de esa serie y lo que va con ellos) se queda donde estaba; si todavía tiene archivos, pasa a llamarse <code>Nombre de la Serie (2008) [tmdbid-12345] (archivos adicionales)</code>. La <b>publicidad del lanzamiento</b> (accesos <code>.url</code>, léame con enlaces, vídeos cortos o imágenes con nombre de sitio) no va con los episodios, como en las películas; con <b>Enviar la publicidad del lanzamiento a la Papelera</b>, va a la Papelera después de mover los episodios, y la carpeta antigua va entera cuando solo queda ella. Deshacer no los saca de la Papelera.</p>
<h4>Metadatos (.nfo e imágenes)</h4>
<p>Con <b>Guardar .nfo e imágenes para Jellyfin</b>, al renombrar el programa crea:</p>
<ul>
  <li>en la <b>carpeta de la serie</b>: <code>tvshow.nfo</code> (título, título original, año, sinopsis, estado, duración, nota, clasificación por edad, géneros, palabras clave, cadenas y estudios, creadores, tráiler, reparto con personajes y los ID de TMDB, IMDb y TVDB), <code>poster.jpg</code> y el póster de cada temporada (<code>season01-poster.jpg</code>); opcionalmente <code>fanart.jpg</code> y <code>logo.png</code>;</li>
  <li>en la <b>carpeta de la temporada</b>: <code>season.nfo</code>, con el nombre y la sinopsis de la temporada;</li>
  <li>junto a <b>cada episodio</b>: <code>….nfo</code> (título, temporada y número, fecha de emisión, sinopsis, duración, nota, dirección, guion y actores invitados) y la miniatura <code>…-thumb.jpg</code>.</li>
</ul>
<p>Los archivos de la serie y la temporada solo se crean cuando los episodios están en una carpeta de la serie (con su nombre o con <code>[tmdbid-…]</code>), la de antes o la que crea la opción de carpetas. Los episodios que ya tienen el nombre correcto también reciben los metadatos. Los archivos que ya existen no se reemplazan, y deshacer borra lo creado.</p>
<h4>Datos dentro del vídeo</h4>
<p>Con <b>Grabar los datos y la portada dentro del vídeo</b>, cada episodio MKV o MP4 recibe la serie (con título original, géneros, palabras clave, canal, estudios, clasificación por edad, reparto con personajes y tráiler), la temporada, el número y el título del episodio, la fecha en que se emitió, la sinopsis, la nota, los directores, los guionistas, los actores invitados, el póster de la temporada (o de la serie) y la imagen de fondo de la serie. Las opciones de borrar los datos antiguos y dar nombre a las pistas funcionan como en las películas, con las mismas limitaciones; no vale para series buscadas en AniList.</p>
<h4>Subtítulos</h4>
<p><b>Descargar subtítulos</b> funciona como en la regla de películas (vea <b>Película (TMDB)</b>), para los episodios ya identificados: la búsqueda es por serie, temporada y episodio, y el subtítulo recibe el nombre nuevo del episodio (<code>Serie (2008) - S01E03 - Título.es.srt</code>). Limitaciones: solo con TMDB (con AniList, la opción desaparece); un archivo con varios episodios se queda sin subtítulo; un paquete de temporada de SubDL se abre y solo se usa el subtítulo del episodio, cuando su nombre dice cuál es (<code>S01E03</code>).</p>
<h4>Episodios que faltan</h4>
<p>Con <b>Mostrar los episodios que faltan</b> (activada por defecto), tras la búsqueda la lista muestra filas atenuadas para los episodios ya emitidos que ningún vídeo de la lista tiene, por ejemplo <code>S01E16 · Título</code>, con la fecha de emisión. Quedan en el lugar del episodio, entre sus vecinos, y la barra inferior dice cuántos faltan. Son solo un aviso: no se pueden seleccionar y no cuentan para totales, renombrado ni la exportación de la lista. <b>Haga clic en ese total</b> para guardar los episodios faltantes en un archivo CSV (serie, temporada, episodio, código, título y fecha de emisión), para abrir en una hoja de cálculo. La ventana se abre en la carpeta de la serie, con su nombre en el del archivo; se puede elegir otro lugar.</p>
<p>Solo se revisan las temporadas de las que la lista tiene al menos un vídeo; las temporadas enteras que no tienes no aparecen. Tampoco los episodios aún no emitidos o sin fecha. Un episodio que solo tiene el subtítulo cuenta como faltante.</p>
<h4>Anime en AniList</h4>
<p>En <b>Dónde buscar</b>, <b>AniList</b> busca el anime en AniList (anilist.co), sin cuenta ni clave; no se usan TMDB ni su clave. El campo <b>Serie</b> acepta también el id de AniList o el enlace de su página (<code>anilist.co/anime/…</code>). En AniList cada temporada es una entrada aparte, enlazada con la siguiente: el programa parte de la primera temporada y junta las que siguen, en orden (temporada 1, 2…), y la búsqueda no ofrece las temporadas siguientes como series aparte. Las películas y los especiales quedan fuera. La numeración corrida (<code>Serie - 30</code>) se cuenta a través de las temporadas, como con TMDB.</p>
<ul>
  <li>Los <b>títulos de los episodios</b> vienen de la lista de los servicios de streaming que guarda AniList (<code>Episode 3 - Título</code>), en inglés; cuando no existe, el episodio queda sin título, y la búsqueda por el título en el nombre del archivo no ayuda.</li>
  <li>La <b>fecha de emisión</b> viene de la programación de AniList (solo las últimas 50 de cada temporada); un episodio que falta en ella queda con la fecha del anterior (varios se estrenan el mismo día), y el primero, con la fecha de estreno.</li>
  <li>La serie queda con el nombre del archivo cuando es uno de sus nombres en AniList (una traducción, por ejemplo); si no, con el nombre en inglés, o el principal, en japonés romanizado.</li>
  <li><code>{id}</code> es el de AniList, y el <code>[tmdbid-{id}]</code> de la plantilla pasa a <code>[anilistid-…]</code>, que entiende el plugin de AniList para Jellyfin. Más variables: <code>{género}</code>, <code>{géneros}</code> y <code>{país}</code>.</li>
  <li>Los archivos <b>.nfo e imágenes</b> son solo de TMDB: con AniList, la opción desaparece.</li>
</ul>
<h4>Limitaciones</h4>
<ul>
  <li><b>AniList</b>: las temporadas siguen sus entradas enlazadas como continuación; una segunda parte registrada como otra cosa (un especial, un ONA aparte) queda fuera, y sus archivos van a la revisión. Solo uso no comercial y unas 30 consultas por minuto (el programa espera 2 segundos entre ellas; una serie con 6 temporadas tarda unos 12 segundos la primera vez). Las respuestas se guardan 7 días como mucho.</li>
  <li>Una serie solo se reconoce en el nombre del archivo por los nombres que tiene en TMDB (en cualquier idioma o país) o por lo que usted escribió. Un apodo o una sigla que TMDB no conoce hace que el archivo cuente como de otra serie: escriba la serie, o use ese nombre en el campo.</li>
  <li>La división en temporadas es la de TMDB. El anime y las series con numeración corrida a veces están divididos de otra forma allí, y los números del archivo no coinciden; revíselo en la revisión.</li>
  <li>Los especiales (temporada 0) suelen tener una numeración distinta de la de su emisión y casi siempre necesitan revisión.</li>
  <li>Un archivo con varios episodios solo se reconoce cuando son de la misma temporada.</li>
  <li>Los episodios que faltan siguen la numeración de TMDB: si tus archivos usan otra (la del DVD, o la numeración corrida de los animes), la lista de lo que falta puede salir mal. Los episodios ocultos por el filtro también cuentan como faltantes.</li>
</ul>
<p class="tip">Solo se envía a TMDB (o a AniList) el nombre de la serie, nunca los nombres de los archivos ni las carpetas.</p>`,
  },
  {
    id: "r-music",
    title: "Música (etiquetas)",
    sub: true,
    html: `
<p>Da a cada canción el nombre que viene de las <b>etiquetas</b> guardadas en el archivo (ID3 del MP3, Vorbis del FLAC y del OGG, MP4 del M4A y otras), sin necesidad de internet.</p>
${ex("01.mp3", "01 - Título de la Canción.mp3")}
<ul>
  <li><b>Plantilla</b>: <code>{pista}</code>, <code>{título}</code>, <code>{artista}</code>, <code>{artista del álbum}</code>, <code>{álbum}</code>, <code>{año}</code>, <code>{disco}</code>, <code>{género}</code> y <code>{compositor}</code>. La predeterminada es <code>{pista} - {título}</code>. La pista tiene dos dígitos (tres en álbumes con más de 99 pistas). <code>{disco}</code> solo tiene valor en álbumes de más de un disco: en un álbum de un solo disco, queda vacío.</li>
  <li>También: <code>{total de pistas}</code>, <code>{total de discos}</code>, <code>{año original}</code> (el del primer lanzamiento del álbum; sin él, el <code>{año}</code>), <code>{sello}</code>, <code>{catálogo}</code> (el número de catálogo), <code>{artista invertido}</code> y <code>{artista del álbum invertido}</code> (cómo se ordena el artista: <i>Beatles, The</i>; sin esa etiqueta, el propio nombre) e <code>{inicial}</code> (la primera letra del artista del álbum invertido, para carpetas como <code>{inicial}/{artista del álbum invertido}</code>). Estos vienen de las etiquetas o, cuando el álbum se encuentra en MusicBrainz, del lanzamiento. Del propio archivo: <code>{formato}</code> (<code>FLAC</code>, <code>MP3</code>…), <code>{tasa de bits}</code> (en kbit/s), <code>{muestreo}</code> (en kHz: <code>44.1</code>, <code>96</code>) y <code>{bits}</code> (<code>16</code>, <code>24</code>; los formatos con pérdida, como MP3, no tienen). Ejemplo: <code>{álbum} &lt;[{formato} {bits}-{muestreo}]&gt;</code> da <code>Álbum [FLAC 24-96]</code>.</li>
  <li><b>Fecha de lanzamiento</b>, de las etiquetas (o de MusicBrainz, al identificar el álbum). Fechas: <code>{fecha}</code> (<code>2010-05-03</code>), <code>{mes}</code> (<code>05</code>), <code>{día}</code> y el nombre del mes en el idioma de la variable: <code>{nombre del mes}</code> da <code>mayo</code>, <code>{month name}</code> da <code>May</code> y <code>{nome do mês}</code> da <code>maio</code>. Limitación: muchos archivos solo tienen el año; entonces mes y día quedan vacíos.</li>
  <li><b>Partes opcionales</b>: una parte entre <code>&lt; &gt;</code> solo aparece cuando todas las variables dentro de ella tienen valor (los signos <code>&lt; &gt;</code> no van al nombre). En la plantilla de carpetas, <code>{artista del álbum}/{álbum}/&lt;CD{disco}&gt;</code> crea la carpeta <code>CD1</code>, <code>CD2</code>… solo en álbumes de más de un disco.</li>
  <li><b>Alternativa</b>: <code>{a|b}</code> pone la primera de esas variables que tenga valor. <code>{título|año}</code> da el título, o el año cuando no hay título. Puede tener más de dos (<code>{a|b|c}</code>) y funciona dentro de una parte opcional.</li>
  <li><b>Cifras</b>: <code>{variable:N}</code> escribe los números con N cifras. <code>{a:3}</code> da <code>005</code> en vez de <code>05</code>, y <code>{a:1}</code> da <code>5</code>, sin ceros delante. Los decimales (<code>12.1</code>) y el disco antes de la pista (<code>1-05</code>) quedan como están; el texto sin número no cambia.</li>
  <li>Sin número de pista en las etiquetas, queda el número con el que empieza el nombre del archivo (<code>07. Título.flac</code>), para no perder el orden. Un álbum queda con un solo año, el más común entre sus pistas: una pista extra de una reedición no recibe una carpeta aparte.</li>
  <li>Las etiquetas vacías no dejan restos: con <code>{pista} - {artista} - {título}</code>, una canción sin artista queda <code>01 - Título</code>.</li>
  <li><b>Número de disco en la pista</b>: en álbumes con más de un disco, la pista queda <code>1-01</code>, <code>2-01</code>…, para que los discos no se mezclen.</li>
  <li><b>El álbum como un todo</b>: las pistas de un mismo álbum (misma carpeta, o discos <code>CD 01</code>/<code>CD 02</code>, y mismo nombre de álbum) comparten los datos del álbum. Una pista sin año recibe el de las demás. Sin "artista del álbum" en las etiquetas, vale el artista de la mayoría de las pistas (sin contar colaboraciones como <code>feat.</code>); sin mayoría, el álbum es una recopilación: <code>Various Artists</code>, como lo reconoce Jellyfin. Así, las pistas de un álbum nunca se reparten en carpetas distintas.</li>
  <li><b>Pistas extra</b>: en una carpeta donde la mayoría de las canciones son de un álbum, las pistas con otro álbum en las etiquetas (un sencillo, una banda sonora) y numeradas después de las del álbum (<code>15</code>, <code>16</code> después de <code>01</code>–<code>14</code>) quedan con ese álbum.</li>
  <li><b>Sencillos</b>: una canción con el álbum <code>Single</code> en las etiquetas toma su propio título como álbum.</li>
  <li><b>Recopilaciones</b>: en un álbum donde la mayoría de las pistas son de otros artistas que el del álbum, el artista entra en el nombre antes del título cuando la plantilla no lo tiene: <code>03 - Artista de la Pista - Título</code>.</li>
  <li>Si el nombre del álbum ya trae un año (<code>Programa 12 (2025-05-04)</code>), se omite el <code>({año})</code> de la plantilla.</li>
  <li>Las canciones <b>sin título en las etiquetas</b> quedan como están y reciben <b>✕</b> (salvo que la búsqueda las identifique por el sonido, vea abajo); la tarjeta muestra cuántas son. Con <b>Completar con el nombre del archivo</b>, el programa lee <code>01 - Artista - Título</code>, <code>01. Título</code> o <code>1-05 Título</code> del nombre, y el álbum y el año de la carpeta (<code>Artista - Álbum (1975)</code>, o solo <code>Álbum</code>; una carpeta <code>CD2</code> da el disco). Las etiquetas existentes tienen prioridad.</li>
</ul>
<h4>Carpetas de artista y álbum</h4>
<p>Con <b>Organizar en carpetas de artista y álbum</b>, cada canción va a <code>{artista del álbum}/{álbum} ({año})</code> (la plantilla de carpetas se puede cambiar; cada <code>/</code> es un nivel). Así, <code>Música/Artista/Album/CD1/01.mp3</code> queda <code>Música/Artista/Álbum (1975)/01 - Título de la Canción.mp3</code>: las carpetas que ya llevan el nombre del artista, del álbum o de un disco (o que están dentro de la del artista) se reemplazan, no reciben carpetas nuevas dentro. Los archivos sueltos reciben las carpetas dentro de la carpeta donde están, salvo que solo tenga canciones de un álbum: entonces cuenta como la carpeta del álbum, tenga el nombre que tenga (<code>Música/Carpeta nueva/01.flac</code> queda <code>Música/Artista/Álbum (1975)/01 - Título de la Canción.flac</code>), y se borra si queda vacía. La carpeta personal, Música, Descargas y las demás carpetas del sistema nunca cuentan. Las pequeñas diferencias de escritura entre la carpeta y la etiqueta no molestan. Una carpeta que ya reúne álbumes con su nombre (<code>Programa (1000 - ..)</code> para los álbumes "Programa 1037 - …") se trata como colección: los álbumes quedan directamente en ella, sin carpetas de artista en medio.</p>
<div class="notice">
<p><b>Las carpetas de canciones sueltas quedan juntas</b></p>
<p>Una carpeta en la que casi todas las canciones son de álbumes distintos, con una o dos pistas de cada uno (como una carpeta <code>Sueltas</code>, <code>Misc</code> o <code>Singles</code>), se trata como una recopilación que usted armó. Sus canciones se renombran como siempre, pero <b>quedan en ella</b>: no van cada una a la carpeta de su álbum. El álbum de cada una sigue en sus etiquetas.</p>
<p>La regla exacta: al menos 3 canciones, de al menos 3 álbumes, y al menos 4 de cada 5 de esos álbumes con una o dos pistas en la carpeta. La carpeta de un álbum de verdad, con varias pistas del mismo disco, se organiza como siempre. Si quiere separar las sueltas de todos modos, muévalas a mano a las carpetas que prefiera.</p>
</div>
<p><b>Copias</b>: si dos copias idénticas de un álbum (encontradas por el programa, como en <b>Copias idénticas</b>) irían al mismo lugar, la primera sigue y la otra se queda donde está, marcada como copia.</p>
<ul>
  <li>Las letras (<code>.lrc</code>) con el nombre de una canción reciben su nuevo nombre y van con ella.</li>
  <li>Las portadas, <code>.cue</code>, <code>.log</code> y otros archivos de la carpeta del álbum van con la mayoría de las canciones de la carpeta (las canciones de otros álbumes que no son pistas extra siguen el suyo). Las subcarpetas sin canciones (<code>Artwork</code>, <code>Scans</code>) van con él, con el mismo nombre; también los archivos de la carpeta de encima de <code>CD 01</code>/<code>CD 02</code>. Si dos de esos archivos quedarían con el mismo nombre (un <code>log.txt</code> en cada disco), reciben el nombre de su carpeta: <code>log (CD 01).txt</code>.</li>
  <li>Los nombres de artista o álbum que solo difieren en mayúsculas (<code>nombre del artista</code> y <code>Nombre del Artista</code>, de etiquetas de álbumes distintos) quedan en una sola carpeta: la que ya existe en el disco o la grafía más usada.</li>
  <li>Las carpetas antiguas que quedan vacías se borran; deshacer lo devuelve todo a su sitio.</li>
  <li><b>Crear una lista de reproducción por álbum</b>: después de renombrar, graba <code>&lt;nombre de la carpeta&gt;.m3u8</code> en la carpeta de cada álbum, con las canciones (de todos los discos) en el orden de los discos y pistas. También vale para los álbumes que ya tienen los nombres correctos (cuentan en el botón <b>Renombrar</b>). No se crea si el álbum ya tiene una lista (<code>.m3u</code> o <code>.m3u8</code>): esa se actualiza con los nombres nuevos, y el resumen del final lo avisa. Un <code>.cue</code> no lo impide, porque describe el disco y la mayoría de los reproductores no lo usan como lista. Tampoco se crea para una canción sola. Deshacer borra la lista creada.</li>
  <li>Los archivos <code>.cue</code> y las listas <code>.m3u</code> pasan a citar los nuevos nombres de las canciones (vea <b>Renombrar y deshacer</b>).</li>
</ul>
<h4>Corregir con MusicBrainz</h4>
<p>Para etiquetas erróneas o incompletas, <b>Buscar en MusicBrainz</b> identifica cada álbum en <b>MusicBrainz</b> (musicbrainz.org), una base de datos abierta de música. No necesita clave.</p>
<ul>
  <li>Las canciones visibles se agrupan por álbum. Si las etiquetas ya traen el ID de MusicBrainz, el álbum se reconoce directamente (cuando todas las canciones están en él; si no, pasa a la revisión); si no, el programa busca por artista y nombre del álbum.</li>
  <li>Un mismo álbum suele tener varias ediciones (original, remasterizada, de lujo, de otro país). El programa comprueba el <b>número de pistas</b>, el <b>título</b> y la <b>duración de cada una</b> (una pista con el mismo número pero otro título y otra duración no cuenta): si la mejor edición encontrada coincide con las canciones, se elige sola (<b>✓</b>). Si no, se abre la revisión, con portada, fecha, país, formato, sello y número de pistas (en verde cuando es igual al de la carpeta), para que usted elija, o <b>Ninguno</b> para mantener las etiquetas.</li>
  <li>Con el álbum elegido, los nombres y las carpetas usan los datos de MusicBrainz: título de cada pista, artista, artista del álbum, nombre del álbum y año, con la grafía oficial. Cada canción se empareja con su pista por disco y número (o por título).</li>
  <li><b>Guardar la portada del álbum</b>: graba <code>cover.jpg</code> (del Cover Art Archive) en la carpeta del álbum, si aún no tiene portada. Si la edición elegida no tiene imagen (un casete, por ejemplo), se usa la portada del álbum. Deshacer borra la portada creada.</li>
  <li><b>Grabar las etiquetas en los archivos</b>: después de renombrar, graba en las canciones identificadas todo lo que MusicBrainz sabe de ellas: título, artistas (también cada uno por separado), artista del álbum, álbum, fecha y fecha original, pista y disco (con los totales), sello, número de catálogo, código de barras, país, tipo de lanzamiento, soporte, ISRC, géneros, idioma, compositor, letrista, productor, arreglista, mezcla y los IDs de MusicBrainz, que usan Jellyfin, Navidrome y Plex. Para eso, cada álbum se consulta una vez más (unos 2 segundos). También vale para las canciones que ya tienen el nombre correcto (cuentan en el botón <b>Renombrar</b>). Una canción que ya tiene todo esto no se vuelve a grabar. Funciona con MP3 (grabado en ID3v2.3), FLAC, OGG, Opus y M4A.</li>
  <li><b>Borrar las demás etiquetas</b>: quita lo que no viene de MusicBrainz (comentarios, direcciones de sitios, datos de quien ripeó, "codificado por"), y en MP3 también las etiquetas secundarias (ID3v1 y APE). Quedan las letras, el ReplayGain, el BPM, la hoja de pistas incrustada (CUESHEET) y el género y el compositor cuando MusicBrainz no los tiene. Desmarcada, las demás etiquetas quedan como están.</li>
  <li><b>Incluir la portada en los archivos</b>: quita las imágenes que ya están dentro de cada canción y pone la portada del álbum (del Cover Art Archive o, si no hay, la <code>cover.jpg</code> de la carpeta). En <b>Tamaño de la portada</b>, elija 500 o 250 px para radios de coche y reproductores antiguos que se traban con portadas grandes o no las muestran; las canciones también quedan más pequeñas. La <code>cover.jpg</code> guardada en la carpeta sigue grande. Limitación: una portada sacada de la carpeta (cuando el Cover Art Archive no tiene) entra con el tamaño que tenga, sin reducirse.</li>
  <li>La grabación se hace en una copia, que solo ocupa el lugar del archivo al final; un corte a mitad no estropea la canción. Si se cierra el programa o se apaga el equipo durante la grabación, la próxima vez que Renome abra las canciones ya grabadas van al <b>Historial</b>, para deshacer, y la copia que se estaba grabando se borra. Deshacer devuelve las etiquetas y las imágenes antiguas (en MP3 y M4A, los campos raros que quitó la limpieza y que no son texto, como datos binarios de otros programas, y las etiquetas ID3v1 y APE no vuelven). La fecha de modificación cambia, para que los reproductores relean las etiquetas. Como el contenido cambia, un torrent ya no reconoce esos archivos.</li>
  <li>Las consultas se espacian (una cada 2 segundos), como pide MusicBrainz; cada álbum tarda unos 4 segundos.</li>
</ul>
<h4>Discogs (opcional)</h4>
<p>Muchos lanzamientos regionales, independientes y en vinilo están en <b>Discogs</b> (discogs.com) y no en MusicBrainz. Para usarlo, cree una cuenta gratuita en Discogs, genere un <b>token personal</b> en Configuración → Desarrolladores y péguelo en <b>Opciones → Discogs</b>.</p>
<ul>
  <li>Con el token, cuando MusicBrainz no encuentra nada para un álbum, el programa busca en Discogs por el artista y el nombre del álbum. La edición se comprueba igual (número de pistas, títulos y duraciones): si coincide, se elige sola; si no, va a la revisión. Los candidatos de Discogs llevan la etiqueta <b>Discogs</b>.</li>
  <li>En la revisión, junto a <b>Buscar</b>, elija <b>MusicBrainz</b> o <b>Discogs</b> para buscar en la otra fuente, aunque la primera haya encontrado algo.</li>
  <li>Los nombres, las carpetas, la portada (<code>cover.jpg</code>), las pistas que faltan y la escritura de etiquetas funcionan igual, con los datos de Discogs. Los discos salen de la posición de las pistas (<code>1-05</code>, <code>CD2-3</code>); las caras de vinilo (<code>A1</code>, <code>B2</code>) se numeran como un solo disco. Las partes de una obra (<code>Sonata: I. Allegro</code>) cuentan como pistas.</li>
  <li>A Discogs van solo el artista y el nombre del álbum, con su token. El token se guarda solo en este equipo, en el almacén de contraseñas del sistema.</li>
</ul>
<p><b>Limitaciones de Discogs:</b> solo se consulta cuando MusicBrainz no encuentra nada (o cuando usted lo elige en la revisión); la identificación por el sonido no usa Discogs. Las etiquetas escritas desde Discogs tienen menos campos: título, artistas, álbum, fechas, pista, disco, sello, número de catálogo, código de barras y géneros (los estilos de Discogs primero); no hay IDs, compositores, productores ni ISRC, y por eso una búsqueda posterior vuelve a buscar el álbum. La portada es la de Discogs, en general de unos 600 píxeles: el <b>Tamaño de la portada</b> puede reducirla (500 o 250), pero la opción Grande se queda con los 600. El país y el año que muestra la revisión son los de la búsqueda; el número de pistas solo aparece después de abrir la edición. Discogs acepta unas 60 consultas por minuto; cada álbum usa 2 o 3.</p>
<h4>Identificar por el sonido (AcoustID)</h4>
<p>Con <b>Identificar por el sonido</b> marcado (el valor por defecto), la búsqueda también se ocupa de las canciones <b>sin título en las etiquetas</b> (incluso con <b>Completar con el nombre del archivo</b>, ya que el nombre es solo una suposición) y de los álbumes que la búsqueda por nombre no encontró o dejó en duda. En un álbum en duda, lo escuchado solo vale si identifica un lanzamiento con seguridad; si no, quedan los candidatos de la búsqueda. El programa escucha los 2 primeros minutos de cada canción, calcula la <b>huella digital</b> del sonido y le pregunta a <b>AcoustID</b> (acoustid.org), una base abierta de huellas digitales ligada a MusicBrainz, qué grabación es.</p>
<ul>
  <li>Las canciones de una carpeta se reparten entre los álbumes en que aparecen sus grabaciones: si la mayoría está en un mismo álbum, la carpeta es ese álbum; las canciones sueltas van al álbum de estudio del artista, y no a un recopilatorio.</li>
  <li>Entre las ediciones, queda la de número de pistas más cercano al de la carpeta y, después, la más antigua. Si las pistas y las duraciones coinciden, el álbum se elige solo; si no, va a la revisión, que muestra <b>Por el sonido:</b> con el álbum escuchado.</li>
  <li>Una canción sin título recibe el nombre de su pista en el álbum elegido. Una canción que AcoustID no conoce aparece como <b>no reconocida</b> y queda como está.</li>
  <li>Lee MP3, FLAC, OGG, M4A (AAC y ALAC), WAV y AIFF. Otros formatos, como Opus y WMA, no se escuchan.</li>
  <li>Cada canción tarda cerca de medio segundo en escucharse y consultarse.</li>
</ul>
<p class="tip">A AcoustID solo van la huella digital del sonido y la duración de cada canción, nunca el archivo.</p>
<h4>Editar las etiquetas a mano</h4>
<p>Para lo que MusicBrainz y Discogs no encuentran o encuentran mal (grabaciones caseras, recopilaciones propias, lanzamientos raros), seleccione las canciones en la lista y haga clic en <b>Editar los datos</b>, en la regla. En la ventana, escriba título, artista, artista del álbum, género, álbum, año, pista, total de pistas, disco y total de discos. Lo que escriba vale en lugar de lo que dicen la canción y el catálogo: el nombre nuevo se hace con eso y, con <b>Grabar las etiquetas en los archivos</b>, va a las etiquetas (la portada solo viene de la carpeta). Con varias seleccionadas, solo los campos que cambie valen para todas (útil para poner el mismo álbum, año o género de una vez); un campo con valores distintos aparece vacío y queda como lo tiene cada una. Cambiar el álbum o el artista del álbum, o editar una canción que no se encontró, quita de las etiquetas las identificaciones de MusicBrainz, que serían de otro lanzamiento; cambiar solo el título, la pista o el género de una canción encontrada las mantiene. Limitaciones: los datos escritos valen mientras el programa esté abierto y los archivos en la lista (como las búsquedas); <b>Limpiar</b> los olvida y Ctrl+Z no los deshace; otros campos (compositor, sello, letra) no se editan aquí; sin <b>Grabar las etiquetas en los archivos</b>, solo cambia el nombre.</p>
<h4>Pistas que faltan</h4>
<p>Con <b>Mostrar las pistas que faltan</b> (activada por defecto), en los álbumes identificados en MusicBrainz la lista muestra filas atenuadas para las pistas de la edición elegida que ninguna canción de la lista tiene, como <code>05 · Título</code> (<code>2-05</code> en álbumes con más de un disco), en su lugar, entre sus vecinas. Son solo un aviso: no entran en conteos ni en el renombrado. <b>Haga clic en el total</b>, en la barra de abajo, para guardar la lista en un archivo CSV (álbum, disco, pista y título). No hay consulta extra: la lista de pistas es la que ya se usó para identificar el álbum.</p>
<p>La lista es la de la <b>edición elegida</b>: una edición con pistas extra muestra las extra que usted no tiene; otra edición del mismo álbum puede no tenerlas. En la revisión se puede elegir la edición que corresponde a la suya. Una canción que no casó con ninguna pista de la edición hace que su pista aparezca como faltante.</p>
<h4>Limitaciones</h4>
<ul>
  <li>Sin la búsqueda en MusicBrainz, el nombre depende solo de las etiquetas: etiquetas erróneas dan nombres erróneos.</li>
  <li>Los lanzamientos regionales, independientes, piratas o muy recientes pueden no estar en MusicBrainz; entonces valen las etiquetas, salvo que Discogs (con su token) los tenga.</li>
  <li>Por el sonido, grabaciones muy parecidas (una remasterización, una regrabación del propio artista) pueden confundirse. Cuando el álbum queda en duda, va a la revisión.</li>
  <li>Las canciones en Opus, WMA y otros formatos no citados arriba no se escuchan.</li>
  <li>En MP3 y M4A, deshacer la grabación de etiquetas no devuelve los campos raros que no son texto ni las etiquetas ID3v1 y APE.</li>
  <li>En MP3, varios valores de un campo (géneros, compositores…) quedan en uno solo (<code>Rock; Pop</code>), porque el formato usado para que Windows lea las etiquetas (ID3v2.3) guarda un valor por campo.</li>
</ul>
<p class="tip">Sin <b>Grabar las etiquetas en los archivos</b>, Renome solo lee las etiquetas; las canciones en sí no cambian. A MusicBrainz solo se envían el artista y el nombre del álbum.</p>`,
  },
  {
    id: "r-book",
    title: "Libro (Open Library, Google Books)",
    sub: true,
    html: `
<p>Da a cada libro el nombre que viene de <b>Open Library</b> (openlibrary.org), un catálogo abierto de libros mantenido por el Internet Archive. Cuando Open Library no conoce el ISBN, se busca en <b>BrasilAPI</b> (brasilapi.com.br), que reúne los registros de las editoriales brasileñas en la CBL. Ninguno de los dos necesita clave. Con una clave gratuita de <b>Google Books</b>, puesta en <b>Opciones → Google Books</b>, los libros que Open Library no resuelve se buscan también allí (vea abajo).</p>
${ex("titulo_del_libro_autor.pdf", "Nombre del Autor - Título del Libro (1937).pdf")}
<ol>
  <li>Añada la regla y haga clic en <b>Buscar en Open Library</b>. Para cada libro (EPUB, MOBI, AZW3, PDF, FB2 y DjVu), el programa lee los datos grabados en el propio archivo: título, autor, ISBN, editorial y serie. Lo que falte viene del nombre del archivo.</li>
  <li>Con el <b>ISBN</b>, el libro se encuentra directamente, en su edición exacta (<b>✓</b>), en Open Library o en BrasilAPI. Sin él, el programa busca por el título y el autor: si coinciden sin dudas, el libro se elige solo; si no (<b>?</b>), se abre la revisión, con portada, autores, título original y número de ediciones, para que usted elija (haga clic o pulse 1–9).</li>
  <li>La revisión muestra la <b>portada del archivo</b> en la esquina (la portada del EPUB, o la primera página del PDF) y la compara con la portada de cada candidato: los de portada con el mismo dibujo reciben la marca <b>misma portada</b>. Una edición con otra portada (otro arte, otra editorial) no la recibe, aunque sea el libro correcto.</li>
  <li>Si ninguno sirve, corrija el título o el autor en la ventana y busque de nuevo. También se puede buscar solo por el autor, con el título vacío, y ver sus libros. O marque <b>Ninguno de estos</b> (<b>✕</b>: el archivo queda como está).</li>
</ol>
<h4>Google Books</h4>
<p>Google Books es opcional y necesita una clave gratuita: cree un proyecto en Google Cloud, active la <b>Books API</b> y cree una clave de API. El orden importa: active primero la Books API (en <b>APIs y servicios → Biblioteca</b>, busque "Books API" y haga clic en <b>Habilitar</b>), porque el campo <b>Restricciones de API</b> de la clave solo muestra las APIs ya activadas en el proyecto. Después, en <b>Credenciales → Crear credenciales → Clave de API</b>, elija la Books API en las restricciones y deje <b>Restricciones de aplicaciones</b> en <b>Ninguna</b> (las otras opciones son para sitios web, direcciones IP y apps de móvil). No pide cuenta de servicio ni tarjeta. Con ella:</p>
<ul>
  <li>un ISBN que Open Library no conoce se busca primero en Google Books, después en BrasilAPI; la edición encontrada viene con editorial, año, páginas, idioma, portada y sinopsis;</li>
  <li>un libro sin ISBN que Open Library no elige solo se busca también por el título y el apellido del autor, primero en ediciones en el idioma de los títulos. Cuando Google encuentra el mismo libro que Open Library (título y autor coinciden), solo completa lo que falta: editorial, páginas, ISBN, portada y sinopsis; el resto viene de Open Library. Los otros libros que encuentra entran en la revisión después de los de Open Library, marcados <b>Google Books</b>. Si Open Library no encuentra nada, un libro de Google que coincide sin duda se elige solo;</li>
  <li>la portada guardada viene de Open Library; solo cuando no tiene, de Google Books, en el mayor tamaño que da (unos 800 píxeles de ancho). La sinopsis de Google va al <code>metadata.opf</code> cuando Open Library no tiene una.</li>
</ul>
<h4>Audiolibros</h4>
<p>Con <b>Audiolibros también</b> marcado (por defecto), la regla también toma archivos de audio (MP3, M4B, M4A, FLAC, OGG, Opus…), en la estructura que leen Audiobookshelf, Jellyfin y Plex: <code>Autor/Título/</code>.</p>
<ul>
  <li><b>Qué archivos son un libro</b>: los de una carpeta con el mismo álbum en las etiquetas (o sin álbum) son un solo libro; las carpetas de disco (<code>CD1</code>, <code>Disco 2</code>) cuentan como la carpeta del libro. Un <code>.m4b</code> sin álbum es un libro por sí solo, como suele ser.</li>
  <li><b>De dónde vienen los datos</b>: título del álbum, autor del artista del álbum (o del artista), año de la fecha, narrador del compositor (donde lo guardan los programas de audiolibros) y serie del "movimiento" (<code>MVNM</code>/<code>©mvn</code>, que Mp3tag usa para audiolibros). Sin etiquetas, del nombre de la carpeta: <code>Autor - Título (Año)</code>, con el narrador entre llaves (<code>{Nombre}</code>) o tras "narrado por"; palabras como <code>(Unabridged)</code>, <code>[64kbps]</code> y <code>audiolibro</code> se ignoran.</li>
  <li>Cada libro se busca <b>una sola vez</b> en Open Library y Google Books, y la elección vale para todos sus archivos.</li>
  <li><b>Partes</b>: con varios archivos, cada uno lleva el número de su parte al final del nombre (<code>Autor - Título - 03.mp3</code>), en orden de disco, pista y nombre. Para ponerlo en otro sitio, use <code>{parte}</code> en el modelo (<code>{parte} - {título}</code>). <code>{narrador}</code> da el narrador (<code>{título} &lt;{{narrador}}&gt;</code>, al estilo de Audiobookshelf).</li>
  <li>Con <b>Organizar en carpetas de autor y libro</b>, el libro va a <code>Autor/Título</code> y sale de su carpeta antigua y de las de disco; la portada, el <code>.cue</code> y lo demás de la carpeta del libro van con él. La portada y el <code>metadata.opf</code> pedidos se graban una vez, en la carpeta del libro.</li>
  <li><b>Grabar los datos y la portada dentro de los audiolibros</b> (en Dentro del archivo, desactivado por defecto): después de renombrar, cada archivo MP3, M4B, M4A, FLAC, OGG u Opus recibe el libro como álbum, el título con la parte como título de la pista (<code>Título - 03</code>), el autor como artista y artista del álbum, el narrador como compositor, la parte como pista (3 de 12), el año, la editorial, el idioma, la serie y su número (en el "movimiento", donde los lee Audiobookshelf), la sinopsis como comentario, el género <code>Audiobook</code> y la portada del catálogo, reducida a 1200 píxeles como máximo (sin portada en el catálogo, la de la carpeta del libro). Lo que el libro no dice queda como estaba. El audio no se regraba, y <b>deshacer</b> devuelve las etiquetas y las portadas como eran. Con <b>Borrar las otras etiquetas</b>, se van también comentarios, direcciones de sitios y portadas antiguas.</li>
  <li><b>Limitaciones</b>: sin la opción anterior, no se graba nada dentro de los archivos de audio; con ella, WAV, AAC suelto y WMA quedan fuera y la portada va en cada archivo (100 a 300 KB más en cada uno); el número en la serie solo se graba cuando es entero; no se leen los capítulos de dentro de un <code>.m4b</code>; un libro dividido en carpetas que no son de disco (<code>Parte 1</code>, <code>Parte 2</code>) queda como un libro por carpeta; y la serie solo sale de las etiquetas cuando está en el campo de movimiento.</li>
</ul>
<h4>De dónde vienen los datos</h4>
<ul>
  <li><b>EPUB</b>: título, autores, ISBN, editorial, idioma y serie (de los datos de EPUB 2 o 3). Sin ISBN en los datos, el programa lo busca en el texto de las primeras y las últimas páginas, donde está la página de créditos.</li>
  <li><b>MOBI y AZW3</b> (Kindle): título, autor, ISBN, editorial y fecha, de la cabecera del archivo.</li>
  <li><b>PDF</b>: título y autor de los datos del documento, y el ISBN buscado en el texto de las primeras y las últimas páginas. Los títulos que los programas ponen solos (<code>Microsoft Word - final.docx</code>, <code>Sin título</code>) se ignoran.</li>
  <li><b>FB2</b>: título, autores, serie, editorial, año e ISBN.</li>
  <li><b>DjVu</b>: solo el nombre del archivo.</li>
  <li><b>Nombre del archivo</b>: entiende <code>Autor - Título</code> y <code>Título - Autor</code> (la búsqueda descubre cuál es cuál), <code>Título by Autor</code>, el año entre paréntesis (<code>(1899)</code>, <code>(2015, Editorial)</code>), el número en la serie (<code>Autor - 03 - …</code>) y el ISBN. Marcas como <code>z-lib.org</code>, <code>libgen</code>, <code>epub</code> y <code>retail</code> se ignoran, y <code>_</code> se convierte en espacio.</li>
</ul>
<ul>
  <li><b>Plantilla</b>: <code>{autor}</code> (el primero), <code>{autores}</code> (todos, separados por &amp;), <code>{autor invertido}</code> (por el apellido: <i>Apellido, Nombre</i>), <code>{inicial}</code> (la primera letra del apellido), <code>{título}</code>, <code>{título original}</code>, <code>{año}</code> (de la primera publicación de la obra), <code>{año de edición}</code>, <code>{editorial}</code>, <code>{isbn}</code>, <code>{serie}</code>, <code>{volumen}</code> (el número en la serie, con dos dígitos: <code>03</code>, para que los libros queden en orden) e <code>{id}</code> (de Open Library). La predeterminada es <code>{autor} - {título} ({año})</code>. Los valores que faltan no dejan restos: sin serie, <code>{serie} {volumen} - {título}</code> queda solo con el título.</li>
  <li><b>Más variables</b>: <code>{idioma}</code> (<code>pt</code>, <code>en</code>) y <code>{páginas}</code> (de Open Library: las de la edición hallada por el ISBN, si no, el número más común entre las ediciones). Limitación: el traductor no está disponible, porque Open Library no lo da.</li>
  <li><b>Lo que ya está al lado</b>: un <code>.opf</code> con el nombre del libro, o el <code>metadata.opf</code> de una carpeta que solo tiene ese libro (como los que graban Renome y los gestores de bibliotecas), vale más que los datos de dentro del archivo: título, autores, ISBN, año, editorial, idioma y serie vienen de él.</li>
  <li><b>Partes opcionales</b>: una parte entre <code>&lt; &gt;</code> solo aparece cuando todas las variables dentro de ella tienen valor (los signos <code>&lt; &gt;</code> no van al nombre). <code>{autor} - &lt;{serie} {volumen} - &gt;{título}</code> da <code>Autor - Serie 03 - Título</code> para libros de una serie y <code>Autor - Título</code> para los demás. También vale en la plantilla de carpetas.</li>
  <li><b>Alternativa</b>: <code>{a|b}</code> pone la primera de esas variables que tenga valor. <code>{título|año}</code> da el título, o el año cuando no hay título. Puede tener más de dos (<code>{a|b|c}</code>) y funciona dentro de una parte opcional.</li>
  <li><b>Cifras</b>: <code>{variable:N}</code> escribe los números con N cifras. <code>{a:3}</code> da <code>005</code> en vez de <code>05</code>, y <code>{a:1}</code> da <code>5</code>, sin ceros delante. Los decimales (<code>12.1</code>) y el disco antes de la pista (<code>1-05</code>) quedan como están; el texto sin número no cambia.</li>
  <li><b>Intercambiar título y autor</b>: el botón ⇄ de la revisión intercambia los dos campos, para nombres leídos al revés.</li>
  <li>El <b>título</b> es el de la edición en el idioma elegido en Opciones (<b>Idioma de los títulos</b>). Cuando el archivo trae otro título, de otra traducción, queda el del archivo. El título original aparece en la revisión y en <code>{título original}</code>.</li>
  <li>El mismo libro en varios formatos (<code>.epub</code>, <code>.pdf</code>, <code>.mobi</code>) con los mismos datos hace una sola búsqueda y recibe la misma elección.</li>
</ul>
<h4>Carpetas, portada y datos</h4>
<ul>
  <li><b>Organizar en carpetas de autor y libro</b>: cada libro va a <code>{autor}/{título}</code> (la plantilla de las carpetas se puede cambiar; cada <code>/</code> es un nivel), como espera Audiobookshelf. En bibliotecas grandes, <code>{inicial}/{autor invertido}/{título}</code> da <code>A/Apellido, Nombre/Título del Libro</code>. Un punto al final del nombre de una carpeta (<i>Apellido, C. S.</i>) se quita, porque Windows no acepta carpetas que terminen en punto. Las carpetas que ya tienen el nombre del autor o del libro se aprovechan, sin crear carpetas nuevas dentro. Una carpeta que solo tiene un libro (en uno o más formatos) cuenta como la suya, tenga el nombre que tenga: las carpetas nuevas quedan junto a ella, no dentro. Las carpetas que queden vacías se borran; deshacer lo devuelve todo a su sitio.</li>
  <li><b>Guardar la portada</b>: guarda la portada de Open Library (o, si no tiene, la de Google Books) como <code>cover.jpg</code> en la carpeta del libro; sin la opción de carpetas, con el nombre del archivo del libro (<code>….jpg</code>).</li>
  <li><b>Guardar los datos del libro</b>: guarda <code>metadata.opf</code> (o <code>….opf</code>, sin la opción de carpetas), en formato OPF, con título, autores, sinopsis, temas, editorial, año, idioma, ISBN y serie. Audiobookshelf y los gestores de libros electrónicos leen este archivo.</li>
  <li>Los libros que ya tienen el nombre correcto también reciben la portada y los datos (cuentan en el botón <b>Renombrar</b>). Los archivos que ya existen no se reemplazan, y deshacer borra lo creado. Sin la opción de abajo, el archivo del libro nunca cambia.</li>
  <li><b>Grabar los datos dentro del libro</b>, en <b>EPUB</b>, <b>AZW3</b>, <b>MOBI</b> y <b>FB2</b>: en el EPUB, título, autores, año, editorial, idioma, ISBN y serie van a los datos de dentro del propio EPUB (el archivo OPF que trae), que muestran los lectores y gestores de libros electrónicos. Solo se cambian los datos que cambian; el resto queda como estaba: sinopsis, temas, ilustradores, traductores, la portada y el identificador propio del libro (con el que lectores como Kobo lo reconocen). Un ISBN nuevo entra al lado de ese identificador, sin ocupar su lugar. La serie se graba de las dos formas más leídas (la antigua, y la de EPUB 3 en los EPUB 3). El texto, las imágenes y el resto del libro se copian tal como están. Los libros que ya tienen el nombre correcto también reciben los datos, y los que ya tienen los mismos se saltan.</li>
  <li>En <b>AZW3</b> y <b>MOBI</b>, los mismos datos van a la cabecera del libro (los registros EXTH y el nombre del libro), que leen los Kindle y los gestores; en un libro con las dos versiones juntas (MOBI y KF8), en las dos. El texto y las imágenes no cambian. La serie no tiene lugar en estos formatos. En <b>FB2</b>, autores, título, fecha, idioma y serie van a <code>title-info</code>, y editorial, año e ISBN a <code>publish-info</code>, en el orden que pide el formato; la sinopsis, los géneros, la portada y lo demás se quedan, y el archivo sigue en la codificación en que estaba (como Windows-1251). En estos tres formatos el libro se escribe de nuevo entero (es pequeño) y el original queda guardado en el Historial hasta deshacer. Los libros con DRM nunca se tocan.</li>
  <li><b>Actualizar EPUB 2 a EPUB 3</b>: el EPUB antiguo recibe la página de navegación de EPUB 3, hecha del índice (NCX) que ya tiene, la fecha de modificación y la portada marcada como pide EPUB 3; el índice antiguo se queda, para lectores antiguos. El texto, los estilos, las fuentes y las imágenes no cambian. Un EPUB que ya es 3 queda como está.</li>
  <li><b>Reducir imágenes grandes del EPUB</b>: las imágenes JPEG y PNG de más de 1600 píxeles en el lado mayor quedan en 1600, y los JPEG de más de 300 KB se comprimen de nuevo (calidad 85); cada imagen solo se cambia si queda al menos un 10% más pequeña. Los nombres de las imágenes no cambian, así que el libro sigue apuntando a ellas. Bueno para enviar al Kindle por correo (que limita el tamaño) o para lectores con poco espacio.</li>
  <li><b>Limitaciones</b> de estas tres opciones: una imagen reducida pierde detalle (mapas e ilustraciones finas pueden leerse peor); un GIF, un SVG o una imagen en un formato raro no se tocan; el EPUB 3 hecho así no lo verifica un validador oficial; el original de un libro reescrito queda guardado en el Historial (ocupa el mismo espacio hasta que se borra con la entrada); con más de 1 GB, el libro queda como está.</li>
  <li>La grabación se hace en una copia, que ocupa el lugar del libro solo al final; si el programa se cierra a mitad, lo ya grabado va al <b>Historial</b>. Deshacer devuelve los datos antiguos exactamente como eran. Como el contenido cambia, un torrent ya no reconoce esos archivos.</li>
</ul>
<h4>Editar los datos a mano</h4>
<p>Para lo que ningún catálogo encuentra o encuentra mal (ediciones independientes, apuntes, traducciones de fans), seleccione los libros en la lista y haga clic en <b>Editar los datos</b>, en la regla. En la ventana, escriba título, autores (separados por <code>;</code>), año, editorial, idioma (<code>pt</code>, <code>en</code>…), serie, número en la serie e ISBN. La ventana viene con lo que encontró el catálogo o, sin búsqueda, con lo que el libro dice de sí (datos dentro del archivo y nombre). Lo que escriba vale en su lugar: el nombre nuevo se hace con eso; con <b>Grabar los datos dentro del EPUB</b>, va dentro del EPUB y, con <b>Guardar los datos del libro</b>, al <code>metadata.opf</code>. Con varios seleccionados, solo los campos que cambie valen para todos; un campo con valores distintos aparece vacío y queda como lo tiene cada uno. Cambiar el título o los autores deja de usar el libro del catálogo: su portada y su sinopsis no se guardan. Limitaciones: los datos escritos valen mientras el programa esté abierto y los archivos en la lista (como las búsquedas); <b>Limpiar</b> los olvida y Ctrl+Z no los deshace; hay un solo año (el de la edición y el original pasan a ser el mismo); otros campos (sinopsis, traductor, temas) no se editan aquí; en PDF, MOBI y otros formatos, solo cambian el nombre y el <code>metadata.opf</code>.</p>
<h4>Volúmenes que faltan</h4>
<p>Con <b>Mostrar los volúmenes que faltan de la serie</b> (activada por defecto), después de la búsqueda, en los libros de una serie la lista muestra filas atenuadas para los volúmenes que faltan <b>entre los suyos</b>, del 1 al mayor número que tiene, como <code>3</code>, en su lugar. Son solo un aviso: no entran en conteos ni en el renombrado. <b>Haga clic en el total</b>, en la barra de abajo, para guardar la lista en un archivo CSV (serie y volumen).</p>
<p>Ningún catálogo tiene una lista fiable de los libros de cada serie, por eso el programa solo ve los huecos entre sus archivos: lo que viene después de su último volumen no aparece. La serie viene de los datos del libro (EPUB, FB2); el número, de ellos o del nombre del archivo (<code>Autor - 03 - Título</code>). Los libros sin serie en sus datos no entran. Volúmenes como <code>2.5</code> (relatos entre dos libros) no llenan ni abren huecos.</p>
<h4>Convertir a otro formato</h4>
<p>En <b>Convertir a</b>, elija <b>EPUB</b>, <b>AZW3</b> (para Kindle), <b>FB2</b>, <b>PDF</b>, <b>KEPUB</b> (Kobo), <b>TXT</b> (texto plano), <b>Markdown</b>, <b>DOCX</b> (Word) u <b>ODT</b> (LibreOffice). Después de renombrar, cada libro en otro formato se convierte: EPUB, MOBI, AZW, AZW3, PRC, PDF, FB2 y FBZ, y también documentos de Word (DOCX), de LibreOffice (ODT), textos (TXT) y páginas (HTML, HTMLZ), que entran en la regla al elegir un formato. La lista ya muestra el nombre con la extensión nueva. El original queda al lado con su extensión (<code>Nombre.docx</code>) o va a la Papelera, según <b>El archivo original</b>; deshacer devuelve el original cuando quedó al lado. Los datos hallados en el catálogo o escritos van dentro del libro nuevo. Un libro que ya está en el formato elegido se queda como está, así que un TXT no se convierte a TXT, ni un DOCX a DOCX.</p>
<p>Lo que va junto: los títulos se vuelven capítulos y el índice (el del propio libro, cuando lo tiene); cursiva, negrita, subrayado, versalitas y superíndices; listas, tablas, citas, poemas y epígrafes; notas al pie, con enlace de la llamada a la nota y de vuelta; imágenes y portada; párrafos centrados y a la derecha. Fuentes, tamaños de letra en puntos y márgenes fijos quedan fuera, para que el lector los ajuste. De un EPUB a otro formato, el estilo del propio libro va junto.</p>
<p><b>Desde PDF</b>: un PDF solo guarda dónde está cada letra en la página, así que el texto se reconstruye. Las letras se vuelven palabras y líneas, las líneas bloques, y las columnas se ponen en orden de lectura. Se quitan encabezados, pies y números de página repetidos. Los párrafos se rehacen por la sangría, la línea corta al final y el espacio entre ellos; la palabra partida con guion al final de la línea se une; el párrafo cortado por una página continúa. Los títulos salen del tamaño de la letra y de los marcadores del PDF, que también dividen los capítulos. Un PDF escaneado, sin texto, se vuelve un libro de páginas fijas, cada página una imagen. Una página cuyo texto las fuentes no dejan leer (símbolos en lugar de letras) entra como imagen.</p>
<p><b>A PDF</b>: el libro se maqueta en páginas A5, o del tamaño de la pantalla del lector elegido (texto justificado, cada capítulo en una página nueva) y lo imprime el propio navegador del sistema, en una ventana que no se muestra; el PDF recibe título, autores e idioma.</p>
<p><b>Para el lector (opcional)</b>: déjelo en <b>Cualquiera</b> para solo llevar los libros a un formato. Eligiendo su aparato (los más usados arriba, después todos por marca), los formatos que no abre de fábrica quedan marcados en el menú, con un aviso de cuál usar; se pueden seguir eligiendo. <b>Uso otro programa de lectura en él</b> (KOReader en un Kindle o Kobo desbloqueado, o una aplicación) quita el aviso. Con PDF, las páginas salen del tamaño de su pantalla.</p>
<h4>DRM</h4>
<p><b>Renome nunca convierte libros protegidos por DRM, y nunca intenta abrir o eludir esa protección</b>: la ley lo prohíbe (en Estados Unidos, la DMCA; en Brasil, la Ley 9.610/98, art. 107; en España y la UE, la directiva de derechos de autor). Un libro con DRM recibe la marca <b>DRM</b> en la lista y no se convierte; el nombre aún puede cambiar. Se reconocen: EPUB con el contenido cifrado (Adobe, Apple, Readium LCP y otros), libros de Kindle con cifrado (MOBI, AZW, AZW3) y KFX, y PDF con candado, incluso los que abren sin contraseña pero limitan lo que se puede hacer con ellos. Las fuentes ofuscadas de un EPUB no son DRM: el libro se convierte, sin ellas. Convertir un libro sin DRM para leerlo en su propio aparato es uso personal; lo que haga con los archivos es responsabilidad suya.</p>
<h4>Limitaciones</h4>
<ul>
  <li><b>PDF</b>: muchos PDF tienen los datos del documento vacíos o erróneos (el nombre del archivo de Word, el nombre del equipo de quien lo hizo). Un PDF <b>escaneado</b> es solo una serie de imágenes, sin texto donde buscar el ISBN. En esos casos queda el nombre del archivo: un nombre claro, como <code>Autor - Título</code>, ayuda mucho; uno confuso lleva a la revisión. Conviene arreglar el nombre de esos archivos con las otras reglas, puestas encima de esta en la lista: la búsqueda lee el nombre tal como sale de ellas.</li>
  <li><b>Sin ISBN</b>, el libro se encuentra por el título y el autor, pero no se sabe qué edición es: el nombre usa la editorial y el ISBN del propio archivo, si los tiene, y <code>{año de edición}</code> queda vacío.</li>
  <li><b>Open Library</b> lo mantienen voluntarios. Los libros recientes, de editoriales pequeñas o de algunos países pueden no estar, o estar sin portada, sin año o repetidos, con datos algo distintos en cada copia. Faltan muchas traducciones: cuando el título no aparece, la revisión muestra los otros libros del autor, donde la obra puede estar con el título original, o no estar. En ese caso, marque <b>Ninguno de estos</b> y renómbrelo a mano.</li>
  <li><b>BrasilAPI</b> solo ayuda con libros con ISBN, casi siempre de editoriales brasileñas. Suele venir sin portada y sin año. El año de la primera publicación y la portada vienen de Open Library cuando tiene la obra; si no, <code>{año}</code> queda vacío y no hay portada. Entre los autores pueden venir el traductor o el ilustrador: cuando el archivo dice quién es el autor, solo queda él.</li>
  <li><b>Google Books</b> necesita su clave y acepta unas 1.000 consultas por día; cada libro gasta de una a cuatro. Agotada la cuota, el programa sigue solo con Open Library y BrasilAPI hasta el día siguiente. Sus respuestas se guardan solo mientras el programa está abierto: los términos de Google no permiten guardarlas en el disco. No da la serie ni el año de la primera publicación, y a veces junta ediciones distintas en un solo registro, con datos mezclados; las portadas pueden faltar o ser pequeñas. Un libro encontrado solo allí, por el título, queda sin <code>{año}</code>, y su editorial y su ISBN no se usan, porque no se sabe si el archivo es esa edición.</li>
  <li>A veces el <b>ISBN guardado en el archivo es de otro libro</b> (el de un anuncio al final, o el de la caja de una colección), o el catálogo tiene un error. Cuando el título y el autor encontrados no coinciden con los del archivo, el libro no se elige solo: va a la revisión.</li>
  <li><code>{año}</code> es el de la primera publicación de la obra: un libro publicado en 1937 queda con 1937, aunque la edición sea de 2019. Cuando el catálogo da un año posterior al de la edición guardada en el archivo, lo que es un error suyo, <code>{año}</code> queda vacío. El año de su edición (<code>{año de edición}</code>) solo se conoce cuando el libro se encuentra por el ISBN.</li>
  <li>La <b>serie</b> y el <b>volumen</b> vienen solo de los datos del archivo (de EPUB o de FB2) o del número en el nombre; Open Library casi nunca los tiene.</li>
  <li>Los cómics (CBZ, CBR) y las revistas no los trata esta regla.</li>
  <li>Los datos solo se <b>graban dentro de EPUB</b>. MOBI, AZW3, PDF y FB2 quedan como están (el <code>metadata.opf</code> al lado sirve para ellos). Un EPUB dañado no se cambia y aparece en la lista de errores. Un EPUB con DRM también se salta, porque el lector podría rechazar el libro cambiado.</li>
  <li><b>Conversión de PDF</b>: el texto se rehace por la posición de las letras, así que columnas, tablas, fórmulas, pies de imagen y textos alrededor de imágenes pueden salir en orden equivocado o mezclados. Las tablas se vuelven líneas de texto. Una nota al pie solo se reconoce cuando la llamada está elevada en el texto y la nota queda al pie de la misma página; las notas al final del libro quedan como texto común. Una palabra con guion de verdad partida al final de la línea (<code>franco-</code> / <code>alemán</code>) pierde el guion cuando el libro no tiene esa palabra entera en otro lugar. El texto vertical o de derecha a izquierda no se trata. No hay reconocimiento de texto (OCR): un PDF escaneado se vuelve páginas fijas, que no se ajustan a la pantalla.</li>
  <li><b>A AZW3</b>: el archivo sigue el formato KF8 y se comprueba leyéndolo de vuelta; se ha probado en un Kindle Paperwhite (libros de texto y cómics), pero no en todos los modelos de Kindle. Los Kindle nuevos también aceptan EPUB por el envío de Amazon.</li>
  <li><b>Desde libros de Kindle</b>: las fuentes incrustadas en AZW3 quedan fuera. Los libros con la compresión de diccionario (HUFF/CDIC) se leen, pero ese camino se ha probado poco.</li>
  <li><b>A FB2</b>: el formato no guarda estilos, así que colores, alineaciones y tamaños se pierden; quedan cursiva, negrita, títulos, notas, poemas, citas, tablas simples e imágenes (menos SVG).</li>
  <li><b>Desde DOCX y ODT</b>: los cuadros de texto van después del párrafo; los comentarios y el texto borrado con control de cambios quedan fuera; las ecuaciones y los dibujos vectoriales (WMF, EMF) no aparecen.</li>
  <li><b>Desde TXT</b>: los capítulos se reconocen por los nombres comunes (<code>Capítulo 1</code>, <code>Parte I</code>, <code>Prólogo</code>…), y la cursiva solo cuando está marcada como <code>_así_</code>.</li>
  <li><b>A PDF</b>: solo en Linux, por ahora. La división de palabras depende de los diccionarios del sistema; sin ellos, el texto justificado puede tener espacios anchos. Las páginas son A5 (o del tamaño de la pantalla del lector), sin número de página. El tamaño de la pantalla en milímetros se calcula por la resolución y la densidad habitual del modelo; en pantallas de 10,3″ que comparten la resolución con las de 7,8″, la letra sale un poco más grande. Tarda unos segundos por libro.</li>
  <li><b>A TXT</b>: solo queda el texto, en UTF-8: los títulos y los párrafos (separados por una línea vacía), las listas (con <code>•</code> o el número), las citas con sangría y los cortes de escena (<code>* * *</code>). Se pierden imágenes, portada, negrita, cursiva, subrayado y colores; las tablas pasan a líneas con <code>|</code> entre las celdas; la dirección de un enlace web queda entre paréntesis después de sus palabras; las notas al pie pasan a <code>[1]</code>, <code>[2]</code>… en el texto y van al final del archivo.</li>
  <li><b>A DOCX</b>: van los títulos (con los estilos de título de Word, que arman el panel de navegación y el índice), párrafos, negrita, cursiva, subrayado, listas numeradas y con viñetas, citas, tablas, imágenes (ajustadas a la página), enlaces, notas al pie de verdad, la portada y los datos del libro. El documento sale en <b>A4</b>, con letra Times New Roman 12 y tamaños estándar: las fuentes, tamaños de letra, márgenes, colores y espaciados del libro de origen no van, para que los ajuste en Word. Cada capítulo (un título de nivel 1) empieza en una página nueva. Los libros de diseño complejo (páginas fijas, cómics, columnas) salen con menos fidelidad, y las imágenes SVG quedan fuera. Se comprobó abriendo los archivos en LibreOffice y leyéndolos de vuelta, pero no en todas las versiones de Word.</li>
  <li><b>A ODT</b>: lo mismo que en DOCX, en el formato de LibreOffice (y de casi todo editor de texto): títulos de verdad (panel de navegación e índice), párrafos, negrita, cursiva, subrayado, listas, citas, tablas, imágenes ajustadas a la página, enlaces, notas al pie, la portada y los datos del libro. Sale en <b>A4</b>, con letra estándar: fuentes, tamaños, márgenes y colores del libro de origen no van. Se comprobó abriendo los archivos en LibreOffice y leyéndolos de vuelta.</li>
  <li><b>A Markdown</b>: texto plano en UTF-8 con títulos (<code>#</code>), negrita, cursiva, listas, citas, tablas, enlaces y notas al pie (<code>[^1]</code>). Las imágenes (y la portada, que es la primera) van a una carpeta al lado, <code>Nombre.assets</code>, y el texto apunta a ellas; deshacer se lleva la carpeta. Colores, fuentes, tamaños, alineación y la portada como página se pierden; subrayado, superíndice y subíndice salen como etiquetas HTML, que la mayoría de los lectores de Markdown aceptan.</li>
  <li><b>A KEPUB</b>: es el EPUB que prefiere el lector de Kobo (archivo <code>.kepub.epub</code>). El texto se divide en frases marcadas para que el lector cuente el tiempo de lectura, muestre el progreso del capítulo y marque palabras; el texto no cambia. En otros lectores se abre como un EPUB común. Las páginas fijas (cómics, libros escaneados) no tienen texto y quedan como están. El original (<code>Nombre.epub</code>) queda al lado o va a la Papelera. Se probó abriendo el archivo de vuelta como EPUB; la lectura en una Kobo de verdad no se probó.</li>
  <li><b>DOC</b> (el formato antiguo de Word) no se ofrece: es un formato binario cerrado, difícil de escribir sin corromper el archivo, y Word abre DOCX. Para tener un DOC, abra el DOCX y guárdelo como DOC.</li>
  <li>DjVu y KFX no se convierten.</li>
</ul>
<p class="tip">A Open Library y a Google Books solo se envían el título, el autor y el ISBN buscados, y a BrasilAPI solo el ISBN, nunca el nombre completo del archivo, las carpetas ni el contenido del libro.</p>`,
  },
  {
    id: "r-comic",
    title: "Cómic",
    sub: true,
    html: `
<p>Da a cada cómic un nombre con la serie y el número. Funciona de dos formas: <b>sin internet</b>, con lo que dice el propio archivo, y, si quiere, <b>buscando la serie en un catálogo</b> para completar el nombre, el año, la editorial y el título de cada número.</p>
${ex("Nombre_de_la_Serie_012_(2019)_(Digital)_(grupo).cbz", "Nombre de la Serie #012 (2019).cbz")}
<div class="notice">
<p><b>Antes de usarla: el nombre de los archivos importa</b></p>
<p>Sin internet, esta regla solo sabe lo que cada archivo dice de sí mismo: su <code>ComicInfo.xml</code>, cuando existe, y su nombre. Entiende las formas habituales de escribir la serie, el volumen y el número, pero no adivina lo que el nombre no dice. Una abreviatura (<code>NmSr 12</code>) o una historia numerada sin el nombre de la serie (<code>07 - Nombre de la Historia</code>) no pueden convertirse en <code>Nombre de la Serie #007</code>.</p>
<p>Para un buen resultado, cada archivo necesita al menos:</p>
<ul>
  <li>el <b>nombre de la serie</b> completo, escrito siempre igual;</li>
  <li>el <b>número</b> (<code>#12</code>, <code>012</code>) y, si la serie tuvo más de una etapa, el <b>volumen</b> (<code>Vol. 2</code>);</li>
  <li>el título o el año, si quiere conservarlos, después de " - " o entre paréntesis.</li>
</ul>
<p>Nombres así funcionan bien: <code>Nombre de la Serie #012</code>, <code>Nombre de la Serie Vol. 2 #005</code>, <code>Nombre de la Serie - Nombre del Álbum (1990)</code>.</p>
<p>Si sus archivos están lejos de eso, ponga encima de esta regla, en la lista, las reglas que arreglan el nombre: <b>Reemplazar texto</b> para cambiar abreviaturas por el nombre completo, <b>Reorganizar partes</b> o <b>Expresión regular</b> para cambiar el orden, <b>Quitar fragmento</b> para quitar restos. La regla <b>Cómic</b> y la búsqueda leen el nombre tal como sale de esas reglas, y la columna <b>Nuevo nombre</b> muestra el resultado antes de renombrar.</p>
<p>Dos atajos: para una carpeta con una sola serie, la opción <b>La serie es el nombre de la carpeta</b> no necesita otras reglas; y, buscando en un catálogo, el campo <b>Serie a buscar</b> encuentra la serie correcta aunque el nombre esté abreviado.</p>
</div>
<h4>Sin internet</h4>
<ul>
  <li>En <b>CBZ, CBR, CB7 y CBT</b>, el programa lee el <code>ComicInfo.xml</code> de dentro del archivo, cuando existe: serie, número, volumen, título, año, editorial, guion y dibujo. Es el dato más fiable, con una excepción: si la serie del <code>ComicInfo.xml</code> es otra que la del nombre del archivo (el original en inglés de una edición traducida, por ejemplo), valen la serie y el título del nombre, que es como usted llamó al archivo.</li>
  <li>Sin él (y siempre en <b>PDF, EPUB y libros de Kindle</b>), usa el nombre del archivo. Entiende el número (<code>Serie 012</code>, <code>#12</code>, <code>nº 12</code>, <code>Número 12</code>, <code>#12.1</code>), el volumen o tomo (<code>v02</code>, <code>Vol. 3</code>, <code>Vol. III</code>, <code>(Vol.03)</code>, <code>Tomo 5</code>, <code>T05</code>, <code>Libro 3</code>), el capítulo de manga (<code>Cap. 21</code>, <code>Ch. 21</code>, <code>c045</code>), el año entre paréntesis y el total (<code>(de 6)</code>, <code>#2 de 6</code>). Lo que hay entre el volumen y el número es de la serie (<code>Serie Vol. 2 Anual #01</code> es el anual, no el número 1). Un número seguido de una palabra es parte del nombre (<code>Nombre con 714 Palabras</code>, <code>10 Años</code>), y un número al principio seguido de un guion es el del número (<code>19 - Nombre de la Historia</code>). Las marcas como <code>(Digital)</code>, <code>(c2c)</code> y los nombres de grupos entre corchetes o paréntesis se ignoran.</li>
  <li>Un archivo solo con el número (<code>012.cbz</code>) toma la serie de su carpeta; una carpeta <code>Nombre de la Serie (2012)</code> también da el año de la serie, y una carpeta <code>Vol. 3</code>, el volumen.</li>
  <li>Un nombre sin espacios, con las palabras pegadas (<code>CapitanAuroraEspecial012.cbz</code>), se separa donde una mayúscula sigue a una minúscula y donde un número sigue a una palabra: <code>Capitan Aurora Especial 012</code>. Nombres como <code>McLane</code> y una minúscula al inicio (<code>iHeroe</code>) quedan juntos. Limitación: siglas pegadas (<code>XMenAnual</code>) pueden separarse en el lugar equivocado; corríjalo en la ventana de elección o con <b>Editar los datos</b>.</li>
  <li>En un nombre que empieza por su número (<code>19 - Nombre de la Historia</code>), el número es el del principio: los números dentro del título no cuentan.</li>
  <li><b>La serie es el nombre de la carpeta</b>: para una carpeta de una sola serie, con archivos que traen el número y el título de la historia (<code>Nombre de la Serie (Completo)/01 - Nombre de la Historia</code>). Cada archivo queda con la serie de la carpeta (sin el año y lo que está entre paréntesis), y lo que traía su nombre pasa a ser el título: <code>Nombre de la Serie #001 - Nombre de la Historia</code>. Si el nombre solo repite la serie, o una parte de ella (<code>SERIE v01</code> en una carpeta con el nombre original y el traducido), no hay título. Viene desactivada, porque en una carpeta que no es de una serie (<code>Descargas</code>) su nombre pasaría a ser la serie de todos.</li>
  <li>Un número único o recopilatorio sin numeración queda con la serie y el año (<code>Nombre del Álbum (2024)</code>), sin las marcas del nombre original.</li>
  <li>Algunos programas guardan las letras acentuadas como su código entre guiones bajos (<code>M_244_nica</code> por <i>Mônica</i>); el programa las restituye.</li>
  <li>Los archivos en los que no se encuentra ni la serie quedan como están.</li>
</ul>
<h4>Buscando en un catálogo</h4>
<p>En <b>Dónde buscar</b>, elija el catálogo:</p>
<ul>
  <li><b>Grand Comics Database</b> (comics.org): hecho por voluntarios, con ediciones de muchos países. Da el nombre de la serie como se publicó, el año, la editorial y la numeración. Funciona mejor con una <b>cuenta gratuita</b> de comics.org, puesta en <b>Opciones → Grand Comics Database</b>. Sin cuenta, el GCD acepta solo unas 30 consultas por hora, y puede dejar de aceptarlas; la primera búsqueda sin cuenta lo avisa.</li>
  <li><b>Metron</b> (metron.cloud): hecho por voluntarios, fuerte en cómics estadounidenses, con cada número y su código de barras. Pide el <b>token</b> de una cuenta gratuita de Metron, pegado en <b>Opciones → Metron</b>. Solo en él se puede encontrar el número por el <b>código de barras</b> (vea abajo).</li>
  <li><b>Comic Vine</b> (comicvine.gamespot.com): fuerte en cómics estadounidenses, con el título de cada número. Pide una clave gratuita, pegada en <b>Opciones</b>.</li>
  <li><b>MangaDex</b> (mangadex.org): manga, sin cuenta ni clave. Da el nombre y el año de la serie (en su idioma, cuando lo hay, o en inglés) y el autor; el volumen y el capítulo quedan los del archivo.</li>
  <li><b>AniList</b> (anilist.co): manga, sin cuenta ni clave. Da el nombre, el año, el autor y el número de tomos de la serie; el volumen y el capítulo quedan los del archivo.</li>
  <li><b>MangaUpdates</b> (mangaupdates.com): manga, sin cuenta ni clave. Da el nombre, el año, el autor, la editorial original y el número de tomos de la serie; el volumen y el capítulo quedan los del archivo. Los datos vienen de MangaUpdates.</li>
</ul>
<p>En AniList y MangaUpdates, cuando el nombre del archivo es uno de los nombres de la serie (una traducción, por ejemplo), la serie queda con ese nombre; si no, con el nombre en inglés (AniList) o el principal, a menudo en japonés romanizado.</p>
<ol>
  <li>Haga clic en <b>Buscar la serie</b>. Los archivos se agrupan por serie (o use <b>Serie a buscar</b> para todos a la vez). Cuando solo una serie tiene ese nombre y el año de los archivos (o es la única encontrada) y números suficientes para los de ellos, se elige sola; sin el año el nombre no basta (una traducción de una serie nueva puede llevar el nombre de una antigua), y usted elige; si no, usted elige entre las publicaciones, que muestran país, idioma, año de inicio y cantidad de números. Si el nombre completo no encuentra nada (<i>Serie: Historia</i>), la búsqueda prueba solo la serie.</li>
  <li>En la ventana de elección puede buscar de nuevo con otro nombre y acotar la lista con el <b>Año</b> en que empezó la serie y la <b>Editorial</b> (basta parte del nombre; los catálogos de manga no se buscan por editorial). Las series con menos números que los de los archivos van al final. El GCD compara el nombre letra por letra: mayúsculas y acentos no cuentan, pero la puntuación sí, por eso el programa busca el nombre tal como se escribió y también sin la puntuación (<i>Serie: Nombre</i> encuentra también <i>Serie Nombre</i>). Con el año, el GCD se consulta por la palabra más larga del nombre, y la puntuación deja de estorbar: <i>Serie Nombre</i> encuentra también <i>Serie: Nombre</i>. En la editorial vale el nombre corto que usa el catálogo (<i>Titan</i> se encuentra con <i>Titan Comics</i>), y se pueden poner varias, separadas por <code>;</code>. En el GCD, la editorial cuesta una consulta más por cada editorial distinta encontrada (hasta 12, las más frecuentes primero): añada el año para que sean pocas, sobre todo sin cuenta.</li>
  <li><b>Editoriales a ignorar</b> (en la regla): las series de estas editoriales nunca entran en las búsquedas, ni en la automática ni en la ventana de elección; solo por enlace pegado. Útil cuando una editorial con series del mismo nombre siempre aparece en lugar de la correcta. Separe con <code>;</code>; basta parte del nombre, como en el campo Editorial. Limitación: MangaDex y AniList no dicen la editorial, así que no se quita nada de ellos.</li>
  <li>Cada archivo se empareja con su número por la numeración (o por el volumen, en un manga numerado por volúmenes; un número único, con el único número de la serie). Los que no coinciden quedan con el nombre de la serie y su propio número, en la misma carpeta que los demás, y abren la revisión, con la lista de números de la serie, para elegir el número exacto. <b>Ninguno de estos</b> devuelve el nombre que dice el archivo.</li>
  <li>La revisión muestra la <b>portada del archivo</b> (su primera página; en un PDF, la primera página dibujada) y la compara con la portada de cada número: los de portada igual suben al principio con la marca <b>misma portada</b>, que vale también para el mismo arte en otro idioma. Con hasta 60 números con portada, la comparación se hace sola; con más, pulse <b>Comparar portadas</b> (los 300 primeros; cada portada se descarga una vez por sesión). Una portada variante, o una página de apertura antes de la portada, no coinciden.</li>
  <li>En <b>Elegir la serie</b>, la portada del archivo aparece en la esquina y se compara con la del mismo número (o volumen) en cada una de las 9 primeras series: las que coinciden suben con la marca <b>misma portada</b>, cuando todas se han comparado. Así se distingue la publicación correcta de otra con el mismo nombre. Funciona con Metron, Comic Vine y MangaDex (una o dos consultas más por serie; las series de más de 200 números quedan fuera); con AniList y MangaUpdates, que solo tienen la portada de la serie, solo para el volumen 1. <b>Grand Comics Database no entrega sus portadas a los programas</b> (ni en la lista de series ni en los números): con él no hay comparación de portadas. Haga clic en una portada (la del archivo, la de una serie o la de un número) para verla grande, junto a la del archivo; Esc o un clic la cierran. Las portadas aparecen poco a poco: cada serie pide al catálogo su lista de números y después descarga la portada, así que el tiempo depende de lo rápido que responde el sitio y del intervalo que exige entre consultas (el programa espera 3 segundos entre las de Metron, cerca de 1 segundo en Comic Vine y medio segundo en MangaDex). Con Metron, comparar las 9 series puede llevar medio minuto; mientras tanto, ya se puede elegir.</li>
</ol>
<ul>
  <li><b>Plantilla lista</b>: <b>Predeterminada de Renome</b> (que sirve también para Komga, que toma cada carpeta como una serie) o <b>Kavita</b> (sin el título después de " - ", que Kavita no lee). Las dos rellenan la plantilla y las carpetas y activan las carpetas de serie, porque los dos servidores quieren cada serie en su carpeta. Después se pueden cambiar libremente.</li>
  <li><b>Plantilla</b>: <code>{serie}</code>, <code>{año de la serie}</code>, <code>{número}</code> (tres dígitos: <code>012</code>), <code>{volumen}</code> (dos), <code>{capítulo}</code> (tres), <code>{título}</code> (del número), <code>{año}</code> (del número), <code>{total}</code>, <code>{editorial}</code>, <code>{guion}</code>, <code>{dibujo}</code> e <code>{id}</code> (del catálogo). La predeterminada es <code>{serie} v{volumen} #{número} c{capítulo} - {título} ({año})</code>: lo que falta se va junto con la marca pegada a ello (<code>v</code>, <code>#</code>, <code>c</code>), terminada en punto (<code>Vol. </code>) o el guion anterior. Así, un número estadounidense queda <code>Serie #012 (2019)</code>, un volumen de manga, <code>Serie v03</code>, y un tomo recopilatorio con título, <code>Serie v01 - Título (2018)</code>.</li>
  <li><b>Más variables</b>, del <code>ComicInfo.xml</code>: <code>{arco}</code>, <code>{sello}</code>, <code>{formato}</code>, <code>{género}</code>, <code>{entintador}</code>, <code>{colorista}</code>, <code>{rotulista}</code>, <code>{portadista}</code>, <code>{editor}</code>, <code>{traductor}</code>, <code>{páginas}</code>, <code>{edad}</code>, <code>{idioma}</code>, <code>{serie alternativa}</code>, <code>{número alternativo}</code>, <code>{gtin}</code>, y la fecha de portada (la del catálogo, cuando el número se encuentra allí). Fechas: <code>{fecha}</code> (<code>2010-05-03</code>), <code>{mes}</code> (<code>05</code>), <code>{día}</code> y el nombre del mes en el idioma de la variable: <code>{nombre del mes}</code> da <code>mayo</code>, <code>{month name}</code> da <code>May</code> y <code>{nome do mês}</code> da <code>maio</code>. <code>{scan}</code> es quien lo digitalizó: el del <code>ComicInfo.xml</code>, si no, la última nota entre paréntesis del nombre que no es año ni palabra conocida (<code>(Grupo)</code>), o lo que sigue a <code>--</code>. Lo que sigue a <code>--</code> o <code>__</code> nunca entra en la serie, y <code>c2c</code> y <code>FCBD</code> se ignoran.</li>
  <li><b>Otros formatos de datos</b>: sin <code>ComicInfo.xml</code>, se lee el <code>MetronInfo.xml</code> de dentro del archivo (serie, número, volumen, historias, fecha de portada, editorial y sello, creadores por función, arco, páginas, clasificación, idioma, GTIN y el ID de Comic Vine); sin ninguno de los dos, los datos que algunos programas guardan en el comentario del zip (ComicBookInfo).</li>
  <li><b>Partes opcionales</b>: una parte entre <code>&lt; &gt;</code> solo aparece cuando todas las variables dentro de ella tienen valor (los signos <code>&lt; &gt;</code> no van al nombre). <code>{serie} #{número}&lt; - {guion}&gt;</code> solo pone el guionista cuando se conoce. También vale en la plantilla de carpetas.</li>
  <li><b>Alternativa</b>: <code>{a|b}</code> pone la primera de esas variables que tenga valor. <code>{título|año}</code> da el título, o el año cuando no hay título. Puede tener más de dos (<code>{a|b|c}</code>) y funciona dentro de una parte opcional.</li>
  <li><b>Cifras</b>: <code>{variable:N}</code> escribe los números con N cifras. <code>{a:3}</code> da <code>005</code> en vez de <code>05</code>, y <code>{a:1}</code> da <code>5</code>, sin ceros delante. Los decimales (<code>12.1</code>) y el disco antes de la pista (<code>1-05</code>) quedan como están; el texto sin número no cambia.</li>
  <li><b>Organizar en carpetas de serie</b>: cada cómic va a <code>{serie} ({año de la serie})</code> (la plantilla de las carpetas se puede cambiar; cada <code>/</code> es un nivel). Un cómic que ya está en una carpeta con el nombre de su serie se queda donde está, aunque la carpeta tenga otro formato (<code>Nombre de la Serie Vol. 2 (1988-1998)</code>, <code>Nombre de la Serie/Vol. 1</code>, <code>Nombre de la Serie</code> para un especial <code>Nombre de la Serie - Especial</code>, o una grafía un poco distinta). Una carpeta en la que todos los cómics son de una sola serie cuenta como la carpeta de la serie, tenga el nombre que tenga (<code>Mis cómics</code>): la carpeta nueva queda junto a ella, no dentro, y lo que quede en ella sigue la regla de las carpetas con sobrantes (vea Vista previa y conflictos). Los cómics de la lista se organizan juntos, como una biblioteca:<ul><li>cada serie queda con una sola grafía, la más común en la lista (mayúsculas, acentos y una letra cambiada en una palabra, como en <code>Apocalipse</code> y <code>Apocalypse</code>, cuentan como la misma serie), en el nombre de la carpeta y en el de los archivos;</li><li>un especial o número único va a la carpeta de la serie con cuyo nombre empieza el suyo (<code>Nombre de la Serie - Especial</code> en <code>Nombre de la Serie</code>; si hay varias, la de nombre más largo);</li><li>los números únicos con la misma parte antes del " - " (<code>Nombre de la Serie - Álbum Uno</code>, <code>Nombre de la Serie - Álbum Dos</code>) van juntos a una carpeta con esa parte;</li><li>los demás van cada uno a la carpeta de su serie, aunque sea un solo archivo.</li></ul>Deshacer lo devuelve todo a su sitio.</li>
</ul>
<h4>Código de barras (Metron)</h4>
<p>Con <b>Metron</b>, un cómic que tiene el código de barras grabado en el <code>ComicInfo.xml</code> (el campo GTIN) o en el <code>MetronInfo.xml</code> se encuentra directamente por él, con el número exacto, sin pasar por la elección de la serie. Con <b>Leer el código de barras impreso en las páginas</b>, el programa también busca el código en la imagen de la primera y las dos últimas páginas (la portada y la contraportada) de los cómics que no lo tienen grabado: el UPC de los estadounidenses, con los 5 dígitos de más que dicen el número y la portada, o el ISBN de un tomo recopilatorio. Un código leído así también va al <code>ComicInfo.xml</code> cuando se graban los datos. Los que no se encuentran por el código siguen la búsqueda por el nombre.</p>
<h4>Grabar los datos en el archivo</h4>
<p>Con <b>Grabar los datos en el archivo (ComicInfo.xml)</b>, después de renombrar, cada CBZ emparejado con un número del catálogo recibe dentro un <code>ComicInfo.xml</code> con serie, número, título, total de números, volumen, fecha de portada, guion, dibujo, editorial, la página del número en el catálogo y lo demás que el archivo ya decía (arco, sello, colorista…). Es el archivo que leen Komga, Kavita y los lectores de cómics. Si el CBZ ya tenía uno, solo se cambian los campos que cambian: la sinopsis, la lista de páginas y el resto se quedan. Las páginas se copian tal como están, sin perder calidad. Los cómics que ya tienen el nombre correcto también reciben los datos (cuentan en el botón <b>Renombrar</b>), y los que ya tienen los mismos se saltan. Los encontrados en MangaDex, AniList y MangaUpdates quedan marcados como manga.</p>
<p>La grabación se hace en una copia, que ocupa el lugar del archivo solo al final; si el programa se cierra a mitad, lo ya grabado va al <b>Historial</b>. Deshacer devuelve el <code>ComicInfo.xml</code> antiguo, o quita el que se puso. Como el contenido cambia, un torrent ya no reconoce esos archivos.</p>
<h4>Editar los datos a mano</h4>
<p>Para lo que ningún catálogo encuentra (ediciones nacionales, fanzines, escaneos raros), seleccione los cómics en la lista y haga clic en <b>Editar los datos</b>, en la regla. En la ventana, escriba serie, año de la serie, volumen, número, título, año, editorial, guion y dibujo. Lo que escriba vale en lugar de lo que dicen el archivo y el catálogo: el nombre nuevo se hace con eso y, con <b>Grabar los datos</b>, va al <code>ComicInfo.xml</code> (sin dirección de catálogo). Con varios seleccionados, solo los campos que cambie valen para todos (útil para corregir la serie o la editorial de una vez); un campo con valores distintos aparece vacío y queda como lo tiene cada uno. Limitaciones: los datos escritos valen mientras el programa esté abierto y los archivos en la lista (como las búsquedas); <b>Limpiar</b> los olvida y Ctrl+Z no los deshace; otros campos (arco, colorista, sinopsis) no se editan aquí.</p>
<h4>Borrar el ComicInfo.xml</h4>
<p>Con <b>Borrar el ComicInfo.xml de los CBZ</b> (y <b>Grabar los datos</b> desactivada), cada CBZ de la regla que tenga un <code>ComicInfo.xml</code> queda sin él después de renombrar. Sirve para limpiar datos erróneos grabados por otro programa. El nombre nuevo se hace antes, todavía con lo que decía. Con <b>Grabar los datos</b> activada, la opción pasa a ser <b>Grabar desde cero</b>: el <code>ComicInfo.xml</code> de los cómics encontrados en el catálogo queda solo con lo que dice el catálogo (la lista de páginas se queda); los no encontrados quedan como están, porque lo que dicen es lo que les da el nombre. Deshacer devuelve el antiguo. Limitaciones: solo sale el <code>ComicInfo.xml</code>; el <code>MetronInfo.xml</code> y los datos en el comentario del zip (ComicBookLover) se quedan; un cómic convertido a CBZ no pasa por esta limpieza.</p>
<h4>Convertir a CBZ</h4>
<p>En <b>Convertir a</b>, <b>CBZ sin pérdida</b> convierte CBR, CB7, CBT, PDF, EPUB, MOBI/AZW3 y carpetas de imágenes: cada cómic en RAR, 7z o TAR pasa a ser un CBZ, el formato que todo lector abre. La extensión cambia ya en la vista previa (<code>Nombre.cbr</code> → <code>Nombre.cbz</code>), y los <code>.cbz</code> que en realidad son RAR o 7z también se convierten, aunque no cambien de nombre (cuentan en el botón <b>Renombrar</b>). Las páginas se copian tal cual, en el mismo orden y sin perder calidad. Un <b>PDF</b> se convierte página por página, siempre de la manera que más conserva. Cuando la página es una sola imagen, como en un cómic escaneado, la imagen sale tal cual: JPEG sigue siendo JPEG; las demás pasan a PNG, sin pérdida. Eso vale también para imágenes en JPEG 2000, JBIG2 y fax, que se decodifican sin pérdida y se graban en PNG. Las imágenes en CMYK (de imprenta) pasan a RGB, con los colores aproximados. Lo que se dibuja debajo de la imagen, como el fondo y el marco de una página web impresa en PDF, queda fuera, siempre que la imagen cubra casi toda la página. Una página que el PDF muestra girada o reflejada sale derecha: un JPEG se gira sin pérdida cuando sus medidas lo permiten (casi siempre); si no, pasa a PNG, más grande, pero también sin pérdida, y una página vacía pasa a ser una página blanca del tamaño de las demás. Solo cuando nada de eso sirve (texto y dibujo de verdad, páginas en capas, varias imágenes en una página, sellos y comentarios encima) la página se <b>dibuja</b> como la muestra un lector, a la resolución de su imagen más nítida (o, si no tiene imágenes, al <b>Tamaño de las páginas dibujadas</b>: 1600, 2400 o 3200 píxeles en el lado mayor), y se graba en PNG o, cuando sale mucho menor, en JPEG. Se dibujan varias páginas a la vez, una por núcleo del procesador. En la vista previa, un PDF que tendrá páginas dibujadas recibe la etiqueta <b>N pág. dibujada(s)</b>, y el aviso del final dice cuántas fueron. En <b>Páginas de PDF que no son solo una imagen</b>, <b>No dibujar</b> deja esos PDF como están: solo se convierten los que se pueden convertir sin dibujar nada. </p>
<p>Un <b>EPUB</b> o un libro de <b>Kindle</b> (MOBI, AZW3) se convierte cuando toda página suya es una imagen, como en los cómics vendidos en esos formatos: las imágenes salen tal cual, en orden de lectura, con la portada primero. Un libro con texto (una página con más que un número, o sin imagen) no es un cómic y queda como está, porque el texto se perdería; un EPUB o libro de Kindle con DRM tampoco. Una <b>carpeta solo de imágenes</b>, añadida con <b>Carpetas (renombrar las propias carpetas)</b>, recibe el nombre del cómic y se vuelve un CBZ con sus imágenes (y las de sus subcarpetas, como capítulos), en el orden de los números; un <code>ComicInfo.xml</code> que esté en ella va junto. Una carpeta con cualquier otro tipo de archivo (vídeo, documento) queda como está.</p>
<p>Con <b>Grabar los datos en el archivo</b> activada, el título y el autor del propio PDF, EPUB o libro de Kindle van al <code>ComicInfo.xml</code> cuando el catálogo no los da. Con <b>Grabar los datos en el archivo</b> también activada, el <code>ComicInfo.xml</code> va ya en el CBZ nuevo; sin ella, lo que traía el original va igual.</p>
<p>El CBZ se escribe en una copia al lado y solo ocupa el lugar del original cuando está completo y comprobado. En <b>El archivo original</b> usted elige qué pasa con él. <b>Mantener al lado</b> deja el original en la misma carpeta, con el nombre nuevo y su propia extensión (<code>Nombre.cbr</code>; una carpeta queda con el nombre nuevo, sin extensión); deshacer lo devuelve y borra el CBZ. <b>Eliminar</b> manda el original a la Papelera del sistema, de donde se puede recuperar; deshacer solo devuelve el nombre antiguo al CBZ, que sigue siendo CBZ.</p>
<p><b>Convertir a</b> es una sola elección: <b>No convertir</b>, <b>CBZ sin pérdida</b>, <b>CBZ reducido</b> o <b>Libro digital</b>. La conversión sin pérdida solo cambia el archivo y no toca las imágenes; para ajustarlas a un dispositivo (contraste, recorte, páginas dobles…), elija <b>Libro digital</b> y, en <b>Formato del libro digital</b>, <b>CBZ</b>. Una regla que pide las dos a la vez (la línea de comandos lo acepta) hace solo el libro digital.</p>
<p><b>Renombrar las páginas en secuencia</b> (con <b>CBZ sin pérdida</b>): dentro de un CBZ las imágenes suelen tener nombres sin sentido (direcciones de sitios, <code>p-10.jpg</code>), y muchos programas muestran esos nombres como índice. Con la opción, las páginas pasan a llamarse <code>001.jpg</code>, <code>002.jpg</code>… (<code>0001</code> en volúmenes de mil páginas o más), en el orden en que el lector las muestra (el orden natural de los nombres: <code>p2</code> antes de <code>p10</code>). Las carpetas dentro del CBZ se aplanan en una sola secuencia. Solo cambian los nombres: las imágenes quedan byte a byte como estaban, en cualquier formato (JPEG, PNG, WebP). Los archivos que no son página (<code>Thumbs.db</code>, <code>.DS_Store</code>, <code>__MACOSX</code>) salen; el <code>ComicInfo.xml</code> queda y su lista de páginas se <b>rehace</b> (número, tamaño en bytes y en píxeles, portada en la primera); las marcas de la lista antigua (portada, página doble, marcador) siguen a sus páginas. Un CBZ ya así, con la lista correcta, no se escribe de nuevo. <b>Deshacer</b> devuelve el archivo antiguo.</p>
<p><b>CBZ reducido</b>: hace un CBZ de páginas en secuencia (como arriba) con las imágenes mayores que el límite reducidas: <b>Tamaño máximo de la página</b> es el lado mayor, en píxeles (1200 para móvil, 1600, 2048 para tableta, u otro valor). Las páginas menores quedan intactas, byte a byte, y nada se agranda. Una imagen reducida sigue en el formato que tenía (JPEG, con la <b>calidad</b> elegida, 85 por defecto; un PNG sigue siendo PNG sin pérdida); un GIF pasa a PNG y otros formatos pasan a JPEG. Reescribir un JPEG pierde un poco de nitidez. Con <b>Formato de las páginas</b> en <b>WebP</b> o <b>AVIF</b>, todas las páginas se rehacen en ese formato (la calidad vale para ellas) y el archivo queda mucho más pequeño; pero no todo lector abre WebP y AVIF (muchos aparatos y programas de cómics antiguos no los abren), y el AVIF tarda en generarse: compruebe su lector con un archivo antes de convertir la colección. También vale para el CBZ de <b>Libro digital</b> con formato <b>CBZ</b>. El CBZ reducido (y la renumeración) se hace aun en cómics que la regla no renombra; uno que ya está como se pidió queda como está. Una página que Renome no puede leer (un AVIF, por ejemplo) no se pierde cuando solo se renumera. Deshacer devuelve el archivo antiguo.</p>
<h4>Libro digital para lectores, tabletas y móviles</h4>
<p>En <b>Convertir a</b>, elija <b>Libro digital</b> y, en <b>Formato del libro digital</b>, el formato; después de renombrar, cada cómic (CBZ, CBR, CB7, CBT o PDF de imágenes) pasa a ser un libro de <b>páginas fijas</b>, una página por imagen. En <b>Para el lector</b>, elija su aparato, para que las páginas salgan del tamaño de su pantalla: los más usados van arriba, y después 127 modelos de Boox, Kindle, Kobo, Nook, PocketBook, reMarkable, Supernote, tolino y Xteink, además de iPad, tableta Android y móvil, agrupados por marca y línea, del más nuevo al más antiguo, cada uno con el tamaño de la pantalla y si es en color. Los formatos que el aparato no abre de fábrica quedan marcados en el menú, con un aviso de cuál usar (el Kindle, por ejemplo, solo abre AZW3 y PDF); se pueden seguir eligiendo. Si usa en él otro programa de lectura, como KOReader en un Kindle o Kobo desbloqueado, o una aplicación, active <b>Uso otro programa de lectura en él</b> y el aviso desaparece. Los formatos:</p>
<ul>
  <li><b>AZW3</b>, para Kindle (cópielo por cable a la carpeta <code>documents</code>).</li>
  <li><b>EPUB</b>, para aplicaciones de lectura y tabletas; <b>KEPUB</b> es el mismo libro con el nombre que usa el lector propio de Kobo (<code>Nombre.kepub.epub</code>), más rápido en él.</li>
  <li><b>CBZ ajustado</b>: un CBZ con las páginas ya recortadas, divididas y al tamaño de la pantalla, para KOReader y Kindles antiguos. Un CBZ que pasa a CBZ se rehace en su lugar, y el antiguo se guarda en el historial.</li>
  <li><b>PDF</b>, para reMarkable y para el Kindle Scribe (que muestra mejor PDF que AZW3). Un PDF de imágenes que pasa a PDF también se rehace en su lugar.</li>
</ul>
<p>El libro lleva los datos del número encontrado o escrito en el editor de datos (serie, número, título, guionista, editorial, año), o los del <code>ComicInfo.xml</code>, y un manga (de una fuente de manga, o con <code>Manga</code> igual a <code>YesAndRightToLeft</code>) se abre de derecha a izquierda. El original se queda al lado, con su extensión, o va a la Papelera, y deshacer lo devuelve.</p>
<ul>
  <li><b>Tamaño</b>: las páginas se reducen para caber en la pantalla del aparato elegido (o en <b>Otro tamaño</b>, escrito); en lectores de pantalla gris quedan en tonos de gris, lo que hace el archivo más pequeño sin cambiar lo que se ve. <b>Tamaño original</b> no toca el tamaño.</li>
  <li><b>Límites</b>: los fabricantes no siempre dan la resolución exacta; algunas pantallas (Kindle Paperwhite y Colorsoft de 2026, Xteink X3) vienen de mediciones de terceros o del modelo anterior igual. Los tolino anteriores a 2024 no abren CBZ. Los Xteink X3 y X4 de fábrica solo leen EPUB sencillo, en una pantalla pequeña con pocos grises: los cómics pueden verse mal en ellos.</li>
  <li><b>Recortar los márgenes vacíos</b>: quita los bordes blancos o negros, iguales alrededor, que deja el escaneo, con un poco de margen. Con <b>Recortar también el número de página</b>, un número o marca pequeña solo arriba o abajo, separado del dibujo por margen, se va con ellos.</li>
  <li><b>Páginas dobles</b> (más anchas que altas): <b>dividir en dos</b>, en orden de lectura (en un manga, la de la derecha primero); <b>girar entera</b>, para leer con el lector de lado; <b>girar y luego dividir</b> (la entera y las dos mitades); o dejarlas. Una portada ancha, escaneada junto con la contraportada, se queda solo con la parte delantera (la mitad derecha; en un manga, la izquierda).</li>
  <li><b>Mejorar el contraste</b> (activada por defecto): estira los tonos para que el negro grisáceo del escaneo pase a negro y el fondo amarillento a blanco; en pantallas de tinta electrónica, oscurece un poco los tonos medios, que muestran demasiado claros.</li>
  <li><b>Ampliar páginas pequeñas</b>: una página más pequeña que la pantalla se amplía para llenarla.</li>
  <li><b>Usar solo los 16 grises de la pantalla</b> (pantallas grises): la página se reduce a los 16 tonos que muestra la pantalla y se guarda en PNG cuando así ocupa menos que en JPEG, lo que casi siempre pasa en dibujos de línea.</li>
  <li><b>Suavizar tramas</b> (pantallas de tinta en color, como Colorsoft y Kobo Libra Colour): un ligero desenfoque reduce el "arcoíris" que los puntos finos de trama hacen en esas pantallas.</li>
  <li><b>Webtoon</b>: una tira vertical muy larga se corta en páginas de la altura de la pantalla, en los espacios blancos (o negros) entre viñetas.</li>
  <li><b>Unir los números en un volumen</b>: los números de la misma serie (y volumen) en la misma carpeta pasan a ser un solo libro, <code>Serie #1-5</code>, con una entrada en el índice para cada número, en orden de número. Los cómics siguen en la carpeta, renombrados en su propio formato, y deshacer borra el volumen y devuelve los nombres. Un número solo pasa a ser un libro solo.</li>
  <li><b>Tamaño máximo del libro</b>: por encima, el libro se hace en partes (<code>Nombre.azw3</code>, <code>Nombre (2).azw3</code>…), cada una con el título diciendo cuál es (<code>(2/3)</code>); deshacer borra las partes. El envío por correo al Kindle acepta hasta 50 MB, y la app y el sitio, hasta 200 MB.</li>
</ul>
<p>Una página que no necesita ningún cambio (ni recorte, ni división, ni reducción, ni ajuste de tonos) va como estaba, sin perder calidad. Las demás se guardan en JPEG de buena calidad; cuando el escaneo original ya estaba muy comprimido, un poco más, para que el libro no crezca.</p>
<p><b>Limitaciones:</b> las carpetas de imágenes y los cómics que ya son EPUB o MOBI no se convierten (páselos antes a CBZ); el libro está hecho de imágenes (el texto de los globos no se puede buscar ni ampliar como letra); una página doble que no es claramente más ancha que alta no se divide, y una página única muy ancha (un póster) sí; el recorte de márgenes no reconoce bordes con textura o degradado, y el número de página solo se reconoce cuando está separado del dibujo por margen; el ajuste de contraste vale para toda la página (no aclara solo una parte oscura); los webtoons se cortan donde una fila es lisa y blanca o negra, y una tira sin esos espacios se corta por medio de una viñeta; en el Kindle Scribe y en los Kindles en color no se usa PNG (muestran las páginas PNG en blanco), y en ellos el PDF suele funcionar mejor que el AZW3; para unir números, todos deben tener la serie encontrada o escrita, y el volumen usa los datos del primero; un libro hecho en partes se corta entre páginas, sin mirar dónde termina cada número. el AZW3 de páginas fijas se ha probado en un Kindle Paperwhite, pero no en todos los modelos de Kindle; para enviarlo al Kindle, cópielo por cable a la carpeta <code>documents</code> (el correo del Kindle acepta EPUB, pero lo vuelve a convertir).</p>
<h4>Números que faltan</h4>
<p>Con <b>Mostrar los números que faltan</b> (activada por defecto), tras la búsqueda la lista muestra filas atenuadas para los números ya publicados de la serie que ningún archivo de la lista tiene, como <code>#7 · Título</code>, con la fecha de portada. Quedan en el lugar del número, entre sus vecinos, y la barra inferior dice cuántos faltan. Son solo un aviso: no se pueden seleccionar y no cuentan para totales ni renombrado. <b>Haga clic en ese total</b> para guardar los números faltantes en un archivo CSV (serie, número, título y fecha de portada); la ventana se abre en la carpeta de la serie. Solo cuentan las series con algún archivo casado con un número.</p>
<h4>Limitaciones</h4>
<ul>
  <li>Los <b>CBR</b> (RAR) se leen con libarchive, una biblioteca de código abierto incluida en el programa. Abre casi todos, pero algunos RAR antiguos dan error (el programa oficial de RAR los abre): esos se quedan como están y aparecen en la lista de errores. Los RAR con contraseña y los divididos en partes (<code>.part1.rar</code>) no se convierten. Los RAR no se pueden escribir: para grabar los datos en un CBR, hay que convertirlo.</li>
  <li>Los nombres de archivo muy fuera de lo común pueden leerse mal (un número que forma parte del nombre de la serie, por ejemplo). Revise la columna <b>Nuevo nombre</b> antes de renombrar.</li>
  <li>Los catálogos tienen huecos: las ediciones brasileñas y de otros países pueden faltar en Comic Vine, y el GCD, hecho por voluntarios, puede estar incompleto. Cuando no esté la serie correcta, sáltela: los archivos quedan con el nombre que dicen ellos mismos. La búsqueda no siempre encuentra una serie por un nombre traducido; en el selector, puede buscar de nuevo con otro nombre (el original, por ejemplo).</li>
  <li>En el GCD, la revisión muestra solo la numeración, sin títulos ni portadas: traerlos costaría una consulta por número. Una serie con el mismo nombre en otro idioma (la edición francesa, cuando hay una en el suyo) no se elige sola.</li>
  <li>El GCD y Comic Vine cuentan <b>números y volúmenes</b>, no capítulos: los capítulos sueltos de manga no se buscan y quedan con el nombre leído del archivo. Metron también. MangaDex, AniList y MangaUpdates solo dan la serie.</li>
  <li><b>Límites de consultas</b>: el GCD acepta unas 25 por minuto con cuenta (unas 30 por hora sin cuenta); Comic Vine, unas 200 por hora, solo para uso no comercial; Metron, unas 20 por minuto y 5.000 por día (una serie con muchos números gasta una consulta más por cada 100 números, y el programa espera 3 segundos entre ellas); AniList, solo uso no comercial y unas 30 por minuto. El programa usa pocas por serie y guarda las respuestas mientras está abierto; si llega a un límite, espere un poco y busque de nuevo.</li>
  <li>Los <b>números que faltan</b> siguen la lista del catálogo: anuales, especiales y números con numeración rara (<code>#1.5</code>, <code>#0</code>) aparecen como faltantes si no los tiene, y una serie con cientos de números, de la que tiene pocos, llena la lista. Desactive la opción en ese caso. La del GCD no tiene fechas de portada.</li>
  <li>El <b>código de barras</b> solo ayuda en Metron, y solo cuando Metron tiene el código de ese número (muchos antiguos y los brasileños no lo tienen). Muchos archivos no traen la contraportada, o la traen con el código cortado, borroso o demasiado pequeño; los PDF no se leen (habría que dibujar las páginas). Un código que sirve para varios números (el UPC sin los 5 dígitos de más, que usaban las ediciones de quiosco) no dice el número y se ignora. Leer las páginas tarda de medio segundo a unos segundos por archivo, así que en una colección grande tarda. Rara vez, una marca en la imagen puede leerse como un código válido de otro número: revise la vista previa.</li>
  <li><b>MangaDex</b>, <b>AniList</b> y <b>MangaUpdates</b> no tienen la lista de tomos de un manga (solo de los capítulos que subieron los lectores, y los de mangas licenciados suelen haberse retirado). Por eso, con él, los que faltan son solo los que faltan <b>entre sus archivos</b>, del 1 al número más alto que tiene (por tomo cuando todos los archivos tienen uno; si no, por número o capítulo): lo que viene después del último no aparece.</li>
  <li>El <b>GCD</b> registra cada portada variante como un número aparte con el mismo número; el programa se queda con uno por número (la portada normal, cuando la hay), en la cuenta, la revisión y los números que faltan.</li>
  <li>Los datos solo se <b>graban en CBZ</b> (que sean ZIP por dentro). CBR, CB7, CBT, PDF, EPUB y libros de Kindle los reciben solo si se convierten; los EPUB que no son cómics pueden recibirlos con la regla de libros. Un archivo dañado no se cambia y aparece en la lista de errores. Con las opciones apagadas, el archivo nunca cambia.</li>
  <li>La <b>conversión</b> lee y escribe cada archivo entero: en una colección grande lleva tiempo y necesita espacio libre para una copia cada vez. El CBZ queda más o menos del tamaño del original (a veces algo mayor, porque las páginas no se comprimen de nuevo). Con <b>Mantener al lado</b>, los dos quedan en la carpeta, y Komga y Kavita muestran los dos hasta que usted borre los originales. Con <b>Eliminar</b>, deshacer no trae el original de vuelta: queda en la Papelera hasta que la vacíe. Un archivo que no se pudo convertir (dañado, con contraseña) vuelve a la extensión que tiene de verdad (<code>Nombre.cbr</code>).</li>
  <li>Una página <b>dibujada</b> es una imagen de la página: el texto deja de ser texto, la resolución es fija y el archivo queda mucho mayor que el PDF (un libro de texto de 1 MB puede pasar a un CBZ de 90 MB). Las páginas en capas pierden un poco al unirse. El dibujo lo hace <code>hayro</code>, una biblioteca de código abierto incluida en el programa, que aún no reproduce todo lo del PDF (algunos modos de mezcla de colores y transparencia), y tarda unos segundos por libro. Los PDF protegidos con contraseña no se convierten. Las imágenes guardadas dentro del contenido de la página solo se extraen tal cual cuando no están comprimidas (las demás se dibujan).</li>
  <li>Un <b>EPUB</b> o libro de <b>Kindle</b> con texto no se convierte, ni siquiera un libro ilustrado o un cómic que lleve el texto de los globos sobre las imágenes: el CBZ solo guarda imágenes, y no hay cómo dibujar el texto del libro en ellas. Tampoco se convierten los que tienen varias imágenes en una página (la posición de cada una se perdería), los que tienen DRM (casi todos los comprados en tiendas) y los libros de Kindle con la compresión más fuerte del formato (algunos hechos por el programa de Amazon). Los EPUB del Internet Archive, hechos por reconocimiento de texto, tienen páginas sin imagen y no se convierten. Un AZW3 que quede al lado conserva esa extensión; un MOBI, o un AZW3 con las dos versiones del formato, queda <code>.mobi</code>.</li>
  <li>Una <b>carpeta de imágenes</b> solo se convierte si tiene únicamente imágenes (JPEG, PNG, GIF, WebP, AVIF, JPEG XL), el <code>ComicInfo.xml</code> y los archivos que el sistema crea solo (<code>Thumbs.db</code>, archivos ocultos), en hasta tres niveles de subcarpetas. Una carpeta de fotos también es solo de imágenes: si está en la lista con la regla activada, se vuelve un CBZ, así que revise la vista previa.</li>
  <li>Solo se graba lo que dice el catálogo (o el propio archivo): en el GCD, los números vienen sin título, y los catálogos de manga solo dan la serie. Un <code>MetronInfo.xml</code> que tenga el archivo no se actualiza.</li>
</ul>
<p class="tip">A los catálogos solo van el nombre de la serie buscada y los números de las series y los números, nunca el nombre completo del archivo, las carpetas ni el contenido. El acceso del GCD solo va a comics.org.</p>`,
  },
  {
    id: "r-photo",
    title: "Foto",
    sub: true,
    html: `
<p>Nombra <b>fotos y vídeos</b> de móvil o cámara por la <b>fecha en que se tomaron</b> y, si quiere, los organiza en carpetas por fecha. Funciona sin internet: todo se lee de los propios archivos.</p>
${ex("IMG_4821.JPG", "2019-05-12 14.30.22.JPG")}
${ex("IMG-20190513-WA0001.jpg", "2019-05-13.jpg")}
<h4>De dónde viene la fecha</h4>
<ol>
  <li><b>De dentro del archivo</b>: en las fotos, la fecha del EXIF (JPEG, HEIC, PNG, WebP, TIFF y los RAW basados en TIFF, como DNG, CR2, NEF, ARW, PEF y SRW); en los vídeos MP4, MOV, M4V y 3GP, la fecha de grabación.</li>
  <li><b>Del nombre del archivo</b> (opción activada por defecto): <code>IMG_20190512_143022</code>, <code>PXL_20190512_143022123</code>, <code>VID_20190512_143022</code>, <code>IMG-20190512-WA0001</code> (WhatsApp: el día en que llegó la foto, vea las limitaciones), <code>Screenshot_2019-05-12-14-30-22</code>, <code>WhatsApp Image 2019-05-12 at 14.30.22</code>, <code>2019-05-12 14.30.22</code>. Un nombre solo con el día deja la hora vacía. En los <b>vídeos</b>, un nombre con fecha y hora (<code>20260913_185946</code>, <code>VID_…</code>) vale más que la fecha de dentro: el móvil pone en el nombre el inicio de la grabación, y dentro del vídeo suele quedar la hora en que se cerró el archivo, segundos o minutos después.</li>
  <li><b>De la fecha de modificación</b>, solo si activa la opción. En una foto copiada, descargada o recibida suele ser la fecha de la copia.</li>
</ol>
<p>Sin ninguna, el archivo <b>queda como está</b> y lleva una marca en la lista; la tarjeta dice cuántos quedaron así. Una fecha tomada del nombre o de la modificación también lleva marca (pase el ratón para ver de dónde vino).</p>
<h4>Definir la fecha a mano</h4>
<p>Cuando la fecha de una foto está mal o falta (una foto recibida por WhatsApp pierde la fecha en que se tomó y solo guarda, en el nombre, el día en que llegó), seleccione las fotos y vídeos en la lista y haga clic en <b>Definir la fecha</b>, en la regla. Escriba día, mes y año y, si quiere, hora y minuto. La fecha escrita vale más que todas las demás: el archivo se nombra con ella, va a la carpeta de esa fecha y, con <b>Corregir la fecha del archivo</b>, la recibe como fecha de modificación. Sin hora, cada foto se queda con la hora que tenía (de dentro o del nombre), o sin hora. Con varias seleccionadas, todas reciben los campos que cambie. Borrar todos los campos vuelve a la fecha del archivo. La marca en la lista dice <b>Fecha escrita a mano</b>. Limitaciones: la fecha no se graba dentro de la foto (en el EXIF), solo en el nombre, la carpeta y la fecha de modificación; vale mientras el programa esté abierto y los archivos en la lista; <b>Limpiar</b> la olvida.</p>
<h4>Plantilla</h4>
<p>Use <code>{año}</code>, <code>{mes}</code>, <code>{día}</code>, <code>{hora}</code>, <code>{minuto}</code>, <code>{segundo}</code>, <code>{fecha}</code> (2019-05-12), <code>{nombre del mes}</code>, <code>{cámara}</code> (marca y modelo, como <code>Apple iPhone 12</code>), <code>{ancho}</code>, <code>{alto}</code> y <code>{nombre}</code> (el nombre actual). Las plantillas listas dan <code>2019-05-12 14.30.22</code>, <code>20190512_143022</code>, con la cámara entre paréntesis, o la fecha antes del nombre actual. Lo que queda vacío (una hora que no se sabe, una cámara que la foto no dice) desaparece junto con los separadores y paréntesis de alrededor.</p>
<h4>Dónde se tomó la foto</h4>
<p><code>{ciudad}</code>, <code>{estado}</code> y <code>{país}</code> dicen dónde se tomó la foto, por la posición GPS guardada en ella (los móviles la guardan con la ubicación activada, en fotos y vídeos). Sirven en el nombre y en las carpetas: <code>{año}/{país}/{ciudad}</code>, <code>{año}-{mes}-{día} - {ciudad}</code>. El lugar sale de una lista de ciudades del mundo que va dentro de Renome (GeoNames, lugares de 500 habitantes o más): <b>no se envía nada a internet</b>. El país sale en el idioma del programa; la ciudad y el estado, como GeoNames los escribe (en general, en el idioma del país o en inglés: <code>São Paulo</code>, <code>Munich</code>, <code>State of Berlin</code>). Una foto sin GPS los deja vacíos; los signos alrededor desaparecen, como con <code>{cámara}</code>.</p>
<p><b>Limitaciones</b>: es la ciudad más cercana, ponderada por tamaño (un barrio alejado de una ciudad grande queda con la ciudad, no con el pueblo vecino), no un mapa con límites. Cerca de un límite, la foto puede caer en la ciudad de al lado. En Brasil, Portugal y Japón los barrios y distritos dan el nombre del municipio; en otros países, un barrio grande puede aparecer en lugar de la ciudad (<code>Brooklyn</code>, <code>Manhattan</code>). Lejos de cualquier lugar (más de 150 km, en el mar), queda vacío. Solo fotos: no se lee la posición de los videos.</p>
<h4>Archivos que van juntos</h4>
<p>En una carpeta, los archivos con el <b>mismo nombre antes de la extensión</b> son una sola foto y reciben el mismo nombre nuevo: el JPEG y el RAW (<code>IMG_0001.JPG</code> e <code>IMG_0001.CR2</code>), las ediciones (<code>IMG_0001.xmp</code>, <code>IMG_0001.CR2.xmp</code>, el <code>.AAE</code> del iPhone) y la foto y el vídeo de una Live Photo (<code>IMG_0001.HEIC</code> e <code>IMG_0001.MOV</code>). La fecha es la del archivo que la tiene dentro (la foto antes del RAW y del vídeo).</p>
<h4>Fotos del mismo segundo</h4>
<p>Las fotos en ráfaga, y las fotos cuyo nombre nuevo ya existe en la carpeta, reciben <code>-1</code>, <code>-2</code>… en vez de un conflicto, en el orden de sus nombres actuales; los archivos que van juntos reciben el mismo número. Renombradas así, quedan igual la próxima vez. Las copias idénticas no reciben número: el conflicto avisa que son iguales. En cambio, dos versiones de una misma foto que no son copias exactas (el original de 15 MB y un JPG recomprimido de 500 KB) <b>se llevan las dos</b>, cada una con su número. Para quedarse solo con la mejor, abra <b>Comparar</b> en las imágenes parecidas antes de renombrar y use <b>Conservar solo la mayor</b>.</p>
<h4>Opciones</h4>
<ul>
  <li><b>Corregir el reloj</b>: horas sumadas a la fecha de la cámara y a la del nombre (no a la de modificación, ni a un nombre solo con el día), para una cámara con el reloj mal o fotos de viaje en otro huso horario. Vale para todos los archivos de la lista: para corregir solo los de una cámara, filtre la lista antes.</li>
  <li><b>Organizar en carpetas por fecha</b>: plantilla de carpeta con <code>/</code> entre los niveles (<code>{año}/{año}-{mes}</code>, <code>{año}/{mes} - {nombre del mes}</code>…). Las carpetas se crean en la carpeta que añadió; si ya es una carpeta de fecha (<code>Fotos/2019/2019-05</code>), en la carpeta de encima. Las carpetas que queden vacías se borran.</li>
  <li><b>Corregir la fecha del archivo</b>: la fecha de modificación de los archivos renombrados o movidos pasa a ser la de la foto, lo que ayuda a galerías y móviles que ordenan por ella. El contenido del archivo no cambia, y deshacer devuelve la fecha antigua.</li>
</ul>
<p>Las <b>copias idénticas</b> y las <b>fotos parecidas</b> siguen funcionando con la regla: aparecen en el pie, y un doble clic en la marca de una abre la comparación lado a lado, desde donde las que sobran van a la Papelera (vea <b>Copias idénticas</b>).</p>
<p><b>Limitaciones:</b></p>
<ul>
  <li><b>Fotos sin la fecha en que se tomaron.</b> WhatsApp y muchas otras aplicaciones de mensajería y redes sociales borran los datos EXIF al enviar o guardar una foto, y lo mismo pasa con muchas fotos descargadas de internet o editadas. En ellas solo queda la fecha del nombre, que en WhatsApp (<code>IMG-20190513-WA0001</code>) es el día en que la foto <b>llegó</b>, y no el día en que se tomó, o la fecha de modificación, que es el día de la copia o de la descarga. Renome no tiene forma de saber la fecha verdadera: una foto tomada en 2015 y recibida en 2019 se nombra y va a la carpeta de 2019. Antes de renombrar, filtre la lista por <code>WA</code> o pase el ratón por las marcas de fecha tomada del nombre y corrija esas fotos con <b>Definir la fecha</b>; o desactive <b>Del nombre del archivo</b> para que se queden como están. Para recibir una foto con su fecha, pida que se la envíen por WhatsApp <b>como documento</b>: así el archivo llega sin cambios, con el EXIF.</li>
  <li>La primera vez, se lee el comienzo de cada foto y vídeo para hallar la fecha: en un disco duro externo, cerca de un minuto para 13 mil archivos, con el avance abajo (<b>Leyendo las fechas de las fotos…</b>). La lista aparece cuando termina la lectura; después, la vista previa es instantánea. La ventana sigue respondiendo, y la búsqueda de copias y de imágenes parecidas espera esta lectura. Copiar una colección grande a otra carpeta lleva el tiempo de copiar todos los datos.</li>
  <li>Algunos RAW pueden no tener la fecha leída (como CR3, RAF, ORF, RW2, X3F, CRW y MRW): toman la del JPEG con el mismo nombre, o la del nombre. Los vídeos MTS, M2TS y AVI solo tienen la fecha del nombre o la de modificación.</li>
  <li>La fecha de grabación de un vídeo viene, por la regla del formato, en hora universal (UTC), y se muestra en el huso de este ordenador; un vídeo grabado en otro huso queda con la hora de aquí. Los vídeos del iPhone dicen su huso y quedan bien. Algunas cámaras graban la hora local como si fuera UTC: corríjalo con <b>Corregir el reloj</b>.</li>
  <li>Dos archivos distintos con el mismo nombre y extensiones distintas en una carpeta (<code>foto.jpg</code> y <code>foto.png</code>) se toman como una sola foto.</li>
  <li>Con carpetas por fecha, una foto en una subcarpeta (<code>Fotos/Viaje</code>) sale de ella hacia la carpeta de la fecha.</li>
  <li><b>Corregir la fecha del archivo</b> vale solo para los archivos renombrados o movidos; uno que ya tiene el nombre correcto no se toca. La fecha de creación no cambia.</li>
  <li>No se graba nada dentro de las fotos.</li>
  <li>El lugar de un vídeo solo se lee en los MP4 y MOV de móvil (iPhone y Android). Los vídeos de cámaras (MTS, M2TS, AVI) y de cámaras de acción, que guardan la posición de otro modo, quedan sin lugar.</li>
</ul>`,
  },
  {
    id: "r-subtitle",
    title: "Subtítulo",
    sub: true,
    html: `
<p>Arregla <b>subtítulos de texto</b> y saca los que vienen <b>dentro de vídeos MKV</b>. Funciona sin internet y no cambia el nombre de los archivos: solo la extensión, cuando el subtítulo pasa a SRT. Puede usarse junto a la regla Película o Serie, que dan el nombre. Todo se puede deshacer desde el Historial: el subtítulo vuelve exactamente como era, y los extraídos se borran.</p>
${ex("Película.es.ass", "Película.es.srt")}
<p>Formatos leídos: <b>SRT</b> (SubRip), <b>ASS</b> y <b>SSA</b> (SubStation), <b>VTT</b> (WebVTT), <b>SUB</b> de texto (MicroDVD y SubViewer) y <b>SMI</b> (SAMI). El formato se reconoce por el contenido, no por la extensión. Un archivo que no es un subtítulo de texto conocido (un <code>.sub</code> de imagen de VobSub, un <code>.sub</code> que es otra cosa) <b>no se toca</b>. En la lista, cada subtítulo que va a cambiar lleva una marca con lo que se hará (pase el ratón para ver los detalles).</p>
<h4>Opciones</h4>
<ul>
  <li><b>Convertir a SRT</b>: los subtítulos en otros formatos pasan a SRT, que lee casi todo aparato, TV y programa. Cursiva, negrita, subrayado y el subtítulo colocado arriba (<code>{\\an8}</code>) van juntos; en SubStation, también un estilo en cursiva. Colores, fuentes, tamaños, posiciones exactas, karaoke y dibujos se pierden. El original queda al lado, con su extensión, o va a la Papelera, como usted elija.</li>
  <li><b>Grabar en UTF-8</b> (activada por defecto): los subtítulos antiguos en otras codificaciones pasan a UTF-8, y los acentos dejan de verse como símbolos raros. La codificación se deduce por el idioma del nombre del archivo (<code>.ru</code> es Windows-1251, <code>.pl</code> es Windows-1250…) o, sin idioma, por el propio texto, como lo hacen los navegadores (occidental, Europa Central, cirílica, griega, turca, hebrea, árabe, japonesa, china, coreana…). Sin esta opción, un subtítulo editado sigue en la codificación que tenía.</li>
  <li><b>Quitar publicidad y créditos</b>: quita las líneas con avisos de sitios de subtítulos (en cualquier punto de la película) y, solo al principio y al final, direcciones web y créditos de quien hizo, sincronizó o tradujo el subtítulo (<code>Subtítulos por…</code>, <code>Traducción:</code> con los nombres debajo). Una frase que solo menciona un sitio, en medio de un diálogo, se queda.</li>
  <li><b>Quitar marcas para sordos</b>: quita sonidos y descripciones entre corchetes (<code>[música]</code>, <code>[risas]</code>); entre paréntesis cuando están en mayúsculas, solos y cortos en la línea, o antes de lo que se dice (<code>(Suspira)</code>); nombres de quien habla, en mayúsculas, antes de dos puntos (<code>JUAN: ¿Dónde estabas?</code>); y líneas solo de notas musicales. Cuando queda una sola frase de un diálogo, su guion también se quita.</li>
  <li><b>Retrasar o adelantar</b>: segundos sumados a todos los tiempos (positivo retrasa, negativo adelanta; admite décimas, como <code>-1,5</code>). Las líneas que quedarían antes del principio del vídeo se quitan.</li>
  <li><b>Fotogramas por segundo</b>: para el subtítulo que empieza bien y se va atrasando o adelantando poco a poco. Se hizo para otra versión del vídeo (cine y Blu-ray a 23,976 fotogramas por segundo, TV europea a 25). Elija de qué valor a cuál: los tiempos se estiran o encogen en la misma proporción.</li>
  <li><b>Extraer subtítulos de vídeos MKV</b>: los subtítulos de texto (SRT, ASS, VTT) de dentro del vídeo pasan a archivos a su lado, con el nombre del vídeo, el idioma de la pista y las marcas <code>.forced</code> y <code>.sdh</code> cuando la pista lo dice (<code>Película.es.forced.srt</code>). En <b>Idiomas</b>, elija cuáles (<code>es, en</code>); vacío, todos. Con <b>Convertir a SRT</b> salen en SRT; las limpiezas también valen para ellos, pero los tiempos no cambian, porque la pista ya está a tiempo con el vídeo. El vídeo no se modifica.</li>
</ul>
<p><b>Limitaciones:</b></p>
<ul>
  <li>Los <b>subtítulos en imagen</b> (PGS de los Blu-ray, VobSub de los DVD, DVB) no son texto: no se pueden extraer ni convertir, porque habría que reconocer las letras de cada imagen. La lista dice cuántos hay en cada vídeo.</li>
  <li>La extracción lee el <b>vídeo entero</b> (el subtítulo está repartido por el archivo): en un disco externo, una película de 20 GB tarda unos minutos. Hay progreso y el botón Detener. Solo vídeos MKV y WebM: los subtítulos dentro de MP4 y AVI no se extraen.</li>
  <li>La conversión a SRT pierde lo que el SRT no tiene: colores, fuentes, posiciones exactas, efectos y karaoke. Un subtítulo ASS lleno de rótulos colocados los deja todos como frases normales, abajo.</li>
  <li>La <b>codificación</b> de un subtítulo antiguo sin idioma en el nombre es una suposición hecha por el texto: un subtítulo muy corto, o en una codificación parecida a otra (como la turca y la occidental), puede salir mal. Deshacer devuelve el archivo original.</li>
  <li>Las limpiezas siguen patrones, no entienden el texto: una frase entera corta entre paréntesis, o un nombre en mayúsculas antes de dos puntos, también se quita; un sonido descrito en minúsculas en medio de una frase se queda. Los subtítulos escritos todos en mayúsculas solo pierden lo que está entre corchetes o solo entre paréntesis. Los créditos se buscan en portugués, inglés y español.</li>
  <li>Un subtítulo que solo tiene publicidad o créditos no se vacía: queda como está, con un aviso.</li>
  <li>Un subtítulo <b>MicroDVD</b> marca los tiempos en fotogramas: sin los fotogramas por segundo en él (<code>{1}{1}23.976</code>) o en un vídeo al lado cuyo nombre empiece igual, no se puede convertir ni cambiar de tiempo, y lleva la marca <b>sin fotogramas/s</b>.</li>
  <li>SAMI (<code>.smi</code>) con varios idiomas: solo se convierte el primero. Un SAMI solo se limpia o cambia de tiempo cuando se convierte a SRT.</li>
  <li>Un subtítulo editado se graba de nuevo entero, en la forma estándar del formato: la numeración de las frases, líneas en blanco de más y finales de línea mezclados pueden cambiar, sin cambiar lo que se ve en pantalla.</li>
</ul>`,
  },
  {
    id: "preview",
    title: "Vista previa y conflictos",
    html: `
<p>La columna <b>Nuevo nombre</b> muestra el resultado de las reglas al instante. En las filas que cambian:</p>
<ul>
  <li>en <b>Nombre actual</b>, lo que se va aparece <span class="del">en rojo, tachado</span>;</li>
  <li>en <b>Nuevo nombre</b>, lo que entra aparece <span class="ins">en azul</span>;</li>
  <li>lo que solo cambió de lugar (el autor que pasó delante del título, por ejemplo) aparece <span class="mov">en morado, subrayado con puntos</span>, en los dos lados.</li>
  <li>un archivo que cambia de carpeta recibe un icono de carpeta en el nombre nuevo, y la columna <b>Carpeta</b> muestra, en azul, la carpeta completa adonde va (<code>→ ~/Música/Artista/Álbum (2019)</code>), escrita como la carpeta actual de los demás archivos.</li>
  <li>con una regla de búsqueda activa (película, serie, música, libro, cómic), un archivo que ella no trata (un <code>.zip</code> en la carpeta de la serie, por ejemplo) recibe la etiqueta gris <b>fuera de la regla</b>; pase el ratón para ver el motivo. La fila sigue normal: puede renombrarlo a mano, pero la búsqueda no lo tocará.</li>
</ul>
<p>En la primera columna, ● indica que el archivo se renombrará, un <span class="bad">!</span> rojo es un conflicto y un <span class="warn">!</span> amarillo es un aviso. Pase el ratón para ver el motivo.</p>
<h4>Editar a mano</h4>
<p>Haga doble clic en el nuevo nombre (o seleccione un archivo y pulse <kbd>F2</kbd>) para escribir el nombre que quiera. <kbd>Enter</kbd> confirma y <kbd>Esc</kbd> cancela. Un nombre editado a mano ignora las reglas, pero la carpeta a la que ellas llevan el archivo (la de la serie, la de la película) sigue valiendo; ↺ vuelve a usar las reglas.</p>
<h4>Carpetas antiguas que se quedan con archivos</h4>
<p>Cuando las reglas dan un nombre nuevo a la carpeta de una serie, una película, un álbum, un autor o una serie de cómics, la carpeta nueva se crea <b>junto a</b> la antigua y los archivos pasan a ella. La carpeta antigua que quede vacía se borra. Si todavía quedan archivos en ella (extras, imágenes, un archivo en conflicto, un archivo fuera de la lista), no se borra: pasa a llamarse como la nueva, con <code>(archivos adicionales)</code> al final, y las dos aparecen juntas. Por ejemplo, <code>Nombre de la Película.1999.1080p.BluRay</code> con un <code>sample.mkv</code> queda <code>Nombre de la Película (1999) [tmdbid-12345] (archivos adicionales)</code>, junto a <code>Nombre de la Película (1999) [tmdbid-12345]</code>.</p>
<ul>
  <li>Antes de renombrar, la barra de abajo muestra, en amarillo, <b>carpeta(s) con sobrantes</b> (pase el ratón para ver cuáles), y la confirmación dice qué carpeta y cuántos archivos quedan en ella, aunque la confirmación esté desactivada.</li>
  <li><b>Deshacer</b> devuelve los archivos y el nombre antiguo de la carpeta.</li>
  <li>La carpeta personal, Descargas, Documentos, Vídeos, Música, Imágenes, el Escritorio y la raíz de un disco nunca se renombran.</li>
  <li>Una carpeta que pasa a ser dos (<code>Título del Libro</code> → <code>Autor/Título del Libro</code>) se queda con su nombre: no hay una sola carpeta nueva junto a ella. Lo mismo vale para una carpeta cuyos archivos van a lugares distintos (una carpeta con canciones de varios artistas).</li>
  <li>Una película solo recibe su carpeta nueva al lado cuando la carpeta donde está lleva su nombre (con o sin marcas como 1080p) o la del vídeo, o solo tiene la película y lo que la acompaña: subtítulos, imágenes, <code>.nfo</code>, <code>.txt</code>, extras y publicidad del lanzamiento. Una carpeta con otro vídeo, un documento o una hoja de cálculo no cuenta: la carpeta de la película se crea dentro.</li>
</ul>
<h4>Conflictos</h4>
<p>Los archivos con conflicto no se renombran. Los motivos son:</p>
<ul>
  <li>nombre vacío, o que contiene <code>/</code>;</li>
  <li>nombre de más de 255 bytes (en Windows, de más de 255 caracteres);</li>
  <li>dos archivos quedarían con el mismo nombre en la misma carpeta;</li>
  <li>ya existe un archivo con ese nombre fuera de la lista (nada se sobrescribe);</li>
  <li>en Windows: los caracteres <code>\\ : * ? " &lt; &gt; |</code>, o un punto o espacio al final del nombre.</li>
</ul>
<p>En otros sistemas, esos caracteres de Windows solo generan un aviso amarillo, que se puede desactivar en Opciones. En Windows, macOS y los discos que no distinguen mayúsculas (exFAT, FAT, NTFS, como los pendrives), los nombres que solo difieren en mayúsculas cuentan como iguales.</p>
<p><b>Exportar lista</b>, en el pie, guarda la lista tal como se ve (carpeta, nombre actual, nombre nuevo, carpeta a la que va, estado y problema) en un archivo CSV, que se abre en cualquier hoja de cálculo. Sirve para revisar con calma un lote grande antes de renombrar.</p>
<p>Cuando hay algo que falta (episodios, números, pistas, películas o volúmenes), el pie muestra el total, con una casilla al lado: <b>desmarcada</b>, las filas atenuadas desaparecen de la lista, para ver solo sus archivos; <b>marcada</b>, vuelven. No se busca nada de nuevo, y el total y la exportación siguen iguales. La elección queda guardada.</p>
`,
  },
  {
    id: "identical",
    title: "Copias idénticas",
    html: `
<p>Después de añadir archivos, el programa busca, en segundo plano, archivos de la lista con <b>contenido idéntico</b>, aunque tengan nombres distintos. No se borra ni se cambia nada: es solo un aviso.</p>
<ul>
  <li>Los archivos con copia llevan una etiqueta con un <b>número de grupo</b> junto al nombre: los archivos con el mismo número son idénticos entre sí, aunque tengan nombres distintos.</li>
  <li><b>Seleccione un archivo</b> y sus copias se resaltan en la lista. Pasar el ratón sobre la etiqueta muestra los nombres de las otras copias.</li>
  <li>El pie muestra cuántos archivos tienen copia. <b>Haga clic</b> para ver solo esos archivos, con las copias juntas; otro clic muestra todos. Desde ahí puede quitarlos de la lista o renombrarlos aparte.</li>
  <li>Cuando dos copias quedarían con el mismo nombre, el conflicto avisa que los archivos son idénticos.</li>
  <li>Cuando el <b>mismo archivo ya está en el destino</b> con el nombre nuevo (un episodio copiado otra vez a la biblioteca, por ejemplo), no se mueve ni se copia, no recibe <code>(2)</code> ni <code>.nfo</code> ni imágenes: se queda donde está, marcado <b>ya en el destino</b>. El programa compara el tamaño y trozos del principio, el medio y el final de los dos archivos, sin leerlos enteros.</li>
</ul>
<p>La búsqueda se hace por etapas para ser rápida: solo se comparan archivos del mismo tamaño; luego solo el inicio y el final; el archivo entero solo se lee cuando todo eso coincide. Con archivos grandes, el pie muestra el progreso. Los archivos vacíos, las carpetas y los enlaces simbólicos quedan fuera.</p>
<h4>Canciones repetidas</h4>
<p>Además de las copias idénticas, el programa encuentra la <b>misma canción en archivos distintos</b>: un MP3 y un FLAC de la misma pista, o una canción en su álbum y otra vez en un recopilatorio. Reciben una etiqueta con contorno, <b>♪</b> y el número del grupo (pase el ratón para ver cuáles son las otras), y el pie muestra <b>N canción(es) repetida(s)</b>: haga clic para ver solo esas, agrupadas. No se borra ni se cambia nada.</p>
<ul>
  <li>Cuentan como la misma canción: mismo <b>título</b> y mismo <b>artista</b> en las etiquetas, sin importar mayúsculas, acentos y puntuación, y sin lo que va entre paréntesis o corchetes (<code>(Remaster 2011)</code>); las colaboraciones (<code>feat.</code>) no cuentan. La <b>duración</b> debe ser la misma, con hasta 3 segundos de diferencia.</li>
  <li>Las copias idénticas de un mismo archivo ya aparecen como copias; solo entran aquí cuando hay también otro archivo de la misma canción.</li>
</ul>
<p><b>Limitaciones:</b> solo cuentan las etiquetas, no el sonido. Las canciones sin título, sin artista o sin duración quedan fuera; las etiquetas erróneas dan falsas alarmas o dejan pasar repetidas. Una versión en vivo o remezclada con el mismo título y casi la misma duración cuenta como la misma canción, y la misma grabación con títulos escritos de forma distinta (<code>Pt. 1</code> y <code>Part One</code>) no se reconoce. La primera vez se leen las etiquetas de cada canción de la lista, lo que tarda un poco en carpetas grandes.</p>
<h4>Películas, episodios, cómics y libros repetidos</h4>
<p>En la misma búsqueda, el programa encuentra la <b>misma película, episodio, cómic o libro en archivos distintos</b>: una película en 4K y en 1080p, un número en CBR y en CBZ, un libro en EPUB y en PDF. Reciben una etiqueta <b>≡</b> con el número del grupo, y el que vale la pena conservar recibe <b>★</b>. Pase el ratón para ver los otros archivos, la resolución y el códec de cada vídeo, el tamaño de cada uno y por qué ese es el mejor. El pie los suma en <b>N archivo(s) repetido(s)</b> (junto con las canciones): haga clic para ver solo esos, agrupados. No se borra ni se cambia nada; para quedarse solo con el mejor, seleccione los otros y quítelos o bórrelos usted.</p>
<ul>
  <li><b>Películas</b>: mismo título y año en el nombre (<code>Pelicula.2010.1080p…</code> y <code>Película (2010)</code>), o el mismo <code>[tmdbid-…]</code>. Sin año en el nombre no entra, porque podría ser otra versión. Tráileres, muestras y extras (<code>-trailer</code>, <code>-sample</code>, carpetas <code>Extras</code>, <code>Bonus</code>…) y lo que sigue al año tras un guion (<code>Película (2010) - Making Of</code>) no cuentan como la película. El mejor es el de mayor resolución y, con la misma, el archivo más grande.</li>
  <li><b>Episodios</b>: misma serie (en el nombre, o en la carpeta encima de la de la temporada), misma temporada y episodio (o fecha, o número absoluto); las partes de un episodio (<code>Parte 1</code>, <code>Parte 2</code>) quedan separadas. El mejor, como en las películas.</li>
  <li><b>Cómics</b>: misma serie, volumen y número, del <code>ComicInfo.xml</code> o del nombre. El mejor es el más grande, que suele tener las páginas más nítidas; con tamaño parecido, el CBZ.</li>
  <li><b>Libros</b>: mismo ISBN y título en los datos del libro, o las mismas palabras en el nombre (en cualquier orden: <code>Autor - Título</code> y <code>Título - Autor</code>) en <b>formatos distintos</b>. El mejor es el formato más práctico: EPUB, luego AZW3, MOBI, FB2 y PDF.</li>
</ul>
<p><b>Limitaciones:</b> todo sale del nombre y de los datos dentro de los archivos, no del contenido: nombres engañosos dan falsas alarmas o dejan pasar repetidos. Dos archivos del mismo formato con el mismo nombre en carpetas distintas solo cuentan como el mismo libro si el ISBN y el título coinciden (documentos como facturas mensuales suelen tener el mismo nombre). La resolución solo se lee de vídeos MKV, MP4, AVI y otros formatos comunes; sin ella, decide el tamaño. "Mejor" es una regla simple: un archivo más grande no siempre es mejor, y dos versiones distintas de la misma película (una edición extendida, por ejemplo) aparecen como repetidas.</p>
<h4>Imágenes parecidas</h4>
<p>Después, el programa compara las <b>imágenes</b> de la lista y encuentra las que se parecen: la misma foto en otro tamaño o formato, recomprimida o con pequeños retoques (brillo, un texto encima), y fotos tomadas una tras otra. Reciben una etiqueta con contorno, un icono de imagen y el número del grupo (pasa el ratón para ver cuáles son las otras), y el pie muestra <b>N imagen(es) parecida(s)</b>: haz clic para ver solo esas, agrupadas. No se borra ni se cambia nada.</p>
<ul>
  <li>Cada imagen se convierte en una "huella" de su dibujo, tomada de una copia muy pequeña en tonos de gris, ya girada como se muestra la foto. Las imágenes con huellas casi iguales quedan en el mismo grupo; una imagen parecida a otras dos junta las tres.</li>
  <li>Formatos: JPEG, PNG, WebP, GIF (el primer cuadro), BMP y TIFF. HEIC y archivos RAW de cámara solo entran cuando llevan dentro una miniatura en JPEG (casi todos los RAW la llevan; los HEIC casi nunca).</li>
  <li>Las copias idénticas de un mismo archivo ya aparecen como copias; solo entran aquí cuando hay también otra imagen parecida.</li>
  <li>Las huellas se guardan en la carpeta de caché del programa: la próxima vez solo se leen las imágenes nuevas o cambiadas. Una huella que no se usa en 90 días se olvida.</li>
</ul>
<p><b>Limitaciones:</b> solo cuenta la forma general de la imagen, no lo que muestra. Una foto <b>recortada</b>, girada a mano o reflejada no se reconoce, y dos imágenes distintas con la misma composición (capturas de pantalla del mismo programa, páginas de texto, cielos) pueden tomarse como parecidas. Las imágenes de un solo color quedan fuera. La primera vez se lee cada imagen entera: en un disco duro externo, unos miles de fotos tardan minutos (unos 2 minutos para 3.700 fotos), con el progreso en el pie.</p>
<h4>Comparar y mandar a la Papelera</h4>
<p>Con el filtro de <b>imágenes parecidas</b> o de <b>copias idénticas</b> activo, el pie muestra <b>Comparar</b>; hacer doble clic en la etiqueta de grupo de una fila también abre la comparación en ese grupo. La ventana muestra un grupo cada vez, lado a lado:</p>
<ul>
  <li>Cada archivo aparece con la imagen, el nombre, la carpeta, el tamaño en píxeles y en bytes, y la fecha en que se tomó la foto (o, sin ella, la de la última modificación). El de más píxeles (o, si empatan, el archivo mayor) recibe la marca <b>★ mayor</b>, y el más antiguo, <b>más antigua</b>.</li>
  <li>Haz clic en una imagen para verla grande; las flechas recorren las imágenes del grupo (viéndola grande) o los grupos. <b>Esc</b> vuelve o cierra.</li>
  <li>Marca <b>Mandar a la Papelera</b> en los archivos que no quieras, en tantos grupos como quieras. <b>Conservar solo la mayor</b> marca todos los del grupo menos el mayor.</li>
  <li>Nada se mueve hasta que hagas clic en <b>Mover a la Papelera</b> y confirmes. Si en algún grupo están todos marcados, la confirmación lo avisa. Los archivos van a la <b>Papelera del sistema</b> (de donde se pueden recuperar hasta que se vacíe) y salen de la lista; los grupos se rehacen.</li>
</ul>
<p><b>Limitaciones:</b> mandar a la Papelera no queda en el Historial: para recuperar un archivo, usa la Papelera del sistema (en macOS, arrástralo de la Papelera a una carpeta: el <b>Devolver</b> del Finder no aparece para él). Los archivos que no son imágenes (copias idénticas de vídeos, canciones) aparecen sin imagen, solo con sus datos. En un disco sin Papelera (algunos pendrives y discos de red), el archivo se queda donde está y el programa avisa.</p>`,
  },
  {
    id: "r-rom",
    title: "Juego",
    sub: true,
    html: `
<p>Da a las <b>ROM e imágenes de disco</b> el nombre que el proyecto de preservación da a cada una, <b>identificando el archivo por su contenido</b>. Funciona con <b>DAT</b>: archivos .dat o .xml (formato Logiqx) que listan los juegos de un sistema, con el tamaño y los códigos (CRC32, MD5 y SHA-1) de cada archivo. Renome <b>no trae DAT ni juegos</b>: usted descarga los DAT del proyecto que use. Sirve para organizar archivos que ya tiene.</p>
<h4>Cómo usarlo</h4>
<ol>
  <li>Añada los archivos (o la carpeta de las ROM) a la lista como de costumbre: arrastrando, por la carpeta o por el icono de añadir.</li>
  <li>Elija la regla <b>Juego</b> en el menú <b>+ Regla</b> y, en la tarjeta, <b>añada los DAT</b> (un archivo, varios o una carpeta con ellos).</li>
  <li>Haga clic en <b>Examinar</b>. Renome lee los archivos (con progreso y botón <b>Parar</b>) y la lista muestra, para cada uno, el nombre nuevo y las etiquetas de lo que es: el DAT en que se identificó, <b>desconocido</b>, <b>repetido</b>, el estado del juego…</li>
  <li>Revise la vista previa y haga clic en <b>Renombrar</b>. Todo va al <b>Historial</b> y se puede deshacer. Si la lista cambia (archivos nuevos), examine de nuevo: lo ya leído queda guardado y no se vuelve a leer.</li>
</ol>
<h4>La lista de DAT</h4>
<p>La tarjeta muestra los DAT por su nombre (la ruta completa está en la sugerencia), con cuántos juegos tiene cada uno y el total arriba. La lista se desplaza sola y tiene <b>búsqueda</b> por nombre. Cada fila tiene un botón para <b>quitarla de la lista</b>, y <b>Quitar todos</b> lo limpia todo. Al añadir una <b>carpeta</b>, los DAT que tiene entran uno a uno (el aviso dice cuántos), para que quite los que no le interesan. Un archivo que desapareció aparece como <b>no encontrado</b>, y uno que no es DAT dice por qué.</p>
<h4>Cómo identifica</h4>
<p>Solo el <b>contenido</b> identifica: el tamaño y los códigos del archivo se comparan con los del DAT. El nombre del archivo nunca decide (solo sirve de pista, en el informe, para decir que un archivo desconocido tiene el nombre de un elemento, pero otro tamaño u otro contenido). Los archivos dentro de <b>zip, 7z y RAR</b> se leen por dentro; un comprimido que tiene <b>todos</b> los archivos de un juego, y nada más, recibe el nombre del juego (el nombre de los archivos de dentro solo se verifica). Solo se lee lo que puede coincidir: un archivo cuyo tamaño no tiene ningún elemento ni se abre. Lo ya leído queda guardado mientras el tamaño y la fecha del archivo no cambien; <b>Leer todo de nuevo</b> lo ignora.</p>
<h4>El estado de cada juego</h4>
<p>Todo se comprueba siempre: nombres (y mayúsculas), tamaños, contenido, elementos que faltan y archivos que sobran. No hay nada que activar o desactivar: la <b>vista previa</b> es el control. Cada archivo muestra, además del DAT, el estado del juego:</p>
<ul>
  <li><b>Identificado</b>: recibe el nombre del DAT (el modelo <code>{file}</code> es el nombre del elemento; también hay <code>{game}</code>, <code>{description}</code>, <code>{year}</code>, <code>{maker}</code>, <code>{parent}</code>, <code>{system}</code>, <code>{item}</code> y <code>{ext}</code>). Si el juego tiene otros archivos que no están en la lista, la etiqueta <b>juego incompleto: faltan N</b> lo avisa.</li>
  <li><b>Incompleto: faltan N</b> (un comprimido con parte de un juego) y <b>con sobrantes: N</b> (un comprimido con archivos que el DAT no conoce): <b>no se renombran</b> y, al enviar a otra carpeta, <b>se quedan donde están</b> hasta que haga clic en la etiqueta. La confirmación antes de renombrar dice cuántos son.</li>
  <li><b>Desconocido</b>, <b>más de un juego</b> (ningún nombre decide) o <b>ilegible</b>: no se renombran.</li>
  <li><b>Repetido</b>: tiene el mismo contenido que otro archivo de la lista, que recibe el nombre; este se queda como está.</li>
  <li>Los archivos <b>ignorados</b> (la lista de nombres ignorados, como <code>*.nfo</code>, o las extensiones elegidas) quedan fuera. Sin examinar, nada cambia.</li>
</ul>
<p>Los elementos que nadie logró copiar (<b>sin dump</b>) nunca cuentan como faltantes, y un archivo que coincide con un elemento marcado como <b>dump malo</b> se avisa. Se puede filtrar por <b>sistema</b> (parte del nombre del DAT).</p>
<h4>Empaquetar cada juego en un zip</h4>
<p>Con la opción <b>Empaquetar cada juego entero en un zip</b>, tras renombrar, cada juego que tiene <b>todos</b> sus archivos en la lista pasa a ser un zip con el nombre del juego (el modelo del comprimido), con los elementos dentro con los nombres del DAT; un juego de un solo archivo también pasa a ser zip. El zip se escribe siempre igual (mismo orden, misma fecha, sin extras), se escribe y se <b>comprueba de punta a punta</b> antes de que los archivos salgan de la carpeta, y entra en el <b>Historial</b>: <b>deshacer devuelve los archivos</b> como eran (con su fecha) y borra el zip. Si el zip cambió después, u otro archivo ocupa el lugar de uno de los archivos, deshacer no toca nada y lo avisa. Los juegos incompletos no pasan a ser zip. El zip no es idéntico, byte a byte, a los de otros programas de preservación.</p>
<h4>Enviar a otra carpeta y carpetas por DAT</h4>
<p>Con <b>Mover</b> o <b>Copiar a otra carpeta</b> (junto al botón Renombrar), los archivos identificados van al destino, y la opción <b>En una carpeta con el nombre del DAT</b> separa cada sistema en una carpeta. Un archivo que el DAT <b>no identificó</b> (o que aún no se examinó), y un comprimido <b>incompleto o con sobrantes</b>, <b>no van solos</b>: se quedan donde están, con la etiqueta de lo que son, y la confirmación cuenta cuántos. Haga clic en la etiqueta para enviarlos igualmente, con el nombre que tienen. Un archivo que ya está bien y en su sitio no necesita nada.</p>
<h4>Informe</h4>
<p>El botón <b>Ver informe</b>, en la tarjeta, abre lo que encontró el último examen, con un resumen arriba (completos, incompletos, ausentes, desconocidos, repetidos). Cada <b>juego</b> es un bloque: el nombre, la situación, la carpeta (una sola vez) y los elementos, cada uno <b>presente</b>, <b>que falta</b> (con el tamaño y los códigos para buscarlo) o <b>sobrante</b> en el comprimido. Los <b>desconocidos</b>, los <b>repetidos</b> y <b>otros</b> (los que caben en más de un juego, los que no se pudieron leer, los ignorados) vienen <b>agrupados por carpeta</b>: la ruta aparece una vez y, debajo, solo los nombres. El botón <b>Exportar informe</b> graba lo que hay en pantalla en <b>TXT</b> (bloques por juego, archivos por carpeta), <b>CSV</b> (una fila por archivo, con la carpeta en una columna) o <b>JSON</b>. Las listas de los juegos presentes y de los que faltan también se pueden grabar, con o sin la descripción. El informe solo muestra: el renombrado se hace desde la lista. El informe muestra solo los <b>DAT que tienen algún juego con archivo en la lista</b>, cada uno con sus números; <b>abra un DAT</b> (uno por vez) para ver sus juegos, <b>100 por vez</b> (<b>Mostrar más</b>, hasta 500 en pantalla), con una <b>búsqueda</b> por nombre. Los DAT sin ningún archivo en la lista no se listan ni se cuentan (solo una línea dice cuántos son); marcados por defecto: <b>Completos</b> e <b>Incompletos</b>. Los juegos <b>ausentes</b> muestran solo el nombre y cuántos archivos tienen; el tamaño y los códigos para buscar solo aparecen en los archivos que faltan de un juego <b>incompleto</b>. La exportación es <b>completa</b> (no solo la página) y se graba un DAT por vez, con su avance.</p>
<h4>Reconstruir conjuntos</h4>
<p>El botón <b>Reconstruir conjuntos…</b> (en las herramientas de DAT) monta, con los archivos de la lista <b>y lo que hay dentro de los comprimidos</b> (zip, 7z, RAR), <b>un zip, un 7z o una carpeta por juego</b> en la carpeta de destino. Un archivo puede servir a varios juegos, y un juego puede venir de varios sitios. Eliges:</p>
<ul>
  <li>la <b>disposición</b>, como dicen los campos <code>merge</code> y <code>cloneof</code> del DAT: <b>dividido</b> (el clon solo tiene lo que el padre no), <b>fusionado</b> (el padre tiene también los archivos de los clones; si dos clones tienen un archivo del mismo nombre y distinto contenido, se avisa del conflicto y ese archivo no entra), <b>no fusionado</b> (cada juego tiene todo lo que lista) y <b>autónomo</b> (como el no fusionado, con los archivos de la BIOS que el juego necesita). En un DAT sin clones ni <code>merge</code> (consolas) todos dan lo mismo;</li>
  <li>la <b>salida</b>: un zip por juego (siempre escrito igual, leído entero antes de ponerlo en su sitio) un 7z por juego (cada archivo comprimido por separado, para poder sacar uno sin abrir los demás; comprobado leyéndolo de vuelta; más lento y lo leen menos programas que el zip) o una carpeta por juego; y una carpeta por DAT, si quieres;</li>
  <li>si también monta los conjuntos <b>incompletos</b> (por defecto solo los completos);</li>
  <li>si envía los archivos usados a una <b>carpeta de cuarentena</b> (comprimidos solo cuando se usó todo lo que tienen; no se borra nada).</li>
</ul>
<p>El botón <b>Ver el plan</b> dice qué se haría, sin tocar nada: cuántos conjuntos, cuántos <b>reemplazarían</b> lo que ya está, cuántos ya están correctos (no se rehacen) y los conflictos. Solo entonces <b>Montar</b>. <b>Los originales se quedan donde están</b> (copiar es lo normal); lo que estorbe a un conjunto nuevo va a la carpeta <code>_replaced</code> del destino, nunca a la papelera; todo va al <b>Historial</b>, y deshacer borra los conjuntos nuevos y devuelve lo reemplazado y movido. El destino <b>no puede estar dentro</b> de las carpetas de los archivos de origen. En la línea de comandos: <code>rom rebuild</code>.</p>
<p><b>Limitaciones</b>: las imágenes de disco (CHD) aún no se montan (el plan dice cuántas hay); los dispositivos de las máquinas arcade no se siguen en la disposición autónoma; un DAT que ya es "dividido" no puede pasar a "no fusionado" (los archivos del padre no están listados en el clon); los archivos de los comprimidos 7z y RAR se sacan a una carpeta temporal del destino antes de montar.</p>
<h4>Cabeceras de ROM e imágenes CHD</h4>
<p>Algunas ROM empiezan con una <b>cabecera</b> que los DAT no cuentan (la iNES de NES y la del disco de Famicom, la de Atari 7800 y Lynx, y el bloque de 512 bytes de los copiadores antiguos, como los de Super Nintendo y PC Engine). Si un archivo no coincide con ningún elemento, Renome lo intenta de nuevo <b>sin la cabecera</b>; si el resto coincide, el archivo se identifica y se <b>renombra</b> como de costumbre. El contenido <b>nunca se cambia</b> (quitar la cabecera sería una operación aparte, que Renome aún no hace), y la tabla de cabeceras es la que trae el programa: no se puede editar.</p>
<p>Las imágenes de disco <b>CHD</b> (versiones 3, 4 y 5) se identifican solo por su <b>cabecera</b>, que guarda el SHA-1 que los DAT listan: sin leer los gigabytes. Un CHD de versión más antigua se avisa como ilegible. El nombre sale del elemento del DAT, con <code>.chd</code>. Renome solo <b>identifica y renombra</b> CHD: no los crea, recomprime ni convierte, y la reconstrucción de conjuntos aún no los monta.</p>
<h4>Comprobar la colección (corrupción silenciosa)</h4>
<p>Solo en la línea de comandos: <code>renome-cli rom verify CARPETAS</code> lee todos los archivos y los compara con los códigos guardados de la última lectura. La primera vez solo <b>guarda</b>; después, un archivo que <b>cambió sin cambiar de tamaño ni de fecha</b> (la marca de un archivo que se estropeó solo en el disco) se lista como alterado, y el programa sale con código 1. Un archivo que realmente editaste cambia de fecha y simplemente se guarda de nuevo.</p>
<h4>Qué juegos mirar (filtro)</h4>
<p>El campo <b>Juegos a mirar</b> de la tarjeta limita los DAT a parte de sus juegos, un término por línea: un <b>texto</b> en el nombre, una <b>/expresión/</b> (expresión regular) o <code>region:Europe</code> (la etiqueta entre paréntesis del nombre, como en <code>(Europe, USA)</code>). Un <code>-</code> al principio <b>excluye</b> lo que el término coincide. Un juego se queda si coincide con algún término que incluye (o no hay ninguno) y con ninguno que excluye. Los juegos que no pasan <b>dejan de contar</b>: no aparecen como faltantes y <b>no dan nombre</b> a archivos (un archivo suyo queda como desconocido, donde está). En la línea de comandos: <code>--filter</code>, las veces que quieras.</p>
<h4>Herramientas de DAT</h4>
<ul>
  <li><b>Guardar DAT de lo que falta</b> (después de Examinar): escribe, en una carpeta que eliges, un DAT por cada DAT con algo faltante, solo con los juegos incompletos o ausentes y, en ellos, solo los archivos no encontrados (los sin volcado no entran: nadie los tiene). Sirve para buscar lo que falta en otras fuentes, o para usarlo como DAT en el propio Renome. En la línea de comandos: <code>rom fixdat</code>.</li>
  <li><b>Crear DAT de una carpeta</b>: lee los archivos de una carpeta y escribe un DAT listo para usar, con nombre, tamaño, CRC32, MD5 y SHA-1. Eliges cómo los archivos se vuelven juegos (cada comprimido un juego con sus archivos dentro, cada carpeta un juego, o cada archivo entero un juego), si los nombres van en minúsculas y si un juego en una carpeta con el nombre de otro es su <b>clon</b>. En la línea de comandos: <code>rom mkdat</code>, que también rellena el encabezado (<code>--name</code>, <code>--description</code>, <code>--version</code>, <code>--author</code>, <code>--url</code>) y toma descripción, año y fabricante de otro DAT (<code>--inherit</code>).</li>
  <li><b>Comparar dos DAT</b>: muestra qué cambió de una versión a otra: juegos <b>nuevos</b>, <b>eliminados</b>, <b>renombrados</b> (el mismo contenido con otro nombre) y <b>modificados</b> (archivos añadidos, quitados, corregidos o renombrados). Para renombrar una colección a los nombres nuevos, cambia el DAT en la regla y examina: el contenido identifica los archivos y los nombres nuevos salen en la vista previa. En la línea de comandos: <code>rom diff ANTIGUO NUEVO</code>.</li>
</ul>
<p><b>Limitaciones</b>: lee DAT en XML (Logiqx, lo que escribe MAME, listas de portátiles) y en texto con paréntesis (<code>game ( … )</code>, como publican las bibliotecas de emuladores y las colecciones de DOS);  no recomprime ni hace zips canónicos, no ignora cabeceras de ROM ni lee CHD (las próximas etapas del módulo); los nombres de archivos <i>dentro</i> de un comprimido solo se verifican, no se cambian; un mismo archivo que sirve a varios juegos con nombres distintos no se renombra. En línea de comandos la misma regla funciona con <code>-r rom:dats=ARCHIVO.dat</code> (y <code>pack=true</code> para los zips); <code>rom scan --format txt|csv|json -o ARCHIVO</code> graba el informe.</p>`,
  },
  {
    id: "apply",
    title: "Renombrar y deshacer",
    html: `
<p><b>Renombrar</b> (<kbd>Ctrl</kbd>+<kbd>Enter</kbd>) aplica los nuevos nombres de los archivos visibles que cambian y no tienen conflicto. Antes, el programa pide confirmación (se puede desactivar en Opciones).</p>
<ul>
  <li>El renombrado se hace en dos pasos, pasando por un nombre temporal. Por eso se pueden intercambiar nombres (a ↔ b), y nunca se sobrescribe un archivo.</li>
  <li>Las carpetas y los archivos de dentro se pueden renombrar juntos: primero el contenido, después la carpeta.</li>
  <li>Las hojas de pistas y listas de reproducción (<code>.cue</code>, <code>.m3u</code>, <code>.m3u8</code>) que citan archivos renombrados o movidos se actualizan con los nuevos nombres. Un <code>.cue</code> que solo cita archivos inexistentes (el disco entero en un archivo que luego se dividió en pistas) se rehace con una pista por archivo, emparejando cada <code>TRACK</code> con la canción de la carpeta que tiene ese número en las etiquetas; si no es posible, se borra. Las listas <code>.m3u</code> en las que no existe ninguna canción también se borran. Son los únicos cambios que Renome hace en archivos; el contenido original queda guardado en el historial, y deshacer lo devuelve.</li>
  <li>Al terminar, un aviso en la esquina inferior derecha indica cuántos archivos se renombraron y desaparece solo.</li>
  <li>Si un archivo falla (sin permiso, borrado por otro programa…), los demás siguen, y al final aparece la lista de lo que falló y por qué.</li>
  <li>Después de renombrar, las reglas se desactivan (se puede cambiar en Opciones), para no aplicarlas dos veces.</li>
</ul>
<h4>Enviar a otra carpeta</h4>
<p>Junto al botón Renombrar, el selector dice adónde van los archivos: <b>En la misma carpeta</b> (lo normal: solo renombra), <b>Mover a otra carpeta…</b> o <b>Copiar a otra carpeta…</b>. Sirve para ordenar una carpeta de descargas directamente en su biblioteca, también en otro disco. La elección no se guarda y vuelve a "En la misma carpeta" después de cada envío: la lista pasa a mostrar los archivos en su lugar nuevo, y enviarlos otra vez los mandaría de nuevo.</p>
<ul>
  <li>Las carpetas que crean las reglas (artista y álbum, película, serie y temporada, autor, serie de cómics) quedan dentro de la carpeta elegida: <code>Destino/Artista/Álbum (1999)/01 - Canción.flac</code>.</li>
  <li>Los demás archivos mantienen sus subcarpetas a partir de la carpeta que usted agregó: con <code>Fotos</code> agregada, <code>Fotos/2024/Playa/x.jpg</code> va a <code>Destino/2024/Playa/x.jpg</code>. Los archivos agregados uno por uno van directamente al destino.</li>
  <li>Van todos los archivos visibles, incluso los que mantienen el nombre. La columna Carpeta muestra dónde quedará cada uno.</li>
  <li>Con la regla de películas o la de series, un vídeo (o subtítulo) que TMDB <b>no identificó</b> no va solo a la carpeta de destino: se queda donde está, con la etiqueta <b>no identificado</b> en la lista, y la barra de abajo cuenta cuántos son. Haga clic en la etiqueta para enviarlo de todos modos, con el nombre que tiene (pasa a <b>no identificado · enviar</b>; otro clic lo deshace). Un vídeo que ya está en la carpeta de destino no necesita nada. En la línea de comandos, <code>--move-unidentified</code> los envía todos.</li>
  <li><b>Copiar</b>: los originales quedan exactamente como están, y las copias reciben los nombres nuevos. Portadas, <code>.nfo</code>, listas y etiquetas grabadas van a las copias. Las listas <code>.cue</code>/<code>.m3u</code> copiadas junto pasan a citar las copias; las originales no cambian. La fecha de modificación de cada archivo se mantiene en su copia.</li>
  <li>Las carpetas que queden vacías en el origen se borran, pero solo las que están dentro de la carpeta que usted agregó: ella misma, y las de fuera, quedan.</li>
  <li><b>Mover</b> a otro disco: el archivo se copia y solo se borra del disco de origen cuando la copia está completa y verificada.</li>
  <li>Durante la copia aparecen el progreso y el botón <b>Detener</b>: lo que ya se copió queda (y se puede deshacer), y el resto queda como estaba.</li>
  <li>Cada copia se hace con un nombre provisional y solo recibe el nombre final cuando está entera; si el programa se cierra a mitad, la copia a medias se borra al abrirlo de nuevo. Nada se sobrescribe: un nombre que ya existe en el destino aparece como conflicto.</li>
  <li><b>Deshacer</b> una copia borra las copias creadas, pero solo las que siguen como Renome las dejó. Una copia que usted editó después queda, y el aviso dice cuáles. Deshacer un movimiento trae los archivos de vuelta, incluso desde otro disco.</li>
</ul>
<p><b>Limitaciones</b>: no se comprueba antes el espacio libre en el destino; si se acaba, los archivos que no quepan fallan (sin dejar nada a medias) y aparecen en la lista de errores. Copiar muchos archivos grandes lleva el tiempo del disco: Renome no acelera la copia. Las carpetas agregadas como elementos se copian o mueven enteras.</p>
<h4>Historial</h4>
<p>Cada renombrado queda registrado en el <b>Historial</b>, incluso después de cerrar el programa. Allí puede:</p>
<ul>
  <li><b>Deshacer</b>: recupera los nombres anteriores. Mientras deshace, una barra muestra cuánto falta (las canciones cuyas etiquetas vuelven y, después, los archivos que vuelven de otro disco), con el botón <b>Detener</b>. Detenido, lo que ya volvió queda así y el resto sigue en el Historial, para deshacer después. Limitación: un archivo grande que vuelve de otro disco termina antes de detenerse.</li>
  <li><b>Reintentar</b>: aparece cuando parte del deshacer falló (por ejemplo, un archivo se movió después). Devuelva el archivo a su sitio e inténtelo de nuevo.</li>
  <li><b>✕</b>: borra la entrada del historial. Los archivos no cambian, pero ese renombrado ya no se podrá deshacer.</li>
  <li><b>Vaciar historial</b>: borra todas las entradas de una vez, con el mismo efecto.</li>
</ul>
<p class="tip"><kbd>Ctrl</kbd>+<kbd>Z</kbd> deshace cambios en la <i>lista</i> (añadir, quitar, mover, editar nombre). Para deshacer un renombrado ya hecho, use el Historial.</p>
<p>Si se cierra el programa o se apaga el equipo en medio de un renombrado (o de un deshacer), la próxima vez que Renome se abra termina con seguridad: los archivos que aún tenían un nombre temporal recuperan el nombre de antes, los que ya se habían renombrado entran en el <b>Historial</b>, para deshacerlos si quiere, y los que un deshacer ya había devuelto salen de él. No se pierde ningún archivo.</p>
`,
  },
  {
    id: "recipes",
    title: "Recetas",
    html: `
<h4>Fotos con la fecha en que se tomaron</h4>
<p>Insertar → Fecha en que se tomó la foto, formato <code>%Y-%m-%d %H.%M.%S </code>, al inicio.</p>
${ex("IMG_1234.jpg", "2024-07-15 14.32.10 IMG_1234.jpg")}
<h4>Numerar fotos de varias carpetas</h4>
<p>Añada las carpetas (con subcarpetas). Numerar → plantilla <code>{carpeta} {n}</code>, 3 dígitos, reiniciar en cada carpeta.</p>
${ex("Playa/IMG_0001.jpg", "Playa/Playa 001.jpg")}
<h4>Limpiar nombres de episodios</h4>
<p>Reemplazar texto <code>.</code> por un espacio (Nombre sin extensión), luego Quitar fragmento desde el texto <code> 720p</code> hasta el final.</p>
${ex("Serie.S01E02.720p.WEB.mkv", "Serie S01E02.mkv")}
<h4>Unificar extensiones</h4>
<p>Extensión → minúsculas. Añada Extensión → Definir <code>jpg</code> con el filtro <code>*.jpeg</code> para unificarlas.</p>`,
  },
  {
    id: "shortcuts",
    title: "Atajos de teclado",
    html: `
<table>
  <tr><td><kbd>Ctrl</kbd>+<kbd>Enter</kbd></td><td>Renombrar (funciona incluso escribiendo en una regla)</td></tr>
  <tr><td><kbd>Ctrl</kbd>+<kbd>Z</kbd></td><td>Deshacer el último cambio en la lista</td></tr>
  <tr><td><kbd>Ctrl</kbd>+<kbd>O</kbd></td><td>Añadir archivos</td></tr>
  <tr><td><kbd>F2</kbd></td><td>Editar el nuevo nombre del archivo seleccionado</td></tr>
  <tr><td><kbd>↑</kbd> <kbd>↓</kbd> <kbd>Inicio</kbd> <kbd>Fin</kbd></td><td>Moverse por la lista de archivos y seleccionar (llegue a ella con <kbd>Tab</kbd> o un clic); con <kbd>Mayús</kbd>, amplía la selección</td></tr>
  <tr><td><kbd>Supr</kbd></td><td>Quitar los seleccionados de la lista</td></tr>
  <tr><td><kbd>Ctrl</kbd>+<kbd>A</kbd></td><td>Seleccionar todos</td></tr>
  <tr><td><kbd>F1</kbd></td><td>Abrir esta ayuda</td></tr>
  <tr><td><kbd>Esc</kbd></td><td>Cerrar ventana o menú</td></tr>
</table>
<p>En macOS, use <kbd>⌘</kbd> en lugar de <kbd>Ctrl</kbd>.</p>`,
  },
  {
    id: "options",
    title: "Opciones",
    html: `
<p>El engranaje abre las opciones, divididas en <b>General</b>, <b>Renombrado</b>, <b>Búsquedas en línea</b>, <b>Cuentas y claves</b> (cada servicio con clave muestra <b>configurado</b>, y el menú cuenta cuántos están listos) y <b>Atajos</b>:</p>
<ul>
  <li><b>Idioma</b> y <b>Tema</b> (claro, oscuro o del sistema).</li>
  <li><b>Tamaño del texto</b>: <b>Normal</b>, <b>Grande</b> (15% mayor) o <b>Mayor</b> (30% mayor). Toda la ventana crece en la misma proporción, como el zoom de un navegador; en una pantalla pequeña, agrande también la ventana.</li>
  <li><b>Recordar las reglas al cerrar el programa</b>.</li>
  <li><b>Incluir archivos ocultos al añadir carpetas</b>.</li>
  <li><b>Buscar versiones nuevas al abrir</b> (activado por defecto): Renome consulta su página en GitHub y, si hay versión nueva, muestra en el pie <b>Versión … disponible</b>. En el AppImage, en Windows y en macOS, el botón la descarga, comprueba la firma del proyecto (un archivo alterado por el camino se descarta y no se instala nada), la instala y vuelve a abrir el programa. Con <code>.deb</code> o <code>.rpm</code>, el botón abre la página de la versión para descargar el paquete. En el Flatpak la opción no aparece: Flatpak lo actualiza. Limitación: en Windows y macOS Renome no está firmado por Microsoft ni por Apple, así que el sistema puede mostrar un aviso como en la primera instalación; y en macOS, con claves guardadas en Opciones, la primera apertura de cada versión nueva pide la contraseña del Mac para que Renome lea las claves (elija <b>Permitir siempre</b>).</li>
  <li><b>Pedir confirmación antes de renombrar</b>.</li>
  <li><b>Si dos archivos quedan con el mismo nombre, añadir (2), (3)…</b> (desactivado por defecto): en lugar de que ambos aparezcan como problema y no se renombren, el primero conserva el nombre y los demás reciben <code> (2)</code>, <code> (3)</code>… antes de la extensión. También vale para un nombre que otro archivo de la carpeta ya tiene y conserva. Las copias idénticas halladas por <b>Archivos idénticos</b> siguen marcadas como copias.</li>
  <li><b>Desactivar las reglas después de renombrar</b>.</li>
  <li><b>Avisar sobre nombres que Windows no acepta</b>: caracteres como <code>:</code> y <code>?</code>, punto o espacio al final, y nombres reservados como <code>CON</code> y <code>NUL</code>. Útil para archivos que van a Windows. En un pendrive o disco formateado para Windows (FAT, exFAT), esos nombres no se aceptan de ninguna manera: allí son un error, con o sin esta opción.</li>
  <li><b>Búsquedas en línea: guardar las respuestas durante</b> 1 día, 7 días (lo predeterminado), 30 días, 6 meses, o no guardar. Las respuestas de TMDB, MusicBrainz, AcoustID, Discogs, Open Library, Grand Comics Database, Comic Vine, Metron, MangaDex, AniList y MangaUpdates se guardan en el disco; buscar de nuevo los mismos archivos es instantáneo y no gasta los límites de los servicios (el GCD sin cuenta acepta solo unas 30 consultas por hora). TMDB solo permite guardarlas hasta 6 meses, las de AniList se guardan 7 días como mucho (sus términos no permiten hacer una copia de sus datos) y las de Discogs valen solo 6 horas, sea cual sea la elección. Las claves y contraseñas no se guardan con ellas. <b>Vaciar</b> las borra todas y muestra cuánto ocupan. Limitación: una serie aún en emisión, una serie de cómics en curso o una corrección hecha en un catálogo solo aparecen cuando vence la respuesta guardada; para verlas ya, vacíe.</li>
  <li><b>TMDB</b>, <b>Google Books</b>, <b>Comic Vine</b>, <b>Metron</b>, <b>Grand Comics Database</b> y <b>Discogs</b>: las claves, los tokens y la cuenta que usan las reglas de película, serie, libro, cómic y música; cada uno tiene un botón <b>Probar</b>.</li>
  <li><b>Servidor multimedia</b> (pestaña propia; Jellyfin, Emby o Plex, uno o más): con la dirección y la clave (en Plex, el token), <b>Leer las bibliotecas</b> trae las carpetas de cada biblioteca del servidor (las colecciones y listas que arma el propio servidor no aparecen: no son carpetas de archivos). Cuando la misma ruta existe en este equipo, la carpeta queda lista; cuando el servidor la ve con otra ruta (en un contenedor o en otro equipo), elija aquí la misma carpeta. Desmarque las carpetas de las que no quiere avisar. Tras renombrar o deshacer, Renome toma las carpetas de donde salieron los archivos y adonde fueron y, de las que están dentro de esas bibliotecas, avisa solo de ellas al servidor, con la ruta que este usa; las vuelve a revisar y los archivos aparecen con el nombre nuevo. Los archivos fuera de las bibliotecas no generan aviso. El pie dice cuántas carpetas se avisaron. Solo se envían el pedido y la ruta de las carpetas. Limitaciones: si el servidor rechaza el aviso por carpeta, se revisa la biblioteca entera; y un servidor con certificado propio (https casero) no se acepta: use su dirección <code>http://</code> de la red local. Una biblioteca creada después en el servidor solo entra con <b>Leer de nuevo</b>.</li>
  <li>Las claves, el token y la contraseña quedan solo en este equipo, <b>cifrados en el almacén de contraseñas del sistema</b> (el Llavero de GNOME o la Cartera de KDE en Linux, el Administrador de credenciales en Windows, el Llavero en macOS), no en el archivo de opciones. Limitación: un sistema sin almacén de contraseñas (algunas instalaciones mínimas de Linux) no tiene dónde cifrarlos; entonces quedan en el archivo de opciones, sin cifrar, y las Opciones lo avisan. El almacén los protege de quien lee los archivos del disco, no de otro programa abierto en su propia sesión.</li>
  <li>Cuando el almacén está bloqueado (por ejemplo, con inicio de sesión automático en Linux), el sistema pide su contraseña; el programa se abre igual, y las claves aparecen después de desbloquearlo. En macOS, como Renome no está firmado por Apple, el sistema puede preguntar si puede usar el Llavero, de nuevo con cada versión nueva; elija <b>Permitir siempre</b>. Si se niega el acceso (o el almacén no se desbloquea), las claves guardadas allí no se borran ni se reemplazan: las Opciones lo avisan y tienen un botón <b>Intentar de nuevo</b>.</li>
</ul>
<p>Las opciones se guardan en <code>~/.config/renome</code> (Linux), <code>%APPDATA%\\renome</code> (Windows) o <code>~/Library/Application Support/renome</code> (macOS). El historial está en <code>~/.local/share/renome/history</code> en Linux y en la misma carpeta de las opciones en los demás sistemas. Las respuestas guardadas de las búsquedas están en <code>~/.cache/renome/answers</code> (Linux), <code>%LOCALAPPDATA%\\io.github.rafaellgc.Renome\\cache\\answers</code> (Windows) o <code>~/Library/Caches/renome/answers</code> (macOS).</p>`,
  },
  {
    id: "cli",
    title: "Línea de comandos",
    html: `
<p>Todo lo que hace la ventana también se puede hacer desde la terminal, con <code>renome-cli</code>: las mismas reglas, las mismas búsquedas, las mismas Opciones, claves, conjuntos guardados y el mismo Historial. Lo renombrado desde la terminal se puede deshacer en la ventana, y al revés.</p>
<p>Este capítulo también es para quien nunca ha usado una terminal. Tiene cuatro partes: esta (cómo abrir el programa y dar los primeros pasos), <b>Línea de comandos: renombrar</b> (las reglas y todas las opciones de <code>preview</code> y <code>apply</code>, cada una con un ejemplo), <b>Línea de comandos: los otros comandos</b> (Historial, conjuntos, Opciones, claves y el resto, con todos los subcomandos) y <b>Línea de comandos: scripts y limitaciones</b>.</p>
<h4>Dónde está</h4>
<ul>
  <li><b>Linux, paquete .deb o .rpm</b>: <code>renome-cli</code>, ya en la ruta del sistema.</li>
  <li><b>AppImage</b>: <code>./Renome.AppImage cli …</code> (la palabra <code>cli</code> antes del comando).</li>
  <li><b>Flatpak</b>: <code>flatpak run --command=renome-cli io.github.rafaellgc.Renome …</code></li>
  <li><b>Windows</b>: <code>renome-cli.exe</code>, en la carpeta donde se instaló Renome (normalmente <code>%LOCALAPPDATA%\\Renome</code>). Al instalar, el instalador pregunta si añadir esa carpeta al <code>PATH</code> del usuario, para llamarlo desde cualquier carpeta (vale para las terminales abiertas después); las actualizaciones mantienen la respuesta y desinstalar quita la carpeta de nuevo. Para cambiar de idea, instale de nuevo y responda otra vez.</li>
  <li><b>macOS</b>: <code>/Applications/Renome.app/Contents/MacOS/renome-cli</code>. Para llamarlo solo por el nombre: <code>sudo mkdir -p /usr/local/bin &amp;&amp; sudo ln -s /Applications/Renome.app/Contents/MacOS/renome-cli /usr/local/bin/renome-cli</code>.</li>
</ul>
<h4>Cómo leer los ejemplos</h4>
<ul>
  <li>La línea que empieza con <code>$</code> es lo que usted escribe (sin el <code>$</code>) y termina con <kbd>Enter</kbd>. Las líneas de abajo, con sangría, son la respuesta del programa, copiada de una ejecución real.</li>
  <li>En los ejemplos el programa se llama <code>renome-cli</code>. Si el suyo es el AppImage, el Flatpak o el de macOS, cambie ese nombre por la forma de la lista de arriba.</li>
  <li><code>.</code> significa "la carpeta donde está la terminal". Para ir a una carpeta, use <code>cd</code>: <code>cd ~/Fotos</code> (en Windows PowerShell: <code>cd $HOME\\Fotos</code>). Un nombre con espacio va entre comillas: <code>cd "Mis Fotos"</code>. Consejo: escriba el comienzo de un nombre y pulse <kbd>Tab</kbd> para que la terminal lo complete; <kbd>↑</kbd> trae de vuelta el comando anterior.</li>
  <li>Las reglas van entre comillas simples (<code>-r 'replace:find=_,replace= '</code>) para que la terminal no toque <code>$</code>, <code>*</code> ni <code>\\</code>. En Windows, use <b>PowerShell</b>, donde las comillas simples también valen (en el antiguo Símbolo del sistema, no).</li>
  <li>Para abreviar, los ejemplos usan pocos archivos de prueba y muestran la lista entera que escribió el programa. La suya tendrá sus archivos.</li>
</ul>
<h4>Primer paseo: ver, renombrar, deshacer</h4>
<p><b>1. Ver qué pasaría.</b> <code>preview</code> muestra el nombre actual y el nuevo y <b>no cambia nada</b>. Aquí la regla cambia el <code>_</code> por un espacio:</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= '", "~/Fotos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  informe_final_v2.txt → informe final v2.txt\n4 archivos · 3 modificados · 1 sin cambio")}
<p>La última línea cuenta: 4 archivos en la carpeta, 3 cambiarían y 1 ya está bien. Los que no cambian quedan ocultos; <code>--all</code> los muestra todos:</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= ' --all", "~/Fotos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  ficha.pdf\n  informe_final_v2.txt → informe final v2.txt\n4 archivos · 3 modificados")}
<p><b>2. Renombrar de verdad.</b> <code>apply</code> usa los mismos argumentos, muestra la lista y <b>pregunta</b> antes. Responda <code>s</code> y <kbd>Enter</kbd> para renombrar; solo <kbd>Enter</kbd> (o <code>n</code>) cancela:</p>
${cmd("renome-cli apply . -r 'replace:find=_,replace= '", "~/Fotos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  informe_final_v2.txt → informe final v2.txt\n4 archivos · 3 modificados · 1 sin cambio\n¿Renombrar? [s/N] s\n3 archivos renombrados")}
<p><b>3. Revisar el Historial.</b> Cada renombrado queda registrado. El primer número es el <b>ID</b> de la entrada; después vienen la fecha, cuántos archivos y, si es el caso, <code>deshecho</code>:</p>
${cmd("renome-cli history", "20261127-093015-482-31207  2026-11-27 09:30:15  3 archivos  ")}
<p><b>4. Deshacer.</b> <code>undo</code> solo deshace el último renombrado:</p>
${cmd("renome-cli undo", "3 archivos restaurados")}
${cmd("renome-cli history", "20261127-093015-482-31207  2026-11-27 09:30:15  3 archivos  deshecho")}
<p>Listo: ya sabe lo esencial. El resto del capítulo explica cada regla, cada opción y cada comando.</p>
<h4>Consejos para quien empieza</h4>
<ul>
  <li><b>Solo cuatro comandos tocan sus archivos</b>: <code>apply</code>, <code>undo</code>, <code>rom rename</code> y <code>duplicates --trash</code> (que envía a la Papelera). Todos los demás solo leen o cambian los ajustes de Renome. <code>preview</code> siempre es seguro: úselo sin miedo hasta que la lista quede como usted quiere.</li>
  <li>¿Escribió algo mal? El programa dice qué, y no se renombra nada. Vea <b>Cuando el comando da error</b>, en la parte "renombrar".</li>
  <li><code>renome-cli --help</code> lista los comandos; <code>renome-cli COMANDO --help</code> (por ejemplo <code>renome-cli history --help</code>) lista las opciones del comando; <code>renome-cli history show --help</code> las del subcomando.</li>
  <li><kbd>Ctrl</kbd>+<kbd>C</kbd> detiene lo que esté corriendo (vea "Búsquedas en línea" en la próxima parte).</li>
  <li><code>renome-cli manual</code> muestra el índice de este manual en la terminal; <code>renome-cli manual cli</code> abre este capítulo; <code>renome-cli manual r-number</code> (o <code>number</code>), la regla de numerar.</li>
</ul>
<h4>Los comandos, en resumen</h4>
<table>
  <tr><td><code>preview</code>, <code>apply</code></td><td>muestran / hacen el renombrado, el movimiento o la copia. Parte "renombrar".</td></tr>
  <tr><td><code>rules</code></td><td>lista los tipos de regla y las opciones de cada una</td></tr>
  <tr><td><code>undo [ID]</code></td><td>deshace el último renombrado, o el del ID</td></tr>
  <tr><td><code>history</code></td><td>lista (<code>list</code>), muestra (<code>show ID</code>), borra una (<code>delete ID</code>) o todas (<code>clear</code>) las entradas del Historial</td></tr>
  <tr><td><code>sets</code></td><td>conjuntos de reglas guardados: <code>list</code>, <code>show</code>, <code>save</code>, <code>export</code>, <code>import</code>, <code>rename</code>, <code>delete</code></td></tr>
  <tr><td><code>options</code></td><td>lee y cambia las Opciones: <code>list</code>, <code>get</code>, <code>set</code>, <code>reset</code></td></tr>
  <tr><td><code>keys</code></td><td>claves y cuentas de los servicios, en el almacén de contraseñas: <code>list</code>, <code>set</code>, <code>delete</code>, <code>test</code></td></tr>
  <tr><td><code>servers</code></td><td>servidores de medios: <code>list</code>, <code>add</code>, <code>remove</code>, <code>libraries</code>, <code>pair</code>, <code>on</code>, <code>off</code>, <code>test</code></td></tr>
  <tr><td><code>duplicates CARPETAS</code></td><td>copias idénticas, la misma canción u obra repetida, fotos parecidas</td></tr>
  <tr><td><code>rom scan|rename CARPETAS</code></td><td>ROMs e imágenes de disco: identifica por contenido con sus DAT y renombra</td></tr>
  <tr><td><code>rom rebuild CARPETAS --to DESTINO | verify CARPETAS | fixdat CARPETAS | mkdat CARPETA | diff ANTIGUO NUEVO</code></td><td>DAT de lo que falta, DAT de una carpeta, qué cambió entre dos DAT (las herramientas de la tarjeta).</td></tr>
  <tr><td><code>update</code></td><td>busca la versión nueva (<code>check</code>) o la instala (<code>install</code>)</td></tr>
  <tr><td><code>manual [CAPÍTULO]</code></td><td>este manual, en la terminal</td></tr>
  <tr><td><code>cache</code></td><td>tamaño (<code>size</code>) y limpieza (<code>clear</code>) de las respuestas guardadas</td></tr>
  <tr><td><code>completions SHELL</code></td><td>el complemento con <kbd>Tab</kbd> para bash, zsh, fish, PowerShell o elvish</td></tr>
</table>
<p>Los mensajes siguen el idioma de las Opciones; <code>--lang pt</code> (o <code>en</code>, <code>es</code>) lo cambia solo esta vez.</p>`,
  },
  {
    id: "cli-rename",
    title: "Línea de comandos: renombrar",
    sub: true,
    html: `
<p>Es lo que hace la ventana con la lista de archivos y las reglas: <code>renome-cli preview RUTAS… -r REGLA</code> muestra, <code>renome-cli apply RUTAS… -r REGLA</code> renombra. Las <b>rutas</b> son archivos y carpetas (una carpeta entra con sus subcarpetas). <code>apply</code> muestra la lista y pregunta antes; <code>--yes</code> no pregunta, pero avisa, como la ventana, de las carpetas viejas que quedan con restos y de los anuncios que van a la Papelera (y también cuando el lector elegido no abre el formato del libro electrónico).</p>
<h4>Escribir una regla</h4>
<p>Cada <code>-r</code> es una regla: <code>-r TIPO:opción=valor,opción=valor</code>. El <b>tipo</b> va primero, luego dos puntos, luego las opciones separadas por comas. Vea los tipos con <code>renome-cli rules</code>:</p>
${cmd("renome-cli rules", "Reglas (renome-cli rules TIPO muestra las opciones):\n  replace      Reemplazar texto\n  regex        Expresión regular\n  rearrange    Reorganizar partes\n  list         Nombres de una lista\n  case         Mayúsculas / minúsculas\n  insert       Insertar\n  number       Numerar\n  remove       Quitar caracteres\n  convert      Convertir caracteres\n  removeRange  Quitar fragmento\n  charAt       Carácter en posición\n  extension    Extensión\n  movie        Película\n  series       Serie\n  music        Música\n  book         Libro\n  comic        Cómic\n  photo        Foto\n  subtitle     Subtítulo")}
<p>Y las opciones de un tipo con <code>renome-cli rules TIPO</code>; cada opción trae el nombre (en inglés, igual en cualquier idioma), lo que hace, los valores aceptados y el <b>valor por defecto</b>, que vale cuando no la escribe:</p>
${cmd("renome-cli rules number", "Numerar (number)\n\nOpciones:\n  template\n      Plantilla\n      {n} número · {nombre} nombre actual · {carpeta} nombre de la carpeta\n      plantilla con {claves} · por defecto: {nombre} {n}\n  start\n      Inicio\n      número entero · por defecto: 1\n  step\n      Paso\n      número entero · por defecto: 1\n  digits\n      Dígitos\n      número entero 0…12 · por defecto: 2\n  perFolder\n      Reiniciar la numeración en cada carpeta\n      sí/no · por defecto: no\n  pairs\n      Mismo nombre con otra extensión cuenta como uno\n      Un video y sus subtítulos (pelicula.mkv, pelicula.es.srt) o una foto y su RAW reciben el mismo número o la misma línea.\n      sí/no · por defecto: yes\n\nToda regla acepta también only=FILTRO (solo en archivos) y off (desactivada).")}
<ul>
  <li><b>Solo el tipo</b> usa todo por defecto: <code>-r case</code> es "mayúsculas / minúsculas" en el modo por defecto (Título inteligente).</li>
  <li><b>Sí/no</b>: escriba <code>yes</code> o <code>no</code> (también valen <code>sí</code>, <code>true</code>, <code>false</code>, <code>1</code> y <code>0</code>).</li>
  <li><b>Texto con coma, o con espacio al principio o al final</b>: póngalo entre comillas dobles <i>dentro</i> de la regla, como <code>find="a,b"</code>. Un espacio en medio del texto no necesita comillas.</li>
</ul>
${cmd("renome-cli preview . -r 'replace:find=\"a,b\",replace=x'", "~/Fotos\n  a,b.txt → x.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r 'replace:find=\" \",replace=_'", "~/Fotos\n  uno dos tres.txt → uno_dos_tres.txt\n1 archivo · 1 modificado")}
<p>Varias reglas: repita el <code>-r</code>. Corren <b>en el orden en que las escribe</b>, y cada una ve el resultado de la anterior. Aquí la primera cambia <code>_</code> por espacio y la segunda arregla las mayúsculas:</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= ' -r case", "~/Fotos\n  IMG_0001.jpg → Img 0001.jpg\n  IMG_0002.jpg → Img 0002.jpg\n  ficha.pdf → Ficha.pdf\n  informe_final_v2.txt → Informe Final V2.txt\n4 archivos · 4 modificados")}
<p>Todo tipo de regla acepta además dos opciones extra:</p>
<ul>
  <li><code>only=FILTRO</code>: la regla solo actúa en los archivos que coinciden con el filtro (el mismo de la lista de la ventana: <code>*.mp4</code>, <code>&gt;40MB</code>, <code>-trailer</code>…). Los otros pasan por ella sin cambiar.</li>
  <li><code>off</code>: deja la regla apagada, como el interruptor de la ventana. Útil para guardar una regla en un conjunto sin usarla.</li>
</ul>
${cmd("renome-cli preview . -r 'replace:find=Clase,replace=Lección,only=*.mp4'", "~/Clases\n  Clase 01 - Intro.mp4 → Lección 01 - Intro.mp4\n  Clase 02 - Basico.mp4 → Lección 02 - Basico.mp4\n  Clase 03 - Final.mp4 → Lección 03 - Final.mp4\n4 archivos · 3 modificados · 1 sin cambio")}
${cmd("renome-cli preview . -r 'replace:find=Clase,replace=Lección,off'", "3 archivos · 0 modificados")}
<p>De dónde vienen las reglas (use una forma o combínelas; valen en el orden en que aparecen):</p>
<table>
  <tr><td><code>-r 'replace:find=_,replace= '</code></td><td>una regla escrita en el momento (repetible)</td></tr>
  <tr><td><code>--set "Mis series"</code></td><td>un conjunto guardado (vea <code>sets</code>, en la próxima parte)</td></tr>
  <tr><td><code>--rules reglas.json</code></td><td>un archivo de reglas exportado por la ventana; <code>-</code> lee de la entrada de la terminal</td></tr>
  <tr><td><code>--saved</code></td><td>las reglas que la ventana recordó al cerrarse</td></tr>
</table>
<h4>Cuando el comando da error</h4>
<p>Un error de escritura nunca renombra nada: el programa dice qué no entendió y sale con el código <code>3</code>.</p>
${cmd("renome-cli preview . -r replace_text:find=a", "Error: Regla desconocida: replace_text (vea renome-cli rules)")}
${cmd("renome-cli preview . -r replace:search=a", "Error: La regla replace no tiene la opción search (vea renome-cli rules replace)")}
${cmd("renome-cli preview . -r number:digits=many", "Error: Valor inválido para number.digits: many (se esperaba: número entero 0…12)")}
${cmd("renome-cli preview .", "Error: Ninguna regla: use -r, --set, --rules o --saved.")}
<h4>Las reglas de texto, una por una</h4>
<p>Cada regla de abajo tiene un ejemplo; el capítulo de la regla (<code>renome-cli manual replace</code>, por ejemplo) explica las opciones con más calma. Todas aceptan <code>target=name</code> (solo el nombre, el valor por defecto), <code>target=ext</code> (solo la extensión) o <code>target=full</code> (nombre y extensión), cuando la regla tiene esa opción.</p>
<p><b>Sustituir texto</b> (<code>replace</code>): <code>find</code> es lo que buscar, <code>replace</code> lo que poner en su lugar, <code>caseSensitive=yes</code> distingue mayúsculas, <code>firstOnly=yes</code> cambia solo la primera aparición.</p>
${cmd("renome-cli preview . -r 'replace:find=_,replace= '", "~/Fotos\n  informe_final_v2.txt → informe final v2.txt\n2 archivos · 1 modificado · 1 sin cambio")}
${cmd("renome-cli preview . -r replace:find=jpg,replace=jpeg,target=ext", "~/Fotos\n  Foto Playa.jpg → Foto Playa.jpeg\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r replace:find=A,replace=x,caseSensitive=yes,firstOnly=yes", "~/Fotos\n  ARQ2.txt → xRQ2.txt\n2 archivos · 1 modificado · 1 sin cambio")}
<p><b>Expresión regular</b> (<code>regex</code>): como la anterior, pero <code>pattern</code> es un patrón. En el texto nuevo, <code>$1</code>, <code>$2</code>… son los trozos entre paréntesis (y no <code>\\1</code>). Entre comillas simples, la terminal no toca el <code>$</code>.</p>
${cmd("renome-cli preview . -r 'regex:pattern=^Clase (\\d+) - (.*)$,replace=$2 ($1)'", "~/Clases\n  Clase 01 - Intro.mp4 → Intro (01).mp4\n  Clase 02 - Basico.mp4 → Basico (02).mp4\n  Clase 03 - Final.mp4 → Final (03).mp4\n3 archivos · 3 modificados")}
${cmd("renome-cli preview . -r 'regex:pattern=\\d+,replace=#'", "~/Clases\n  Clase 01 - Intro.mp4 → Clase # - Intro.mp4\n  Clase 02 - Basico.mp4 → Clase # - Basico.mp4\n  Clase 03 - Final.mp4 → Clase # - Final.mp4\n3 archivos · 3 modificados")}
<p><b>Reorganizar partes</b> (<code>rearrange</code>): corta el nombre en las partes separadas por <code>separator</code> y las monta en el orden de <code>order</code> (números de las partes).</p>
${cmd("renome-cli preview . -r 'rearrange:separator= - ,order=2 1'", "~/Clases\n  Clase 01 - Intro.mp4 → Intro Clase 01.mp4\n  Clase 02 - Basico.mp4 → Basico Clase 02.mp4\n  Clase 03 - Final.mp4 → Final Clase 03.mp4\n3 archivos · 3 modificados")}
<p><b>Nombres de una lista</b> (<code>list</code>): el 1.er archivo recibe la 1.ª línea de <code>names</code>, el 2.º la 2.ª, y así sucesivamente. Separe las líneas con <code>\\n</code>. Vale el orden de la lista (vea <code>--sort</code>).</p>
${cmd("renome-cli preview . -r 'list:names=Introducción\\nPrimeros pasos\\nCierre'", "~/Clases\n  Clase 01 - Intro.mp4 → Introducción.mp4\n  Clase 02 - Basico.mp4 → Primeros pasos.mp4\n  Clase 03 - Final.mp4 → Cierre.mp4\n3 archivos · 3 modificados\n3 nombres para 3 archivos")}
<p><b>Mayúsculas / minúsculas</b> (<code>case</code>), con <code>mode</code>: <code>lower</code>, <code>upper</code>, <code>sentence</code> (solo la 1.ª letra), <code>title</code> (cada palabra) o <code>titleSmart</code> (el valor por defecto: como <code>title</code>, pero las palabras cortas de enlace — de, la, y, of, the… — quedan en minúsculas, salvo al comienzo del nombre). En cualquier modo, <code>keepWords=SWAT,USA</code> mantiene esas palabras como están escritas.</p>
${cmd("renome-cli preview . -r case:mode=upper", "~/Fotos\n  informe económico.txt → INFORME ECONÓMICO.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r case:mode=lower", "~/Fotos\n  INFORME ECONÓMICO.TXT → informe económico.TXT\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r case:mode=sentence", "~/Fotos\n  uno dos tres.txt → Uno dos tres.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r case:mode=title", "~/Fotos\n  uno dos tres.txt → Uno Dos Tres.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r case:mode=upper,target=ext", "~/Fotos\n  Foto Playa.jpg → Foto Playa.JPG\n1 archivo · 1 modificado")}
<p><b>Insertar</b> (<code>insert</code>): pone un texto (<code>source=text</code>, con <code>text=</code>) o una fecha/nombre (<code>source=now</code> la fecha de hoy, <code>modified</code> la de modificación del archivo, <code>taken</code> la de la foto, <code>folder</code> el nombre de la carpeta) en el lugar dado por <code>at</code>: <code>start</code>, <code>end</code> (antes de la extensión), <code>index</code> (en la posición <code>position</code>, contando desde el comienzo) o <code>fromEnd</code> (contando desde el final). <code>dateFormat</code> elige el formato de la fecha (<code>%Y</code> año, <code>%m</code> mes, <code>%d</code> día, <code>%H</code> hora, <code>%M</code> minuto, <code>%S</code> segundo).</p>
${cmd("renome-cli preview . -r 'insert:text=Curso ,at=start'", "~/Clases\n  Clase 01 - Intro.mp4 → Curso Clase 01 - Intro.mp4\n  Clase 02 - Basico.mp4 → Curso Clase 02 - Basico.mp4\n  Clase 03 - Final.mp4 → Curso Clase 03 - Final.mp4\n3 archivos · 3 modificados")}
${cmd("renome-cli preview . -r insert:text=_v2,at=end", "~/Fotos\n  a1.txt → a1_v2.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r insert:text=X,at=index,position=2", "~/Fotos\n  a1.txt → aX1.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r insert:text=-,at=fromEnd,position=2", "~/Fotos\n  uno dos tres.txt → uno dos tr-es.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r 'insert:source=now,dateFormat=%Y-%m-%d ,at=start'", "~/Fotos\n  a1.txt → 2026-11-27 a1.txt\n1 archivo · 1 modificado")}
<p><b>Numerar</b> (<code>number</code>): <code>template</code> usa <code>{n}</code> (el número), <code>{nombre}</code> (el nombre actual) y <code>{carpeta}</code>; <code>start</code>, <code>step</code> y <code>digits</code> (cuántos dígitos, con ceros a la izquierda); <code>perFolder=yes</code> reinicia la cuenta en cada carpeta. La numeración sigue el orden de la lista (<code>--sort</code>, <code>--desc</code>).</p>
${cmd("renome-cli preview . -r 'number:template={n}. {nombre}'", "~/Clases\n  Clase 01 - Intro.mp4 → 01. Clase 01 - Intro.mp4\n  Clase 02 - Basico.mp4 → 02. Clase 02 - Basico.mp4\n  Clase 03 - Final.mp4 → 03. Clase 03 - Final.mp4\n3 archivos · 3 modificados")}
${cmd("renome-cli preview . -r 'number:template=Clase {n},start=10,step=5,digits=3'", "~/Clases\n  Clase 01 - Intro.mp4 → Clase 010.mp4\n  Clase 02 - Basico.mp4 → Clase 015.mp4\n  Clase 03 - Final.mp4 → Clase 020.mp4\n3 archivos · 3 modificados")}
<p><b>Quitar caracteres</b> (<code>remove</code>): <code>extraSpaces</code> (espacios repetidos y en los extremos), <code>allSpaces</code>, <code>accents</code>, <code>digits</code>, <code>leadingNumber</code> (el número de pista del comienzo), <code>chars</code> (una lista de caracteres que quitar) y <code>maxLength</code> (corta el nombre a ese tamaño).</p>
${cmd("renome-cli preview . -r remove:extraSpaces=yes", "~/Fotos\n    espacios   de más .txt → espacios de más.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r remove:accents=yes", "~/Fotos\n  informe económico.txt → informe economico.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r remove:chars=-", "~/Clases\n  Clase 01 - Intro.mp4 → Clase 01 Intro.mp4\n  Clase 02 - Basico.mp4 → Clase 02 Basico.mp4\n  Clase 03 - Final.mp4 → Clase 03 Final.mp4\n3 archivos · 3 modificados")}
${cmd("renome-cli preview . -r remove:digits=yes", "~/Clases\n  Clase 01 - Intro.mp4 → Clase - Intro.mp4\n  Clase 02 - Basico.mp4 → Clase - Basico.mp4\n  Clase 03 - Final.mp4 → Clase - Final.mp4\n3 archivos · 3 modificados")}
${cmd("renome-cli preview . -r remove:maxLength=12", "~/Fotos\n  un nombre muy largo de verdad.txt → un nombre mu.txt\n1 archivo · 1 modificado")}
<p><b>Convertir caracteres</b> (<code>convert</code>): <code>mojibake</code> (arregla acentos rotos; activado por defecto), <code>transliterate</code> (otros alfabetos en letras latinas), <code>splitWords</code> (separa palabras pegadas) y <code>webSafe</code> (<code>dash</code> o <code>underscore</code>: solo letras sin acento, números y puntos).</p>
${cmd("renome-cli preview . -r convert:mojibake=yes", "~/Fotos\n  SÃ£o Paulo.txt → São Paulo.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r convert:webSafe=dash", "~/Fotos\n  Café Negro.txt → Cafe-Negro.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r convert:splitWords=yes", "~/Fotos\n  MiViajeDeVacaciones.txt → Mi Viaje De Vacaciones.txt\n1 archivo · 1 modificado")}
<p><b>Quitar tramo</b> (<code>removeRange</code>): desde el punto <code>from</code> (<code>start</code>, <code>position</code> con <code>fromPosition</code>, o <code>text</code> con <code>fromText</code>) hasta el punto <code>to</code> (<code>end</code>, <code>position</code> con <code>toPosition</code>, o <code>text</code> con <code>toText</code>); <code>inclusive=yes</code> se lleva también los textos que delimitan.</p>
${cmd("renome-cli preview . -r 'removeRange:from=text,fromText=Clase ,to=text,toText= - ,inclusive=yes'", "~/Clases\n  Clase 01 - Intro.mp4 → Intro.mp4\n  Clase 02 - Basico.mp4 → Basico.mp4\n  Clase 03 - Final.mp4 → Final.mp4\n3 archivos · 3 modificados")}
${cmd("renome-cli preview . -r removeRange:from=start,to=position,toPosition=6", "~/Clases\n  Clase 01 - Intro.mp4 → 01 - Intro.mp4\n  Clase 02 - Basico.mp4 → 02 - Basico.mp4\n  Clase 03 - Final.mp4 → 03 - Final.mp4\n3 archivos · 3 modificados")}
<p><b>Carácter en posición</b> (<code>charAt</code>): cambia (<code>replace</code>), o quita si <code>replace</code> queda vacío, el carácter de la posición <code>position</code> (<code>fromEnd=yes</code> cuenta desde el final); <code>onlyIf</code> lo hace solo si el carácter es ese.</p>
${cmd("renome-cli preview . -r 'charAt:position=1,replace=#'", "~/Fotos\n  a1.txt → #1.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r charAt:position=1,fromEnd=yes", "~/Fotos\n  uno dos tres.txt → uno dos tre.txt\n1 archivo · 1 modificado")}
<p><b>Extensión</b> (<code>extension</code>), con <code>mode</code>: <code>lower</code>, <code>upper</code>, <code>set</code> (la extensión de <code>value</code>), <code>remove</code> o <code>content</code> (la que el archivo realmente es: un <code>.jpg</code> que es PNG pasa a <code>.png</code>).</p>
${cmd("renome-cli preview . -r extension:mode=lower", "~/Fotos\n  Note.TXT → Note.txt\n  Photo.JPG → Photo.jpg\n2 archivos · 2 modificados")}
${cmd("renome-cli preview . -r extension:mode=set,value=jpg", "~/Fotos\n  other.JPG → other.jpg\n  photo.jpeg → photo.jpg\n2 archivos · 2 modificados")}
${cmd("renome-cli preview . -r extension:mode=remove", "~/Fotos\n  leeme.txt → leeme\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r extension:mode=content", "~/Fotos\n  figura.jpg → figura.png\n1 archivo · 1 modificado")}
<h4>Las reglas que buscan en internet o leen el archivo</h4>
<p>Las de <b>película, serie, música, libro y cómic</b> buscan en los catálogos (TMDB, MusicBrainz, Open Library, Grand Comics Database…) y necesitan las claves que la ventana también pide (<code>renome-cli keys</code>, en la próxima parte). <b>Foto</b> y <b>subtítulo</b> trabajan solo con lo que hay en el archivo y en el nombre, sin internet. En todas, <code>renome-cli rules TIPO</code> lista las opciones con su valor por defecto, y <code>renome-cli manual TIPO</code> trae el capítulo de la regla. Ejemplos de partida:</p>
<ul>
  <li><code>renome-cli preview . -r movie</code>: películas, en la plantilla <code>{título} ({año}) [tmdbid-{id}]</code>. Cambie la plantilla con <code>-r 'movie:template={título} ({año})'</code> (los nombres entre llaves siguen el idioma; <code>renome-cli rules movie</code> muestra cuáles hay).</li>
  <li><code>renome-cli preview . -r 'series:folders=yes'</code>: episodios de serie, con las carpetas de la serie ordenadas.</li>
  <li><code>renome-cli preview . -r music</code>: canciones, por sus etiquetas (y, si el archivo no las tiene, por el sonido).</li>
  <li><code>renome-cli preview . -r book</code>, <code>-r comic</code>: libros y cómics.</li>
  <li><code>renome-cli preview . -r subtitle</code>: subtítulos (convertir, quitar anuncios, ajustar el tiempo).</li>
</ul>
<p>La regla de foto da nombre por la fecha en que se tomó la foto (la del archivo, si no la del nombre) y funciona sin internet:</p>
${cmd("renome-cli preview . -r photo", "~/Fotos\n  IMG_20240315_101530.jpg → 2024-03-15 10.15.30.jpg\n  Screenshot_2023-12-01-08-05-00.png → 2023-12-01 08.05.00.png\n2 archivos · 2 modificados")}
<h4>Todas las opciones de preview y apply</h4>
<p>Las opciones valen para los dos comandos. En cada una, el ejemplo muestra el efecto.</p>
<p><b><code>--filter EXPRESIÓN</code></b>: el filtro de la lista de la ventana; solo lo que muestra se renombra. Acepta nombres (<code>*.mp4</code>), tamaño (<code>&gt;40MB</code>), fecha (<code>=2024</code>, <code>&gt;=2024-06</code>), antigüedad (<code>&lt;7d</code>), carpeta (<code>carpeta:Temporada</code> o <code>folder:…</code>) y <code>-</code> delante para ocultar (<code>-trailer</code>). Vea el capítulo "Lista de archivos". La última línea dice cuántos archivos entraron en el filtro.</p>
${cmd("renome-cli preview . -r case:mode=upper --filter '>1MB'", "~/Fotos\n  grande.bin → GRANDE.bin\n1 de 2 archivos (filtro) · 1 modificado")}
${cmd("renome-cli preview . -r case:mode=upper --filter '*.mp4 -notas'", "~/Fotos\n  Clase 01.mp4 → CLASE 01.mp4\n1 de 3 archivos (filtro) · 1 modificado")}
<p><b><code>--sort ORDEN</code></b> y <b><code>--desc</code></b>: el orden de los archivos (<code>name</code>, <code>new</code>, <code>ext</code>, <code>dir</code>, <code>size</code>, <code>modified</code>), que la numeración y la regla de lista siguen; <code>--desc</code> lo invierte.</p>
${cmd("renome-cli preview . -r 'number:template={n} {nombre}' --sort name --desc", "~/Clases\n  Clase 03 - Final.mp4 → 01 Clase 03 - Final.mp4\n  Clase 02 - Basico.mp4 → 02 Clase 02 - Basico.mp4\n  Clase 01 - Intro.mp4 → 03 Clase 01 - Intro.mp4\n3 archivos · 3 modificados")}
<p><b><code>--hidden</code></b> incluye los archivos ocultos (nombres que empiezan con punto). <b><code>--no-recursive</code></b> no entra en las subcarpetas. Sin él, entran las subcarpetas de las carpetas dadas:</p>
${cmd("renome-cli preview . -r case:mode=upper", "~/Fotos\n  a.txt → A.txt\n~/Fotos/sub\n  b.txt → B.txt\n2 archivos · 2 modificados")}
${cmd("renome-cli preview . -r case:mode=upper --no-recursive", "~/Fotos\n  a.txt → A.txt\n1 archivo · 1 modificado")}
${cmd("renome-cli preview . -r case:mode=upper --hidden", "~/Fotos\n  .secreto.txt → .SECRETO.txt\n  a.txt → A.txt\n2 archivos · 2 modificados")}
<p><b><code>--folders</code></b>: las carpetas dadas entran ellas mismas, para renombrarlas (en vez de lo que hay dentro).</p>
${cmd("renome-cli preview vacaciones --folders -r case:mode=upper", "~/Fotos\n  vacaciones → VACACIONES\n1 archivo · 1 modificado")}
<p><b><code>--name RUTA=NOMBRE</code></b>: da un nombre a mano a un archivo, como escribir en la columna Nombre nuevo. Repetible. Necesita al menos una regla (use <code>off</code> si solo quiere el nombre a mano).</p>
${cmd("renome-cli preview . -r case:mode=upper --name a1.txt=primero.txt", "~/Fotos\n  a1.txt → primero.txt  (a mano)\n  a2.txt → A2.txt\n2 archivos · 2 modificados")}
<p><b><code>--to CARPETA</code></b> mueve los archivos (ya con el nombre nuevo) a la carpeta; <b><code>--copy</code></b>, junto, copia en vez de mover. La carpeta se crea si no existe. Con la regla de películas o la de series, los vídeos que TMDB no identificó se quedan donde están (y la salida dice cuántos); <b><code>--move-unidentified</code></b>, junto, envía también esos.</p>
${cmd("renome-cli preview . -r case:mode=upper --to ~/Organizado", "~/Fotos\n  a.txt → ~/Organizado/A.txt\n  b.txt → ~/Organizado/B.txt\n2 archivos · 2 modificados")}
${cmd("renome-cli apply a.txt --to ~/Copias --copy -r case:mode=upper --yes", "~/Fotos\n  a.txt → ~/Copias/A.txt\n1 archivo · 1 modificado\n1 archivo copiado")}
<p><b><code>--all</code></b> lista también los archivos que no cambian (que normalmente quedan ocultos):</p>
${cmd("renome-cli preview . -r case:mode=upper --all", "~/Fotos\n  B.txt\n  a.txt → A.txt\n2 archivos · 1 modificado")}
<p><b><code>--csv ARCHIVO</code></b> graba la lista en un archivo CSV (el <b>Exportar lista</b> de la ventana), que abre cualquier hoja de cálculo. <b><code>--missing</code></b> lista también lo que falta (episodios, números, pistas, películas de la colección, volúmenes) y <b><code>--missing-csv ARCHIVO</code></b> lo graba en un CSV.</p>
${cmd("renome-cli preview . -r case:mode=upper --csv list.csv", "~/Fotos\n  a.txt → A.txt\nLista exportada\n2 archivos · 1 modificado · 1 sin cambio")}
<p><b><code>--yes</code></b> (<code>-y</code>) no pregunta antes de renombrar. En un script, sin terminal para responder, <code>apply</code> exige <code>--yes</code>:</p>
${cmd("renome-cli apply . -r case:mode=upper", "~/Fotos\n  a.txt → A.txt\n1 archivo · 1 modificado\nError: Sin terminal para preguntar: use --yes para renombrar.")}
<p><b><code>--strict</code></b>: si queda cualquier conflicto (dos archivos con el mismo nombre, un nombre que ya existe…), no renombra <b>nada</b>. Sin él, renombra lo que está bien y deja solo los conflictos. Aquí <code>a1.txt</code> choca con el <code>arq.txt</code> que ya existe:</p>
${cmd("renome-cli apply . -r replace:find=a1,replace=arq -r 'insert:text=_,at=end,only=b1*' --yes", "~/Fotos\n  a1.txt → arq.txt  (Ya existe un archivo con ese nombre)\n  b1.txt → b1_.txt\n3 archivos · 1 modificado · 1 conflicto · 1 sin cambio\n1 archivo renombrado")}
${cmd("renome-cli apply . -r replace:find=a1,replace=arq -r 'insert:text=_,at=end,only=b1*' --strict --yes", "~/Fotos\n  a1.txt → arq.txt  (Ya existe un archivo con ese nombre)\n  b1.txt → b1_.txt\n3 archivos · 1 modificado · 1 conflicto · 1 sin cambio\n1 conflicto: no se renombró nada (--strict).")}
<p><b>Búsquedas dudosas</b>: <code>--choose ask</code> (el valor por defecto en la terminal) muestra los candidatos numerados y espera el número; <code>auto</code> se queda solo con lo que es seguro; <code>skip</code> ni siquiera busca los dudosos. En vez del número, se puede escribir otra búsqueda, como en las ventanas de elección: un enlace o ID del catálogo, o el nombre, con <code>Título 1999</code> en una película, <code>título / autor</code> en un libro, <code>artista / álbum</code> en un álbum y <code>nombre 1999 / editorial</code> en una serie de cómics. <code>--pick RUTA=ID</code> fuerza una elección (<code>tmdb:603</code>, un enlace del catálogo o un título).</p>
<p><b><code>--edit RUTA:CAMPO=VALOR,…</code></b> hace lo que hace la ventana <b>Editar los datos</b>: corrige a mano los datos que la regla lee de un archivo. Los campos cambian con la regla (<code>renome-cli preview --help</code> los lista todos): música <code>title</code>, <code>artist</code>, <code>album</code>, <code>year</code>, <code>track</code>…; libro <code>title</code>, <code>authors</code>, <code>year</code>, <code>isbn</code>…; cómic <code>series</code>, <code>volume</code>, <code>number</code>…; foto <code>date</code>, <code>day</code>, <code>month</code>, <code>year</code>, <code>hour</code>, <code>minute</code>. Ejemplo para un libro: <code>--edit "libro.epub:title=El Título,authors=Fulano; Mengano"</code>. Una foto con la fecha equivocada:</p>
${cmd("renome-cli preview . -r photo --edit 'IMG_20240315_101530.jpg:date=2018-03-27 14:30'", "~/Fotos\n  IMG_20240315_101530.jpg → 2018-03-27 14.30.00.jpg\n1 archivo · 1 modificado")}
<p><b>Parar con <kbd>Ctrl</kbd>+<kbd>C</kbd></b>: durante las búsquedas hace el papel del botón Parar: lo que ya se encontró queda elegido, y el programa pregunta si sigue con eso. Durante el renombrado, se detiene donde está: lo que ya se renombró queda en el Historial (y se puede deshacer), y los pasos siguientes no se hacen. Un segundo <kbd>Ctrl</kbd>+<kbd>C</kbd>, o uno mientras una pregunta espera respuesta, termina en el acto.</p>
<p>Después de renombrar, el resto ocurre como en la ventana: etiquetas y portadas grabadas, archivos <code>.nfo</code>, listas de reproducción, subtítulos descargados, libros convertidos y los servidores de medios avisados (<code>--no-server</code> no avisa).</p>
<h4>Opciones que valen para todos los comandos</h4>
<table>
  <tr><td><code>--lang pt|en|es</code></td><td>idioma de los mensajes, solo esta vez (el valor por defecto es el de las Opciones)</td></tr>
  <tr><td><code>--json</code></td><td>escribe el resultado en JSON, para scripts (parte "scripts y limitaciones")</td></tr>
  <tr><td><code>--color auto|always|never</code></td><td>colores; <code>never</code> (o la variable <code>NO_COLOR</code>) los quita todos</td></tr>
  <tr><td><code>-q</code>, <code>--quiet</code></td><td>menos mensajes: solo los errores</td></tr>
  <tr><td><code>--no-server</code></td><td>no avisa a los servidores de medios después de renombrar</td></tr>
  <tr><td><code>-h</code>, <code>--help</code></td><td>la ayuda del comando</td></tr>
  <tr><td><code>-V</code>, <code>--version</code></td><td>la versión del programa</td></tr>
</table>`,
  },
  {
    id: "cli-commands",
    title: "Línea de comandos: los otros comandos",
    sub: true,
    html: `
<p>Los ejemplos de esta parte se ejecutaron de verdad, en una carpeta de prueba. Los ID y las horas del Historial son solo de ejemplo: los suyos serán otros.</p>
<h4>undo e history: el Historial</h4>
<p>Cada renombrado hecho por <code>apply</code> (o por la ventana) se convierte en una <b>entrada</b> del Historial, con un <b>ID</b> como <code>20261127-093015-482-31207</code> (fecha, hora y un sufijo). Con ella se puede ver lo que se hizo y deshacerlo. Para los ejemplos, dos renombrados seguidos en la misma carpeta:</p>
${cmd("renome-cli apply . -r 'replace:find=_,replace= ' --yes", "~/Fotos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  informe_final_v2.txt → informe final v2.txt\n4 archivos · 3 modificados · 1 sin cambio\n3 archivos renombrados")}
${cmd("renome-cli apply . -r case:mode=upper,target=ext --yes", "~/Fotos\n  IMG 0001.jpg → IMG 0001.JPG\n  IMG 0002.jpg → IMG 0002.JPG\n  ficha.pdf → ficha.PDF\n  informe final v2.txt → informe final v2.TXT\n4 archivos · 4 modificados\n4 archivos renombrados")}
<p><b><code>renome-cli history</code></b> (o <code>history list</code>, que es lo mismo): lista las entradas, de la más nueva a la más vieja. Cada línea tiene el ID, la fecha, cuántos archivos y, si es el caso, <code>deshecho</code>. Es de donde se copia el ID para los otros comandos.</p>
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 archivos  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 archivos  ")}
${cmd("renome-cli history list", "20261127-101244-097-31544  2026-11-27 10:12:44  4 archivos  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 archivos  ")}
<p><b><code>renome-cli history show ID</code></b>: muestra lo que renombró esa entrada, nombre antiguo → nuevo. <b>El ID tiene que ser entero</b>, como aparece en la lista: selecciónelo con el ratón, cópielo y péguelo en el comando. Un número como <code>1</code> no vale:</p>
${cmd("renome-cli history show 20261127-093015-482-31207", "~/Fotos\n  IMG_0001.jpg → IMG 0001.jpg\n  IMG_0002.jpg → IMG 0002.jpg\n  informe_final_v2.txt → informe final v2.txt")}
${cmd("renome-cli history show 1", "Error: No hay ninguna entrada 1 en el Historial.")}
<p><b><code>renome-cli undo</code></b>: deshace el <b>último</b> renombrado que aún no se haya deshecho, devolviendo los nombres antiguos (y devolviendo a su sitio lo que se movió).</p>
${cmd("renome-cli undo", "4 archivos restaurados")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 archivos  deshecho\n20261127-093015-482-31207  2026-11-27 09:30:15  3 archivos  ")}
<p><b><code>renome-cli undo ID</code></b>: deshace una entrada concreta (copie el ID de la lista). Aquí, la más vieja, después de que la más nueva ya se deshizo:</p>
${cmd("renome-cli undo 20261127-093015-482-31207", "3 archivos restaurados")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 archivos  deshecho\n20261127-093015-482-31207  2026-11-27 09:30:15  3 archivos  deshecho")}
<p>Sin nada que deshacer, <code>undo</code> solo lo avisa:</p>
${cmd("renome-cli undo", "Nada que deshacer")}
<p><b>Cuidado con el orden.</b> Deshaga primero la más nueva y después las más viejas. Si una entrada más nueva tocó los mismos archivos y aún no se deshizo, deshacer la más vieja falla, porque los archivos ya no tienen el nombre que ella espera. Aquí, de nuevo dos renombrados seguidos (como al comienzo de esta sección), sin ninguno deshecho:</p>
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 archivos  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 archivos  ")}
${cmd("renome-cli undo 20261127-093015-482-31207", "0 archivos restaurados\nError: IMG 0001.jpg — archivo no encontrado (¿se movió o se borró?)\nError: IMG 0002.jpg — archivo no encontrado (¿se movió o se borró?)\nError: informe final v2.txt — archivo no encontrado (¿se movió o se borró?)")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 archivos  \n20261127-093015-482-31207  2026-11-27 09:30:15  3 archivos  No se pudo deshacer")}
<p>Cuando algo no pudo volver (un archivo se movió, se borró o ya tiene otro nombre), el programa cuenta cuántos volvieron, lista los que fallaron y termina con el código <code>1</code>; la entrada queda marcada <b>No se pudo deshacer</b> en el Historial.</p>
<p><b><code>renome-cli history delete ID</code></b>: borra <b>solo la entrada</b> del Historial. <b>Los archivos quedan como están</b> (con el nombre nuevo) y, sin la entrada, ese renombrado ya no se puede deshacer con el programa. Sirve para limpiar entradas que no va a deshacer más.</p>
${cmd("renome-cli history delete 20261127-093015-482-31207", "Entrada 20261127-093015-482-31207 borrada.")}
${cmd("renome-cli history", "20261127-101244-097-31544  2026-11-27 10:12:44  4 archivos  deshecho")}
<p><b><code>renome-cli history clear</code></b>: borra <b>todas</b> las entradas. Tampoco toca los archivos. No pregunta nada, así que úselo con cuidado.</p>
${cmd("renome-cli history clear", "1 entrada borrada.")}
${cmd("renome-cli history", "El Historial está vacío.")}
<h4>sets: conjuntos de reglas guardados</h4>
<p>Un conjunto es una lista de reglas con un nombre, los mismos <b>Conjuntos</b> de la ventana. Para guardar, escriba las reglas como en <code>apply</code> (con <code>-r</code>, <code>--set</code>, <code>--rules</code> o <code>--saved</code>) y póngale nombre:</p>
${cmd("renome-cli sets save 'Clases del curso' -r 'removeRange:from=text,fromText=Clase ,to=text,toText= - ,inclusive=yes' -r case", "Conjunto Clases del curso guardado, con 2 reglas.")}
<p><code>sets list</code> lista los conjuntos con cuántas reglas tiene cada uno; <code>sets show NOMBRE</code> muestra las reglas en el mismo formato de <code>-r</code> (se pueden copiar y volver a usar):</p>
${cmd("renome-cli sets list", "Clases del curso  2 reglas")}
${cmd("renome-cli sets show 'Clases del curso'", "-r 'removeRange:fromText=\"Clase \",toText=\" - \"'\n-r case")}
<p>Para usar un conjunto, <code>--set NOMBRE</code> en <code>preview</code> o <code>apply</code>:</p>
${cmd("renome-cli preview . --set 'Clases del curso'", "~/Clases\n  Clase 01 - Intro.mp4 → Intro.mp4\n  Clase 02 - Basico.mp4 → Basico.mp4\n  Clase 03 - Final.mp4 → Final.mp4\n3 archivos · 3 modificados")}
<p><code>sets export NOMBRE ARCHIVO</code> graba el conjunto en un archivo JSON, el mismo formato que exporta la ventana; sin el archivo (o con <code>-</code>) escribe en pantalla, para ver o redirigir (<code>… &gt; clases.json</code>). <code>sets import ARCHIVO</code> lee un archivo así y lo guarda como conjunto, con el nombre del archivo (<code>clases.json</code> pasa a ser el conjunto <code>clases</code>). Un archivo de reglas también se puede usar directamente, sin importar, con <code>--rules</code>:</p>
${cmd("renome-cli sets export 'Clases del curso' clases.json")}
${cmd("renome-cli sets export 'Clases del curso'", "[\n  {\n    \"enabled\": true,\n    \"id\": \"s1a21b2c157000\",\n    \"rule\": {\n      \"from\": \"text\",\n      \"fromPosition\": 1,\n      \"fromText\": \"Clase \",\n      \"inclusive\": true,\n      \"to\": \"text\",\n      \"toPosition\": 1,\n      \"toText\": \" - \",\n      \"type\": \"removeRange\"\n    }\n  },\n  {\n    \"enabled\": true,\n    \"id\": \"s1a21b2c157010\",\n    \"rule\": {\n      \"keepWords\": \"\",\n      \"mode\": \"titleSmart\",\n      \"target\": \"name\",\n      \"type\": \"case\"\n    }\n  }\n]")}
${cmd("renome-cli sets import clases.json", "Conjunto clases guardado, con 2 reglas.")}
${cmd("renome-cli preview . --rules clases.json --filter '*.mp4'", "~/Clases\n  Clase 01 - Intro.mp4 → Intro.mp4\n  Clase 02 - Basico.mp4 → Basico.mp4\n  Clase 03 - Final.mp4 → Final.mp4\n3 de 4 archivos (filtro) · 3 modificados")}
<p><code>sets rename NOMBRE NUEVO</code> cambia el nombre y <code>sets delete NOMBRE</code> borra (solo el conjunto guardado; ningún archivo suyo):</p>
${cmd("renome-cli sets rename 'Clases del curso' 'Limpiar clases'", "El conjunto Clases del curso ahora se llama Limpiar clases.")}
${cmd("renome-cli sets list", "clases  2 reglas\nLimpiar clases  2 reglas")}
${cmd("renome-cli sets delete 'Limpiar clases'", "Conjunto Limpiar clases borrado.")}
${cmd("renome-cli sets list", "clases  2 reglas")}
<h4>options: las Opciones del programa</h4>
<p>Las mismas Opciones del engranaje de la ventana. <code>options list</code> muestra todas, con el valor actual y lo que hace cada una. Las marcadas "solo de la ventana" no afectan a la terminal (tema, tamaño del texto…), pero se pueden leer y cambiar.</p>
${cmd("renome-cli options list", "lang = es\n    Idioma · uno de pt, en, es\nincludeHidden = false\n    Incluir archivos ocultos al añadir carpetas · sí/no\nwarnWindows = true\n    Avisar sobre nombres que Windows no acepta · sí/no\nnumberClashes = false\n    Si dos archivos quedan con el mismo nombre, añadir (2), (3)… · sí/no\ntmdbLang = \n    Idioma de los títulos · uno de auto, pt-BR, pt-PT, en-US, en-GB, es-ES, es-MX, fr-FR, it-IT, de-DE, ja-JP\ncacheDays = 7\n    Guardar las respuestas durante · uno de 0, 1, 7, 30, 180\ncheckUpdates = true\n    Buscar versiones nuevas al abrir · sí/no\ntheme = system (solo de la ventana)\n    Tema · uno de light, dark, system\ntextSize = normal (solo de la ventana)\n    Tamaño del texto · uno de normal, large, larger\nconfirmApply = true (solo de la ventana)\n    Pedir confirmación antes de renombrar · sí/no\ndisableRulesAfterApply = true (solo de la ventana)\n    Desactivar las reglas después de renombrar · sí/no\nrememberRules = true (solo de la ventana)\n    Recordar las reglas al cerrar el programa · sí/no\nshowMissing = true (solo de la ventana)\n    Mostrar en la lista las filas atenuadas de lo que falta. Desmarcada, desaparecen, pero siguen contadas aquí y en la exportación. · sí/no")}
<p><code>options get NOMBRE</code> muestra el valor de una; <code>options set NOMBRE VALOR</code> lo cambia; <code>options reset NOMBRE</code> la devuelve al valor por defecto. Los valores aceptados aparecen en la lista (<code>uno de …</code>, <code>sí/no</code>, número); un valor fuera de la lista da error y no cambia nada:</p>
${cmd("renome-cli options get lang", "es")}
${cmd("renome-cli options set cacheDays 30", "cacheDays = 30. Con la ventana abierta, puede escribir encima al cerrarse.")}
${cmd("renome-cli options set warnWindows no", "warnWindows = false. Con la ventana abierta, puede escribir encima al cerrarse.")}
${cmd("renome-cli options set cacheDays 5", "Error: Valor inválido para options.cacheDays: 5 (se esperaba: uno de 0, 1, 7, 30, 180)")}
${cmd("renome-cli options get language", "Error: Opción desconocida: language (vea renome-cli options list)")}
${cmd("renome-cli options reset cacheDays", "cacheDays = —. Con la ventana abierta, puede escribir encima al cerrarse.")}
<p>En sí/no, escriba <code>yes</code> o <code>no</code> (también valen <code>sí</code>, <code>true</code> y <code>false</code>). Después de <code>reset</code> el programa muestra <code>—</code>: la opción ya no tiene valor guardado y vale el de por defecto. <b>Atención</b>: cambie las Opciones con la ventana cerrada. Si está abierta, graba las Opciones que tiene al cerrarse y puede deshacer su cambio (es el aviso que el programa repite).</p>
<h4>cache: las respuestas guardadas de las búsquedas</h4>
<p>Las respuestas de los catálogos se guardan en el disco (las Opciones dicen por cuánto tiempo). <code>cache size</code> dice cuánto ocupan; <code>cache clear</code> borra todo (las claves y contraseñas no están ahí), para que una búsqueda nueva muestre lo que cambió en el catálogo:</p>
${cmd("renome-cli cache size", "Las respuestas guardadas ocupan 0 B.")}
${cmd("renome-cli cache clear", "Respuestas guardadas borradas.")}
<h4>keys: claves y cuentas de los servicios</h4>
<p>Las búsquedas en línea necesitan claves de API o cuentas gratuitas. <code>keys</code> las guarda en el <b>almacén de contraseñas del sistema</b>, como la ventana, y nunca muestra los valores.</p>
<ul>
  <li><code>renome-cli keys list</code>: lista las claves y si están definidas (nunca los valores). Los nombres son: <code>tmdb</code>, <code>google-books</code>, <code>comicvine</code>, <code>metron</code>, <code>discogs</code>, <code>opensubtitles-key</code>, <code>opensubtitles-user</code>, <code>opensubtitles-password</code>, <code>subdl</code>, <code>subsource</code>, <code>gcd-email</code>, <code>gcd-password</code>.</li>
  <li><code>renome-cli keys set tmdb</code>: pide el valor y usted lo escribe <b>sin que aparezca</b> en pantalla. En un script, <code>--stdin</code> lee el valor de la entrada, para que la clave no acabe en el historial de la terminal: <code>printf '%s' "$CLAVE" | renome-cli keys set tmdb --stdin</code>. <b>Cuidado</b>: un valor vacío borra la clave.</li>
  <li><code>renome-cli keys test tmdb</code>: prueba la clave o la cuenta, como el botón <b>Probar</b> de las Opciones, y dice si el servicio respondió y la aceptó.</li>
  <li><code>renome-cli keys delete tmdb</code>: borra la clave del almacén.</li>
</ul>
<p>En sistemas sin almacén de contraseñas, la clave va al archivo de opciones, sin cifrar, y el programa lo avisa.</p>
<h4>servers: avisar a los servidores de medios</h4>
<p>Después de renombrar, Renome puede avisar a Jellyfin, Emby o Plex de que esas carpetas cambiaron, como en la pestaña <b>Servidor de medios</b> de las Opciones. Cada servidor tiene un <b>ID</b>, que se ve en <code>servers list</code>.</p>
<ol>
  <li><code>renome-cli servers add jellyfin http://192.168.0.10:8096</code> (use <code>jellyfin</code> también para Emby; para Plex, <code>plex</code>): añade el servidor, <b>pide la clave</b> (en Plex, el token; <code>--stdin</code> la lee de la entrada) y lee las bibliotecas enseguida.</li>
  <li><code>renome-cli servers list</code>: lista los servidores y las carpetas de cada biblioteca, diciendo cuál se avisa y cuál no tiene carpeta en este equipo.</li>
  <li><code>renome-cli servers pair ID CARPETA_EN_EL_SERVIDOR CARPETA_AQUÍ</code>: cuando el servidor ve la carpeta con otra ruta (en un contenedor, o en otro equipo), dice qué carpeta de aquí es la misma. Ejemplo: <code>renome-cli servers pair ID /media/peliculas ~/Peliculas</code>.</li>
  <li><code>renome-cli servers on ID CARPETA_EN_EL_SERVIDOR</code> avisa sobre esa carpeta; <code>servers off ID CARPETA_EN_EL_SERVIDOR</code> deja de avisar.</li>
  <li><code>renome-cli servers libraries ID</code>: lee de nuevo las bibliotecas (para una biblioteca creada después en el servidor); los pares se quedan.</li>
  <li><code>renome-cli servers test ID</code>: prueba la dirección y la clave.</li>
  <li><code>renome-cli servers remove ID</code>: quita el servidor.</li>
</ol>
<p>Para renombrar sin avisar: <code>--no-server</code> en cualquier comando que renombre.</p>
<h4>duplicates: archivos repetidos</h4>
<p><code>renome-cli duplicates CARPETAS</code> busca repeticiones (las carpetas entran con sus subcarpetas) y <b>no borra nada</b>. Elija qué buscar:</p>
<ul>
  <li><code>--identical</code>: copias idénticas, byte a byte, aunque tengan nombres distintos.</li>
  <li><code>--repeated</code>: la misma canción, película, episodio, cómic o libro en varios archivos (formatos o calidades distintos); la mejor de cada grupo se marca con ★.</li>
  <li><code>--similar</code>: fotos parecidas (más lento, pues compara las imágenes).</li>
  <li>Sin ninguna de las tres, busca las copias idénticas y las obras repetidas.</li>
</ul>
${cmd("renome-cli duplicates . --identical", "2 archivos con copia idéntica\n  1\n    ~/Fotos/copia de foto2.jpg (14 B)\n    ~/Fotos/photo2.jpg (14 B)")}
<p>Los grupos vienen numerados, y el programa no elige por usted (solo <code>--repeated</code> marca la mejor con ★). Para quedarse con uno de cada, envíe los otros a la <b>Papelera</b> con <code>--trash ARCHIVO…</code>, que recibe los archivos que enviar y <b>no busca nada</b>. El programa lista los archivos y pregunta antes (<code>--yes</code> no pregunta). Esto <b>no</b> se puede deshacer desde el Historial, pero la Papelera del sistema guarda los archivos y se pueden restaurar desde allí:</p>
<p><code>renome-cli duplicates --trash "copia de foto2.jpg"</code></p>
<p>También aceptan <code>--hidden</code> (incluye archivos ocultos) y <code>--no-recursive</code> (sin subcarpetas).</p>
<h4>rom: ROMs e imágenes de disco</h4>
<p><code>renome-cli rom scan CARPETAS --dat DAT</code> examina las carpetas e informa lo completo, parcial, ausente o desconocido, <b>sin cambiar nada</b>; <code>renome-cli rom rename CARPETAS --dat DAT</code> da a los archivos identificados los nombres del DAT: muestra el plan y pregunta antes (<code>--yes</code> no pregunta). Es el mismo módulo de la ventana (vea la regla <b>Juego</b>). En <code>preview</code> y <code>apply</code> la misma identificación es la regla <code>rom</code>: <code>renome-cli apply CARPETA -r rom:dats=sistema.dat</code> da el nombre del DAT a los archivos identificados (con <code>--to</code>, los que ningún DAT conoce se quedan donde están, y <code>--move-unidentified</code> los envía igualmente).</p>
<ul>
  <li><code>--dat DAT</code> (obligatorio; se puede repetir): un archivo DAT o una carpeta de DAT. <code>--system TEXTO</code>: solo los DAT cuyo nombre tiene el texto.</li>
  <li><code>--ignore GLOB</code>, <code>--ext EXT</code>: ignora nombres (<code>*</code> y <code>?</code> valen) o deja solo estas extensiones; se pueden repetir.</li>
  <li><code>--check NOMBRE=off|verify|fix</code>: cada verificación (<code>missing</code>, <code>name</code>, <code>case</code>, <code>size</code>, <code>hash</code>, <code>unneeded</code>). En <code>rename</code>, nombres y mayúsculas ya corrigen.</li>
  <li><code>--name MODELO</code> y <code>--archive-name MODELO</code>: el nombre de un archivo suelto (por defecto <code>{file}</code>) y el de un comprimido con un juego entero (por defecto <code>{game}</code>); campos <code>{file} {item} {ext} {game} {description} {year} {maker} {parent} {system}</code>.</li>
  <li><code>--fresh</code> lee todo de nuevo; <code>--threads N</code>; <code>--no-nodump</code>.</li>
  <li><code>scan --list present|missing [--description]</code>: solo la lista de juegos, uno por línea; <code>scan --show complete,partial,absent</code>: qué juegos detallar (por defecto: parciales).</li>
  <li><code>rename --to CARPETA [--copy] [--by-dat]</code>: envía los identificados a la carpeta, copiando o moviendo, con el nombre del DAT.</li>
</ul>
${cmd("renome-cli rom scan ~/roms --dat sistema.dat --show partial", "24 archivos examinados · 20 identificados · 4 desconocidos · 18 juegos completos · 2 parciales · 5 ausentes · 7 elementos que faltan")}
<p>Solo <code>rom rename</code> toca los archivos, y va al Historial (<code>renome-cli undo</code> lo deshace). Detener con <kbd>Ctrl</kbd>+<kbd>C</kbd> deja todo consistente.</p>
<h4>update: la versión nueva</h4>
<ul>
  <li><code>renome-cli update check</code>: solo busca, y dice si hay versión nueva y la dirección de su página. (<code>renome-cli update</code> a secas solo muestra la ayuda.)</li>
  <li><code>renome-cli update install</code>: descarga la versión nueva, comprueba la firma del proyecto (un archivo alterado en el camino se descarta) y la instala, en el AppImage, en Windows y en macOS. Con <code>.deb</code> o <code>.rpm</code>, descargue el paquete de la página de la versión; en Flatpak, el propio Flatpak actualiza.</li>
</ul>
<h4>manual: este manual</h4>
<p><code>renome-cli manual</code> muestra el índice, con el código de cada capítulo; <code>renome-cli manual CÓDIGO</code> muestra un capítulo (vale también el comienzo del título: <code>renome-cli manual numerar</code>); <code>--all</code> muestra el manual entero, que puede leer poco a poco: <code>renome-cli manual --all | less</code>. Con <code>--json</code>, la salida es para que la lea un programa.</p>
${cmd("renome-cli manual", "  start          Primeros pasos\n  files          Lista de archivos\n  rules          Cómo funcionan las reglas\n  Por tipo de archivo\n    r-comic        Cómic\n    r-photo        Foto\n    r-book         Libro (Open Library, Google Books)\n    r-music        Música (etiquetas)\n    r-movie        Película (TMDB)\n    r-series       Serie (TMDB, AniList)\n    r-subtitle     Subtítulo\n  Texto del nombre\n    r-charAt       Carácter en posición\n    r-convert      Convertir caracteres\n    r-regex        Expresión regular\n    r-extension    Extensión\n    r-insert       Insertar\n    r-case         Mayúsculas / minúsculas\n    r-list         Nombres de una lista\n    r-number       Numerar\n    r-remove       Quitar caracteres\n    r-removeRange  Quitar fragmento\n    r-replace      Reemplazar texto\n    r-rearrange    Reorganizar partes\n  preview        Vista previa y conflictos\n  identical      Copias idénticas\n  apply          Renombrar y deshacer\n  recipes        Recetas\n  shortcuts      Atajos de teclado\n  options        Opciones\n  cli            Línea de comandos\n\nPara leer un capítulo: renome-cli manual CÓDIGO")}
<h4>completions: Tab completa los comandos</h4>
<p><code>renome-cli completions SHELL</code> escribe el complemento, y usted lo guarda donde su terminal lo lee. Después, <kbd>Tab</kbd> completa comandos, opciones y hasta los tipos de regla. Vuelva a abrir la terminal después de instalarlo.</p>
<table>
  <tr><td>bash</td><td><code>renome-cli completions bash &gt; ~/.local/share/bash-completion/completions/renome-cli</code></td></tr>
  <tr><td>zsh</td><td><code>mkdir -p ~/.zfunc &amp;&amp; renome-cli completions zsh &gt; ~/.zfunc/_renome-cli</code>, y en <code>~/.zshrc</code>: <code>fpath+=(~/.zfunc)</code> y <code>autoload -U compinit &amp;&amp; compinit</code></td></tr>
  <tr><td>fish</td><td><code>renome-cli completions fish &gt; ~/.config/fish/completions/renome-cli.fish</code></td></tr>
  <tr><td>PowerShell</td><td><code>renome-cli completions powershell | Out-File -Append $PROFILE</code></td></tr>
  <tr><td>elvish</td><td><code>renome-cli completions elvish</code> (guárdelo donde lo lee su elvish)</td></tr>
</table>`,
  },
  {
    id: "cli-scripts",
    title: "Línea de comandos: scripts y limitaciones",
    sub: true,
    html: `
<h4>Salida para programas: --json</h4>
<p><code>--json</code> escribe el resultado en JSON (los nombres de los campos están en inglés y no cambian, en ningún idioma). <code>preview</code> trae cada archivo (<code>path</code>, <code>newPath</code>, <code>status</code>, <code>problem</code>) y los totales:</p>
${cmd("renome-cli preview . -r case:mode=upper --json", "{\n  \"items\": [\n    {\n      \"isDir\": false,\n      \"manual\": false,\n      \"newPath\": \"/home/ana/Fotos/A.txt\",\n      \"path\": \"/home/ana/Fotos/a.txt\",\n      \"problem\": null,\n      \"status\": \"ok\",\n      \"tags\": []\n    }\n  ],\n  \"missing\": [],\n  \"notes\": [],\n  \"totals\": {\n    \"changed\": 1,\n    \"conflicts\": 0,\n    \"files\": 1,\n    \"leftFolders\": 0,\n    \"sameThere\": 0\n  },\n  \"trash\": [],\n  \"trashFolders\": []\n}")}
<p>Los otros comandos también: <code>history --json</code> lista las entradas (<code>failed</code> mayor que cero es una entrada que no se pudo deshacer), <code>undo --json</code> dice cuántos volvieron y cuáles fallaron, <code>duplicates --json</code> trae los grupos.</p>
${cmd("renome-cli history --json", "[\n  {\n    \"id\": \"20261127-101244-097-31544\",\n    \"created\": \"2026-11-27T10:12:44.482911037-03:00\",\n    \"count\": 4,\n    \"undone\": false,\n    \"reverted\": 0,\n    \"failed\": 0,\n    \"extra\": 0,\n    \"tagged\": 0\n  },\n  {\n    \"id\": \"20261127-093015-482-31207\",\n    \"created\": \"2026-11-27T09:30:15.482911037-03:00\",\n    \"count\": 3,\n    \"undone\": false,\n    \"reverted\": 0,\n    \"failed\": 3,\n    \"extra\": 0,\n    \"tagged\": 0\n  }\n]")}
${cmd("renome-cli undo --json", "{\"failed\":[],\"restored\":4}")}
${cmd("renome-cli duplicates . --identical --json", "{\n  \"identical\": [\n    [\n      \"/home/ana/Fotos/copia de foto2.jpg\",\n      \"/home/ana/Fotos/photo2.jpg\"\n    ]\n  ],\n  \"similar\": [],\n  \"songs\": [],\n  \"works\": []\n}")}
<p>Con <code>jq</code> (un programa de terminal para leer JSON): <code>renome-cli history --json | jq -r '.[0].id'</code> escribe el ID de la entrada más nueva.</p>
<h4>Códigos de salida</h4>
<p>El código de salida dice cómo terminó; en bash, <code>echo $?</code> muestra el del último comando (en PowerShell, <code>$LASTEXITCODE</code>).</p>
<table>
  <tr><td><code>0</code></td><td>salió bien</td></tr>
  <tr><td><code>1</code></td><td>algún archivo falló (no se pudo renombrar, o no pudo volver)</td></tr>
  <tr><td><code>2</code></td><td>quedaron conflictos, o casos dudosos sin elección. Lo que estaba bien se renombró (con <code>--strict</code>, nada)</td></tr>
  <tr><td><code>3</code></td><td>comando, regla, opción o valor equivocados (no se hizo nada)</td></tr>
  <tr><td><code>130</code></td><td>detenido con <kbd>Ctrl</kbd>+<kbd>C</kbd></td></tr>
</table>
<p>Un ejemplo de script en bash: renombra y solo muestra el mensaje final si no hubo problema.</p>
<p><code>if renome-cli apply ~/Fotos -r 'case:mode=lower' --yes --strict; then echo "todo bien"; else echo "se detuvo, código $?"; fi</code></p>
<h4>En scripts y tareas programadas</h4>
<ul>
  <li>Sin terminal para preguntar, <code>apply</code> exige <code>--yes</code> y, sin <code>--choose</code>, los casos dudosos se tratan como <code>auto</code> (solo lo que es seguro).</li>
  <li><code>--color never</code> (o la variable <code>NO_COLOR</code>) quita los colores de lo que va a un archivo de registro.</li>
  <li>Use <code>--strict</code> cuando prefiera no renombrar nada a renombrar a medias.</li>
  <li>Guarde el ID de la entrada (<code>history --json</code>) si quiere deshacer después.</li>
</ul>
<h4>Limitaciones</h4>
<ul>
  <li>Convertir un libro a <b>PDF</b> necesita la ventana (es ella la que imprime las páginas); desde la terminal, la conversión a PDF lo avisa y el libro queda como está.</li>
  <li>La ventana y la terminal nunca renombran al mismo tiempo: una espera a que la otra termine.</li>
  <li>Una Opción cambiada desde la terminal con la ventana abierta puede deshacerse cuando la ventana se cierra, porque ella graba las Opciones que tiene; cambie las Opciones con la ventana cerrada.</li>
  <li>Las elecciones en la terminal muestran texto, no las portadas que compara la ventana.</li>
  <li>En Windows, en una sesión SSH las claves no se pueden leer ni guardar (Windows no abre el Administrador de credenciales para ella): use una terminal de la propia sesión.</li>
  <li>En macOS, en una sesión SSH las claves se pueden leer pero no guardar (el llavero lo rechaza): la clave va al archivo de opciones, y renome-cli lo avisa. La primera vez que renome-cli lee las claves guardadas por la ventana, macOS pide la contraseña de la sesión: elija <b>Permitir siempre</b>.</li>
  <li><code>history show</code> y <code>undo ID</code> piden el ID entero, y <code>history clear</code> y <code>duplicates --trash</code> no se pueden deshacer con el programa.</li>
</ul>`,
  },
];
