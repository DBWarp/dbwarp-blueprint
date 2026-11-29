# Presentación visual de resumen

> **Aviso de traducción:** Esta es una traducción asistida por máquina pendiente de revisión técnica por una persona nativa. El inglés es la fuente canónica y este texto no debe considerarse apto para uso contractual. Consulte el [documento canónico en inglés](../../DECK.md).

**Idiomas:** [English](../../DECK.md) | [Deutsch](../de/DECK.md) | [Français](../fr/DECK.md) | **Español** | [Polski](../pl/DECK.md) | [日本語](../ja/DECK.md) | [中文](../zh/DECK.md)

`dbwarp-blueprint --deck blueprint.pptx` escribe un resumen opcional en PowerPoint
(`.pptx`) del Blueprint junto al archivo TOML indicado por `--out`.
`dbwarp-blueprint --from-toml blueprint.toml --deck blueprint.pptx` genera posteriormente
la misma presentación a partir de un archivo Blueprint existente y revisado,
sin conectarse a una base de datos. Es una presentación de los mismos datos
anonimizados: no se lee nada más de su base de datos ni se le envía nada. La
presentación calcula únicamente los resúmenes y proyecciones locales
documentados a partir de campos ya presentes en el Blueprint.

```bash
./dbwarp-blueprint \
  --connect postgresql://app@db.internal/payments \
  --password-file /etc/dbwarp/db.pass \
  --tls-mode verify-full \
  --tls-ca /etc/pki/internal-root.crt \
  --out blueprint.toml \
  --deck blueprint.pptx \
  --yes
```

```bash
./dbwarp-blueprint \
  --from-toml blueprint.toml \
  --deck blueprint.pptx \
  --lang ja
```

`--lang en|de|fr|es|pl|ja|zh` localiza el texto de la presentación dirigido a
personas y los metadatos de idioma de PowerPoint. Los identificadores
anónimos, los nombres de tipos de base de datos, los métodos de índice, las
mediciones y el TOML de origen permanecen canónicos e independientes del
idioma. La validación se detiene y rechaza un catálogo incompleto en lugar de
sustituir por inglés una frase ausente de la presentación. Consulte
[`docs/INTERNATIONALISATION.md`](INTERNATIONALISATION.md).

Cada diapositiva también incluye notas para el presentador, adaptadas al idioma. Estas notas transforman la información visible en un resumen conciso y en lenguaje natural, en lugar de repetir cada etiqueta y valor de la diapositiva. Utilizan únicamente las mediciones de Blueprint y omiten el pie de página repetido, de modo que la vista del presentador y las notas exportadas añaden interpretación sin introducir nuevos datos.

## Pie de página y confidencialidad

Cada diapositiva de contenido tiene el mismo pie de página: un pequeño logotipo en la parte izquierda, un separador opcional y el nivel de confidencialidad, un número de diapositiva centrado y `DBWarp.com` en la parte derecha. La diapositiva de título no tiene número.

Use `--deck-confidentiality public|internal|confidential|restricted` para añadir
una de las etiquetas de clasificación integradas y localizadas. Cualquier otro
valor seguro y no vacío se trata como una etiqueta personalizada y se muestra
literalmente; entrecomille los valores que contengan espacios, por ejemplo
`--deck-confidentiality "CLIENT // SENSITIVE"`. Las etiquetas no pueden tener
espacios iniciales o finales, caracteres de control o de formato bidireccional,
ni superar 48 unidades de ancho de visualización. Omita la opción para no
mostrar ninguna etiqueta. La configuración solo cambia la presentación; no
modifica el archivo Blueprint ni los datos resumidos en la presentación. Con
exactamente el mismo Blueprint revisado, idioma, etiqueta y marca de tiempo,
los bytes de la presentación son reproducibles.

## Propiedades de confianza

- **Generada localmente y desde memoria.** La presentación se representa a
  partir del mismo Blueprint en memoria que produce `blueprint.toml`. No se ejecuta
  ninguna consulta adicional a la base de datos ni una segunda pasada por el
  catálogo. En modo `--from-toml`, el Blueprint en memoria se carga en cambio desde
  el archivo TOML revisado.
- **Sin red de la aplicación.** La generación de la presentación no abre
  ninguna conexión de red; la lectura de un Blueprint desde una ruta montada
  en red sigue dependiendo de la pila de almacenamiento del host.
