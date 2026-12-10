<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" height="96" alt="Icono de Renome">
</p>

<h1 align="center">Renome</h1>

<p align="center">
  Organice sus fotos, películas, series, música, libros, cómics y juegos:
  nombres correctos, carpetas ordenadas, datos y carátulas de los mejores
  catálogos, subtítulos, conversiones y copias repetidas localizadas.<br>
  Usted lo ve todo antes de que nada cambie y puede deshacerlo después.<br>
  Gratuito y de código abierto, para Linux, Windows y macOS.
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <b>Español</b>
</p>

<p align="center">
  <a href="https://github.com/rafaellgc/Renome/releases/latest"><b>Descargar</b></a> ·
  <a href="#funciones">Funciones</a> ·
  <a href="#capturas-de-pantalla">Capturas de pantalla</a>
</p>

![Renome ordenando nombres de archivos: los guiones bajos pasan a ser espacios, los espacios de más desaparecen y cada palabra lleva mayúscula, con los cambios resaltados](docs/screenshots/es/main.png)

## Cómo funciona

1. **Añada los archivos**: arrastre archivos o carpetas a la ventana.
2. **Elija las reglas**: hay reglas para cada tipo de archivo (Foto,
   Película, Serie, Subtítulo, Música, Libro, Cómic y Juego), que leen los
   datos del propio archivo o los buscan en los catálogos, y reglas para el
   texto del nombre (reemplazar texto, numerar, reorganizar partes…). Las
   reglas se apilan: cada una trabaja sobre el resultado de la anterior.
3. **Revise la vista previa**: los nombres y las carpetas nuevas aparecen
   mientras ajusta las reglas, con los cambios resaltados. Cuando una
   búsqueda tiene dudas, usted elige; los problemas, como dos archivos que
   acabarían con el mismo nombre, se señalan antes de que nada ocurra.
4. **Aplique**: además de cambiar nombres y mover archivos, Renome hace lo
   que usted activó en las opciones de las reglas, como guardar carátulas y
   archivos `.nfo`, descargar subtítulos, escribir etiquetas y convertir
   formatos. Nunca se sobrescribe nada, y todo se puede deshacer desde el
   Historial, incluso después de cerrar el programa.

El manual integrado (F1) explica cada regla con ejemplos.

## Funciones

### Reglas para el nombre

- **Reemplazar texto** y **Expresión regular**.
- **Reorganizar partes**: `Serie - Título - S01E01` → `Serie - S01E01 - Título`.
- **Nombres de una lista**: cada línea de un texto pasa a ser el nombre de
  un archivo, en el orden de la tabla.
- **Mayúsculas / minúsculas**.
- **Insertar** texto, una fecha (incluida la fecha en que se tomó la foto,
  leída del EXIF) o el nombre de la carpeta.
- **Numerar**, con la opción de reiniciar la cuenta en cada carpeta.
- **Quitar caracteres**, **Quitar fragmento**, **Carácter en posición** y
  **Extensión**.
- **Convertir caracteres**: arregla tildes rotas (`CanciÃ³n` → `Canción`),
  pasa el cirílico y el griego a letras latinas, separa palabras pegadas
  (`MiViajeDeVerano` → `Mi Viaje De Verano`) y crea nombres seguros para
  internet.
- También cambia el nombre de carpetas, incluso junto con los archivos que
  contienen.
- Las búsquedas de películas, series, libros y cómics leen el nombre tal
  como lo dejan las reglas que tienen encima; así, un «Reemplazar texto»
  puede corregir una abreviatura antes de la búsqueda.

### Vista previa y lista

- La vista previa resalta lo que se quita y lo que se añade en cada nombre.
- Cualquier nombre nuevo se puede editar a mano en la propia vista previa
  (doble clic o F2).
- Filtro de la lista: solo cambian de nombre los archivos visibles. Además
  del nombre, el filtro admite tamaños (`>40MB`), fechas (`=2024`, `<7d`) y
  carpetas (`folder:"Season 2"`).
