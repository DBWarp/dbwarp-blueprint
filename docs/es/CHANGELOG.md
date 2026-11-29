# Historial de cambios

> **Aviso de traducción:** Esta es una traducción asistida por máquina pendiente de revisión técnica por una persona nativa y puede contener errores. No debe considerarse texto apto para uso contractual. Consulte el [documento canónico en inglés](../../CHANGELOG.md).

**Idiomas:** [English](../../CHANGELOG.md) | [Deutsch](../de/CHANGELOG.md) | [Français](../fr/CHANGELOG.md) | **Español** | [Polski](../pl/CHANGELOG.md) | [日本語](../ja/CHANGELOG.md) | [简体中文](../zh/CHANGELOG.md)

Las versiones de publicación identifican al recopilador. La versión del esquema
Blueprint y la codificación de las muestras de compresión son contratos de
compatibilidad independientes; consulte [FORMAT.md](FORMAT.md) y
[medición de compresión](COMPRESSION_MEASUREMENT.md).

## 1.6.1

### Captura y correcciones para el operador

- La generación de la presentación verifica que la ruta PowerPoint sea diferente de la ruta de entrada o salida Blueprint antes de escribir cualquiera de los archivos.
- Las capturas alternativas de MySQL y SQL Server emiten `len_avg = 0` para longitudes no medidas. Los anchos de columna declarados ya no aparecen como promedios observados.
- Los scripts de concesión de permisos de PostgreSQL terminan con un error si la contraseña del recolector está vacía o aún configurada con el marcador de posición.
- PostgreSQL La eliminación predeterminada tiene el mismo alcance de esquema que el aprovisionamiento. Para un alcance seleccionado, copie la lista de esquemas separada por comas de cada nivel en el script de revocación. Privilegios adicionales, como UPDATE, bloquean la eliminación y revierten la transacción.
- Las compilaciones a partir de archivos fuente descomprimidos informan sobre la revisión de origen y un estado desconocido del árbol de trabajo.
- El registro de auditoría guarda la versión del compilador proporcionada o `rustc-unspecified` cuando la compilación no proporcionó ninguna.

### Construir a partir del código fuente

- Compile los binarios de la versión publicada con Rust 1.99.1 y registre el compilador exacto en la información de procedencia de la versión. Las compilaciones ordinarias desde el código fuente aceptan un compilador instalado cuya versión sea igual o superior a la mínima indicada en `Cargo.toml`, sin descargar el compilador de la versión publicada.

### Evidencia de tipos de PostgreSQL

- Corrija el valor portable de `type` para las columnas PostgreSQL `timestamp(n) with time zone`, de `timestamp` a `timestamptz`, de acuerdo con la asignación existente para las declaraciones simples `timestamptz`. Las comparaciones con los Blueprints de 1.6.0 mostrarán este cambio de tipo.
- Mantenga privados los nombres de tipos PostgreSQL definidos en el sitio, incluso cuando un tipo se haya creado en `pg_catalog`; las declaraciones nativas requieren pruebas de que el tipo es integrado.
- Conserve las declaraciones de catálogo seguras para el "sanitizer" PostgreSQL para los tipos base, de rango y multirango integrados, y para los tipos de extensión `citext`, `vector`, `halfvec`, `sparsevec`, `hstore`, `geometry` y `geography` aprobados. Los prefijos de esquema se eliminan antes de que se escriba la declaración. Las declaraciones canónicas que contienen identificadores entre comillas, incluido el `"char"` integrado de PostgreSQL, siguen omitiéndose.
- Mantenga los dominios, enumeraciones, compuestos, otras extensiones y otros nombres de tipos definidos por el sitio fuera de Blueprint. Si la consulta opcional de origen de tipo no se puede completar, las nuevas declaraciones afectadas se omitirán sin retirar el inventario de tablas o columnas. Una fila opcional ilegible solo omite los datos de esa fila y deja disponibles otros datos legibles. El catálogo de columnas obligatorio aún proporciona las declaraciones integradas de tiempo y marca de tiempo.
- Añada las declaraciones de tiempo y marca de tiempo PostgreSQL, conservando
  la precisión declarada y la identidad de la zona horaria, sin retener los
  identificadores de origen.
