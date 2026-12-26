# Living in a Cell · Plan del motor procedural

Documento de diseño. Las cifras de rendimiento son objetivos de prueba, pendientes de medir. El visor actual no cambia en esta etapa.

## Objetivo

Volar desde el exterior celular hasta un átomo sin cambiar de espacio. El coste por fotograma debe depender de lo visible y de los procesos activos. Mantener Rust, WebAssembly, WebGL2 y shaders propios. Conservar cámara FPS, ratón capturado, rueda de velocidad y Shift temporal. Las distancias se expresan en nanómetros. Para ampliar el mundo usar coordenadas globales de doble precisión y restar el origen de la cámara antes de enviar posiciones relativas a la GPU.

## Qué verá el usuario

El agua representa alrededor del 70 % o más de la masa celular. Las macromoléculas suelen ocupar cerca del 20–30 % del volumen citoplasmático. Son medidas distintas. El espacio entre ellas contiene sobre todo disolvente y solutos. Ambas cifras son orientativas y dependen del sistema.

Fuentes — [Cooper, The Molecular Composition of Cells](https://www.ncbi.nlm.nih.gov/sites/books/NBK9879/) y [Hacinamiento macromolecular en el citoplasma](https://pmc.ncbi.nlm.nih.gov/articles/PMC2586562/).

Separar tres decisiones por entidad. Qué existe en el modelo, qué requiere simulación y qué se dibuja. La opacidad CPK es una convención de visualización. Ocultar una entidad no borra su identidad ni interrumpe automáticamente sus interacciones.

| Materia | Exploración predeterminada | Inspección local |
|---|---|---|
| Agua | Medio continuo sin esferas individuales | Muestra explícita opcional en un volumen pequeño. Distinguir agua experimental de agua generada. |
| Iones y metabolitos | Campos de concentración o muestras dispersas y reproducibles | Individuos cercanos de las especies elegidas |
| Proteínas de fondo | Superficies simplificadas y densidad agregada a distancia | Detalle atómico disponible, con prioridad para lo seleccionado |
| Membranas | Envoltura semitransparente y atravesable por la cámara | Parche detallado y plano de corte reversible |
| ADN, ARN y complejos activos | Silueta reconocible y nivel de detalle según tamaño aparente | CPK completo cuando haya coordenadas. Conservar la maquinaria directamente implicada. |

Tres modos propuestos. Exploración para viajar, inspección para aislar un proceso y densidad para comprobar cuánto material se está omitiendo. Mostrar los filtros activos en el inspector. El modo de densidad se restringe a un volumen acotado y distingue muestras de recuentos completos.

Al acercarse demasiado a una superficie, aplicar un recorte suave centrado en la cámara. Si un objeto tapa el objetivo seleccionado, permitir un corte local a lo largo de la línea de visión. Preservar el objetivo, evitar desplazar materia y restaurar el contexto al salir. La cámara es un observador sin volumen físico. Evitar millones de esferas transparentes superpuestas. Descartar lo oculto antes de generar geometría y usar un medio continuo para el fondo.

## Punto de partida

- `src/cell_world.rs` y `src/morphology.rs` generan variaciones reproducibles. Las partículas de contexto se construyen juntas.
- `src/dna_structure.rs` conserva 4094 átomos y sus vecinos para el fragmento de 100 pares. `src/spatial_segment.rs` y `web/molecular_renderer.js` ya permiten descartar segmentos fuera de cámara.
- `src/duplex_motion.rs` ofrece una prueba de física local, suspensión y recuperación con torsión parcial.
- `web/shaders/landmark.frag` atenúa el color de los objetos ya enviados a la GPU. Falta descartar detalle antes de construirlo o transferirlo.

## Contratos de arquitectura

| Componente | Responsabilidad |
|---|---|
| Catálogo de plantillas | Conservar geometría local, elementos, radios, identificadores, procedencia y representaciones reutilizables. |
| Identidad estable | Clave compuesta por versión, semilla, región de origen, entidad y átomo local. Preservarla si la entidad se mueve. Los índices GPU son temporales. |
| Índice espacial | Cuadrícula dispersa por escala. Usar piso matemático en coordenadas negativas. Una región propietaria por objeto y referencias vecinas si cruza límites. |
| Generación | Muestreo por clave independiente del orden de visita. Compartir márgenes y resolver conflictos de borde con prioridad estable. Respetar compartimentos y exclusiones. |
| Caché y persistencia | Regenerar lo estático. Conservar solo los cambios, eventos y estados relevantes. Fijar objetos seleccionados o activos hasta guardar su estado. |
| Visibilidad | Aplicar filtros por materia, horizonte y volumen de cámara antes de pedir detalle. Mantener presupuestos distintos de geometría y física. |

## Etapas y criterios de avance

### 0 · Medición y prueba de legibilidad

Crear un recorrido reproducible con exterior, entrada en el núcleo, zona molecular densa, giro rápido, aceleración, selección, reposo y vuelta. Comparar exactamente la misma escena con agua explícita, agua implícita y aislamiento de una molécula. Registrar cobertura de pantalla por categoría y visibilidad del objetivo.

Medir tiempos de generación, física, transferencia y dibujo. Registrar fotogramas p50, p95 y p99, bytes CPU y GPU, llamadas de dibujo y átomos potenciales, residentes, enviados y físicamente activos. Separar GPU real de renderizado por software. Instrumentación opcional fuera de la interfaz normal.

Se completa al tener una línea de base y elegir una política de visibilidad que permita orientarse sin crear espacios físicos artificiales.

### 1 · Población virtual y memoria acotada

Construir catálogo, regiones, generación por semilla y caché. Probar una escena sintética separada de la célula. Cada región contiene cuatro copias de 1BNA con 486 átomos cada una. Compartir la geometría y diferenciar identidades. Esta carga no representa una concentración celular real.

| Cuadrícula | Regiones posibles | Átomos potenciales |
|---|---:|---:|
| 8³ | 512 | 995 328 |
| 16³ | 4096 | 7 962 624 |
| 32³ | 32 768 | 63 700 992 |

Calcular la población por fórmula sin reservar todas las regiones. Empezar con cubos de 16 nm y comparar otros tamaños conservando densidad. Repetir una trayectoria interior con semilla, vecindad y distancia visible idénticas. Mantener las fronteras fuera del horizonte de carga.

Se completa al cruzar límites sin duplicados, expulsar regiones y recuperar las mismas identidades y posiciones. Comparar tres ejecuciones por volumen, incluyendo arranque en frío y caché caliente.

### 2 · Niebla, descarte y detalle progresivo

Calcular primero qué límites espaciales intersectan la cámara y el horizonte de detalle. Usar la distancia a la superficie más próxima del objeto. Conservar objetos grandes que cruzan un borde. Seleccionar detalle según el error geométrico proyectado en píxeles. Priorizar la selección y los procesos cercanos.

Modelar la transmisión visual del medio con T(d) = exp(−σd), con d en nm y σ en nm⁻¹. Para una transmisión del 1 %, el horizonte orientativo es 4,605/σ. Aplicar el corte únicamente cuando la contribución visual sea despreciable. Ajustar por compartimento y escala de representación. Esta niebla es una decisión artística.

Pasar de CPK a iluminación simplificada, superficie molecular, agregados y densidad continua. Mezclar niveles en una banda de transición con histéresis. Separar el horizonte del detalle atómico del de los orgánulos. Si falta presupuesto, degradar primero la periferia.

Se completa cuando la geometría enviada disminuye al ocultar regiones, sin agujeros, parpadeos ni cambios de tamaño o identidad al cruzar límites.

### 3 · Carga progresiva y GPU

Mover generación pesada a un Web Worker con WASM y buffers transferibles. Priorizar lo visible y próximo. Precargar en la dirección de vuelo según velocidad y latencia. Cancelar solicitudes obsoletas. Mantener la representación anterior hasta que llegue la siguiente. Reutilizar buffers GPU y limitar las transferencias por fotograma.

Se completa al volar diez minutos con giros, frenadas y Shift sin crecimiento sostenido de memoria. En reposo no deben reconstruirse ni transferirse regiones estáticas.

### 4 · Física y persistencia

Integrar el ADN de 100 pares como prueba de entidad activa entre regiones. Mantener paso fijo y un margen de interacción. Separar actividad de visibilidad. Definir por proceso si se suspende, avanza de forma resumida o conserva detalle fuera de cámara.

Se completa al atravesar una frontera durante la apertura, alejarse, descargar la región y volver sin perder estado, selección ni continuidad de las uniones.

### 5 · Integración biológica gradual

Comenzar por un volumen del nucleoplasma. Sustituir las plantillas de prueba por componentes con procedencia documentada y densidades apropiadas para el tipo celular elegido. Ampliar después al citoplasma y a los orgánulos. Mantener distinguibles las coordenadas experimentales, las reconstrucciones y las muestras visuales.

## Presupuestos iniciales que se deben validar

- 1920 × 1080 píxeles internos. Aspirar a p95 ≤ 16,7 ms y p99 ≤ 33,3 ms en movimiento sostenido. Registrar hardware, navegador y resolución.
- Techo inicial de 50 000 instancias atómicas detalladas por fotograma. Comparar 20 000, 50 000 y 80 000. Medir aparte superficies, píxeles cubiertos y transparencia.
- Probar 256 MiB de caché CPU y 128 MiB de recursos GPU para la capa procedural. Registrar por separado la memoria temporal y WASM.
- Limitar inicialmente el trabajo incremental del hilo principal a 2 ms por fotograma.
- Buscar menos del 10 % de variación del p95 y la memoria residente entre 8³ y 32³ con la misma vecindad visible. Revisar los presupuestos con mediciones.

## Primer hito

Completar las etapas 0 y 1 antes de ampliar la escena. Entregar una comparación de legibilidad, un recorrido reproducible, pruebas de identidad y una tabla de coste por volumen. Usar esos resultados para fijar la niebla y los niveles de detalle.

