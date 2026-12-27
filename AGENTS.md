# Living in a Cell

These guidelines apply throughout the project.

- Write all source code, identifiers, comments, diagnostics, tests and development documentation in English. Use idiomatic names that express intent. Reserve abbreviations for established terms such as DNA and PDB. Only user interface copy is multilingual. Keep translations in locale resources and keep internal identifiers independent of language.
- Keep chemistry, structure parsing, simulation and camera logic in Rust. Keep the DOM, browser events and WebGL2 in web/. Shaders control appearance.
- Separate responsibilities. Prefer small functions, explicit interfaces, composition and reusable modules. Avoid mutable global state, circular dependencies and abstractions without a concrete use.
- Preserve source identifiers. Draw indices are transient. Make chemical relationships queryable independently of colors, radii and proximity.
- Use nanometers and seconds. Convert units on import. Document sources, conventions, omissions and approximations. Preserve dimensions regardless of framing.
- Keep structural data independent of visual choices. Distinguish element, atom and residue properties. Document new physical models and their limits.
- Avoid rebuilding static geometry each frame. Measure before optimizing. Test transforms, identity, units and picking when they change.
- Run cargo fmt --check, cargo clippy --all-targets -- -D warnings and cargo test. Rebuild WebAssembly and check affected routes in a browser. Never edit web/pkg manually.
- Maintain a custom engine. Implement simulation, camera, WebGL2 rendering, shaders and detail management directly. Avoid Three.js, game engines and external physics engines. List helper libraries and data preparation tools separately.
- Separate physical state from visibility and draw indices. Test suspension, reactivation, joint continuity and persistent identity across segment boundaries.
- For local iterations update the localhost viewer and verify navigation. Create ZIP archives only on request.
- The cell world owns the camera, navigation and pause state. Load inspectors on demand. Show molecule and organelle controls only in context. Keep the cell view as the entry point and distinguish visual approximations from experimental data.
- Maintain a single spatial scale and continuous world camera. Opening and closing inspectors must preserve framing. In free flight the wheel adjusts travel speed while preserving object sizes.
- Use first-person controls. Click to capture the mouse, Esc to release, WASD and Q/E to fly. The wheel adjusts speed only. Holding Shift triples speed. Avoid orbital controls, wheel zoom and variable scale bars. Seed procedural variation reproducibly and preserve molecular dimensions and identity.
