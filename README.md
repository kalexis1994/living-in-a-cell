# Living in a Cell

[Open the interactive viewer](https://kalexis1994.github.io/living-in-a-cell/) · [Explore chromatin](https://kalexis1994.github.io/living-in-a-cell/?seed=17&fold=open#genome) · [Visit a nuclear pore](https://kalexis1994.github.io/living-in-a-cell/?seed=17#pore)

Use a WebGL2 browser. Click to capture the pointer, fly with WASD and Q/E,
adjust speed with the wheel, hold Shift to accelerate and press Esc to release.
Touch controls are available on mobile.

## GitHub Pages

The [deployment workflow](.github/workflows/pages.yml) rebuilds the nucleotide
fields and Rust WebAssembly module on pushes to `main`. It loads the generated
module and creates a camera. `python tools/prepare_pages.py` stages the contents
of `web/` in `target/pages/` for upload. It embeds the shader sources in the
entry page and preloads static modules. Keep the Pages source
set to **GitHub Actions** and use **Run workflow** on `main` to redeploy.
When updating `wasm-bindgen`, update the matching CLI version and Linux archive
checksum in the workflow. Keep asset URLs relative to the project directory.

The world starts with seeded chromosome territories, a coarse density field
and the active simulation clock. It fetches 1KX5 within 1.75 nuclear radii of
the center or on a chromosome visit. The separate 7R5J scaffold loads near
a pore or on an explicit pore visit. Each resource stays resident for the
session. These thresholds control streaming only. A fast flight can reach
the detailed region while a download is still pending.

## Laboratorio procedural

Run `python serve.py` from the repository root and open the [local laboratory](http://localhost:8765/lab.html) or enter from the cell viewer. The server listens on loopback by default.

Clic para capturar el ratón, WASD y Q/E para volar, rueda para graduar la velocidad, Shift para triplicarla, H para ocultar paneles y R para regresar al inicio. Un segundo clic identifica el átomo bajo la mira. Esc libera el ratón. Los límites de la cuadrícula contienen la cámara.

Elige población, presupuesto y materia. El botón Comparar ejecuta nueve recorridos automáticos y permite descargar JSON. Mantén la pestaña visible y el tamaño de la ventana constante durante la prueba. Los tres tamaños se comparan bajo el presupuesto y modo elegidos. La escala de concentración es artificial. Se contabilizan por separado población virtual, referencias en caché e instancias enviadas.

[Mediciones y metodología](docs/benchmarks/README.md)

## Explorar la célula

Run `python serve.py` from this directory and open http://127.0.0.1:8765/ with WebGL2. The development server disables caching so the browser loads matching shaders, JavaScript and WebAssembly after each rebuild. Use `--port 8766` if the default port is occupied. Press Ctrl+C to stop the server.

La vista inicial representa una célula humana nucleada genérica de unos 20 µm con un núcleo de unos 6 µm. Son dimensiones elegidas para esta demostración. El núcleo, la cromatina periférica, el nucléolo, las mitocondrias y el ribosoma son aproximaciones visuales procedurales. El ciclo del ribosoma es ilustrativo e independiente del ADN. La cámara recorre un espacio común en nm y los marcadores inferiores ofrecen encuadres opcionales. Las membranas son atravesables.

La navegación es en primera persona. Haz clic en la escena o pulsa F para capturar el cursor. Gira con el ratón, vuela con WASD, baja con Q y sube con E. Esc libera el cursor. La rueda cambia únicamente la velocidad base, entre 0,01 nm/s y 100 µm/s. Mantén Shift para triplicarla temporalmente. El indicador muestra el valor efectivo. V o un clic sobre el indicador recuperan la velocidad adaptativa. R recupera el encuadre.

Desde el exterior avanza hacia el centro para encontrar el fragmento. Para inspeccionarlo usa la mira y haz clic o selecciona ADN. Frontal, Axial y Completa son encuadres explícitos. Abrir el panel o cerrarlo mantiene la posición. Otra célula recarga la escena con una nueva semilla reproducible en la URL (?seed=18). Varían los contornos, la cromatina periférica y la distribución de orgánulos. Los puntos de interés mantienen posiciones estables. La variación no modifica el ADN.

El tamaño nominal se eligió como ejemplo de célula humana y no representa todos los tipos celulares. Referencias de escala [Exploratorium](https://www.exploratorium.edu/snacks/how-many-hela) y [Mechanics of the Nucleus](https://pmc.ncbi.nlm.nih.gov/articles/PMC4600468/).

La ruta /cell.html conserva el prototipo esquemático previo, independiente del modelo molecular.

## Modelo de 100 pares

El control Par elige dónde aplicar la apertura. Frontal centra el par indicado. Abrir aplica una fuerza local, Cerrar la retira y Recorrer desplaza la apertura a tres pares por segundo de reproducción. Detener mantiene la apertura en ese lugar. Completa muestra toda la estructura. Frontal vuelve al lugar elegido. El inspector permite resaltar también el par complementario.

La cadena A repite el motivo de 1BNA hasta completar 100 posiciones. La cadena B es la complementaria antiparalela. Se numeran ambas desde su propio extremo 5′. El par 1 contiene A1 y B100. El código de átomo generado pertenece a este modelo. El archivo 1BNA conserva su propia numeración. Hay 200 nucleótidos, 198 grupos fosfato y 4094 átomos sin hidrógenos. La separación de centros es 0,34 nm. Entre los centros de los pares extremos hay 99 pasos o 33,66 nm. Se modelan 10,5 pares por vuelta.

Las cuatro plantillas proceden de un ajuste geométrico por mínimos cuadrados a los residuos internos de 1BNA, con simetría entre hebras y restricciones de distancias internas, adyacentes y cruzadas. El modelo generado es idealizado. El archivo web/structures/nucleotide_templates.pdb contiene cuatro plantillas independientes en coordenadas locales. Para regenerarlo de forma opcional se usa python tools/fit_templates.py con NumPy y SciPy. El visor solo necesita el módulo WebAssembly compilado.

## Física y niveles de detalle

Rust integra una separación y una fase angular amortiguadas por par a pasos de 1/120 s. Al abrirse dos pares vecinos, disminuye su giro relativo preferido. Los pares reciben torques opuestos y un término restaurador local representa el entorno. La proyección del esqueleto mantiene además una separación aproximada entre oxígenos del fosfato. Se acoplan vecinos y se usan rigideces relativas distintas para A-T y G-C. Cada nucleótido se trata como cuerpo rígido. Una proyección iterativa de distancias mantiene las 198 uniones O3′–P. La zona móvil aproxima la acción de apertura. Todavía no se modelan la ARN polimerasa, el superenrollamiento global, los choques entre todos los átomos, el solvente ni la transcripción. Los coeficientes son ilustrativos y el tiempo de reproducción no corresponde a una cinética experimental.

El gráfico muestra el giro relativo de los marcos de pares consecutivos. La línea horizontal representa 360°/10,5 y el punto indica el paso seleccionado. El par 100 usa el paso 99–100. La curva se calcula solo para los pasos activos y sus bordes. El modelo permite un desenrollamiento parcial y recuperación local. No conserva un número de enlace global.

Se actualiza la región perturbada y un margen. Por encima de 14 nm del foco se conserva el estado y se suspende la física. Por debajo de 11 nm se reanuda sin recuperar los pasos omitidos. Un salto explícito a un par fuera de la región activa inicia otro ensayo y restablece el anterior. En reposo no se integran fuerzas.

Diez segmentos contiguos de diez pares mantienen sus límites espaciales. Se descartan del dibujo los segmentos fuera de cámara. La iluminación interpola entre 8 y 24 vecinos según el diámetro proyectado de cada átomo, entre 9 y 22 píxeles. La lista aproximada de vecinos se elige en reposo y sus coordenadas se actualizan al moverse. Se conserva la geometría CPK en todos los niveles. Los datos de los 4094 átomos permanecen en memoria. La carga bajo demanda y las mallas simplificadas quedan para cadenas mayores.

El motor usa Rust, WebAssembly, JavaScript, WebGL2 y GLSL propios. glam aporta álgebra lineal y wasm-bindgen proporciona la interfaz web.

## Referencia experimental de 12 pares

[1BNA](https://www.rcsb.org/structure/1BNA), Drew y colaboradores, difracción de rayos X a 1,90 Å. [Archivo original](https://files.rcsb.org/download/1BNA.pdb) incluido en web/structures. Se leen registros ATOM de esta entrada, sin aguas ni hidrógenos reconstruidos. El lector está acotado a ADN canónico de un modelo sin ubicaciones alternativas ni códigos de inserción.

1 Å equivale a 0,1 nm. El centrado y la rotación son rígidos. Los radios de van der Waals de [Bondi](https://doi.org/10.1021/j100785a001) se expresan en nm. C 0,170 · O 0,152 · N 0,155 · P 0,180. La paleta CPK está ajustada para contraste. Las sombras aproximan la oclusión con 24 vecinos por átomo.

La referencia se abre en [1BNA](http://127.0.0.1:8765/?reference). La estructura contiene cadenas y nucleótidos con grupos de identificadores PDB. Por convención O3′ y O5′ se agrupan con el azúcar, P y OP1/OP2 con el fosfato. Es una clasificación de pertenencia. La referencia permanece estática para comparar con el modelo generado.

## Compilar

En este equipo Windows ejecuta `./build.ps1` con Rust stable MSVC, el destino wasm32-unknown-unknown y wasm-bindgen-cli 0.2.127. Para probar usa `cargo +stable-x86_64-pc-windows-msvc test`. En otras plataformas compila con `cargo build --release --target wasm32-unknown-unknown` y ejecuta `wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/living_in_a_cell.wasm`.