- Registre datos estructurales de las columnas de PostgreSQL: `type_kind` para
  columnas de tipo array, dominio, compuestas, de rango y de enumeración;
  `member_count` para el número exacto de miembros de la enumeración; y
  `domain_has_check`, que incluye restricciones CHECK heredadas de dominios
  base. Nunca se escriben nombres de tipos ni etiquetas de enumeración. Si
  esta consulta opcional no puede completarse, solo se omiten estos datos.

### Seguridad y dependencias

- Esta versión actualiza las pilas de dependencias de Arrow, Parquet, TLS, el entorno de
  ejecución asíncrono y la compresión a las versiones compatibles
  más recientes, junto con los
  avisos y archivos de licencia de terceros correspondientes. La versión elimina la
  dependencia `rustls-pemfile` no mantenida utilizando el soporte mantenido
  PEM en `rustls-pki-types`; las comprobaciones de avisos de seguridad solo conservan
  las excepciones documentadas para las dependencias que no tienen una versión
  parcheada.
- MySQL `verify-ca` clasifica los fallos de rustls relacionados con el nombre
  del certificado según su error tipado. Verifica la cadena de CA
  proporcionada sin exigir que coincida el nombre de host, mientras que
  cualquier otro fallo del certificado sigue siendo fatal.

- Acepta archivos SQL Server CA que contengan un paquete de certificados PEM o un solo certificado DER. Se ignora la marca de orden de bytes UTF-8 inicial para los archivos escritos por versiones anteriores de Windows PowerShell.
- Blueprint acepta archivos CA de PostgreSQL y MySQL que comienzan con una marca de orden de bytes UTF-8, como ya hacía para SQL Server.

### Núcleo compartido de Blueprint

- La biblioteca central compartida Blueprint, que lee y valida archivos
  Blueprint, recibió correcciones internas. La salida Blueprint del CLI no se
  ve afectada por ellas.

### Paquete de captura preliminar de Oracle

- Los scripts de captura Oracle Basic DBA se modificaron en esta versión, por lo que su resumen de script registrado cambió. Utilice el paquete de captura que se incluye con 1.6.1. Un spool capturado con un paquete anterior se rechazará con `DBP1505E` y debe ser capturado nuevamente.

### Presentación

- Actualice la diapositiva de título con el logotipo DBWarp Blueprint, el
  color de acento Blueprint Sky y el logotipo DBWarp en la esquina inferior
  derecha. Las demás diapositivas conservarán la paleta de colores existente
  de la empresa.
- Incluya la firma gráfica DBWarp Blueprint en el pie de cada diapositiva de
  contenido, con el mismo tamaño que la marca denominativa anterior.

### Terminal

- El logotipo del terminal es ahora la firma DBWarp Blueprint, elegida según
  el ancho: en una línea a partir de 90 columnas, con DBWarp sobre Blueprint a
  partir de 48 columnas y como texto sin formato en terminales más estrechos.
  El ancho se lee desde la consola en Windows, Linux y macOS.
- `--help` y `--version` muestran el logotipo solo cuando su salida se dirige
  a un terminal. Por tanto, la salida canalizada o capturada contiene solo
  texto. `--banner` siempre muestra el logotipo.
- Las representaciones muestreadas `half`, `blocks` y `braille` del logotipo
  de DBWarp se han retirado. `--banner-mode` sigue aceptando esos valores y
  todos muestran la firma DBWarp Blueprint.

### Entorno de origen de SQL Server

- Solicite la evidencia opcional de capacidad del sistema operativo de SQL
  Server para cada modo de detalle de artefactos distinto de `none`:
  `summary`, `graph` y `analyzed`. Con `--artifact-detail none`, la
  capacidad no se solicita. Una DMV no disponible solo reduce la información
  complementaria del entorno de origen.