- Orden por el nombre nuevo (predeterminado) o por cualquier columna.
- Exportación de la lista (nombre actual, nombre nuevo, carpeta y estado) a
  CSV, para revisar un lote grande en una hoja de cálculo.
- Conjuntos de reglas guardados en JSON.
- Uso con el teclado: Ctrl+Intro cambia los nombres, Ctrl+Z deshace el
  último cambio en la lista, las flechas recorren la lista, F2 edita un
  nombre y F1 abre el manual.

### Seguridad

- Los conflictos se detectan antes de cambiar los nombres: nombres
  repetidos, archivos que ya existen, nombres no válidos y caracteres que
  Windows no acepta.
- Cambio de nombre en dos fases: los intercambios entre archivos (a↔b)
  funcionan y ningún archivo se sobrescribe. Si el programa o el ordenador
  se detiene a mitad de un cambio de nombre o de un deshacer, en el
  siguiente inicio todos los archivos vuelven a tener un nombre de verdad.
- Historial permanente con **deshacer**, incluso después de cerrar el
  programa.

### Archivos repetidos

- Encuentra en la lista archivos con contenido idéntico, aunque tengan
  nombres distintos, y los muestra agrupados.
- Encuentra la misma película, episodio, cómic o libro en varios archivos
  (una película en 4K y en 1080p, un número en CBR y en CBZ, un libro en
  EPUB y en PDF) y marca el que vale la pena conservar.
- Encuentra imágenes parecidas (la misma foto redimensionada, recomprimida
  o ligeramente editada, y fotos tomadas una tras otra) y las muestra
  agrupadas.
- Las imágenes de ambos tipos de grupo se pueden comparar lado a lado
  (tamaño, píxeles, fecha en que se tomaron, con la más grande señalada), y
  las que marque solo van a la Papelera cuando usted lo confirme.

### Fotos

- Pone nombre a fotos, archivos RAW, ediciones y vídeos de móvil según el
  momento en que se tomaron (la fecha guardada en el archivo o, si no la
  hay, la que aparece en el nombre), sin conexión.
- Usa claves como año, mes, cámara, tamaño y la ciudad, el estado o la
  provincia y el país donde se tomó la foto. El lugar sale del GPS de las
  fotos y de los vídeos de móvil y se busca en una lista de lugares de todo
  el mundo (GeoNames) incluida en el programa; no se envía nada a ningún
  sitio.
- Puede ordenar las fotos en carpetas `Año/Año-Mes`.
- Los archivos de una misma foto (JPEG, RAW, `.xmp` y el vídeo de la Live
  Photo) se mantienen juntos, y las fotos tomadas en el mismo segundo se
  numeran.
- Puede cambiar la fecha de cada archivo al momento en que se tomó (se
  deshace junto con el cambio de nombre). No se escribe nada dentro de los
  archivos.

### Películas y series

- **Películas**: pone nombre a los archivos con datos de TMDB
  (`Título (Año) [tmdbid-12345]`, el formato que reconoce Jellyfin). Elige
  la película por sí solo cuando está seguro y le deja elegir cuando no lo
  está.
- Opcionalmente, guarda el `.nfo` y el póster junto a cada película, para
  Jellyfin, Kodi y Emby.
- **Series**: pone nombre a los episodios con datos de TMDB
  (`Serie (Año) - S01E02 - Título`). Entiende el número del episodio escrito
  de muchas formas (`S01E02`, `1x02`, `T1 E2`, `Season 1 Episode 2`,
  numeración absoluta) y lo contrasta con el título que aparece en el
  nombre; cuando no coinciden, usted decide.
- Una carpeta que mezcla varias series se busca serie por serie.
- Opcionalmente, organiza los episodios en
  `Serie (Año) [tmdbid-…]/Season 01` y guarda `tvshow.nfo`, un `.nfo` por
  episodio y las imágenes, para Jellyfin, Kodi y Emby.
- Los episodios ya emitidos que faltan en las temporadas que tiene aparecen
  como filas atenuadas y se pueden exportar a CSV.
- El anime se puede buscar en AniList, sin clave, con las temporadas
  reunidas en una sola serie.