- **Sin bibliotecas de terceros.** El generador OOXML está implementado en
  `src/deck.rs` y sus módulos `deck_*`. El archivo `.pptx` es un ZIP compuesto
  por partes XML que puede examinar con `unzip`. No utiliza automatización de
  PowerPoint, servicios de renderizado ni dependencias adicionales.
  Las imágenes de logotipo DBWarp Blueprint y DBWarp, y las fuentes estáticas
  DM Sans están incrustadas en el binario Rust y se escriben como partes de
  medios/fuentes OOXML; la generación no lee una ruta de recurso en tiempo de
  ejecución.
- **Sin identificadores reales ni datos de filas.** Las tablas, columnas e
  índices aparecen como los mismos marcadores anónimos que en el archivo de
  Blueprint (`table-001`, `col-1`, `idx-1`, `schema-A`). Las mediciones de origen
  conservan la precisión documentada; cualquier proyección se calcula solo a
  partir de campos ya presentes en el Blueprint. La presentación no contiene
  nada específico de su base de datos más allá de esa entrada.
- **Reproducible a partir de una entrada fija.** El mismo Blueprint revisado
  produce un `.pptx` idéntico byte a byte para el mismo idioma, etiqueta de
  confidencialidad y marca de tiempo fijada (orden y marcas de tiempo fijos).
  Esto no hace idénticas dos capturas en vivo: también requieren el mismo
  `--anonymization-key-file` protegido, el mismo estado de origen y las mismas
  opciones de captura.

## Contenido

La presentación se adapta al tamaño del esquema:

- **Título:** logotipo y eslogan de DBWarp Blueprint, motor, versión, tipo de
  origen, número de tablas, marca de tiempo de generación y el logotipo de
  DBWarp.
- **Resumen ejecutivo:** señales para dirección sobre escala de migración,
  concentración de datos, complejidad de relaciones e indicadores de evidencia
  para revisión.
- **Resumen:** totales de tablas, filas, tamaño de datos y tamaño de índices,
  además de los números de columnas, índices, claves foráneas y esquemas.
- **Esquemas pequeños** (unas pocas tablas): un panel dimensionado por tabla
  (filas, bytes, tipos de columnas e índices) y un diagrama de claves foráneas.
- **Esquemas grandes:** caracterización en lugar de enumeración:
  - *Tablas más grandes*: las tablas principales por tamaño, con un resto
    `+ N more`.
  - *Composición del esquema*: distribución de tipos de columna y estadísticas
    de índices y totales.
  - *Relaciones*: número de claves foráneas, tablas conectadas frente a
    independientes y las tablas más referenciadas (nodos centrales).
- **Compresión medida** (solo nivel 2): número de tablas muestreadas, proporción
  ponderada de zstd-3, tamaño comprimido proyectado y las tablas muestreadas más
  comprimibles.
- **Lógica de la base de datos más allá de las tablas.** Objetos que no son tablas (`graph` y `analyzed` detallan únicamente): seis grupos en lenguaje sencillo explican la lógica y las dependencias de la base de datos fuera de las definiciones de tablas ordinarias: capas de consulta, lógica ejecutable, comportamiento automático, tipos y objetos que producen valores, dependencias externas y configuración de la plataforma. Los recuentos mostrados provienen del inventario de artefactos Blueprint.
- **Complejidad de los artefactos** (solo con detalle `graph` o `analyzed`): banda agregada de complejidad de los objetos que no son tablas, cobertura de la población de objetos evaluables y bandas de las siete dimensiones. La diapositiva define esas dimensiones como tamaño de la definición, ramificación, uso de funciones, dependencias, requisitos del entorno, código fuente oculto y comportamiento específico del dialecto. Cada dimensión muestra su cobertura junto a su banda, por lo que la evidencia parcial o desconocida no puede confundirse con baja complejidad. Un resultado general `unknown` significa que la evidencia está incompleta; `not applicable` requiere una población de objetos evaluables vacía y cuya integridad esté demostrada.
- **Modelo de confianza:** una diapositiva final que resume las propiedades de confianza
  anteriores.

## Revisión del resultado

El archivo `.pptx` es un paquete OOXML estándar. Para auditar exactamente su
contenido:

```bash
unzip -l blueprint.pptx           # list parts
unzip -p blueprint.pptx ppt/slides/slide1.xml   # read a slide as plain XML
```

Ábrelo en PowerPoint, LibreOffice Impress o Google Slides. El componente de creación de presentaciones es [`src/deck.rs`](../../src/deck.rs) y sus módulos `deck_*`, integrados en el binario Rust. No hay una herramienta separada para crear presentaciones que deba instalarse o auditarse.