### Redacción para operadores y presentaciones

- Use tokens de motivo estables y sin identificadores para los fallos de la
  vista previa de Oracle, en lugar de nombres de diagnóstico específicos de la
  implementación. Simplifique las advertencias de Oracle, la ayuda de la CLI,
  los metadatos de la presentación y la diapositiva de confianza para que
  describan el comportamiento visible para el operador, en vez de tipos o
  métodos de implementación internos.


- Conserve un Blueprint completado cuando no se pueda escribir su presentación
  PowerPoint opcional. El comando informa de `DBP1506W` y finaliza
  correctamente.
- Avise con `DBP1431W` cuando los datos requeridos del catálogo omitan uno o
  más propietarios Oracle seleccionados, conservando todos los propietarios
  legibles.

## 1.6.0

### Esquema Blueprint v7

- Emite el esquema v7 con clasificación explícita de tablas, organización del
  almacenamiento, particionado, estado de los segmentos, ordinales de columnas
  y semántica más completa de tipos, nulabilidad, valores generados e identidad.
- Añade evidencia por tabla y para toda la captura sobre estructura, recuentos
  de filas, bytes asignados, estadísticas y observaciones del entorno de
  origen. La evidencia ausente, denegada, mal formada o limitada por la
  selección permanece explícita en lugar de representarse como un cero medido
  o un inventario completo.
- Añade al inventario de artefactos el estado de requisitos por objeto basado
  en el catálogo y evidencia acotada de complejidad. La completitud agregada
  permanece falsa cuando no puede demostrarse que un catálogo requerido o la
  población de evaluación seleccionada estén completos.
- Mantener la compatibilidad con las versiones de esquema desde schema-v1 hasta schema-v6. Las versiones anteriores podrían no leer archivos schema-v7.
### Fidelidad y seguridad de la captura

- Mantiene separadas las lecturas acotadas completas, las muestras parciales y
  las estimaciones del catálogo en PostgreSQL, MySQL y SQL Server, incluidos
  los límites de seguridad por filas y herencia, las ventanas de rango
  adaptativas de MySQL y las tablas optimizadas en memoria de SQL Server.
- Refuerza la coherencia de cardinalidad, recuentos NULL, particiones,
  relaciones y agregados para impedir que la evidencia redondeada o incompleta
  se convierta en una afirmación exacta.
- Informa de la cobertura de tablas externas de SQL Server como una limitación
  explícita cuando PolyBase no está instalado.
- Mantiene la captura acotada por límites de filas, bytes, valores y tiempo.
  La degradación no fatal permanece visible en el Blueprint y en la auditoría
  mediante códigos de mensaje estables.

### Límite del alcance de Oracle

- Esta versión agrega la captura de catálogo Oracle Basic para Oracle 12c, 19c,
  21c y 23ai/26ai como una vista previa: solo captura el catálogo y no lee filas
  de tablas; está habilitada mediante un mecanismo de confirmación. Consulte
  `sql/grants/ORACLE_PREVIEW.md` para obtener información sobre las limitaciones.

### Artefactos de publicación y autenticación

- Los archivos de publicación de Linux incluyen la autenticación
  Kerberos/GSSAPI de SQL Server. Cargan el entorno de ejecución Kerberos de la
  plataforma solo cuando se selecciona la autenticación integrada, por lo que
  el recopilador se inicia sin bibliotecas Kerberos; la falta del entorno de
  ejecución se informa con `DBP1604E` solo para la autenticación integrada. Los
  binarios de publicación de Windows siguen incluyendo la autenticación SSPI
  de SQL Server.
- Ambos modos integrados utilizan la credencial del sistema operativo y
  rechazan la conexión cuando el principal del servidor no coincide con el
  esperado.

### Operación y compatibilidad