- Al mover a la carpeta de la biblioteca, un archivo que la búsqueda no
  identificó se queda donde está hasta que usted decida.
- **Datos dentro del vídeo**: escribe el contenido del `.nfo` (título,
  título original, fecha, sinopsis, géneros, clasificación por edades,
  puntuación, reparto con personajes, dirección, guion, estudios,
  colección, tráiler, serie, temporada, episodio, póster e imagen de fondo)
  dentro de vídeos MKV y MP4, en segundos y sin reescribir el vídeo.
- Antes, puede quitar la basura que venía con el archivo (títulos de
  sitios web, comentarios, carátulas antiguas) y nombrar las pistas de
  audio y de subtítulos por idioma (`Español (España)`, `English – SDH`),
  distinguiendo dos doblajes o dos subtítulos del mismo idioma.
- Deshacer devuelve el archivo idéntico, byte a byte.

### Subtítulos

- Descarga los subtítulos de películas y episodios en los idiomas que
  elija, de OpenSubtitles.com, SubDL y SubSource (con sus propias claves
  gratuitas), dando preferencia a los hechos para ese archivo en concreto.
- Convierte ASS/SSA, VTT, SUB y SMI a SRT y reescribe en UTF-8 los
  subtítulos con codificaciones antiguas.
- Quita anuncios, créditos y las marcas para personas sordas.
- Retrasa o adelanta los subtítulos y corrige el desfase causado por
  velocidades de fotogramas distintas.
- Extrae los subtítulos de texto de los vídeos MKV a archivos junto a
  ellos.
- Todo sin conexión y se deshace junto con el cambio de nombre.

### Música

- Pone nombre a las canciones a partir de sus etiquetas (`01 - Título`,
  artista, álbum, año, disco…; en los recopilatorios, también el artista)
  y, opcionalmente, las organiza en carpetas `Artista/Álbum (Año)`,
  llevándose consigo las carátulas, las letras y las pistas extra.
- Opcionalmente, identifica cada álbum en MusicBrainz (por el número y la
  duración de las pistas, dejándole elegir la edición en caso de duda) para
  corregir títulos y nombres, y guarda la carátula del álbum.
- Las canciones sin etiquetas y los álbumes que la búsqueda no encuentra se
  identifican por su sonido (AcoustID).
- Puede crear una lista de reproducción `.m3u8` para cada álbum y escribir
  en las propias canciones las etiquetas y la carátula del lanzamiento (se
  puede deshacer).

### Libros y audiolibros

- Pone nombre a archivos EPUB, MOBI, AZW3, PDF, FB2 y DjVu con datos de Open
  Library (`Autor - Título (Año)`), usando el ISBN, el título y el autor
  guardados en el archivo o presentes en su nombre.
- Los ISBN que Open Library no conoce se buscan en Google Books (con su
  propia clave gratuita) y en BrasilAPI (ediciones brasileñas). Google
  Books también completa y amplía la búsqueda por título.
- Elige el libro por sí solo cuando está seguro y le deja elegir cuando no
  lo está.
- Opcionalmente, organiza los libros en carpetas `Autor/Título` y guarda
  `cover.jpg` y un `metadata.opf` (que leen Audiobookshelf y los gestores
  de libros electrónicos).
- Puede escribir los datos dentro de libros EPUB, AZW3, MOBI y FB2, pasar
  libros EPUB 2 a EPUB 3 y reducir sus imágenes grandes, todo ello
  deshecho como cualquier cambio de nombre.
- **Audiolibros** (en la regla de libros): los archivos de una carpeta (con
  sus subcarpetas `CD1`, `CD2`…) o un `.m4b` forman un único libro, que se
  busca una sola vez por las etiquetas y el nombre de la carpeta. Reciben
  nombre con el número de parte y el narrador y se ordenan en
  `Autor/Título` con su carátula, tal como los leen Audiobookshelf,
  Jellyfin y Plex.

### Conversión de libros

