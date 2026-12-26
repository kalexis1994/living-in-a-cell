# Living in a Cell

Estas pautas rigen todo el proyecto.

- Elige nombres en inglés que expliquen la intención de archivos, módulos, estructuras, clases, funciones y variables. Usa las convenciones idiomáticas de cada lenguaje. Reserva las siglas para términos establecidos como PDB y ADN.
- Mantén en Rust las entidades químicas, la lectura de estructuras y la cámara. El DOM, los eventos del navegador y WebGL2 viven en web/. Los shaders se ocupan de la apariencia.
- Separa las responsabilidades. Prefiere funciones pequeñas, interfaces explícitas, composición y módulos reutilizables. Evita estado global mutable, dependencias circulares y abstracciones sin un uso concreto.
- Conserva los identificadores de origen. Un índice de instancia gráfica es transitorio. Las relaciones químicas deben poder consultarse sin inferirlas a partir de colores, radios o proximidad.
- Usa nanómetros y segundos. Convierte unidades al importar. Documenta procedencia, convenciones, omisiones y aproximaciones. No modifiques dimensiones para mejorar el encuadre.
- Mantén los datos de las estructuras independientes de las decisiones visuales. Distingue propiedades del elemento, del átomo y del residuo. Documenta cualquier modelo físico nuevo y sus límites.
- Evita reconstruir geometrías estáticas por fotograma. Mide antes de optimizar. Añade pruebas para transformaciones, identidad, unidades y selección cuando cambien.
- Ejecuta cargo fmt --check, cargo clippy --all-targets -- -D warnings y cargo test. Reconstruye WebAssembly y verifica en navegador las rutas afectadas. No edites web/pkg a mano.

- Mantén un motor propio. Programa directamente la simulación, la cámara, el renderizador WebGL2, los shaders y la gestión de detalle. Evita Three.js, motores de juego y motores de físicas externos. Declara por separado las bibliotecas auxiliares y las herramientas de preparación de datos.
- Separa el estado físico de la visibilidad y de los índices de dibujo. Prueba suspensión, reactivación, continuidad de las uniones y persistencia de la identidad al atravesar segmentos.
Para las iteraciones locales, actualiza el visor en localhost y verifica la navegación. Genera un ZIP solo cuando el usuario lo solicite.
- La cámara, la navegación y la pausa pertenecen al mundo celular. Carga cada inspector bajo demanda. Los controles de una molécula u orgánulo deben aparecer solo en su contexto. Mantén la vista celular como entrada y distingue las aproximaciones visuales de los datos experimentales.
- Conserva una sola escala espacial y la continuidad de la cámara en el mundo. Abrir y cerrar inspectores no debe cambiar el encuadre. En vuelo libre, la rueda cambia la velocidad de desplazamiento sin modificar el tamaño de los objetos.
- Cámara en primera persona. Clic para capturar el ratón, Esc para liberarlo, WASD y Q/E para volar. La rueda solo ajusta la velocidad. Shift la triplica mientras se mantiene pulsada. Evita controles orbitales, zoom de rueda y reglas de escala variables. La variación procedural debe depender de una semilla reproducible y preservar las dimensiones y la identidad molecular.