- Los scripts de permisos Enhanced para SQL Server añaden un permiso a nivel de
  servidor en un lote separado: `VIEW SERVER STATE` para SQL Server 2019 y
  `VIEW SERVER PERFORMANCE STATE` para 2022 y 2025. Esto permite que una captura
  Enhanced con `--artifact-detail graph` o `analyzed` informe de bandas
  aproximadas de CPU y memoria para un servidor autogestionado. Basic y
  Standard no lo otorgan e informan de esas bandas como desconocidas; un DBA
  puede eliminar el lote para conservar Enhanced sin ese permiso.
- Actualiza la pila de dependencias de SQL Server, PostgreSQL, Parquet y la
  autenticación de Windows a versiones que corrigen avisos de seguridad
  publicados. El controlador de SQL Server pasa a la versión 0.13; `--tls-ca`
  conserva su significado restrictivo y solo confía en la CA proporcionada.
  `--max-wall-secs` sigue siendo el único plazo para toda la captura.
- SQL Server solo lee la capacidad del sistema operativo cuando se solicita el
  análisis de objetos que no son tablas (`--artifact-detail graph` o
  `analyzed`). Las demás capturas registran las bandas de capacidad como no
  solicitadas en lugar de como una lectura fallida.
- La documentación en inglés sigue siendo la referencia. El Markdown traducido
complementario y contiene su propio aviso de traducción.

### Presentación

- Añade a la presentación una diapositiva de objetos que no son tablas y otra
  diapositiva independiente sobre la complejidad de los artefactos. La
  diapositiva de complejidad solo aparece cuando se capturó la complejidad y
  muestra la cobertura junto a cada banda, de modo que la evidencia incompleta
  nunca se muestra como complejidad baja.

## 1.5.1

### Captura y fidelidad

- Conserva el esquema Blueprint v6 y distingue las estimaciones del catálogo,
  las observaciones muestreadas y la evidencia no disponible sobre la actualidad
  de las estadísticas.
- Mejora la medición de cargas binarias, el análisis de cargas ya comprimidas
pruebas de compresión con límites definidos. Las relaciones obtenidas de diferentes valores de `sample_encoding` no son intercambiables; verifique la codificación antes de comparar las relaciones.
- Acota los reintentos adaptativos de muestreo de MySQL y SQL Server, incluidos
  los valores de tamaño excesivo y la expansión por el juego de caracteres.
  Registra el sesgo restante debido a prefijos y conserva los metadatos de
  longitud original de los valores muestreados.
- Corrige la detección de truncamiento de MySQL cuando el juego de caracteres de
  la conexión cambia la longitud de los bytes devueltos.

### Operación y revisión

- Aclara la configuración de cuentas dedicadas con privilegios mínimos, las
verificación de la compilación comparativa y las versiones de la base de datos admitidas.
- Actualiza la documentación traducida automáticamente y los textos de ejecución,
  manteniendo el inglés como referencia autoritativa y las traducciones como
  complemento.
- Añade el historial de versiones y las instrucciones de soporte y contribución
  a las distribuciones de código fuente y de binarios.
### Compatibilidad.

Los Blueprints existentes siguen siendo legibles por el nuevo recolector. Lo contrario no está garantizado: la versión 1.5.0 no acepta el nuevo campo opcional `sample_layout`, y las versiones anteriores pueden rechazar las nuevas codificaciones de muestra de compresión. Utilice la misma versión para generar un archivo y para crear una presentación a partir de él.

Fija la versión exacta del artefacto y el valor hash. Los resultados de una versión no están garantizados de coincidir con otra.

## 1.5.0

La versión anterior proporciona captura con esquema v6 para PostgreSQL, MySQL y
SQL Server, inspección de archivos estructurados, salida local de Blueprint y
presentaciones, y scripts de concesión de permisos que tienen en cuenta la
versión. Consulte la
[etiqueta de la versión](https://github.com/DBWarp/dbwarp-blueprint/releases/tag/v1.5.0)
para obtener su código fuente y sus artefactos exactos.

Para informar de problemas, consulte [SUPPORT.md](SUPPORT.md). Para las
instrucciones de contribución, consulte [CONTRIBUTING.md](CONTRIBUTING.md).