- Después de cambiar los nombres, convierte archivos EPUB, MOBI/AZW3, PDF,
  FB2/FBZ, Word (DOCX), LibreOffice (ODT), texto y HTML a EPUB, Kobo KEPUB,
  AZW3 (Kindle), FB2, PDF, Word (DOCX), LibreOffice (ODT), Markdown o texto
  sin formato, con los datos encontrados o escritos a mano.
- Se conservan los títulos, el énfasis, las listas, las tablas, las notas
  al pie (enlazadas en ambos sentidos), las imágenes y la cubierta.
- Los PDF se reconstruyen como texto continuo: columnas, encabezados y
  números de página repetidos, palabras cortadas, párrafos repartidos entre
  páginas y marcadores convertidos en capítulos. Los PDF escaneados pasan a
  ser libros de página fija.
- La salida en PDF usa el componente web del sistema (por ahora, solo en
  Linux).
- El original se queda al lado o va a la Papelera; deshacer lo devuelve.
- Los libros protegidos con DRM nunca se convierten, y la protección nunca
  se rompe.
- Escrito desde cero, sin añadir ningún conversor ni biblioteca nueva.

### Cómics

- Pone nombre a archivos CBZ, CBR, CB7, CBT, PDF, EPUB y MOBI/AZW3 por serie
  y número (`Serie #012 (2019)`, o `Serie v03` para volúmenes de manga), a
  partir del `ComicInfo.xml` que hay dentro del archivo o de su nombre
  (números, volúmenes, tomos, capítulos y años, sin tener en cuenta las
  notas del lanzamiento), sin conexión.
- Opcionalmente, busca la serie en el Grand Comics Database (ediciones de
  muchos países; cuenta gratuita, con la sesión abierta solo mientras dura
  el uso), en Metron (con su propio token; también encuentra el número
  exacto por el código de barras guardado en el archivo o impreso en la
  portada), en Comic Vine (con su propia clave) o, para manga, en MangaDex,
  AniList y MangaUpdates (sin cuenta). La portada del archivo aparece junto
  a la de cada catálogo para ayudarle a elegir.
- Organiza las carpetas por serie, con plantillas listas para Komga y
  Kavita.
- Los números que faltan en sus series aparecen como filas atenuadas y se
  pueden exportar a CSV.
- Opcionalmente, escribe los datos en el `ComicInfo.xml` de cada CBZ, sin
  tocar las páginas.
- Convierte a CBZ archivos CBR (RAR), CB7, CBT y PDF (las imágenes se
  extraen tal cual; las demás páginas se dibujan), cómics EPUB y Kindle
  (MOBI/AZW3) cuyas páginas sean todas imágenes y carpetas de imágenes. El
  original se puede conservar o borrar, y todo se deshace como cualquier
  cambio de nombre.
- El CBZ puede ser sin pérdida (con la opción de renumerar las páginas de
  001 a N, aplanar las carpetas y descartar archivos sobrantes) o reducido
  (páginas reducidas al tamaño y la calidad que elija, en JPEG, WebP o
  AVIF).
- Los archivos RAR se leen con libarchive, integrada en el programa. Con
  su WinRAR (Windows) o el `rar` de línea de comandos (Linux, macOS), los
  datos también se graban en CBR, y un CBR renumerado o reducido puede
  seguir siendo CBR; deshacer devuelve el archivo antiguo idéntico, byte a
  byte. Renome no incluye un programa RAR.

### Cómics para lectores electrónicos

- Convierte cómics en libros de página fija para lectores electrónicos:
  AZW3 para Kindle, EPUB, Kobo KEPUB, un CBZ ajustado (KOReader) o PDF
  (reMarkable, Kindle Scribe).
- Ajusta las páginas a la pantalla de 127 modelos de lectores Boox, Kindle,
  Kobo, Nook, PocketBook, reMarkable, Supernote, tolino y Xteink, a
  tabletas, a móviles o a cualquier tamaño, y ofrece solo los formatos que
  abre cada lector (todos, si tiene KOReader o una aplicación).
- Puede recortar márgenes vacíos y números de página, dividir o girar
  páginas dobles, reducir una portada envolvente a su parte delantera,
  cortar tiras de webtoon entre viñetas y ampliar escaneos pequeños.
