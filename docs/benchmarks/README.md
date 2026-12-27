# Laboratorio procedural · Primera medición

[Escena local](http://localhost:8765/lab.html) · [Plan del motor](../procedural-engine-plan.md)

Chrome en Windows, ANGLE D3D11, NVIDIA GeForce RTX 3080, 1920 × 1080 píxeles internos. Semilla 17, cuatro copias de 1BNA por región de 16 nm. Plantilla de 486 átomos compartida. Los mundos miden 128, 256 y 512 nm por lado. La población es sintética. Los átomos de agua opcionales se cuentan aparte.

## Comparación

Tres repeticiones intercaladas de 72 cuadros por volumen y presupuesto. La misma trayectoria interior incluye reposo, acercamiento, aceleración, giro y regreso. Cada repetición empieza con la caché espacial vacía. Se guarda el primer cuadro aparte y se excluye también un cuadro de preparación. Los percentiles siguientes usan 216 intervalos por fila.

| Límite | Potenciales | Máximo enviado | FPS | p95 en ms | p99 en ms | GPU mediana en ms |
|---:|---:|---:|---:|---:|---:|---:|
|20 000|995 328|19 926|164,8|6,1|6,2|0,36|
|20 000|7 962 624|19 926|164,8|6,2|6,2|0,39|
|20 000|63 700 992|19 926|164,8|6,1|6,2|0,42|
|50 000|995 328|49 572|164,8|6,2|6,2|0,37|
|50 000|7 962 624|49 572|164,8|6,1|6,2|0,42|
|50 000|63 700 992|49 572|164,8|6,1|6,2|0,37|
|80 000|995 328|71 442|164,8|6,1|6,2|0,56|
|80 000|7 962 624|71 442|164,8|6,2|6,2|0,43|
|80 000|63 700 992|71 442|164,8|6,2|6,2|0,53|

El techo de unos 165 FPS es compatible con la cadencia del navegador. Estos datos no determinan el límite de la GPU. En 32³ con límite de 50 000, la CPU de preparación y envío tuvo p95 de 0,2 ms y el dibujo GPU p95 de 1,37 ms. El tiempo de CPU no incluye el navegador completo. Los temporizadores GPU son asíncronos y algunas muestras pueden faltar. Los valores de CPU de 0 ms reflejan la resolución del reloj.

La caché empezó con 84 regiones y llegó a 259 de 512 en la ruta 32³. Sus transformaciones representan hasta 503 496 átomos lógicos, con 41 440 bytes útiles de entradas. Las texturas y el buffer explícitos del laboratorio ocupan 23 392 bytes y la memoria lineal WASM observada fue de 1 507 328 bytes. No se contabilizan aquí estructuras del navegador, framebuffer, controlador ni memoria de vídeo total. Se mandan como máximo 3264 bytes de poses por cuadro con el límite de 50 000. En reposo las poses iguales no se vuelven a transferir.

## Legibilidad

Muestreo por categoría en 256 × 144 píxeles de la misma vista inicial fuera del cronometraje, límite de 50 000.

| Modo | Copia cercana | Otras copias de ADN | Agua |
|---|---:|---:|---:|
| ADN | 5,40 % | 20,78 % | 0 % |
| ADN + agua | 4,08 % | 15,22 % | 9,87 % |
| Aislar copia | 5,40 % | 0 % | 0 % |

Los 80 oxígenos de agua resueltos de 1BNA por copia reducen la visibilidad del objetivo. Además, con un límite común caben menos copias. Por eso se deja el agua oculta al entrar. La prueba no incluye el disolvente completo.

## Alcance

Esta prueba mide generación, visibilidad, caché, transferencia y dibujo de copias rígidas. No hay fuerzas por átomo. Las pruebas Rust cubren identidad, límites de propiedad y regeneración tras expulsión fuera del recorrido medido. La geometría se selecciona por copia completa y la distancia de búsqueda es 52 nm. Los 16 nm de región son el punto de partida. La optimización del tamaño y la sustitución por geometría agregada quedan pendientes.

Datos exportados desde el visor — [20 000](report-20000.json), [50 000](report-50000.json) y [80 000](report-80000.json).

## Etapa 2 · Niebla y detalle en el laboratorio

El catálogo compartido conserva los 486 átomos originales de 1BNA y los 80 oxígenos opcionales. Una partición espacial por el eje más largo genera tres representaciones gráficas adicionales de 128, 32 y 8 esferas de ADN y 16, 4 y 1 de agua. Cada esfera aproxima el volumen sumado de sus componentes, limitado por la envolvente de descarte. Las esferas agregadas carecen de identidad química. Al pulsar, el motor consulta la geometría original en el píxel central. Una silueta aproximada puede cubrir un hueco real y no devolver ningún átomo.

La selección de detalle usa la distancia a la envolvente y el diámetro proyectado de referencia de 0,34 nm. Primero se reserva la cobertura lejana. Las mejoras de detalle se ordenan por distancia normalizada y se cuentan ambas representaciones en el presupuesto de instancias. El HUD cuenta las esferas enviadas, incluso las que el shader omite cuando termina el fundido. El JSON registra las copias por nivel, los átomos del lote de mayor detalle y las llamadas por cuadro.

Durante la transición se alternan dos superficies estáticas mediante máscaras de píxeles complementarias independientes del tiempo. El último 3,5 % de cada intervalo admite invertir el movimiento con las dos representaciones ya coincidentes en pantalla. Puede aparecer un grano fino en la zona de mezcla. La niebla artística se evalúa en la intersección del rayo con la esfera, con distancia radial en nm. Para x = max(0, d − 6) / 46, la transmisión es exp(−4,60517 x (0,42 + 0,58 x)) multiplicada por 1 − smoothstep(0,8, 1, x). A 52 nm coincide con el fondo. Este horizonte solo corresponde a la prueba molecular.

### Medición local con la RTX 3080 a 1920 × 1080

Tres repeticiones de 72 cuadros por volumen, semilla 17 y ADN sin agua. Con presupuesto de 50 000, los tres tamaños dieron 164,8 FPS, p95 de 6,2 ms y un máximo de 25 128 esferas enviadas. Con presupuesto de 20 000 el pico fue 17 524. Con 80 000 el pico volvió a ser 25 128. Las mediciones describen este recorrido y equipo. El mundo de 32³ contiene 63 700 992 átomos potenciales.

La comparación de píxeles en WebGL2 a 640 × 360, con y sin agua, dio cero diferencias al cambiar de lote tras cada fundido y al retirar la copia oculta por la niebla. Al 50 % cada píxel coincidió con una de las dos superficies fijas.

### Ampliación del radio de detalle

A 1080p con focal de 729 px, el primer fundido pasa de 20,1–26,6 nm a 29,4–38,6 nm desde la envolvente. El horizonte sigue en 52 nm. El presupuesto inicial sube a 80 000 para evitar que se acorte el radio durante el recorrido. La presión de carga puede reducirlo, sobre todo con presupuestos menores. En la misma prueba de 32³ se registraron 48 398 esferas como máximo, 164,9 FPS y p95 de 6,2 ms.

## Comparación de intersecciones CPK en WebGL2

La tecla T alterna entre la intersección analítica y el raymarching. La vista dividida aplica la primera a la izquierda y el segundo a la derecha. Ambos usan los mismos rectángulos proyectados, catálogo, cámara, selección, LOD, sombreado y niebla. La selección puntual conserva la intersección analítica con los átomos originales.

El shader recorre el campo de distancia firmado de cada esfera por separado. Parte del plano anterior perpendicular al rayo y avanza hasta el plano tangente en cada iteración. La convexidad permite acelerar la marcha sin saltar la superficie. El máximo es de 16 pasos, con tolerancia de una millonésima del radio. Este cálculo solo sirve para esferas. No evalúa una superficie molecular suavizada ni un campo de distancia global.

La comparación automática usa el modo de materia y presupuesto elegidos. Repite el recorrido predeterminado en los tres volúmenes con ambas técnicas a pantalla completa, invirtiendo el orden en la segunda repetición. La vista dividida mide el coste conjunto y queda fuera de los resultados individuales. La GPU puede no exponer tiempos. El refresco de pantalla puede limitar los FPS.

En Chrome a 1920 × 1080 con RTX 3080, ADN sin agua y presupuesto de 80 000, coincidieron las instancias y los recuentos por LOD en los 648 pares de cuadros. En 32³ se midieron 164,8 FPS y 0,31 ms GPU de mediana para impostores, y 164,9 FPS y 0,34 ms para raymarching. La diferencia es pequeña y puede variar entre ejecuciones.

## Campo de distancia molecular completo de 1BNA

La tecla T recorre impostores, raymarching por esfera y SDF molecular. La vista dividida usa las tres técnicas en ese orden, de izquierda a derecha. La selección de la vista dividida usa la técnica central. El benchmark automático alterna el orden y mide 27 recorridos a pantalla completa. La columna de copias permite comparar el mismo conjunto visible aunque la cantidad de primitivas cambie.

Rust genera una unión suavizada de todas las esferas originales de la plantilla 1BNA. El parámetro de suavizado es 0,08 nm. El volumen local mide 6,6 nm por lado con 144³ vóxeles de unos 0,0458 nm. Una textura RGBA8 almacena el color interpolado y la distancia truncada a ±0,4 nm. Otra R16UI conserva la serie PDB más cercana al centro del vóxel. En las fronteras entre átomos la selección tiene precisión de vóxel. La unión aproxima una superficie visual y puede rellenar huecos pequeños. No es una superficie de exclusión del solvente ni una modificación de los radios químicos.

WebGL2 recorre cada copia en coordenadas locales con hasta 96 pasos y tolerancia de 0,003 nm. La normal procede de diferencias centrales y una muestra a 0,18 nm estima la oclusión local. Se mantienen las mismas transformaciones, recorte, niebla y navegación. El presupuesto de esferas y los LOD de agregados afectan a los dos modos por esfera. El SDF usa la misma resolución en todas las copias visibles y una llamada instanciada. El campo es rígido y se comparte entre copias. Una deformación interna requeriría actualizarlo. Se genera al primer uso y se guarda por separado para ADN y ADN con los 80 oxígenos de agua. Cada variante ocupa 17,09 MiB de texturas. El envío mide tiempo CPU de las llamadas de carga, sin esperar una barrera GPU.

Prueba en Chrome, RTX 3080, 1920 × 1080, plantilla sin agua, presupuesto 80 000, semilla 17. Se verificaron los mismos recuentos de copias en 648 tríos de cuadros. El campo tardó 122,1 ms en generarse y 11,2 ms en enviarse, fuera del recorrido. En 32³ las tres técnicas alcanzaron 164,8 FPS con 147 copias visibles como máximo. Las medianas GPU fueron 0,31, 0,41 y 0,99 ms respectivamente. El coste del SDF incluye la oclusión y el suavizado. El refresco limita la comparación por FPS en este equipo.

## Dinámica de cien pares y SDF por nucleótido

En /nucleotides.html, T alterna los impostores y el SDF. Espacio pausa la dinámica y conserva el vuelo libre. La vista dividida comparte las mismas posiciones. El control de posición fija un sitio en la cadena y R centra la cámara. Se usa la hélice sintética de 100 pares, el motivo repetido y las plantillas de nucleotide_templates.pdb del proyecto, independientes de la estructura experimental 1KX5.

build.ps1 ejecuta examples/bake_nucleotides.rs y escribe web/structures/nucleotide_fields.bin. Cada una de las cinco variantes, incluidos los extremos sin fosfato, tiene 72³ muestras en una caja de 2,1 nm. La unión usa 0,018 nm de suavizado. El fichero tiene los planos de color y distancia RGBA8 e identificador local R16UI de cada plantilla consecutiva. Los 200 nucleótidos comparten estos campos. En cada cuadro las transformaciones incorporan la rotación y las correcciones de los enlaces del modelo de DuplexMotion. La selección combina el primer átomo del residuo y la posición local para consultar los datos originales. No se modela deformación interna de la unidad.

La prueba ejecuta dos ciclos de 180 cuadros por técnica en orden ABBA, con pasos de 1/30 s. Se mide también una apertura fija, excluyendo el fondo común de las imágenes. A 1080p en Chrome con RTX 3080, la intersección sobre unión de las siluetas dio 99,45 % y el error absoluto medio RGB fue 7,41/255. La mediana GPU fue 0,18 ms con impostores y varió de 1,01 a 3,34 ms en dos ejecuciones con SDF. Ambas técnicas alcanzaron aproximadamente 165 FPS. La coincidencia de siluetas no implica igualdad de color, normales ni precisión de selección.

## Brazo y región expuesta

/chromatin.html usa los registros ATOM de [1KX5](https://www.rcsb.org/structure/1KX5), descargados de https://files.rcsb.org/download/1KX5.pdb. Conserva las coordenadas en nm, las cadenas I/J de ADN y A–H de histonas y los números de serie para cada instancia. Excluye HETATM, incluidos los sitios de agua e iones. Se aplican colores distintos al carbono según pertenezca a histonas o ADN. La estructura de referencia es una partícula experimental reconstituida y no describe una secuencia cromosómica humana completa.

El brazo es una trayectoria plegada sintética de semilla fija. Las repeticiones usan el mismo núcleo, sin ajuste estérico ni validación de contactos. Los conectores son tramos sintéticos de doble hélice generados con nucleotide_templates.pdb, con paso axial de 0,34 nm y 10,5 pares por vuelta. Se orientan entre los extremos de la trayectoria y no se ha ajustado la continuidad química de las uniones. La selección distingue estos átomos de los de 1KX5. El bucle comparte el horizonte de visibilidad de la zona compacta. La selección de un átomo solo se ofrece cuando se dibuja su geometría real.

El bucle de 132 nucleosomas visualiza un dominio expuesto, sin inferir actividad transcripcional ni reproducir la transición entre mitosis e interfase. Las 197 pb por unidad sirven para estimar escala, sin imponer una longitud física fija a los conectores. El tamaño toma como referencia la [mediana genómica de genes codificantes humanos](https://pmc.ncbi.nlm.nih.gov/articles/PMC6549324/) y una [repetición media aproximada de 190–200 pb](https://www.ncbi.nlm.nih.gov/books/NBK45032/). No existe una correspondencia obligatoria entre un gen, un bucle y la región local que se hace accesible.

### Visibilidad local del brazo

La niebla radial permanece despejada hasta 7 nm y se vuelve opaca a 32 nm en todas las vistas. A mayor distancia solo se ve la sombra de un volumen de densidad calculado una vez a partir de los centros. La cuadrícula 64 × 128 × 80 tiene celdas de 16 nm. El trazado de volumen se realiza a un sexto de la resolución en cada eje. El efecto de refracción y desenfoque depende de la transmisión y del tiempo. Es una aproximación visual al medio denso. En la posición de inicio se comprueba que no se envían instancias de nucleosomas. Toda geometría visible conserva los radios atómicos originales. Rust descarta bloques de hasta 128 átomos usando límites conservadores que nunca se dibujan. La niebla se aplica por píxel en el punto de intersección con cada átomo. El shader descarta las esferas fuera de cámara antes de proyectar sus rectángulos tangentes.

Prueba exploratoria en Chrome a 1920 × 1080 desde el desplazamiento −90 en el selector, movimiento lateral D durante 100 cuadros. Antes se observaron 5,2 FPS y después 164,9 FPS. La duración y el desplazamiento varían con la frecuencia de cuadro, por lo que sirve para comprobar la caída y su corrección local, sin estimar una aceleración general.



### Continuidad a través del fluido

En /chromatin.html se superponen tres contribuciones. El detalle CPK se atenúa entre 7 y 32 nm. A partir de 14,7 nm, la densidad de grupos atómicos empieza a contribuir a la silueta. Llega a su intensidad normal a 29,8 nm y se desvanece entre 53,8 y 112 nm. La sombra de conjunto del brazo continúa a mayor distancia.

La capa intermedia se calcula a un sexto del ancho y alto del lienzo. Proyecta muestras difusas que acumulan espesor óptico a partir de los mismos bloques de átomos, incluido el ADN de enlace. No tiene superficie opaca, profundidad de colisión ni identificadores seleccionables. La imagen se reutiliza mientras no cambien la cámara, el filtro o el tamaño del lienzo. Es una aproximación visual. El tamaño de la mancha aumenta con la distancia y no es una medida molecular.

La prueba en Rust verifica que la silueta siga recibiendo muestras a 48 y 78 nm cuando ya no se envían átomos aislados. Se revisó también un retroceso en navegador desde la región expuesta a 24 nm.

### Luz de cámara

En cromatina, L alterna entre la luz de cámara y el ambiente anterior. El foco está desplazado ligeramente hacia arriba y a la izquierda del ojo para dar relieve. El perfil angular cae suavemente entre unos 15° y 43° del eje de la mirada. La atenuación es 1 / (1 + (d / 15 nm)²), con un límite suave para los reflejos. El fluido y la silueta usan el mismo perfil angular. Es un recurso de visualización, sin simulación de dispersión física ni sombras proyectadas entre átomos. No cambia la selección, el tamaño ni el horizonte de descarte.

## Fluctuaciones térmicas de los nucleosomas

En [el bucle expuesto](http://localhost:8765/chromatin.html#bucle) y [la zona compacta](http://localhost:8765/chromatin.html#compacta) la tecla T alterna movimiento y reposo. Desactivar restablece la configuración inicial y la semilla. Espacio congela las posiciones y velocidades sin bloquear la cámara. La interfaz permite variar la temperatura de referencia entre 270 y 360 K y el tiempo de reproducción entre 0,25× y 2×. La gráfica muestra los últimos 120 cuadros del centro elegido en el selector y su distancia al reposo en nm. Al volar lejos de ese centro la lectura sigue referida al mismo nucleosoma.

El modelo educativo usa cuerpos rígidos, con traslación y pequeñas rotaciones. Cada núcleo recibe impulsos gaussianos reproducibles mediante un generador propio derivado del índice estable y la semilla 17. El integrador usa pasos de 1/120 s de reproducción. Con fricción γ = 9 por segundo y paso h, la velocidad retenida se multiplica por exp(−γh). La desviación del impulso lineal es 1,55 nm/s multiplicada por la raíz de (1 − exp(−2γh)) T / 310 K. Para el impulso angular se aplica un factor 0,14 rad/nm. Se acoplan las traslaciones de los vecinos de cadena con coeficiente 18 s⁻². El retorno al reposo tiene coeficiente 24 (1 + 1,8 N) s⁻², donde N cuenta contactos de centros a menos de 20 nm en la geometría original, excluidos el propio núcleo y sus dos vecinos consecutivos. Las dos zonas usan la misma ley. Es una aproximación de confinamiento, sin respuesta global a choques ni parámetros experimentales de difusión.

La proyección de las distancias entre extremos reparte los ajustes entre traslación y rotación. Se conserva el número original de pares de cada enlace. La química exacta de las uniones sigue fuera del modelo. El detalle atómico y la densidad intermedia comparten las poses. La sombra lejana permanece estática. Los núcleos se activan a 48 nm y se suspenden a 58 nm de la cámara, con revisión de la vecindad cada 2 nm de recorrido. Conservan el estado durante la suspensión. Aislar 1KX5 es un filtro visual y conserva las restricciones físicas.

### Detalle atómico local

[Cola de H3, cadena E](http://localhost:8765/chromatin.html#cola) abre la estructura [1KX5](https://www.rcsb.org/structure/1KX5) aislada. El selector Relieve compara la iluminación original y la difusión suavizada, con la misma profundidad y selección CPK. El acabado suave ensancha el lóbulo difuso y reduce el brillo especular. Ninguno implementa oclusión ambiental o una superficie de exclusión del solvente.

El reloj de cada núcleo determina fases reproducibles de oscilación, con amplitud proporcional a la raíz de T/310 K. La vibración individual tiene una amplitud de entrada de 0,007 nm por eje a 310 K hasta 2,8 nm del ojo. Se atenúa hasta 4,8 nm y conserva una franja inmóvil de 0,45 nm para los contactos. Los extremos seleccionados de A, E, H, B y G se flexionan mediante rotaciones acumuladas sobre ejes N–CA de residuos pares, excluida la prolina. Su peso depende de la distancia al extremo y cae de 6 a 12 nm. Los tramos y frecuencias son elecciones visuales. La [movilidad de las colas de H3 y H4](https://pubmed.ncbi.nlm.nih.gov/24088044/) motiva la animación. Las trayectorias son ilustrativas.

Las restricciones mecánicas usan separaciones de referencia entre 0,095 y 0,195 nm dentro de cada cadena del PDB o dentro de la plantilla de enlace generada. Son vecinos geométricos, sin asignación de órdenes de enlace. Una grilla de 0,40 nm busca contactos locales. La separación objetivo es el 94 % de la suma de radios, limitada dentro de cada cuerpo por la distancia inicial menos 0,004 nm. Se omiten vecinos internos a menos de 0,21 nm. Se alternan proyecciones de contacto y longitud y se termina priorizando la longitud. Los desplazamientos se calculan en Rust y se transfieren a WebGL por bloques de 128, manteniendo los índices del catálogo.

La corrección actúa sobre posiciones locales sin transmitir impulsos a todo el brazo. Puede quedar penetración, especialmente donde el enlace recto sintético ya atraviesa la estructura. En la prueba de cinco uniones y diez instantes por unión la suma de déficits de distancia entre cuerpos en los pares detectados se redujo un 65 % respecto de las poses rígidas. La desviación máxima de longitud en esa prueba fue 0,00151 nm. El resultado depende del recorrido y del conjunto de contactos.

### Comparación reproducible

El botón Comparar FPS y movimiento ejecuta dos pasadas por condición, en orden sin/con/con/sin física en cada región. Usa un mundo temporal, conserva la cámara de vuelo y descarta el calentamiento. Cada pasada barre 1,4 nm a cada lado desde 13 nm de distancia durante 180 pasos de 1/60 s simulados, independientemente de la velocidad del visor. La prueba conserva la temperatura seleccionada. RMS es la raíz de la media de las distancias al reposo al cuadrado sobre cinco centros contiguos y todos los cuadros medidos. Las repeticiones usan la misma semilla para comparar tiempos, no son réplicas biológicas independientes.

En Chrome a 1920 × 1080, con relieve suave, luz de cámara a su intensidad inicial y 310 K, se obtuvo lo siguiente.

| Región | FPS en reposo | FPS con física | p95 con física | Física media por cuadro | RMS de cinco centros | Activos (mediana) |
|---|---:|---:|---:|---:|---:|---:|
| Bucle expuesto | 164,8 | 164,8 | 6,2 ms | 0,087 ms | 0,349 nm | 9 |
| Compacta | 164,8 | 146,2 | 12,2 ms | 2,269 ms | 0,137 nm | 135 |

El contador de FPS está cerca del refresco del monitor. Física mide el tiempo de CPU de la llamada a Rust, incluida la gestión de vecindad, sin GPU. Los tiempos son específicos de este equipo y estos trayectos. La relación de movimiento 2,54× es un resultado del modelo y la semilla, no una estimación experimental.