- Para pantallas de tinta electrónica, puede realzar los tonos, conservar
  solo los 16 grises que muestran y suavizar la trama de puntos en las
  pantallas a color.
- Une los números de una serie en un solo volumen con índice y divide los
  libros grandes en partes. El manga se lee de derecha a izquierda.

### Juegos (ROM e imágenes de disco)

- Identifica los juegos por su contenido, no por su nombre, comparándolos
  con los archivos DAT de los proyectos de preservación (No-Intro, Redump,
  MAME, FinalBurn Neo…), sueltos o dentro de zip, 7z y RAR, incluso cuando
  una ROM tiene cabecera, está recortada o tiene los bytes intercambiados.
  Después, les pone el nombre que figura en el DAT.
- Los comprimidos con archivos que faltan o desconocidos nunca cambian de
  nombre tal como están. Un juego comprimido junto con archivos sobrantes
  se reescribe sin ellos, y el original se guarda para poder deshacer.
- Informe por estado (completo, incompleto, faltante) y lista de los juegos
  que faltan.
- Selección de juegos por tipo, idioma y región, con un juego por familia
  en los DAT con padres y clones, y patrones de carpetas.
- **Herramientas**:
  - reconstruir conjuntos (split, merged, non-merged, standalone) en zip,
    zip con Zstandard, 7z, carpetas o archivos sueltos, con la opción de
    usar enlaces en lugar de copias y una cuarentena para lo que no se usó;
  - convertir una colección entre tipos de comprimido y corregir los
    nombres dentro de los comprimidos;
  - imágenes CHD: crear, verificar, extraer y recomprimir, con el chdman de
    MAME integrado;
  - parches (IPS, UPS, BPS, PPF, xdelta) aplicados sobre copias, con las
    sumas de comprobación de la cabecera corregidas, también en ROM dentro de
    zip, 7z o rar (el rar usa su WinRAR/rar, si lo hay; si no, sale en zip);
  - ajustar ROM: recortar, deshacer el recorte, orden de bytes de N64 y
    cabeceras;
  - crear un DAT a partir de sus archivos o de lo que falta, y comparar dos
    DAT;
  - listas `.m3u` para juegos en varios discos.
- El programa no incluye ningún DAT; el manual explica dónde conseguirlos.

### Servidores multimedia

- Avisa a los servidores Jellyfin, Emby o Plex para que vuelvan a examinar
  las carpetas de la biblioteca donde se cambiaron de nombre, se movieron o
  se devolvieron archivos. Es opcional: las carpetas se leen del servidor y
  se emparejan con las de este ordenador, también en servidores dentro de
  un contenedor, y solo se envían la solicitud y las rutas de las carpetas.

### Interfaz

- En inglés, portugués y español, con tema claro, oscuro o el del sistema.

## Capturas de pantalla

| | |
|---|---|
| ![Episodios de una serie con nombre de TMDB y ordenados en carpetas de serie y temporada, con los episodios que faltan en filas atenuadas](docs/screenshots/es/tv-missing.png) | ![Elección entre películas con el mismo título, con los pósteres](docs/screenshots/es/movies.png) |
| Series: episodios con nombre y ordenados en `Serie (Año)/Season 01`, con los que faltan a la vista | Películas: cuando varias tienen el mismo título, usted elige |
| ![Subtítulos encontrados por idioma para una película, con el mejor de cada uno ya elegido](docs/screenshots/es/subtitles.png) | ![Canciones con nombre a partir de sus etiquetas y ordenadas en carpetas de artista y álbum](docs/screenshots/es/music.png) |
| Subtítulos: el mejor de cada idioma, de OpenSubtitles, SubDL y SubSource | Música: nombres y carpetas `Artista/Álbum (Año)` a partir de las etiquetas |
| ![Nombres desordenados de cómics convertidos en serie y número, en carpetas por serie, con el tema oscuro](docs/screenshots/es/comics.png) | ![Cómics convertidos en libros para Kindle, con el lector elegido en una lista de modelos](docs/screenshots/es/comic-ebook.png) |
| Cómics: serie, número y carpetas por serie, sin conexión (tema oscuro) | Cómics en libros electrónicos, ajustados a la pantalla de 127 lectores |
| ![Fotos del móvil con nombre según la fecha de su nombre y ordenadas en carpetas de año y mes](docs/screenshots/es/photos.png) | ![El menú + Regla, con reglas por tipo de archivo y reglas para el texto del nombre](docs/screenshots/es/rules-menu.png) |
| Fotos: nombre según cuándo se tomaron, en carpetas `Año/Año-Mes` | Reglas por tipo de archivo y para el texto del nombre |
| ![Manual integrado](docs/screenshots/es/help.png) | ![Ventana Acerca de, con las fuentes de datos](docs/screenshots/es/about.png) |
| Manual integrado, en inglés, portugués y español | Ventana Acerca de, con las fuentes de datos |
| ![Archivos de juegos con nombre de un DAT, reconocidos por su contenido, con los juegos del DAT que faltan en filas atenuadas](docs/screenshots/es/games.png) | ![Películas con nombre de TMDB, con título, año e id de TMDB](docs/screenshots/es/movies-list.png) |
| Juegos: ROMs con nombre de un DAT, por su contenido, con los que faltan a la vista | Películas: título, año e id de TMDB, listas para Jellyfin, Plex y Kodi |

Todos los nombres que aparecen en las capturas de pantalla son inventados.

La especificación funcional está en [SPEC.md](SPEC.md) (en inglés).

## Descarga

Los instaladores se adjuntan a cada [versión](https://github.com/rafaellgc/Renome/releases):

| Sistema | Archivos |
|---|---|
| Linux | `.AppImage` (cualquier distribución), `.flatpak`, `.deb`, `.rpm` |
| Windows | `-setup.exe` o `.msi` |
| macOS | `.dmg` (Intel y Apple Silicon; macOS 11 Big Sur o posterior, con Safari 16.4 o posterior) |

Los instaladores no están firmados, por lo que Windows (SmartScreen) y macOS
(Gatekeeper) muestran un aviso la primera vez. En macOS, haga clic derecho
en la aplicación y elija *Abrir*.

El Flatpak no está en Flathub, pero tiene su propio repositorio, así que las
actualizaciones llegan con `flatpak update` o desde el centro de software:

```
flatpak install --user https://rafaellgc.github.io/Renome/io.github.rafaellgc.Renome.flatpakref
```

El archivo `.flatpak` descargado (doble clic, o `flatpak install --user
Renome_<versión>_x86_64.flatpak`) también recibe actualizaciones de ese
repositorio. El runtime de GNOME que necesita viene de Flathub.

Las versiones AppImage, Windows y macOS buscan una versión nueva al abrirse
(es una opción) y pueden descargarla e instalarla por sí solas; cada
actualización se comprueba con la firma del proyecto antes de instalarse.
Los paquetes `.deb` y `.rpm` solo indican la página de la versión.

## Línea de comandos

Todo lo que hace la ventana está también en `renome-cli`, un segundo
programa incluido en todos los paquetes. Comparte con la ventana las
reglas, las búsquedas, las opciones, las claves, los conjuntos guardados y
el Historial (un cambio de nombre hecho en la terminal se puede deshacer en
la ventana):

```sh
renome-cli preview ~/Videos/Series -r series           # solo mira, no cambia nada
renome-cli apply ~/Musica/nuevas -r music --yes        # etiquetas, carátulas y listas como en la ventana
renome-cli apply . -r 'replace:find=_,replace= ' -r case
renome-cli apply ~/Libros --set "Mi biblioteca" --choose auto --json
renome-cli rom scan --dat ~/DATs ~/Juegos/GBA          # qué juegos tiene, por hash
renome-cli rom scan ~/Juegos/GBA                       # el DAT elegido de la biblioteca, como en la ventana
renome-cli rom rebuild --dat ~/DATs ~/Juegos --to ~/Conjuntos --format 7z
renome-cli undo
renome-cli rules number                                # opciones y valores predeterminados de una regla
renome-cli manual cli                                  # el capítulo del manual, en la terminal
```

El comando es `renome-cli` en los paquetes `.deb` y `.rpm` (con páginas de
manual y autocompletado para bash, zsh y fish), `./Renome.AppImage cli …` en
el AppImage, `flatpak run --command=renome-cli io.github.rafaellgc.Renome …`
en el Flatpak, `renome-cli.exe` en la carpeta de instalación de Windows y
`Renome.app/Contents/MacOS/renome-cli` en macOS.

Cuando una búsqueda tiene dudas, el programa pregunta en la terminal
(`--choose ask|auto|skip`, `--pick RUTA=ID`). `--json` y los códigos de
salida (0 terminado, 1 falló, 2 quedaron dudas o conflictos, 3 uso
incorrecto, 130 interrumpido) sirven para scripts. Los mensajes siguen
`--lang pt|en|es`; los nombres de los comandos y de las opciones están en
inglés. Consulte [SPEC.md §8](SPEC.md) y el capítulo «Línea de comandos»
del manual.

El programa de la ventana también acepta rutas, que entran en su lista
inicial:

```sh
renome ~/Imágenes/viaje archivo1.txt archivo2.txt
```

## Estructura del código

```
crates/renome-core/      núcleo en Rust puro (reglas, vista previa, aplicación, historial, ROM, conversiones) + pruebas
crates/renome-archive/   lectura de RAR con una copia integrada de libarchive
crates/renome-services/  lo que comparten la ventana y la línea de comandos: catálogos, claves, caché, pasos posteriores al cambio de nombre
crates/renome-cli/       la línea de comandos (renome-cli) + pruebas de integración
src-tauri/               aplicación Tauri: comandos que exponen el núcleo a la interfaz
src/                     interfaz en SvelteKit (SPA)
```

## Desarrollo

El núcleo se compila y ejecuta sus pruebas en cualquier lugar:

```sh
cargo test -p renome-core
```

La aplicación necesita Node 22 y los
[requisitos previos de Tauri](https://v2.tauri.app/start/prerequisites/) para su sistema.

```sh
npm install
npm run tauri dev      # modo de desarrollo
npm run tauri build    # instaladores en target/release/bundle/
```

En distribuciones inmutables (Fedora Silverblue, Bazzite…), compile dentro
de un distrobox:

```sh
distrobox create --name renome-dev --image registry.fedoraproject.org/fedora-toolbox:44
distrobox enter renome-dev -- sudo dnf install -y webkit2gtk4.1-devel openssl-devel \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel gcc gcc-c++ nodejs npm rpm-build
distrobox enter renome-dev
```

## Compilaciones y versiones

`.github/workflows/build.yml` compila para los tres sistemas en GitHub:

- en cada push a `main`, los instaladores quedan en
  *Actions → ejecución → Artifacts*;
- al enviar una etiqueta (`git tag v0.2.0 && git push --tags`) se crea un
  borrador de *Release* con todos ellos adjuntos, además de un paquete
  Flatpak generado a partir de `flatpak/io.github.rafaellgc.Renome.yml`
  (también se genera cuando el workflow se ejecuta a mano). La etiqueta
  también actualiza el repositorio Flatpak firmado en la rama `gh-pages`
  (`flatpak/publish-repo.sh`), con la clave GPG del secret
  `FLATPAK_GPG_KEY`;
- las actualizaciones de los instaladores se firman con la clave del secret
  `TAURI_SIGNING_PRIVATE_KEY` (contraseña en
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`), y la versión recibe un
  `latest.json` que leen los programas. Un `npm run tauri build` local
  necesita esas mismas dos variables, o `-- --no-bundle`.

## Créditos

Creado por Rafael Luciano Gonçalves Correia y desarrollado con la ayuda de
Claude (Anthropic).

Renome es y seguirá siendo gratuito. Si le resulta útil y quiere
corresponder, puede [dejar una propina en Ko-fi](https://ko-fi.com/rafaellgc).

## Licencia

[MIT](LICENSE). Las licencias de los componentes de código abierto
integrados en el programa aparecen en su pestaña Licencias (Ayuda →
Licencias), generada al compilar.
